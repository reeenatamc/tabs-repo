//! Pruebas de la sesión.
//!
//! Van en su propio archivo para que el módulo de reglas quepa en una pantalla, y operan
//! sobre [`Session`] directamente: aquí no hay candados ni aplicación que montar, que es
//! justo lo que se ganó al traerla al núcleo.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Mutex;

use crate::edit::EditCommand;
use crate::model::{Beat, BeatAddr, BeatId, Duration, Score, Tuplet};
use crate::ports::{SongEntry, SongStore, StoreError};

use super::{Session, SessionError};

fn sesion() -> Session {
    Session::opened(Score::new("Prueba", 4))
}

fn addr(beat: u32) -> BeatAddr {
    BeatAddr {
        track: 0,
        staff: 0,
        bar: 0,
        voice: 0,
        beat,
    }
}

fn poner_nota(session: &mut Session) -> Result<(), SessionError> {
    session
        .apply(&EditCommand::SetNote {
            addr: addr(0),
            string: 3,
            fret: 5,
        })
        .map_err(SessionError::from)
}

/// Llena el primer compás de corcheas de tresillo.
///
/// Doce son exactamente un 4/4, y cada una vale 1/12, que en binario no se puede escribir.
fn llenar_de_tresillos(session: &mut Session, cuantas: u64) {
    let voz = &mut session.score.tracks[0].staves[0].bars[0].voices[0];
    voz.beats = (0..cuantas)
        .map(|i| {
            let mut beat = Beat::rest(BeatId(100 + i), Duration::Eighth);
            beat.tuplet = Some(Tuplet {
                numerator: 3,
                denominator: 2,
            });
            beat
        })
        .collect();
}

#[test]
fn editar_deja_la_sesion_con_cambios_sin_guardar() {
    let mut session = sesion();
    assert!(
        !session.view().is_dirty,
        "recién abierta no hay nada que guardar"
    );

    poner_nota(&mut session).unwrap();

    assert!(
        session.view().is_dirty,
        "tras editar hay cambios sin guardar"
    );
}

#[test]
fn una_edicion_tira_la_propuesta_de_arreglo_pendiente() {
    // La propuesta se calculó sobre la versión de antes; aceptarla después de editar
    // pisaba en silencio lo que se hubiera escrito en medio.
    let mut session = sesion();
    session.offer(session.score.clone());

    poner_nota(&mut session).unwrap();

    assert!(session.pending.is_none(), "la propuesta caducó al editar");
}

#[test]
fn editar_actualiza_el_alphatex_devuelto() {
    let mut session = sesion();
    let antes = session.view();
    assert!(!antes.can_undo);

    poner_nota(&mut session).unwrap();
    let despues = session.view();

    assert!(despues.can_undo, "tras editar se puede deshacer");
    assert!(
        despues.tex.contains("5.3"),
        "la nota aparece en el AlphaTex"
    );
    assert_ne!(antes.tex, despues.tex);
}

#[test]
fn una_edicion_invalida_no_deja_el_historial_a_medias() {
    let mut session = sesion();

    let error = session
        .apply(&EditCommand::SetNote {
            addr: addr(0),
            string: 9,
            fret: 0,
        })
        .unwrap_err();
    assert!(matches!(
        error,
        crate::edit::EditError::InvalidString { .. }
    ));

    assert!(
        !session.view().can_undo,
        "una operación fallida no entra en el historial"
    );
}

#[test]
fn aceptar_un_arreglo_se_puede_deshacer() {
    // Antes se reiniciaba el historial y no había vuelta atrás: si el arreglo no gustaba
    // después de oírlo entero, la versión propia ya no estaba.
    let mut session = sesion();
    poner_nota(&mut session).unwrap();
    let propia = session.score.clone();

    let mut adornada = propia.clone();
    adornada.meta.title = "Con arreglos".to_owned();
    session.offer(adornada);

    session.accept_pending().unwrap();
    let aceptada = session.view();
    assert_eq!(aceptada.title, "Con arreglos");
    assert!(aceptada.can_undo, "el arreglo entra en el historial");

    session.undo().unwrap();

    assert_eq!(
        session.score, propia,
        "deshacer devuelve la partitura de antes"
    );
}

#[test]
fn aceptar_sin_propuesta_avisa_en_vez_de_reventar() {
    let mut session = sesion();
    assert!(matches!(
        session.accept_pending().unwrap_err(),
        SessionError::NothingPending
    ));
}

