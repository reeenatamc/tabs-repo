//! El historial: qué se ha hecho y cómo desandarlo.
//!
//! Guarda inversas, no copias de la partitura. Una tablatura entera por cada tecla pulsada
//! no cabe, y la inversa de una operación es pequeña y exacta.

use crate::model::Score;

use super::command::{apply, EditCommand};
use super::error::EditError;

/// Pila de deshacer y rehacer.
#[derive(Default, Debug)]
pub struct EditHistory {
    undo_stack: Vec<EditCommand>,
    redo_stack: Vec<EditCommand>,
}

impl EditHistory {
    /// Crea un historial vacío.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Aplica una operación y la registra para poder deshacerla.
    ///
    /// # Errors
    ///
    /// Propaga el error de la operación sin tocar el historial.
    pub fn apply(&mut self, score: &mut Score, command: &EditCommand) -> Result<(), EditError> {
        let inverse = apply(score, command)?;
        self.undo_stack.push(inverse);
        // Una edición nueva invalida lo que hubiera para rehacer.
        self.redo_stack.clear();
        Ok(())
    }

    /// Deshace la última operación. Devuelve `false` si no había nada que deshacer.
    ///
    /// # Errors
    ///
    /// Devuelve error si la inversa no se puede aplicar, señal de que el historial y la
    /// partitura se desincronizaron.
    pub fn undo(&mut self, score: &mut Score) -> Result<bool, EditError> {
        let Some(command) = self.undo_stack.pop() else {
            return Ok(false);
        };
        let inverse = apply(score, &command)?;
        self.redo_stack.push(inverse);
        Ok(true)
    }

    /// Rehace la última operación deshecha. Devuelve `false` si no había nada.
    ///
    /// # Errors
    ///
    /// Igual que [`EditHistory::undo`].
    pub fn redo(&mut self, score: &mut Score) -> Result<bool, EditError> {
        let Some(command) = self.redo_stack.pop() else {
            return Ok(false);
        };
        let inverse = apply(score, &command)?;
        self.undo_stack.push(inverse);
        Ok(true)
    }

    /// ¿Hay algo que deshacer?
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// ¿Hay algo que rehacer?
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}
