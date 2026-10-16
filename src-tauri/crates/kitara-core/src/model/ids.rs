//! Identificadores y direcciones: cómo se señala un sitio concreto de la partitura.

use serde::{Deserialize, Serialize};

// ─────────────────────────────────────────────────────────── Identificadores

/// Identificador estable de un pulso dentro de una partitura.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BeatId(pub u64);

/// Identificador estable de una nota dentro de una partitura.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NoteId(pub u64);

/// Dirección de un pulso: dónde vive dentro de la jerarquía.
///
/// Es lo que usan la interfaz de usuario y la capa de IA para señalar un sitio concreto.
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BeatAddr {
    /// Índice de pista.
    pub track: u32,
    /// Índice de pentagrama dentro de la pista.
    pub staff: u32,
    /// Índice de compás.
    pub bar: u32,
    /// Índice de voz dentro del compás.
    pub voice: u32,
    /// Índice del pulso dentro de la voz.
    pub beat: u32,
}
