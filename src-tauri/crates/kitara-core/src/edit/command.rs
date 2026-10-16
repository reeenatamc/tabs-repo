//! Las operaciones que la interfaz puede pedir, y quién las reparte.
//!
//! Cada operación devuelve su inversa, que es lo que el historial guarda para deshacer.
//! Ese es el contrato: si una operación nueva no sabe decir cómo se desanda, no entra.

use serde::{Deserialize, Serialize};

use crate::model::{Duration, Score};

use crate::model::BeatAddr;

use super::error::EditError;
use super::ops::{
    clear_string, insert_beat, remove_beat, set_duration, set_note, set_rest, set_technique,
};

/// Una operación de edición.
///
/// Se serializa porque el frontend las envía por IPC y porque el historial se puede
/// guardar para depurar una sesión de transcripción.
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EditCommand {
    /// Pone una nota en una cuerda. Si ya había otra en esa cuerda, la sustituye.
    SetNote {
        /// Dónde.
        addr: BeatAddr,
        /// Cuerda, donde 1 es la más aguda.
        string: u8,
        /// Traste, relativo a la cejilla.
        fret: u8,
    },
    /// Quita la nota que haya en una cuerda.
    ClearString {
        /// Dónde.
        addr: BeatAddr,
        /// Cuerda a limpiar.
        string: u8,
    },
    /// Cambia la figura rítmica de un pulso.
    SetDuration {
        /// Dónde.
        addr: BeatAddr,
        /// Figura nueva.
        #[cfg_attr(feature = "typescript", ts(type = "number"))]
        duration: Duration,
        /// Puntillos.
        dots: u8,
    },
    /// Convierte el pulso en silencio, o lo devuelve a nota.
    SetRest {
        /// Dónde.
        addr: BeatAddr,
        /// Si debe quedar como silencio.
        is_rest: bool,
    },
    /// Activa o desactiva una técnica sobre una nota.
    ///
    /// La técnica viaja como máscara de bits en lugar de como [`NoteTechniques`]: los
    /// `bitflags` se serializan a JSON como texto con los nombres de las banderas, y la
    /// interfaz sólo tiene números.
    SetTechnique {
        /// Dónde.
        addr: BeatAddr,
        /// Cuerda de la nota.
        string: u8,
        /// Técnica a modificar, como máscara de bits.
        technique: u32,
        /// Si se activa o se apaga.
        on: bool,
    },
    /// Inserta un pulso vacío en una posición, desplazando los siguientes.
    InsertBeat {
        /// Dónde.
        addr: BeatAddr,
        /// Figura del pulso nuevo.
        #[cfg_attr(feature = "typescript", ts(type = "number"))]
        duration: Duration,
    },
    /// Quita un pulso entero.
    RemoveBeat {
        /// Dónde.
        addr: BeatAddr,
    },
    /// Varias operaciones que se deshacen juntas.
    Batch {
        /// Operaciones en orden de aplicación.
        commands: Vec<EditCommand>,
    },
    /// Sustituye la partitura entera.
    ///
    /// La usa el arreglo automático, que reescribe la pieza de arriba abajo: eso no se
    /// puede expresar como operaciones sueltas, y sin esta variante aceptar un arreglo
    /// dejaba el historial inservible y el cambio sin forma de deshacerse. Su inversa es
    /// ella misma con la partitura de antes.
    ///
    /// No se manda desde la interfaz, así que no sale en los tipos de TypeScript: llevaría
    /// el modelo entero al frontend sin que nadie lo use.
    #[cfg_attr(feature = "typescript", ts(skip))]
    ReplaceScore {
        /// La partitura que queda. Va en caja porque es mucho más grande que el resto de
        /// las variantes y las haría crecer a todas.
        score: Box<Score>,
    },
}

/// Aplica una operación y devuelve la inversa, que es lo que deshace el cambio.
///
/// # Errors
///
/// Devuelve error si la posición no existe o si la nota no cabe en el instrumento.
pub fn apply(score: &mut Score, command: &EditCommand) -> Result<EditCommand, EditError> {
    match command {
        EditCommand::SetNote { addr, string, fret } => set_note(score, *addr, *string, *fret),
        EditCommand::ClearString { addr, string } => clear_string(score, *addr, *string),
        EditCommand::SetDuration {
            addr,
            duration,
            dots,
        } => set_duration(score, *addr, *duration, *dots),
        EditCommand::SetRest { addr, is_rest } => set_rest(score, *addr, *is_rest),
        EditCommand::SetTechnique {
            addr,
            string,
            technique,
            on,
        } => set_technique(score, *addr, *string, *technique, *on),
        EditCommand::InsertBeat { addr, duration } => insert_beat(score, *addr, *duration),
        EditCommand::RemoveBeat { addr } => remove_beat(score, *addr),
        EditCommand::ReplaceScore { score: nueva } => {
            let anterior = std::mem::replace(score, (**nueva).clone());
            Ok(EditCommand::ReplaceScore {
                score: Box::new(anterior),
            })
        }
        EditCommand::Batch { commands } => {
            let mut inverses = Vec::with_capacity(commands.len());
            for command in commands {
                inverses.push(apply(score, command)?);
            }
            // Para deshacer un lote hay que revertir en orden inverso.
            inverses.reverse();
            Ok(EditCommand::Batch { commands: inverses })
        }
    }
}
