//! Leer y escribir sin dejar el archivo a medias.
//!
//! Escribir directamente vacía el archivo antes de llenarlo: un corte de luz a mitad deja
//! una tablatura truncada, ni la nueva ni la vieja. Se escribe a un temporal y se renombra,
//! que en el mismo sistema de archivos es atómico.

use std::path::{Path, PathBuf};

use super::error::StorageError;
use super::SONGS_DIR;

/// Carpeta de canciones, creándola si hace falta.
pub(crate) fn songs_dir(root: &Path) -> Result<PathBuf, StorageError> {
    let dir = root.join(SONGS_DIR);
    std::fs::create_dir_all(&dir).map_err(|error| StorageError::Io {
        path: dir.display().to_string(),
        reason: error.to_string(),
    })?;
    Ok(dir)
}

/// Escribe un archivo sin que pueda quedar a medias.
///
/// `fs::write` vacía el archivo y después escribe, así que un corte de luz, un disco lleno
/// o un cierre a la fuerza en ese hueco dejan la tablatura truncada: ni la nueva ni la
/// anterior. Escribiendo en un temporal al lado y renombrándolo encima, el `rename` es
/// atómico dentro del mismo sistema de archivos, así que siempre queda una de las dos
/// versiones entera. El temporal va en la misma carpeta a propósito: desde `/tmp` el
/// `rename` cruzaría de sistema de archivos y dejaría de ser atómico.
pub(crate) fn write_atomic(path: &Path, contents: &str) -> Result<(), StorageError> {
    let temporal = path.with_extension("json.tmp");

    std::fs::write(&temporal, contents).map_err(|error| StorageError::Io {
        path: temporal.display().to_string(),
        reason: error.to_string(),
    })?;

    std::fs::rename(&temporal, path).map_err(|error| {
        // Si el renombrado falla, el temporal sobra y no debe quedar tirado en la carpeta.
        let _ = std::fs::remove_file(&temporal);
        StorageError::Io {
            path: path.display().to_string(),
            reason: error.to_string(),
        }
    })
}

/// Lee un archivo distinguiendo la ausencia de los demás fallos.
///
/// # Errors
///
/// [`StorageError::NotFound`] si no existe, [`StorageError::Io`] en lo demás.
pub(crate) fn read_file(path: &Path) -> Result<String, StorageError> {
    match std::fs::read_to_string(path) {
        Ok(json) => Ok(json),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Err(StorageError::NotFound {
            path: path.display().to_string(),
        }),
        Err(error) => Err(StorageError::Io {
            path: path.display().to_string(),
            reason: error.to_string(),
        }),
    }
}
