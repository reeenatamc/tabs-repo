//! Pruebas del historial: deshacer, rehacer y en qué orden.

use crate::edit::{EditCommand, EditHistory};

use super::{addr, score};

#[test]
fn deshacer_devuelve_la_nota_anterior() {
    let mut score = score();
    let mut history = EditHistory::new();
    let at = addr(0, 0);

    history
        .apply(
            &mut score,
            &EditCommand::SetNote {
                addr: at,
                string: 3,
                fret: 5,
            },
        )
        .unwrap();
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
    assert_eq!(score.beat_at(at).unwrap().notes[0].fret, 7);

    assert!(history.undo(&mut score).unwrap());
    assert_eq!(
        score.beat_at(at).unwrap().notes[0].fret,
        5,
        "vuelve al traste anterior"
    );

    assert!(history.undo(&mut score).unwrap());
    assert!(
        score.beat_at(at).unwrap().notes.is_empty(),
        "vuelve a no haber nota"
    );
}

#[test]
fn rehacer_reaplica_lo_deshecho() {
    let mut score = score();
    let mut history = EditHistory::new();
    let at = addr(0, 0);

    history
        .apply(
            &mut score,
            &EditCommand::SetNote {
                addr: at,
                string: 2,
                fret: 3,
            },
        )
        .unwrap();
    history.undo(&mut score).unwrap();
    assert_eq!(
        score.beat_at(at).unwrap().notes.len(),
        0,
        "deshacer quita la nota"
    );

    assert!(history.redo(&mut score).unwrap());
    assert_eq!(score.beat_at(at).unwrap().notes[0].fret, 3);
}

#[test]
fn una_edicion_nueva_borra_lo_que_habia_para_rehacer() {
    let mut score = score();
    let mut history = EditHistory::new();

    history
        .apply(
            &mut score,
            &EditCommand::SetNote {
                addr: addr(0, 0),
                string: 1,
                fret: 1,
            },
        )
        .unwrap();
    history.undo(&mut score).unwrap();
    assert!(history.can_redo());

    history
        .apply(
            &mut score,
            &EditCommand::SetNote {
                addr: addr(0, 0),
                string: 1,
                fret: 9,
            },
        )
        .unwrap();
    assert!(!history.can_redo(), "la rama deshecha ya no tiene sentido");
}

#[test]
fn deshacer_sin_historial_no_falla() {
    let mut score = score();
    let mut history = EditHistory::new();
    assert!(
        !history.undo(&mut score).unwrap(),
        "devuelve false, no error"
    );
    assert!(!history.can_undo());
}

#[test]
fn un_lote_se_deshace_de_una_vez_y_en_orden_inverso() {
    let mut score = score();
    let mut history = EditHistory::new();
    let at = addr(0, 0);

    history
        .apply(
            &mut score,
            &EditCommand::Batch {
                commands: vec![
                    EditCommand::SetNote {
                        addr: at,
                        string: 3,
                        fret: 0,
                    },
                    EditCommand::SetNote {
                        addr: at,
                        string: 2,
                        fret: 1,
                    },
                    EditCommand::SetNote {
                        addr: at,
                        string: 1,
                        fret: 0,
                    },
                ],
            },
        )
        .unwrap();
    assert_eq!(score.beat_at(at).unwrap().notes.len(), 3);

    history.undo(&mut score).unwrap();
    assert!(
        score.beat_at(at).unwrap().notes.is_empty(),
        "el acorde entero se deshace junto"
    );
}
