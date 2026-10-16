//! El vocabulario del arreglo: qué movimientos existen, cuáles se hicieron y con qué
//! ajustes.
//!
//! Va aparte del algoritmo porque es lo que viaja a la interfaz: la persona tiene que poder
//! leer qué se le hizo a su pieza antes de aceptarlo.

use serde::{Deserialize, Serialize};

/// Un arreglo aplicado, tal como se le enseña a quien toca.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AppliedMove {
    /// Identificador interno del tipo de arreglo.
    pub move_id: String,
    /// Compás donde se aplicó, empezando en 1 para mostrarlo.
    pub bar: u32,
    /// Descripción en español, para la interfaz.
    pub description: String,
    /// Cuánto subió la dificultad global al aplicarlo.
    pub delta: f32,
}

/// Resultado de una transformación.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Arrangement {
    /// Dificultad antes.
    pub before: f32,
    /// Dificultad después.
    pub after: f32,
    /// Arreglos aplicados, en orden.
    pub moves: Vec<AppliedMove>,
    /// Proporción de pulsos que quedaron sin tocar, de 0 a 1.
    pub untouched_ratio: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MoveKind {
    /// Dos notas contiguas en la misma cuerda, a uno o dos trastes: se ligan.
    Legato,
    /// Dos notas en la misma cuerda algo más separadas: se conectan con un arrastre.
    Slide,
    /// Una nota larga y sostenida: se le pone vibrato.
    Vibrato,
    /// Una nota larga: se parte en dos repeticiones de la misma altura.
    Subdivide,
    /// Hueco de dos o más trastes en la misma cuerda: se rellena con una nota de paso.
    PassingNote,
}

impl MoveKind {
    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::Legato => "legato",
            Self::Slide => "slide",
            Self::Vibrato => "vibrato",
            Self::Subdivide => "subdivide",
            Self::PassingNote => "passing_note",
        }
    }

    pub(crate) fn describe(self) -> &'static str {
        match self {
            Self::Legato => "Ligado entre notas contiguas",
            Self::Slide => "Arrastre para conectar el cambio de posición",
            Self::Vibrato => "Vibrato sobre la nota larga",
            Self::Subdivide => "Nota larga partida en dos",
            Self::PassingNote => "Nota de paso rellenando el salto",
        }
    }
}

/// Opciones de la transformación.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Cuánto subir la dificultad, en tanto por uno. `0.15` es «un poco más difícil».
    pub target_delta: f32,
    /// Proporción mínima de pulsos que debe quedar intacta.
    pub min_untouched: f32,
    /// Cuántos arreglos puede acumular un mismo compás como mucho.
    pub max_moves_per_bar: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            target_delta: 0.15,
            min_untouched: 0.40,
            // Tres arreglos por compás como techo, y sólo si las primeras pasadas no
            // alcanzaron el objetivo. Lo que de verdad protege la canción es el suelo de
            // pulsos intactos, no dejar compases enteros en blanco.
            max_moves_per_bar: 3,
        }
    }
}
