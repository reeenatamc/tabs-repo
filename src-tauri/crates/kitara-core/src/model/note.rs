//! La nota y lo que se le puede hacer a una cuerda.

use bitflags::bitflags;
use serde::{Deserialize, Serialize};

use super::{is_false, Duration, NoteId};

/// Una nota dentro de un pulso.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Note {
    /// Identificador estable.
    pub id: NoteId,
    /// Cuerda, donde 1 es la más aguda.
    pub string: u8,
    /// Traste, relativo a la cejilla. Cero es al aire.
    pub fret: u8,
    /// Técnicas de mano izquierda y derecha.
    #[serde(default, skip_serializing_if = "NoteTechniques::is_empty")]
    pub techniques: NoteTechniques,
    /// Curva de bend, como lista de puntos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bend: Option<Vec<BendPoint>>,
    /// Entrada por glissando.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slide_in: Option<SlideIn>,
    /// Salida por glissando.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slide_out: Option<SlideOut>,
    /// Armónico.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub harmonic: Option<Harmonic>,
    /// Trino: traste destino y velocidad.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trill: Option<(u8, Duration)>,
    /// La nota anterior se prolonga en esta.
    #[serde(default, skip_serializing_if = "is_false")]
    pub tie_destination: bool,
}

impl Note {
    /// Crea una nota simple en una cuerda y traste.
    #[must_use]
    pub fn new(id: NoteId, string: u8, fret: u8) -> Self {
        Self {
            id,
            string,
            fret,
            techniques: NoteTechniques::empty(),
            bend: None,
            slide_in: None,
            slide_out: None,
            harmonic: None,
            trill: None,
            tie_destination: false,
        }
    }
}

bitflags! {
    /// Técnicas que puede llevar una nota.
    #[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct NoteTechniques: u32 {
        /// Ligado desde la nota anterior.
        const HAMMER_PULL  = 1 << 0;
        /// Nota fantasma, apagada parcialmente.
        const GHOST        = 1 << 1;
        /// Nota muerta, sin altura definida.
        const DEAD         = 1 << 2;
        /// Apagada con la palma.
        const PALM_MUTE    = 1 << 3;
        /// Dejar sonar.
        const LET_RING     = 1 << 4;
        /// Staccato.
        const STACCATO     = 1 << 5;
        /// Acentuada.
        const ACCENT       = 1 << 6;
        /// Muy acentuada.
        const HEAVY_ACCENT = 1 << 7;
        /// Vibrato.
        const VIBRATO      = 1 << 8;
        /// Vibrato amplio.
        const VIBRATO_WIDE = 1 << 9;
    }
}

/// Punto de una curva de bend.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct BendPoint {
    /// Posición dentro de la nota, de 0 a 60.
    pub offset: u8,
    /// Altura en cuartos de tono. 4 es un tono entero.
    pub value: i8,
}

/// Glissando de entrada a una nota.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlideIn {
    /// Desde un traste inferior.
    FromBelow,
    /// Desde un traste superior.
    FromAbove,
}

/// Glissando de salida de una nota.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlideOut {
    /// Ligado hasta la nota siguiente.
    Legato,
    /// Con ataque en la nota destino.
    Shift,
    /// Hacia arriba, sin destino.
    OutUp,
    /// Hacia abajo, sin destino.
    OutDown,
}

/// Tipo de armónico.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Harmonic {
    /// Natural, rozando la cuerda sobre el traste.
    Natural,
    /// Artificial, con el traste indicado.
    Artificial(u8),
    /// De pellizco.
    Pinch,
    /// Con tapping, con el traste indicado.
    Tap(u8),
}

/// Rastro de qué transformación creó o tocó un elemento.
///
/// Es lo que permite pintar el antes y el después, y aceptar o rechazar arreglo por arreglo.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Provenance {
    /// Identificador de la transformación aplicada.
    pub move_id: String,
    /// Número de tanda, para agrupar los cambios de una misma operación.
    pub batch: u32,
    /// Si la persona lo aceptó.
    pub accepted: bool,
}