#[test]
fn un_compas_lleno_de_tresillos_se_ve_lleno() {
    // Sumar 1/12 en coma flotante da 0,99999... y el compás se queda diciendo que le falta
    // algo para siempre. Es el caso que vigila que la suma use fracciones.
    let mut session = sesion();
    llenar_de_tresillos(&mut session, 12);

    let compas = session.bar_view(0);

    assert_eq!(compas.beats.len(), 12);
    assert!(compas.is_full, "doce tresillos llenan el 4/4");
    assert!(
        (compas.filled - 1.0).abs() < 1e-9,
        "y la barra de progreso llega al tope, salió {}",
        compas.filled
    );
}

#[test]
fn a_un_compas_de_tresillos_al_que_le_falta_uno_se_le_nota() {
    let mut session = sesion();
    llenar_de_tresillos(&mut session, 11);

    assert!(!session.bar_view(0).is_full, "falta un tresillo");
}

// ─────────────────────────────────────────── Almacén de mentira

/// Almacén de mentira, para probar los caminos que el disco no deja provocar.
///
/// Al disco no se le puede pedir que se llene, ni que falle a la tercera escritura. Sin
/// algo así, lo que pasa cuando guardar falla no se puede comprobar, y es justo donde se
/// pierde el trabajo.
struct AlmacenFalso {
    guardadas: Mutex<Vec<Score>>,
    fallo: Option<StoreError>,
}

impl AlmacenFalso {
    fn que_funciona() -> Self {
        Self {
            guardadas: Mutex::new(Vec::new()),
            fallo: None,
        }
    }

    fn que_falla(fallo: StoreError) -> Self {
        Self {
            guardadas: Mutex::new(Vec::new()),
            fallo: Some(fallo),
        }
    }

    fn cuantas_guardo(&self) -> usize {
        self.guardadas.lock().unwrap().len()
    }
}

impl SongStore for AlmacenFalso {
    fn load(&self, song: &str) -> Result<Score, StoreError> {
        match &self.fallo {
            Some(fallo) => Err(fallo.clone()),
            None => Ok(Score::new(song, 1)),
        }
    }

    fn save(&self, score: &mut Score) -> Result<String, StoreError> {
        if let Some(fallo) = &self.fallo {
            return Err(fallo.clone());
        }
        self.guardadas.lock().unwrap().push(score.clone());
        Ok("guardada".to_owned())
    }

    fn list(&self) -> Result<Vec<SongEntry>, StoreError> {
        match &self.fallo {
            Some(fallo) => Err(fallo.clone()),
            None => Ok(Vec::new()),
        }
    }
}

#[test]
fn si_guardar_falla_la_sesion_sigue_avisando_de_cambios_sin_guardar() {
    // El caso que no se podía escribir antes de tener el puerto, y el que importa: si la
    // marca se limpiara igual, la interfaz dejaría cerrar y la transcripción se iría
    // creyendo que estaba en disco.
    let mut session = sesion();
    poner_nota(&mut session).unwrap();

    let disco_lleno = AlmacenFalso::que_falla(StoreError::Failed {
        song: "Prueba".to_owned(),
        reason: "no queda sitio en el disco".to_owned(),
    });

    let error = session.save_in(&disco_lleno).unwrap_err();

    assert!(matches!(error, StoreError::Failed { .. }));
    assert!(
        session.view().is_dirty,
        "si el guardado falló, los cambios siguen sin guardar"
    );
}

#[test]
fn guardar_bien_limpia_la_marca_y_escribe_una_vez() {
    let mut session = sesion();
    let almacen = AlmacenFalso::que_funciona();

    poner_nota(&mut session).unwrap();
    assert!(session.view().is_dirty);

    let slug = session.save_in(&almacen).unwrap();

    assert_eq!(slug, "guardada");
    assert_eq!(almacen.cuantas_guardo(), 1, "se escribe una sola vez");
    assert!(
        !session.view().is_dirty,
        "tras guardar no quedan cambios pendientes"
    );
}

#[test]
fn una_cancion_corrupta_no_se_confunde_con_una_que_no_existe() {
    // Darlas por iguales es lo que hacía desaparecer el progreso: se daba por vacío lo que
    // estaba escrito pero ilegible, y se guardaba encima.
    let corrupta = AlmacenFalso::que_falla(StoreError::Damaged {
        song: "blackbird".to_owned(),
        reason: "falta una llave".to_owned(),
    });
    let ausente = AlmacenFalso::que_falla(StoreError::Missing {
        song: "blackbird".to_owned(),
    });

    assert!(matches!(
        corrupta.load("blackbird"),
        Err(StoreError::Damaged { .. })
    ));
    assert!(matches!(
        ausente.load("blackbird"),
        Err(StoreError::Missing { .. })
    ));
    assert_ne!(
        corrupta.load("blackbird").unwrap_err(),
        ausente.load("blackbird").unwrap_err()
    );
}
