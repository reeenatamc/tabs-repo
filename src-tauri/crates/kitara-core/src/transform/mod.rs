//! Motor de arreglos: hace una tablatura un poco más difícil sin desfigurarla.
//!
//! Resuelve el problema de partida: las tablaturas que circulan son o triviales o
//! imposibles, y falta el punto medio.
//!
//! Tres reglas protegen la identidad de la canción, y son lo que hace que «un poco»
//! signifique algo:
//!
//! 1. **Se reparten a lo ancho antes de insistir en un compás.** Se trabaja en pasadas:
//!    primero un arreglo por compás en los mejores sitios, y sólo si falta para el
//!    objetivo se permite un segundo. Sin esto la canción queda con un trozo recargado y
//!    el resto igual que estaba.
//! 2. **Al menos el 40 % de los pulsos queda intacto.** Sin este suelo no se obtiene la
//!    misma canción más difícil, se obtiene otra canción.
//! 3. **Nunca se quita ni se cambia una nota original.** Se adorna y se añade; reescribir
//!    la melodía sería otra cosa.
//!
//! Los arreglos activos son los de bajo riesgo: ligados, arrastres, vibrato,
//! subdivisiones y notas de paso. Los que cambian el carácter del arreglo —doblar
//! octavas, dobles cuerdas, terceras— no entran aquí todavía.

pub mod candidates;
pub mod moves;
pub mod plan;

#[cfg(test)]
mod tests;

pub use plan::{AppliedMove, Arrangement, Options};

use plan::MoveKind;

use crate::difficulty::{evaluate, Difficulty};
use crate::model::Score;

use candidates::{collect_candidates, count_beats};
use moves::apply_move;

/// Hace la partitura un poco más difícil.
///
/// Devuelve la partitura modificada junto con el detalle de lo que se hizo, para que se
/// pueda revisar arreglo por arreglo antes de quedársela.
#[must_use]
pub fn embellish(score: &Score, options: Options) -> (Score, Arrangement) {
    let baseline: Difficulty = evaluate(score);
    let total_beats = count_beats(score);

    let mut working = score.clone();
    let mut applied: Vec<AppliedMove> = Vec::new();
    let mut touched_beats = 0_usize;
    // Cuántos arreglos lleva cada compás, para repartirlos en vez de amontonarlos.
    let bar_slots = score.bar_count() as usize + 1;
    let mut moves_per_bar: Vec<usize> = vec![0; bar_slots];
    // Qué tipos de arreglo lleva ya cada compás. Un compás con cuatro ligados seguidos
    // no suena a arreglo, suena a tic: la variedad es parte de que quede bien.
    let mut kinds_per_bar: Vec<Vec<MoveKind>> = vec![Vec::new(); bar_slots];

    let target = baseline.score * (1.0 + options.target_delta);
    let max_touched = ((1.0 - options.min_untouched) * total_beats as f32).floor() as usize;

    // Se trabaja en pasadas: en la primera, un arreglo por compás y sólo en los mejores
    // sitios. Si aún falta para el objetivo, otra vuelta permitiendo un segundo arreglo
    // por compás, y así.
    //
    // Repartir a lo ancho antes que insistir en un compás es lo que evita que la canción
    // quede con un trozo recargado y el resto igual que estaba.
    'passes: for pass in 0..options.max_moves_per_bar {
        if evaluate(&working).score >= target || touched_beats >= max_touched {
            break;
        }

        // Se vuelven a buscar los sitios en cada pasada: los arreglos que añaden notas
        // corren los pulsos siguientes, así que las posiciones de la pasada anterior ya
        // no valdrían.
        let mut candidates = collect_candidates(&working);
        // El orden es por criterio musical, no por cuánta dificultad añade: el objetivo
        // es que el arreglo suene bien, no que el número suba rápido.
        candidates.sort_by(|a, b| b.prior.total_cmp(&a.prior));

        for candidate in candidates {
            if touched_beats >= max_touched {
                break 'passes;
            }
            if evaluate(&working).score >= target {
                break 'passes;
            }
            // En la pasada N cada compás admite como mucho N+1 arreglos.
            if moves_per_bar.get(candidate.bar).copied().unwrap_or(0) > pass {
                continue;
            }
            // Cada tipo de arreglo, una vez por compás. Sin esto gana siempre el mismo
            // —el de mayor prioridad— y el compás acaba con cuatro ligados idénticos.
            if kinds_per_bar
                .get(candidate.bar)
                .is_some_and(|kinds| kinds.contains(&candidate.kind))
            {
                continue;
            }

            let current = evaluate(&working);
            let mut attempt = working.clone();
            if !apply_move(&mut attempt, candidate) {
                continue;
            }
            let result = evaluate(&attempt);

            // Un arreglo se juzga por lo que le hace a SU compás, no al total.
            //
            // Medirlo contra la puntuación global lo diluye entre todos los compases
            // hasta volverlo indistinguible del ruido, y entonces se descartan uno tras
            // otro arreglos que sí estaban haciendo su trabajo.
            let bar_before = current.per_bar.get(candidate.bar).copied().unwrap_or(0.0);
            let bar_after = result.per_bar.get(candidate.bar).copied().unwrap_or(0.0);
            if bar_after <= bar_before + 0.05 {
                continue;
            }

            working = attempt;
            touched_beats += 1;
            if let Some(count) = moves_per_bar.get_mut(candidate.bar) {
                *count += 1;
            }
            if let Some(kinds) = kinds_per_bar.get_mut(candidate.bar) {
                kinds.push(candidate.kind);
            }

            applied.push(AppliedMove {
                move_id: candidate.kind.id().to_owned(),
                bar: candidate.bar as u32 + 1,
                description: candidate.kind.describe().to_owned(),
                delta: result.score - current.score,
            });
        }
    }

    let after = evaluate(&working).score;
    let untouched_ratio = if total_beats == 0 {
        1.0
    } else {
        1.0 - (touched_beats as f32 / total_beats as f32)
    };

    (
        working,
        Arrangement {
            before: baseline.score,
            after,
            moves: applied,
            untouched_ratio,
        },
    )
}
