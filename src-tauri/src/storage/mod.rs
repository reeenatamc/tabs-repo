//! Guardado y carga de tablaturas en disco.
//!
//! Cada canción es un archivo JSON dentro de `songs/`, en el propio repositorio. Es una
//! decisión deliberada: al vivir en git se obtiene copia de seguridad, historial de cómo
//! evolucionó cada arreglo y publicación con un `push`, sin montar nada.
//!
//! El JSON va indentado a propósito. Ocupa algo más, pero un `git diff` de una tablatura
//! se puede leer, y eso vale mucho más que los bytes ahorrados.

pub mod atomic;
pub mod error;
pub mod slug;

#[cfg(test)]
mod tests;

pub use error::StorageError;
pub use slug::slugify;

pub(crate) use atomic::{read_file, write_atomic};
pub(crate) use slug::Slug;

use std::path::Path;

use kitara_core::model::Score;
use kitara_core::ports::SongEntry;

use atomic::songs_dir;

/// Carpeta donde viven las tablaturas, relativa a la raíz del repositorio.
pub(crate) const SONGS_DIR: &str = "songs";

/// Cuántos sufijos se prueban antes de rendirse al buscar nombre de archivo.
///
/// Si se llega al límite es que hay cientos de canciones con títulos que se reducen al
/// mismo nombre, y eso no es un caso que haya que resolver sino uno que hay que avisar.
const MAX_NAME_ATTEMPTS: u32 = 200;

/// Busca el archivo que le toca a esta canción, o el primer nombre libre.
///
/// Dos títulos distintos pueden reducirse al mismo nombre: «Canción bonita» y
/// «¡Canción, bonita!» dan los dos `cancion-bonita`. Antes el segundo guardado pisaba al
/// primero, y como se adoptaba el identificador del archivo encontrado, en git parecía una
/// modificación normal en vez de una canción machacada.
///
/// El título guardado es lo que decide si el archivo es de esta canción: mismo título,
/// mismo archivo —que es lo que permite reabrir una pieza en otra sesión sin estrenar
/// identificador—; título distinto, nombre nuevo con sufijo.
fn claim_name(dir: &Path, base: &str, score: &mut Score) -> Result<String, StorageError> {
    for intento in 1..=MAX_NAME_ATTEMPTS {
        let candidate = if intento == 1 {
            base.to_owned()
        } else {
            format!("{base}-{intento}")
        };
        let path = Slug::new(&candidate)?.file_in(dir);

        if !path.exists() {
            return Ok(candidate);
        }

        // Un archivo que existe pero no se puede leer se trata como ocupado: no se sabe de
        // quién es, y pisarlo sería destruir lo único que queda de esa canción.
        let Ok(json) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(existing) = serde_json::from_str::<Score>(&json) else {
            continue;
        };

        if existing.meta.title == score.meta.title {
            score.id = existing.id;
            return Ok(candidate);
        }
    }

    Err(StorageError::NoFreeName {
        base: base.to_owned(),
    })
}

/// Guarda una partitura y devuelve el nombre de archivo usado.
///
/// Volver a guardar sobre una canción que ya existe conserva su identificador: el archivo
/// sigue siendo la misma canción aunque se haya reabierto en otra sesión. Sin esto, cada
/// guardado estrenaba identificador y el historial de git se llenaba de cambios que no
/// decían nada de la música.
///
/// # Errors
///
/// Falla si el título no da un nombre válido o si no se puede escribir.
pub fn save(root: &Path, score: &mut Score) -> Result<String, StorageError> {
    let base = slugify(&score.meta.title);
    if base.is_empty() {
        return Err(StorageError::EmptyName);
    }

    let dir = songs_dir(root)?;
    let slug = claim_name(&dir, &base, score)?;
    let path = Slug::new(&slug)?.file_in(&dir);

    let json = serde_json::to_string_pretty(score).map_err(|error| StorageError::Malformed {
        path: path.display().to_string(),
        reason: error.to_string(),
    })?;

    write_atomic(&path, &json)?;

    Ok(slug)
}

/// Carga una partitura por su nombre de archivo.
///
/// # Errors
///
/// Falla si el archivo no existe o no contiene una partitura válida.
pub fn load(root: &Path, slug: &str) -> Result<Score, StorageError> {
    let path = Slug::new(slug)?.file_in(&songs_dir(root)?);
    let json = read_file(&path)?;

    let mut score: Score =
        serde_json::from_str(&json).map_err(|error| StorageError::Malformed {
            path: path.display().to_string(),
            reason: error.to_string(),
        })?;

    // Un archivo editado a mano puede traer pulsos sin identificador; se reparan al abrir
    // en lugar de rechazarlo, porque estos archivos están pensados para ser legibles.
    score.assign_missing_ids();
    Ok(score)
}

/// Lista las canciones guardadas.
///
/// Los archivos ilegibles se ignoran en lugar de tumbar el listado: uno corrupto no debe
/// impedir abrir los demás.
///
/// # Errors
///
/// Falla sólo si no se puede leer la carpeta.
pub fn list(root: &Path) -> Result<Vec<SongEntry>, StorageError> {
    let dir = songs_dir(root)?;
    let entries = std::fs::read_dir(&dir).map_err(|error| StorageError::Io {
        path: dir.display().to_string(),
        reason: error.to_string(),
    })?;

    let mut songs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        // `is_none_or` sólo existe desde Rust 1.82 y el proyecto declara 1.77 como mínimo.
        if path.extension().map_or(true, |ext| ext != "json") {
            continue;
        }
        let Some(slug) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let Ok(json) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(score) = serde_json::from_str::<Score>(&json) else {
            continue;
        };

        songs.push(SongEntry {
            slug: slug.to_owned(),
            title: score.meta.title.clone(),
            artist: score.meta.artist.clone(),
            bar_count: score.bar_count(),
            tags: score.meta.tags.clone(),
            tempo_bpm: score.meta.tempo_bpm,
        });
    }

    songs.sort_by_key(|song| song.title.to_lowercase());
    Ok(songs)
}
