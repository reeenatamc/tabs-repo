//! Lo que la interfaz necesita saber de la sesión, en tipos planos.
//!
//! Son datos de salida, sin comportamiento: se calculan a partir de la partitura y se
//! serializan tal cual. Viven aparte de [`crate::session`] porque son la forma del contrato
//! con el frontend y cambian por motivos distintos que las reglas de edición.

use serde::{Deserialize, Serialize};

use crate::model::BeatAddr;

/// Lo que necesita el frontend para pintarse tras cada cambio.
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SessionView {
    /// Partitura serializada, lista para alphaTab.
    pub tex: String,
    /// Título de la canción.
    pub title: String,
    /// Número de compases.
    pub bar_count: u32,
    /// Si hay algo que deshacer.
    pub can_undo: bool,
    /// Si hay algo que rehacer.
    pub can_redo: bool,
    /// Si hay cambios sin guardar.
    ///
    /// Sin este dato la interfaz no puede avisar antes de abrir otra canción, y una
    /// transcripción a medias se perdía en silencio: `can_undo` dice que hubo ediciones,
    /// no si están en disco.
    pub is_dirty: bool,
}

/// Estado de un compás para la interfaz.
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct BarView {
    /// Pulsos que ya existen.
    pub beats: Vec<BeatSummary>,
    /// Pulsos que caben en el compás según su indicación.
    ///
    /// Sin este dato el cursor no sabe cuándo cambiar de compás: un compás vacío tiene
    /// cero pulsos escritos, pero sigue teniendo sitio para cuatro negras.
    pub numerator: u8,
    /// Figura que vale un pulso.
    pub denominator: u8,
    /// Si las figuras escritas ya suman el compás entero.
    ///
    /// Es lo que decide cuándo la barra espaciadora salta al compás siguiente. Sin este
    /// dato el compás crecía sin límite y no había forma de avanzar escribiendo.
    pub is_full: bool,
    /// Qué parte del compás está escrita, de 0 a 1 o más si se pasó.
    ///
    /// Al transcribir es fácil dejar un compás a medias sin darse cuenta, falta una corchea
    /// y se sigue adelante, y entonces lo que se escribe después acaba dentro del compás
    /// incompleto. Mostrarlo evita ese lío antes de que ocurra.
    pub filled: f64,
}

/// Resumen de un pulso para la interfaz.
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct BeatSummary {
    /// Dónde está.
    pub addr: BeatAddr,
    /// Divisor de la redonda: 4 es negra.
    pub duration: u16,
    /// Puntillos.
    pub dots: u8,
    /// Si es silencio.
    pub is_rest: bool,
    /// Notas que suenan.
    pub notes: Vec<NoteSummary>,
}

/// Resumen de una nota para la interfaz.
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct NoteSummary {
    /// Cuerda, 1 es la más aguda.
    pub string: u8,
    /// Traste relativo a la cejilla.
    pub fret: u8,
    /// Técnicas activas, como máscara de bits.
    pub techniques: u32,
}

/// Propuesta de arreglo: la versión más difícil, sin aplicarla todavía.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ArrangementPreview {
    /// Detalle de lo que se hizo y cuánto subió la dificultad.
    pub arrangement: crate::transform::Arrangement,
    /// La versión adornada, lista para renderizar y escuchar.
    pub tex: String,
}
