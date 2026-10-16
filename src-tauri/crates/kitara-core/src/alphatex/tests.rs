//! Pruebas del emisor de AlphaTex.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::to_alphatex;
use crate::model::{Beat, BeatId, Duration, Note, NoteId, NoteTechniques, Score, TimeSignature};

/// Crea una partitura con un compás y los pulsos indicados.
fn score_with_beats(beats: Vec<Beat>) -> Score {
    let mut score = Score::new("Prueba", 1);
    score.meta.tempo_bpm = 90.0;
    score.tracks[0].staves[0].bars[0].voices[0].beats = beats;
    score
}

#[test]
fn se_escriben_los_metadatos() {
    let mut score = Score::new("Wish You Were Here", 1);
    score.meta.artist = Some("Pink Floyd".to_owned());
    score.meta.tempo_bpm = 63.0;

    let tex = to_alphatex(&score);
    assert!(tex.contains("\\title \"Wish You Were Here\""));
    assert!(tex.contains("\\artist \"Pink Floyd\""));
    assert!(tex.contains("\\tempo 63"));
}

#[test]
fn una_nota_se_escribe_traste_punto_cuerda() {
    let mut beat = Beat::new(BeatId(1), Duration::Quarter);
    beat.notes.push(Note::new(NoteId(2), 3, 5));
    let tex = to_alphatex(&score_with_beats(vec![beat]));
    assert!(
        tex.contains("5.3"),
        "traste 5 en la cuerda 3 se escribe 5.3; salió:\n{tex}"
    );
}

#[test]
fn un_acorde_va_entre_parentesis() {
    let mut beat = Beat::new(BeatId(1), Duration::Quarter);
    beat.notes.push(Note::new(NoteId(2), 3, 0));
    beat.notes.push(Note::new(NoteId(3), 2, 1));
    beat.notes.push(Note::new(NoteId(4), 1, 2));
    let tex = to_alphatex(&score_with_beats(vec![beat]));
    assert!(tex.contains("(0.3 1.2 2.1)"), "salió:\n{tex}");
}

#[test]
fn la_duracion_se_arrastra_y_solo_se_escribe_al_cambiar() {
    let beats = vec![
        Beat::new(BeatId(1), Duration::Quarter),
        Beat::new(BeatId(2), Duration::Quarter),
        Beat::new(BeatId(3), Duration::Eighth),
        Beat::new(BeatId(4), Duration::Eighth),
    ];
    let tex = to_alphatex(&score_with_beats(beats));
    assert_eq!(
        tex.matches(":4").count(),
        1,
        "la negra se declara una vez; salió:\n{tex}"
    );
    assert_eq!(
        tex.matches(":8").count(),
        1,
        "la corchea se declara una vez; salió:\n{tex}"
    );
}

#[test]
fn el_silencio_se_escribe_con_r() {
    let tex = to_alphatex(&score_with_beats(vec![Beat::rest(
        BeatId(1),
        Duration::Quarter,
    )]));
    assert!(tex.contains('r'));
}

#[test]
fn las_tecnicas_van_entre_llaves() {
    let mut beat = Beat::new(BeatId(1), Duration::Eighth);
    let mut note = Note::new(NoteId(2), 2, 5);
    note.techniques = NoteTechniques::HAMMER_PULL | NoteTechniques::VIBRATO;
    beat.notes.push(note);
    let tex = to_alphatex(&score_with_beats(vec![beat]));
    assert!(tex.contains("5.2{h v}"), "salió:\n{tex}");
}

#[test]
fn la_nota_muerta_lleva_equis_en_vez_de_traste() {
    let mut beat = Beat::new(BeatId(1), Duration::Eighth);
    let mut note = Note::new(NoteId(2), 4, 7);
    note.techniques = NoteTechniques::DEAD;
    beat.notes.push(note);
    let tex = to_alphatex(&score_with_beats(vec![beat]));
    assert!(tex.contains("x.4"), "salió:\n{tex}");
}

/// Cuenta los silencios que hay en las líneas de compás, ignorando la cabecera.
///
/// La cabecera trae letras `r` en palabras como `Guitarra` o `instrument`, así que
/// contarlas sobre el texto entero daría un número engañoso.
fn count_rests(tex: &str) -> usize {
    tex.lines()
        .filter(|line| line.trim_end().ends_with('|'))
        .flat_map(|line| line.split_whitespace())
        .filter(|token| *token == "r" || *token == "r|")
        .count()
}

#[test]
fn un_compas_vacio_se_rellena_con_silencios() {
    // Regresión: escribir un compás vacío como una barra suelta hacía que alphaTab
    // lo descartara, y una partitura de 4 compases se renderizaba como 1.
    let tex = to_alphatex(&Score::new("Prueba", 4));
    assert_eq!(
        tex.matches('|').count(),
        4,
        "cuatro compases; salió:\n{tex}"
    );
    assert_eq!(
        count_rests(&tex),
        16,
        "cuatro silencios por compás; salió:\n{tex}"
    );
}

#[test]
fn el_relleno_respeta_la_indicacion_de_compas() {
    let mut score = Score::new("Prueba", 1);
    score.master_bars[0].time_signature = TimeSignature {
        numerator: 6,
        denominator: 8,
    };
    let tex = to_alphatex(&score);
    assert!(
        tex.contains(":8"),
        "en 6/8 los silencios son de corchea; salió:\n{tex}"
    );
    assert_eq!(count_rests(&tex), 6, "seis silencios; salió:\n{tex}");
}

#[test]
fn cada_compas_termina_en_barra() {
    let score = Score::new("Prueba", 3);
    let tex = to_alphatex(&score);
    assert_eq!(
        tex.matches('|').count(),
        3,
        "tres compases, tres barras; salió:\n{tex}"
    );
}

#[test]
fn la_indicacion_de_compas_solo_se_escribe_al_cambiar() {
    let mut score = Score::new("Prueba", 3);
    score.master_bars[2].time_signature = TimeSignature {
        numerator: 3,
        denominator: 4,
    };
    let tex = to_alphatex(&score);
    assert!(
        tex.contains("\\ts 4 4"),
        "el compás inicial se declara; salió:\n{tex}"
    );
    assert!(
        tex.contains("\\ts 3 4"),
        "el cambio se declara; salió:\n{tex}"
    );
    assert_eq!(
        tex.matches("\\ts").count(),
        2,
        "sólo dos veces; salió:\n{tex}"
    );
}

#[test]
fn la_afinacion_se_escribe_de_aguda_a_grave() {
    let tex = to_alphatex(&Score::new("Prueba", 1));
    assert!(
        tex.contains("\\tuning E4 B3 G3 D3 A2 E2"),
        "la 1ª cuerda va primero; salió:\n{tex}"
    );
}

#[test]
fn la_cejilla_se_escribe_solo_si_existe() {
    let sin_cejilla = to_alphatex(&Score::new("Prueba", 1));
    assert!(!sin_cejilla.contains("\\capo"));

    let mut score = Score::new("Prueba", 1);
    score.tracks[0].capo = 3;
    assert!(to_alphatex(&score).contains("\\capo 3"));
}

#[test]
fn las_comillas_del_titulo_se_escapan() {
    let mut score = Score::new(r#"Cancion "rara""#, 1);
    score.meta.tempo_bpm = 100.0;
    let tex = to_alphatex(&score);
    assert!(tex.contains(r#"\"rara\""#), "salió:\n{tex}");
}
