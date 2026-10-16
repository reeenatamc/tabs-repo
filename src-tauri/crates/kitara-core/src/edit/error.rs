//! Por qué se rechaza una edición.
//!
//! Cada variante es una condición que la interfaz puede explicar: no se devuelve un texto
//! suelto porque el frontend necesita saber qué pasó para decidir qué enseñar.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::model::BeatAddr;

/// Fallos posibles al editar.
#[derive(Debug, Error, Serialize, Deserialize, PartialEq, Eq)]
pub enum EditError {
    /// La pista, pentagrama, compás o voz no existe.
    #[error("la posición {0:?} no existe en la partitura")]
    InvalidAddress(BeatAddr),
    /// La cuerda no existe en la afinación de la pista.
    #[error("la cuerda {string} no existe: el instrumento tiene {available}")]
    InvalidString {
        /// Cuerda pedida.
        string: u8,
        /// Cuerdas disponibles.
        available: u8,
    },
    /// El traste supera los del instrumento.
    #[error("el traste {fret} supera los {max} del instrumento")]
    FretOutOfRange {
        /// Traste pedido.
        fret: u8,
        /// Traste máximo.
        max: u8,
    },
    /// Se intentó quitar algo que no estaba.
    #[error("no hay nada que quitar en esa posición")]
    NothingToRemove,
}
