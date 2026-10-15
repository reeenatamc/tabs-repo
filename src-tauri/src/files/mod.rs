//! Los enchufes: cumplen los puertos del dominio escribiendo archivos.
//!
//! Su único trabajo de verdad es traducir. Un fallo de sistema de archivos habla de rutas y
//! de códigos de error; el dominio necesita saber otra cosa, si la canción no está o si
//! está y no se entiende. Confundir esas dos es lo que borraba el progreso.

pub mod practice;
pub mod songs;

pub use practice::FilePractice;
pub use songs::FileSongs;

use kitara_core::ports::StoreError;

use crate::storage::StorageError;

/// Traduce un fallo de disco a lo que el dominio necesita distinguir.
pub(crate) fn as_store_error(song: &str, error: StorageError) -> StoreError {
    match error {
        StorageError::NotFound { .. } => StoreError::Missing {
            song: song.to_owned(),
        },
        StorageError::Io { path, reason } => StoreError::Failed {
            song: song.to_owned(),
            reason: format!("{path}: {reason}"),
        },
        StorageError::Malformed { path, reason } => StoreError::Damaged {
            song: song.to_owned(),
            reason: format!("{path}: {reason}"),
        },
        StorageError::EmptyName => StoreError::Unnameable {
            title: song.to_owned(),
        },
        StorageError::InvalidName { name } => StoreError::Unnameable { title: name },
        StorageError::NoFreeName { base } => StoreError::Failed {
            song: song.to_owned(),
            reason: format!("ya hay demasiadas canciones llamadas parecido a «{base}»"),
        },
    }
}
