//! Cómo está organizada la pieza en el tiempo: compases, tempo y secciones.

use serde::{Deserialize, Serialize};

use crate::pitch::KeySignature;

use super::{is_false, is_zero_u8};

/// Datos de un compás compartidos por todas las pistas.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct MasterBar {
    /// Posición del compás dentro de la partitura, empezando en cero.
    pub index: u32,
    /// Indicación de compás.
    pub time_signature: TimeSignature,
    /// Armadura.
    pub key_signature: KeySignature,
    /// Cambio de tempo que empieza en este compás.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tempo: Option<TempoChange>,
    /// Interpretación de swing.
    #[serde(default, skip_serializing_if = "TripletFeel::is_none")]
    pub triplet_feel: TripletFeel,
    /// Aquí abre una repetición.
    #[serde(default, skip_serializing_if = "is_false")]
    pub repeat_start: bool,
    /// Número de repeticiones. Cero significa que no cierra ninguna.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub repeat_count: u8,
    /// Máscara de casillas de final alternativo.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub alternate_endings: u8,
    /// Marcador de sección que empieza aquí.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<SectionMarker>,
    /// Compás sin pulso definido.
    #[serde(default, skip_serializing_if = "is_false")]
    pub free_time: bool,
    /// Compás de anacrusa.
    #[serde(default, skip_serializing_if = "is_false")]
    pub anacrusis: bool,
    /// Doble barra al final.
    #[serde(default, skip_serializing_if = "is_false")]
    pub double_bar: bool,
}

/// Indicación de compás, por ejemplo 4/4.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeSignature {
    /// Pulsos por compás.
    pub numerator: u8,
    /// Figura que vale un pulso.
    pub denominator: u8,
}

impl Default for TimeSignature {
    fn default() -> Self {
        Self {
            numerator: 4,
            denominator: 4,
        }
    }
}

/// Cambio de tempo.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TempoChange {
    /// Pulsaciones por minuto.
    pub bpm: f32,
    /// Etiqueta opcional, por ejemplo `"Lento"`.
    pub label: Option<String>,
}

/// Interpretación rítmica de swing.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TripletFeel {
    /// Sin swing: las figuras suenan tal como están escritas.
    #[default]
    None,
    /// Corcheas con swing de tresillo.
    Triplet8th,
    /// Semicorcheas con swing de tresillo.
    Triplet16th,
    /// Corcheas con puntillo.
    Dotted8th,
    /// Semicorcheas con puntillo.
    Dotted16th,
}

impl TripletFeel {
    /// ¿Es la interpretación recta, sin swing?
    #[must_use]
    pub fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }
}

/// Marcador de sección escrito sobre el compás.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SectionMarker {
    /// Texto visible, por ejemplo `"Coro"`.
    pub text: String,
    /// Abreviatura opcional, por ejemplo `"C"`.
    pub marker: Option<String>,
}

/// Sección lógica de la canción, para navegar y para repartir el presupuesto de arreglos.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Section {
    /// Identificador dentro de la partitura.
    pub id: u32,
    /// Tipo de sección.
    pub kind: SectionKind,
    /// Nombre visible, por ejemplo `"Coro 1"`.
    pub label: String,
    /// Primer compás de la sección, incluido.
    pub bar_start: u32,
    /// Compás siguiente al último, excluido.
    pub bar_end: u32,
}

/// Tipos de sección habituales en una canción.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionKind {
    /// Introducción.
    Intro,
    /// Estrofa.
    Verso,
    /// Pre-estribillo.
    PreCoro,
    /// Estribillo.
    Coro,
    /// Puente.
    Puente,
    /// Solo instrumental.
    Solo,
    /// Interludio.
    Interludio,
    /// Cierre.
    Outro,
    /// Cualquier otra cosa.
    Otro,
}

/// Punto de sincronía entre la partitura y un vídeo o audio externo.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct SyncPoint {
    /// Compás al que corresponde.
    pub bar_index: u32,
    /// Qué pasada por ese compás, contando repeticiones.
    pub occurence: u32,
    /// Posición dentro del compás, de 0.0 a 1.0.
    pub ratio_position: f32,
    /// Instante del medio externo, en milisegundos.
    pub millisecond_offset: f64,
}
