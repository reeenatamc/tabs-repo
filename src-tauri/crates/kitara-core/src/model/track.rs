//! El armazón: pistas, pentagramas, compases y voces.

use serde::{Deserialize, Serialize};

use crate::pitch::Tuning;

use super::Beat;

/// Una pista instrumental.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Track {
    /// Nombre completo.
    pub name: String,
    /// Nombre abreviado, para los márgenes de la partitura.
    pub short_name: String,
    /// Programa General MIDI. 25 es guitarra de nailon, 26 de acero, 29 con distorsión.
    pub midi_program: u8,
    /// Canal MIDI.
    pub midi_channel: u8,
    /// Afinación del instrumento.
    pub tuning: Tuning,
    /// Traste donde está puesta la cejilla. Cero si no hay.
    pub capo: u8,
    /// Número de trastes del instrumento. Límite duro para el validador.
    pub fret_count: u8,
    /// Pentagramas de la pista.
    pub staves: Vec<Staff>,
}

impl Default for Track {
    fn default() -> Self {
        Self {
            name: "Guitarra".to_owned(),
            short_name: "Gtr".to_owned(),
            midi_program: 25,
            midi_channel: 0,
            tuning: Tuning::standard(),
            capo: 0,
            fret_count: 22,
            staves: vec![Staff::default()],
        }
    }
}

/// Un pentagrama dentro de una pista.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Staff {
    /// Mostrar notación estándar.
    pub show_standard: bool,
    /// Mostrar tablatura.
    pub show_tabs: bool,
    /// Compases. Su longitud coincide con la de [`Score::master_bars`].
    pub bars: Vec<Bar>,
}

impl Default for Staff {
    fn default() -> Self {
        Self {
            show_standard: false,
            show_tabs: true,
            bars: Vec::new(),
        }
    }
}

/// Un compás de un pentagrama.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Bar {
    /// Voces simultáneas. La voz cero existe siempre.
    pub voices: Vec<Voice>,
}

impl Default for Bar {
    fn default() -> Self {
        Self {
            voices: vec![Voice::default()],
        }
    }
}

/// Una voz dentro de un compás.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Voice {
    /// Pulsos en orden temporal.
    pub beats: Vec<Beat>,
}
