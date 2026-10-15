//! Cuánto hay escrito en un compás y cuánto cabe.
//!
//! Está aparte porque es donde se decide qué se calcula exacto y qué en coma flotante, y
//! esa distinción es la que importa en todo el cálculo: si el compás está lleno se compara
//! con fracciones, y el porcentaje para pintar la barra es lo único que pasa por `f64`.

use crate::model::{Fraction, Note, Score, TimeSignature};

use super::view::{BeatSummary, NoteSummary};

/// Lo que hay escrito en un compás, pulso por pulso.
pub(super) fn beat_summaries(score: &Score, bar: u32) -> Vec<BeatSummary> {
    score
        .iter_beats()
        .filter(|(addr, _)| addr.bar == bar)
        .map(|(addr, beat)| BeatSummary {
            addr,
            duration: beat.duration as u16,
            dots: beat.dots,
            is_rest: beat.is_rest,
            notes: beat.notes.iter().map(note_summary).collect(),
        })
        .collect()
}

/// Una nota, en lo que necesita la interfaz.
fn note_summary(note: &Note) -> NoteSummary {
    NoteSummary {
        string: note.string,
        fret: note.fret,
        techniques: note.techniques.bits(),
    }
}

/// Cuánto cabe en un compás según su indicación, en redondas.
pub(super) fn capacity(signature: TimeSignature) -> Fraction {
    Fraction::new(
        u64::from(signature.numerator),
        u64::from(signature.denominator),
    )
}

/// Cuánto hay escrito en un compás, en redondas.
///
/// Se suma con aritmética racional exacta: con puntillos y tresillos, pasar por coma
/// flotante daría respuestas erráticas justo en el borde, que es donde importa saber si el
/// compás está lleno. Doce corcheas de tresillo valen exactamente un 4/4, y cada una es
/// 1/12, que en binario no se puede escribir.
pub(super) fn written(score: &Score, bar: u32) -> Fraction {
    score
        .iter_beats()
        .filter(|(addr, _)| addr.bar == bar && addr.voice == 0)
        .fold(Fraction::zero(), |acc, (_, beat)| {
            acc + beat.duration_in_whole_notes()
        })
}

/// Qué parte del compás está escrita, de 0 a 1 o más.
///
/// Esto sí va en coma flotante porque es un porcentaje para pintar. La decisión de si el
/// compás está lleno se toma comparando fracciones, nunca con este número.
pub(super) fn ratio(written: Fraction, capacity: Fraction) -> f64 {
    if capacity.as_f64() > 0.0 {
        written.as_f64() / capacity.as_f64()
    } else {
        0.0
    }
}
