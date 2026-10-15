//! Canciones guardadas como archivos JSON en `songs/`.

use std::path::PathBuf;

use kitara_core::model::Score;
use kitara_core::ports::{SongEntry, SongStore, StoreError};

use super::as_store_error;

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
