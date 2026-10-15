//! El almacén de verdad: archivos JSON dentro del repositorio de tablaturas.
//!
//! Es el enchufe entre los puertos que declara el dominio ([`kitara_core::ports`]) y las
//! funciones que escriben en disco. Su único trabajo de verdad es traducir: un fallo de
//! sistema de archivos habla de rutas y de códigos de error, y el dominio necesita saber
//! otra cosa, si la canción no está o si está y no se entiende.

use std::path::PathBuf;

use kitara_core::model::Score;
use kitara_core::ports::{SongEntry, SongStore, StoreError};

use crate::storage::StorageError;

/// Canciones guardadas como archivos en `songs/`.
pub struct FileSongs {
    root: PathBuf,
}

impl FileSongs {
    /// Apunta a una carpeta de repositorio.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

impl SongStore for FileSongs {
    fn load(&self, song: &str) -> Result<Score, StoreError> {
        crate::storage::load(&self.root, song).map_err(|error| as_store_error(song, error))
    }

    fn save(&self, score: &mut Score) -> Result<String, StoreError> {
        let title = score.meta.title.clone();
        crate::storage::save(&self.root, score).map_err(|error| as_store_error(&title, error))
    }

    fn list(&self) -> Result<Vec<SongEntry>, StoreError> {
        crate::storage::list(&self.root).map_err(|error| as_store_error("el repertorio", error))
    }
}

/// Traduce un fallo de disco a lo que el dominio necesita distinguir.
///
/// La parte que importa es que `Malformed` no acabe pareciendo «no está»: tratar un archivo
/// corrupto como ausente es lo que daba por vacío el progreso y lo guardaba encima.
fn as_store_error(song: &str, error: StorageError) -> StoreError {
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
