//! Progreso de práctica guardado como archivos JSON en `practice/`.
//!
//! Va en una carpeta aparte de las canciones porque es lo único que cambia cada día:
//! separarlo deja el `git log` de las tablaturas legible. Sigue siendo JSON que se lee en
//! un `git diff`, por la misma razón que las tablaturas.

use std::path::{Path, PathBuf};

use kitara_core::ports::{PracticeEntry, PracticeStore, StoreError};
use kitara_core::practice::Practice;

use super::as_store_error;
use crate::storage::{read_file, Slug, StorageError};

/// Carpeta donde vive el progreso, relativa a la raíz del repositorio.
const PRACTICE_DIR: &str = "practice";

/// Progreso guardado como archivos en `practice/`.
pub struct FilePractice {
    root: PathBuf,
}

impl FilePractice {
    /// Apunta a una carpeta de repositorio.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// La carpeta a la que apunta.
    #[cfg(test)]
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// La carpeta de progreso, creándola si hace falta.
    fn dir(&self) -> Result<PathBuf, StorageError> {
        let dir = self.root.join(PRACTICE_DIR);
        std::fs::create_dir_all(&dir).map_err(|error| StorageError::Io {
            path: dir.display().to_string(),
            reason: error.to_string(),
        })?;
        Ok(dir)
    }
}

impl PracticeStore for FilePractice {
    fn load(&self, song: &str) -> Result<Practice, StoreError> {
        leer(&self.dir().map_err(|e| as_store_error(song, e))?, song)
            .map_err(|error| as_store_error(song, error))
    }

    fn save(&self, song: &str, practice: &Practice) -> Result<(), StoreError> {
        escribir(
            &self.dir().map_err(|e| as_store_error(song, e))?,
            song,
            practice,
        )
        .map_err(|error| as_store_error(song, error))
    }

    fn list(&self) -> Result<Vec<PracticeEntry>, StoreError> {
        let dir = self.dir().map_err(|e| as_store_error("el progreso", e))?;
        listar(&dir).map_err(|error| as_store_error("el progreso", error))
    }
}

/// Lee el progreso de una canción.
///
/// Una canción sin archivo de progreso no es un error: es una que todavía no se ha
/// ensayado, y eso se representa con el progreso vacío.
///
/// En cambio un archivo que existe pero no se entiende **sí** lo es. Antes se devolvía el
/// vacío también en ese caso, y como la interfaz guarda en cuanto se cambia cualquier cosa,
/// el vacío acababa escrito encima: los tempos medidos y los compases marcados se perdían
/// para siempre. Y sin red, porque `practice/` no está en git.
fn leer(dir: &Path, song: &str) -> Result<Practice, StorageError> {
    let path = Slug::new(song)?.file_in(dir);
    let json = match read_file(&path) {
        Ok(json) => json,
        Err(StorageError::NotFound { .. }) => return Ok(Practice::default()),
        Err(error) => return Err(error),
    };

    serde_json::from_str(&json).map_err(|error| StorageError::Malformed {
        path: path.display().to_string(),
        reason: error.to_string(),
    })
}

/// Guarda el progreso de una canción.
fn escribir(dir: &Path, song: &str, practice: &Practice) -> Result<(), StorageError> {
    let path = Slug::new(song)?.file_in(dir);
    let json = serde_json::to_string_pretty(practice).map_err(|error| StorageError::Malformed {
        path: path.display().to_string(),
        reason: error.to_string(),
    })?;
    crate::storage::write_atomic(&path, &json)
}

/// Lee el progreso de todas las canciones que tengan alguno.
///
/// La interfaz lo cruza con el repertorio para pintar cada canción con su estado. Un
/// archivo corrupto se salta en vez de tumbar la lista: perder el progreso de una canción
/// no puede impedir ver el de las demás.
fn listar(dir: &Path) -> Result<Vec<PracticeEntry>, StorageError> {
    let entries = std::fs::read_dir(dir).map_err(|error| StorageError::Io {
        path: dir.display().to_string(),
        reason: error.to_string(),
    })?;

    let mut all = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().map_or(true, |ext| ext != "json") {
            continue;
        }
        let Some(slug) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let Ok(json) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(practice) = serde_json::from_str::<Practice>(&json) else {
            continue;
        };
        all.push(PracticeEntry {
            slug: slug.to_owned(),
            practice,
        });
    }

    all.sort_by(|left, right| left.slug.cmp(&right.slug));
    Ok(all)
}

#[cfg(test)]
mod tests;
