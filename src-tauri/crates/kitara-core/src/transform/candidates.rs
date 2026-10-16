//! Dónde se puede adornar, y cuánto apetece hacerlo en cada sitio.
//!
//! Buscar es aparte de aplicar: así se puede ordenar por lo que conviene musicalmente antes
//! de tocar una sola nota.

use crate::model::{Duration, Score};

use super::plan::MoveKind;

/// Cuenta los pulsos con sonido de la partitura.
/// Un sitio donde cabe un arreglo concreto.
#[derive(Clone, Copy, Debug)]
pub(super) struct Candidate {
    pub(super) kind: MoveKind,
    pub(super) bar: usize,
    pub(super) beat: usize,
    /// Prioridad musical: cuanto más alta, mejor sitio. Ver [`musical_prior`].
    pub(super) prior: f32,
}

pub(super) fn count_beats(score: &Score) -> usize {
    score
        .iter_beats()
        .filter(|(_, beat)| !beat.is_rest && !beat.notes.is_empty())
        .count()
}

/// Prioridad musical de un sitio.
///
/// Codifica dónde un guitarrista metería el adorno de forma natural: al final de una
/// frase, en tiempo débil, y nunca de entrada en el primer ni en el último compás, que
/// son los que fijan la identidad de la pieza.
pub(super) fn musical_prior(score: &Score, bar: usize, beat: usize, beats_in_bar: usize) -> f32 {
    let mut prior = 0.5;

    let bar_count = score.bar_count() as usize;
    if bar == 0 || (bar_count > 1 && bar + 1 == bar_count) {
        prior -= 0.35;
    }
    // Final de frase: los últimos pulsos del compás son donde cae bien un adorno.
    if beats_in_bar > 1 && beat + 1 >= beats_in_bar {
        prior += 0.25;
    }
    // Los tiempos débiles admiten adornos mejor que los fuertes.
    if beat % 2 == 1 {
        prior += 0.15;
    }
    prior
}

/// Busca todos los sitios donde cabe algún arreglo.
pub(super) fn collect_candidates(score: &Score) -> Vec<Candidate> {
    let mut candidates = Vec::new();

    let Some(staff) = score.tracks.first().and_then(|track| track.staves.first()) else {
        return candidates;
    };

    for (bar_index, bar) in staff.bars.iter().enumerate() {
        let Some(voice) = bar.voices.first() else {
            continue;
        };
        let beats = &voice.beats;

        for (beat_index, beat) in beats.iter().enumerate() {
            if beat.is_rest || beat.notes.is_empty() {
                continue;
            }

            let prior = musical_prior(score, bar_index, beat_index, beats.len());
            let mut push = |kind: MoveKind, bonus: f32| {
                candidates.push(Candidate {
                    kind,
                    bar: bar_index,
                    beat: beat_index,
                    prior: prior + bonus,
                });
            };

            // Nota larga y sola: admite vibrato o partirse en dos.
            //
            // `Duration` se ordena de larga a corta, así que «al menos una negra» se
            // escribe `<= Quarter`. Escribirlo al revés dejaba fuera justamente a las
            // negras, que son la figura más común, y el motor se quedaba sin sus arreglos
            // de más impacto.
            if beat.notes.len() == 1 && beat.duration <= Duration::Quarter {
                push(MoveKind::Vibrato, 0.10);
                push(MoveKind::Subdivide, 0.0);
            }

            // Relación con la nota siguiente en la misma cuerda.
            let Some(next) = beats.get(beat_index + 1) else {
                continue;
            };
            if next.is_rest {
                continue;
            }

            for note in &beat.notes {
                let Some(next_note) = next.notes.iter().find(|n| n.string == note.string) else {
                    continue;
                };
                let distance = note.fret.abs_diff(next_note.fret);

                match distance {
                    1..=2 if note.fret > 0 && next_note.fret > 0 => push(MoveKind::Legato, 0.20),
                    3..=7 => push(MoveKind::Slide, 0.10),
                    _ => {}
                }

                // Un salto con sitio de sobra pide una nota de paso.
                if (2..=5).contains(&distance) && beat.duration <= Duration::Quarter {
                    push(MoveKind::PassingNote, 0.05);
                }
            }
        }
    }

    candidates
}
