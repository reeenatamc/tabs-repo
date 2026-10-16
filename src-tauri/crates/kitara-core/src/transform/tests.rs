//! Pruebas del arreglo automático.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{embellish, Options};
use crate::difficulty::evaluate;
use crate::model::{Beat, BeatId, Duration, Note, NoteId, Score};

/// Número de compases de la pieza de prueba.
const BARS: usize = 8;

/// Una escala que sube y baja por la tercera cuerda, ocho compases de negras.
///
/// Ocho compases y no cuatro porque las reglas de reparto necesitan sitio para poder
/// elegir; con una pieza diminuta no se distingue el criterio de la falta de opciones.
fn scale() -> Score {
    let mut score = Score::new("Escala", BARS as u32);
    score.meta.tempo_bpm = 100.0;
    let frets = [0_u8, 2, 4, 5, 7, 9, 11, 12];

    for bar in 0..BARS {
        let beats: Vec<Beat> = (0..4)
            .map(|i| {
                // Sube en los compases pares y baja en los impares.
                let step = if bar % 2 == 0 { i } else { 3 - i };
                let mut beat = Beat::new(BeatId(0), Duration::Quarter);
                beat.notes.push(Note::new(
                    NoteId(0),
                    3,
                    frets[(bar / 2 * 2 + step) % frets.len()],
                ));
                beat
            })
            .collect();
        score.tracks[0].staves[0].bars[bar].voices[0].beats = beats;
    }
    score.assign_missing_ids();
    score
}

#[test]
fn la_version_adornada_se_acerca_al_objetivo_pedido() {
    // Regresión: comprobar sólo `después > antes` dejaba pasar un único arreglo que
    // movía la dificultad en milésimas. La versión adornada tiene que notarse.
    let original = scale();
    let options = Options::default();
    let (_, result) = embellish(&original, options);

    let achieved = (result.after - result.before) / result.before;
    assert!(
        achieved >= options.target_delta * 0.5,
        "se pidió +{:.0} % y sólo se logró +{:.1} % ({} → {})",
        options.target_delta * 100.0,
        achieved * 100.0,
        result.before,
        result.after
    );
    assert!(
        result.moves.len() >= 3,
        "con ocho compases deberían caber varios arreglos, salieron {}",
        result.moves.len()
    );
}

#[test]
fn no_se_pasa_mucho_del_objetivo() {
    // «Un poco más difícil» no puede acabar siendo el doble de difícil.
    let options = Options {
        target_delta: 0.15,
        ..Options::default()
    };
    let (_, result) = embellish(&scale(), options);
    let achieved = (result.after - result.before) / result.before;
    assert!(
        achieved <= options.target_delta * 2.0,
        "se pidió +15 % y salió +{:.0} %",
        achieved * 100.0
    );
}

#[test]
fn los_arreglos_no_son_todos_del_mismo_tipo() {
    // Cuatro ligados seguidos no suenan a arreglo, suenan a tic.
    let (_, result) = embellish(&scale(), Options::default());
    let tipos: std::collections::HashSet<&str> =
        result.moves.iter().map(|m| m.move_id.as_str()).collect();
    assert!(
        tipos.len() >= 2,
        "todos los arreglos fueron del mismo tipo: {tipos:?}"
    );
}

#[test]
fn ningun_compas_repite_el_mismo_tipo_de_arreglo() {
    let (_, result) = embellish(&scale(), Options::default());
    let mut vistos = std::collections::HashSet::new();
    for aplicado in &result.moves {
        assert!(
            vistos.insert((aplicado.bar, aplicado.move_id.clone())),
            "el compás {} repitió «{}»",
            aplicado.bar,
            aplicado.move_id
        );
    }
}

#[test]
fn se_respeta_el_suelo_de_pulsos_intactos() {
    let (_, result) = embellish(&scale(), Options::default());
    assert!(
        result.untouched_ratio >= 0.40,
        "sólo quedó intacto el {:.0} %",
        result.untouched_ratio * 100.0
    );
}

#[test]
fn los_arreglos_se_reparten_por_toda_la_pieza() {
    let (_, result) = embellish(&scale(), Options::default());

    let mut por_compas = std::collections::HashMap::new();
    for aplicado in &result.moves {
        *por_compas.entry(aplicado.bar).or_insert(0_usize) += 1;
    }

    // Ningún compás debe llevarse la mayor parte: si uno los concentra, la canción
    // queda con un trozo recargado y el resto igual que estaba.
    let maximo = por_compas.values().copied().max().unwrap_or(0);
    assert!(
        maximo <= 3,
        "un compás se llevó {maximo} arreglos: {por_compas:?}"
    );
    assert!(
        por_compas.len() >= 3,
        "los arreglos se concentraron en sólo {} compases",
        por_compas.len()
    );
}

#[test]
fn el_primer_arreglo_no_cae_en_un_extremo() {
    let (_, result) = embellish(&scale(), Options::default());
    // El primer y el último compás fijan la identidad de la pieza. Con suficientes
    // arreglos acaban tocándose, pero el criterio musical debe dejarlos para después.
    let Some(primero) = result.moves.first() else {
        panic!("debería haber arreglos");
    };
    assert!(
        primero.bar != 1 && primero.bar != BARS as u32,
        "el primer arreglo cayó en un extremo: compás {}",
        primero.bar
    );
}

#[test]
fn no_se_pierde_ninguna_nota_original() {
    // Adornar añade; nunca quita ni cambia lo que ya estaba.
    let original = scale();
    let (arranged, _) = embellish(&original, Options::default());

    let resultantes: Vec<(u8, u8)> = arranged
        .iter_beats()
        .flat_map(|(_, beat)| beat.notes.iter().map(|n| (n.string, n.fret)))
        .collect();

    for (_, beat) in original.iter_beats() {
        for note in &beat.notes {
            assert!(
                resultantes.contains(&(note.string, note.fret)),
                "se perdió la nota {}.{} de la versión original",
                note.fret,
                note.string
            );
        }
    }
}

#[test]
fn pedir_mas_dificultad_produce_mas_arreglos() {
    let (_, poco) = embellish(
        &scale(),
        Options {
            target_delta: 0.05,
            ..Options::default()
        },
    );
    let (_, bastante) = embellish(
        &scale(),
        Options {
            target_delta: 0.30,
            ..Options::default()
        },
    );
    assert!(
        bastante.moves.len() >= poco.moves.len(),
        "un pelín: {} arreglos; bastante: {}",
        poco.moves.len(),
        bastante.moves.len()
    );
}

#[test]
fn una_partitura_vacia_no_revienta() {
    let (result, arrangement) = embellish(&Score::new("Vacía", 4), Options::default());
    assert_eq!(arrangement.moves.len(), 0);
    assert!(evaluate(&result).score < f32::EPSILON);
}

#[test]
fn los_compases_siguen_cuadrando_tras_adornar() {
    // Partir una nota en dos mantiene la duración total: es lo que permite que el
    // compás siga sumando exactamente lo que debe.
    let original = scale();
    let (arranged, _) = embellish(&original, Options::default());

    for bar in 0..BARS {
        let total: crate::model::Fraction = arranged.tracks[0].staves[0].bars[bar].voices[0]
            .beats
            .iter()
            .fold(crate::model::Fraction::zero(), |acc, beat| {
                acc + beat.duration_in_whole_notes()
            });
        assert_eq!(
            total,
            crate::model::Fraction::new(4, 4),
            "el compás {} dejó de cuadrar",
            bar + 1
        );
    }
}
