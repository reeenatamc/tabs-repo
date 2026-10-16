//! Operaciones de edición sobre una partitura, con deshacer y rehacer.
//!
//! Cada operación devuelve **su inversa** al aplicarse. Deshacer es entonces aplicar la
//! inversa, y no hay que guardar copias enteras de la partitura: con una transcripción de
//! varios miles de pulsos, guardar una copia por cada tecla pulsada sería insostenible.
//!
//! Las direcciones son [`BeatAddr`], no índices sueltos, y los pulsos que aún no existen
//! se crean al vuelo: al transcribir se escribe hacia delante, y frenar a la persona para
//! que "cree un pulso" antes de poner una nota sería absurdo.

pub mod command;
pub mod error;
pub mod history;
pub mod ops;

#[cfg(test)]
mod tests;

pub use command::{apply, EditCommand};
pub use error::EditError;
pub use history::EditHistory;
