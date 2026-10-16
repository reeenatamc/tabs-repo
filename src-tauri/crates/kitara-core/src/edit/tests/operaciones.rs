//! Pruebas de las operaciones: que hacen lo que dicen y que rechazan lo imposible.

use crate::edit::{apply, EditCommand, EditError, EditHistory};
use crate::model::{BeatAddr, Duration, NoteTechniques};

use super::{addr, score};

#[test]
fn poner_una_nota_crea_el_pulso_que_falte() {
    let mut score = score();
    // El pulso 2 no existe todavía: escribir hacia delante debe crearlo.
    apply(
        &mut score,
        &EditCommand::SetNote {
            addr: addr(0, 2),
            string: 3,
            fret: 5,
        },
    )
    .unwrap();

    let beat = score.beat_at(addr(0, 2)).expect("el pulso debería existir");
    assert_eq!(beat.notes.len(), 1);
    assert_eq!(beat.notes[0].fret, 5);
    assert!(!beat.is_rest, "poner una nota deja de ser silencio");

    // Los pulsos intermedios se crean como silencios.
    assert!(score.beat_at(addr(0, 0)).unwrap().is_rest);
    assert!(score.beat_at(addr(0, 1)).unwrap().is_rest);
}

#[test]
fn poner_dos_notas_en_la_misma_cuerda_sustituye() {
    let mut score = score();
    let at = addr(0, 0);
    apply(
        &mut score,
        &EditCommand::SetNote {
            addr: at,
            string: 3,
            fret: 5,
        },
    )
    .unwrap();
    apply(
        &mut score,
        &EditCommand::SetNote {
            addr: at,
            string: 3,
            fret: 7,
        },
    )
    .unwrap();

    let beat = score.beat_at(at).unwrap();
    assert_eq!(
        beat.notes.len(),
        1,
        "una cuerda no puede sonar dos veces a la vez"
    );
    assert_eq!(beat.notes[0].fret, 7);
}

#[test]
fn quitar_la_ultima_nota_deja_un_silencio() {
    let mut score = score();
    let at = addr(0, 0);
    apply(
        &mut score,
        &EditCommand::SetNote {
            addr: at,
            string: 4,
            fret: 2,
        },
    )
    .unwrap();
    apply(
        &mut score,
        &EditCommand::ClearString {
            addr: at,
            string: 4,
        },
    )
    .unwrap();

    let beat = score.beat_at(at).unwrap();
    assert_eq!(beat.notes.len(), 0, "el pulso queda sin notas");
    assert!(beat.is_rest, "un pulso sin notas es un silencio");
}

#[test]
fn no_se_aceptan_cuerdas_inexistentes() {
    let mut score = score();
    let error = apply(
        &mut score,
        &EditCommand::SetNote {
            addr: addr(0, 0),
            string: 7,
            fret: 0,
        },
    )
    .unwrap_err();
    assert_eq!(
        error,
        EditError::InvalidString {
            string: 7,
            available: 6
        }
    );
}

#[test]
fn no_se_aceptan_trastes_fuera_del_mastil() {
    let mut score = score();
    let error = apply(
        &mut score,
        &EditCommand::SetNote {
            addr: addr(0, 0),
            string: 1,
            fret: 30,
        },
    )
    .unwrap_err();
    assert_eq!(error, EditError::FretOutOfRange { fret: 30, max: 22 });
}

#[test]
fn la_cejilla_reduce_los_trastes_disponibles() {
    let mut score = score();
    score.tracks[0].capo = 5;
    // Con cejilla en 5, quedan 17 trastes por encima en un mástil de 22.
    apply(
        &mut score,
        &EditCommand::SetNote {
            addr: addr(0, 0),
            string: 1,
            fret: 17,
        },
    )
    .unwrap();
    let error = apply(
        &mut score,
        &EditCommand::SetNote {
            addr: addr(0, 0),
            string: 1,
            fret: 18,
        },
    )
    .unwrap_err();
    assert_eq!(error, EditError::FretOutOfRange { fret: 18, max: 17 });
}

#[test]
fn las_tecnicas_se_activan_y_se_deshacen() {
    let mut score = score();
    let mut history = EditHistory::new();
    let at = addr(0, 0);

    history
        .apply(
            &mut score,
            &EditCommand::SetNote {
                addr: at,
                string: 3,
                fret: 7,
            },
        )
        .unwrap();
    history
        .apply(
            &mut score,
            &EditCommand::SetTechnique {
                addr: at,
                string: 3,
                technique: NoteTechniques::HAMMER_PULL.bits(),
                on: true,
            },
        )
        .unwrap();

    assert!(score.beat_at(at).unwrap().notes[0]
        .techniques
        .contains(NoteTechniques::HAMMER_PULL));

    history.undo(&mut score).unwrap();
    assert!(!score.beat_at(at).unwrap().notes[0]
        .techniques
        .contains(NoteTechniques::HAMMER_PULL));
}

