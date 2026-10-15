//! Pruebas del progreso de práctica.
//!
//! Con un almacén de mentira: aquí no hace falta carpeta temporal, y los caminos de error
//! se pueden provocar, que es lo que no se podía hacer cuando esto vivía pegado al disco.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Mutex;

use crate::ports::{PracticeEntry, PracticeStore, StoreError};

use super::{toggle_bar, update, Change, Practice, Status};

/// Almacén en memoria, opcionalmente roto.
struct AlmacenFalso {
    guardado: Mutex<Option<Practice>>,
    fallo_al_leer: Option<StoreError>,
    fallo_al_guardar: Option<StoreError>,
}

impl AlmacenFalso {
    fn vacio() -> Self {
        Self {
            guardado: Mutex::new(None),
            fallo_al_leer: None,
            fallo_al_guardar: None,
        }
    }

    fn con(practice: Practice) -> Self {
        Self {
            guardado: Mutex::new(Some(practice)),
            fallo_al_leer: None,
            fallo_al_guardar: None,
        }
    }

    fn ilegible() -> Self {
        Self {
            guardado: Mutex::new(None),
            fallo_al_leer: Some(StoreError::Damaged {
                song: "blackbird".to_owned(),
                reason: "falta una llave".to_owned(),
            }),
            fallo_al_guardar: None,
        }
    }

    fn sin_sitio() -> Self {
        Self {
            guardado: Mutex::new(None),
            fallo_al_leer: None,
            fallo_al_guardar: Some(StoreError::Failed {
                song: "blackbird".to_owned(),
                reason: "no queda sitio en el disco".to_owned(),
            }),
        }
    }

    fn guardado(&self) -> Option<Practice> {
        self.guardado.lock().unwrap().clone()
    }
}

impl PracticeStore for AlmacenFalso {
    fn load(&self, _song: &str) -> Result<Practice, StoreError> {
        if let Some(fallo) = &self.fallo_al_leer {
            return Err(fallo.clone());
        }
        Ok(self.guardado.lock().unwrap().clone().unwrap_or_default())
    }

    fn save(&self, _song: &str, practice: &Practice) -> Result<(), StoreError> {
        if let Some(fallo) = &self.fallo_al_guardar {
            return Err(fallo.clone());
        }
        *self.guardado.lock().unwrap() = Some(practice.clone());
        Ok(())
    }

    fn list(&self) -> Result<Vec<PracticeEntry>, StoreError> {
        Ok(Vec::new())
    }
}

#[test]
fn una_cancion_sin_ensayar_empieza_de_cero() {
    let almacen = AlmacenFalso::vacio();
    let practice = update(&almacen, "blackbird", Change::default()).unwrap();

    assert_eq!(practice.status, Status::Sacando);
    assert_eq!(practice.tricky_bars, [] as [u32; 0]);
}

#[test]
fn lo_que_no_se_manda_no_se_toca() {
    // La interfaz cambia una cosa cada vez. Si lo omitido se borrara, mover el tempo
    // perdería los compases marcados.
    let almacen = AlmacenFalso::con(Practice {
        status: Status::Ensayando,
        tempo_bpm: 80.0,
        target_bpm: 120.0,
        tricky_bars: vec![3, 7],
    });

    let practice = update(
        &almacen,
        "blackbird",
        Change {
            tempo_bpm: Some(95.0),
            ..Change::default()
        },
    )
    .unwrap();

    assert!((practice.tempo_bpm - 95.0).abs() < f32::EPSILON);
    assert_eq!(practice.status, Status::Ensayando, "el estado no se tocó");
    assert!((practice.target_bpm - 120.0).abs() < f32::EPSILON);
    assert_eq!(practice.tricky_bars, [3, 7], "los compases siguen ahí");
}

#[test]
fn un_tempo_negativo_se_queda_en_cero() {
    // Llega de un campo de texto, así que puede llegar cualquier cosa.
    let almacen = AlmacenFalso::vacio();
    let practice = update(
        &almacen,
        "blackbird",
        Change {
            tempo_bpm: Some(-40.0),
            ..Change::default()
        },
    )
    .unwrap();

    assert!((practice.tempo_bpm - 0.0).abs() < f32::EPSILON);
}

#[test]
fn la_misma_tecla_marca_y_desmarca_el_compas() {
    let almacen = AlmacenFalso::vacio();

    let practice = toggle_bar(&almacen, "blackbird", 5).unwrap();
    assert_eq!(practice.tricky_bars, [5]);

    let practice = toggle_bar(&almacen, "blackbird", 5).unwrap();
    assert_eq!(practice.tricky_bars, [] as [u32; 0], "la segunda lo quita");
}

#[test]
fn los_compases_marcados_quedan_en_orden_y_sin_repetir() {
    let almacen = AlmacenFalso::vacio();

    for bar in [7, 2, 7, 4] {
        toggle_bar(&almacen, "blackbird", bar).unwrap();
    }

    // El 7 se marcó y se desmarcó, así que quedan el 2 y el 4, ordenados.
    assert_eq!(almacen.guardado().unwrap().tricky_bars, [2, 4]);
}

#[test]
fn un_progreso_ilegible_no_se_da_por_vacio() {
    // Es el fallo que borraba el trabajo: se daba por vacío lo que estaba escrito pero no
    // se entendía, y como la interfaz guarda en cuanto cambia algo, el vacío se escribía
    // encima. Y sin red, porque `practice/` no está en git.
    let almacen = AlmacenFalso::ilegible();

    let error = update(&almacen, "blackbird", Change::default()).unwrap_err();

    assert!(matches!(error, StoreError::Damaged { .. }));
    assert!(
        almacen.guardado().is_none(),
        "y sobre todo: no se escribió nada encima"
    );
}

#[test]
fn si_no_se_puede_guardar_se_avisa() {
    let almacen = AlmacenFalso::sin_sitio();

    let error = toggle_bar(&almacen, "blackbird", 3).unwrap_err();

    assert!(matches!(error, StoreError::Failed { .. }));
}
