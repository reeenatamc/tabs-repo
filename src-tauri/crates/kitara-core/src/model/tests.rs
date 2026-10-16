//! Pruebas del modelo que cruzan varias piezas.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{Beat, BeatId, Duration, Fraction, Note, Score, TimeSignature, Tuplet};

#[test]
fn una_partitura_nueva_tiene_los_compases_pedidos() {
    let score = Score::new("Prueba", 8);
    assert_eq!(score.bar_count(), 8);
    assert_eq!(score.tracks.len(), 1);
    assert_eq!(score.tracks[0].staves[0].bars.len(), 8);
}

#[test]
fn los_identificadores_no_se_repiten() {
    let mut score = Score::new("Prueba", 1);
    let a = score.next_beat_id();
    let b = score.next_beat_id();
    let c = score.next_note_id();
    assert_ne!(a, b);
    assert_ne!(b.0, c.0);
}

#[test]
fn la_negra_dura_un_cuarto_de_redonda() {
    let beat = Beat::new(BeatId(1), Duration::Quarter);
    assert_eq!(beat.duration_in_whole_notes(), Fraction::new(1, 4));
}

#[test]
fn el_puntillo_agrega_la_mitad() {
    let mut beat = Beat::new(BeatId(1), Duration::Quarter);
    beat.dots = 1;
    // Negra con puntillo = 1/4 + 1/8 = 3/8.
    assert_eq!(beat.duration_in_whole_notes(), Fraction::new(3, 8));
}

#[test]
fn el_doble_puntillo_agrega_la_mitad_dos_veces() {
    let mut beat = Beat::new(BeatId(1), Duration::Quarter);
    beat.dots = 2;
    // 1/4 + 1/8 + 1/16 = 7/16.
    assert_eq!(beat.duration_in_whole_notes(), Fraction::new(7, 16));
}

#[test]
fn tres_corcheas_de_tresillo_valen_una_negra() {
    let mut total = Fraction::zero();
    for _ in 0..3 {
        let mut beat = Beat::new(BeatId(1), Duration::Eighth);
        beat.tuplet = Some(Tuplet {
            numerator: 3,
            denominator: 2,
        });
        total = total + beat.duration_in_whole_notes();
    }
    assert_eq!(
        total,
        Fraction::new(1, 4),
        "un tresillo de corcheas llena una negra exacta"
    );
}

#[test]
fn cuatro_negras_llenan_un_compas_de_cuatro_por_cuatro() {
    let signature = TimeSignature::default();
    let expected = Fraction::new(
        u64::from(signature.numerator),
        u64::from(signature.denominator),
    );

    let mut total = Fraction::zero();
    for _ in 0..4 {
        total = total + Beat::new(BeatId(1), Duration::Quarter).duration_in_whole_notes();
    }
    assert_eq!(total, expected);
}

#[test]
fn la_fraccion_se_simplifica() {
    assert_eq!(Fraction::new(2, 8), Fraction::new(1, 4));
    assert_eq!(Fraction::new(6, 4).numerator, 3);
}

#[test]
fn las_fracciones_se_comparan_sin_coma_flotante() {
    // Derivar `Ord` compararía el numerador primero y diría que 1/2 < 1/3.
    assert!(Fraction::new(1, 2) > Fraction::new(1, 3));
    assert!(Fraction::new(1, 3) < Fraction::new(1, 2));

    // Tres tresillos llenan el compás exactamente, y hay que verlo como igual.
    let tresillos = Fraction::new(1, 3) + Fraction::new(1, 3) + Fraction::new(1, 3);
    assert_eq!(tresillos, Fraction::new(1, 1));
    assert!(tresillos >= Fraction::new(1, 1), "el compás está lleno");

    // Faltando una corchea no está lleno, por poco que falte.
    let casi = Fraction::new(7, 8);
    assert!(casi < Fraction::new(1, 1));

    // Denominadores grandes: en `u64` el cruce desbordaría.
    assert!(Fraction::new(1, 3_000_000_000) < Fraction::new(1, 2_000_000_000));
}

#[test]
fn se_recorren_todos_los_pulsos_con_su_direccion() {
    let mut score = Score::new("Prueba", 2);
    let id = score.next_beat_id();
    let note_id = score.next_note_id();
    let mut beat = Beat::new(id, Duration::Quarter);
    beat.notes.push(Note::new(note_id, 1, 3));
    score.tracks[0].staves[0].bars[0].voices[0].beats.push(beat);

    let found: Vec<_> = score.iter_beats().collect();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0.bar, 0);
    assert_eq!(found[0].1.notes[0].fret, 3);
}