#[test]
fn quitar_un_pulso_y_deshacerlo_devuelve_sus_notas() {
    let mut score = score();
    let mut history = EditHistory::new();
    let at = addr(0, 0);

    // Un acorde de tres notas con una figura que no es la de por defecto.
    for (string, fret) in [(3_u8, 0_u8), (2, 1), (1, 0)] {
        history
            .apply(
                &mut score,
                &EditCommand::SetNote {
                    addr: at,
                    string,
                    fret,
                },
            )
            .unwrap();
    }
    history
        .apply(
            &mut score,
            &EditCommand::SetDuration {
                addr: at,
                duration: Duration::Half,
                dots: 1,
            },
        )
        .unwrap();

    history
        .apply(&mut score, &EditCommand::RemoveBeat { addr: at })
        .unwrap();
    history.undo(&mut score).unwrap();

    let beat = score.beat_at(at).expect("el pulso debe volver");
    assert_eq!(beat.notes.len(), 3, "vuelven las tres notas");
    assert_eq!(beat.duration, Duration::Half);
    assert_eq!(beat.dots, 1, "vuelve el puntillo");
}

#[test]
fn insertar_un_pulso_desplaza_los_siguientes() {
    let mut score = score();
    let at = addr(0, 0);
    apply(
        &mut score,
        &EditCommand::SetNote {
            addr: at,
            string: 1,
            fret: 1,
        },
    )
    .unwrap();
    apply(
        &mut score,
        &EditCommand::SetNote {
            addr: addr(0, 1),
            string: 1,
            fret: 2,
        },
    )
    .unwrap();

    apply(
        &mut score,
        &EditCommand::InsertBeat {
            addr: at,
            duration: Duration::Eighth,
        },
    )
    .unwrap();

    assert!(
        score.beat_at(at).unwrap().is_rest,
        "el hueco nuevo va al principio"
    );
    assert_eq!(
        score.beat_at(addr(0, 1)).unwrap().notes[0].fret,
        1,
        "lo anterior se corrió"
    );
    assert_eq!(score.beat_at(addr(0, 2)).unwrap().notes[0].fret, 2);
}

#[test]
fn las_operaciones_se_deserializan_desde_el_json_que_manda_la_interfaz() {
    // Regresión: `Duration` se serializaba como "Quarter" y las técnicas como texto,
    // así que la interfaz mandaba números y el lote entero fallaba antes de aplicarse.
    // El síntoma era desconcertante: escribir no hacía absolutamente nada.
    let json = r#"[
        {"kind":"set_note","addr":{"track":0,"staff":0,"bar":0,"voice":0,"beat":0},
         "string":3,"fret":5},
        {"kind":"set_duration","addr":{"track":0,"staff":0,"bar":0,"voice":0,"beat":0},
         "duration":8,"dots":1},
        {"kind":"set_technique","addr":{"track":0,"staff":0,"bar":0,"voice":0,"beat":0},
         "string":3,"technique":1,"on":true}
    ]"#;

    let commands: Vec<EditCommand> =
        serde_json::from_str(json).expect("la interfaz manda números, no nombres");

    let mut score = score();
    for command in &commands {
        apply(&mut score, command).unwrap();
    }

    let beat = score.beat_at(addr(0, 0)).unwrap();
    assert_eq!(
        beat.duration,
        Duration::Eighth,
        "la figura llegó como número"
    );
    assert_eq!(beat.dots, 1);
    assert!(beat.notes[0]
        .techniques
        .contains(NoteTechniques::HAMMER_PULL));
}

#[test]
fn una_figura_invalida_se_rechaza_al_deserializar() {
    let json = r#"{"kind":"set_duration","addr":{"track":0,"staff":0,"bar":0,"voice":0,
                   "beat":0},"duration":5,"dots":0}"#;
    assert!(
        serde_json::from_str::<EditCommand>(json).is_err(),
        "1/5 no es una figura rítmica"
    );
}

#[test]
fn una_direccion_invalida_da_error_y_no_toca_la_partitura() {
    let mut score = score();
    let bad = BeatAddr {
        track: 9,
        staff: 0,
        bar: 0,
        voice: 0,
        beat: 0,
    };
    let error = apply(
        &mut score,
        &EditCommand::SetNote {
            addr: bad,
            string: 1,
            fret: 0,
        },
    )
    .unwrap_err();
    assert_eq!(error, EditError::InvalidAddress(bad));
}
