//! Comandos del repertorio: guardar, abrir y listar lo que hay en disco.
//!
//! Son los que cruzan al almacén. La sesión no sabe que detrás hay archivos: recibe el
//! puerto y éste le pasa el que escribe en el repositorio.

use kitara_core::ports::{SongEntry, SongStore};
use kitara_core::session::{Session, SessionView};

use crate::state::{AppState, CommandError};

/// Guarda la partitura abierta en `songs/` y devuelve su nombre de archivo.
///
/// # Errors
///
/// Falla si no hay sesión, si el título no da un nombre válido o si no se puede escribir.
#[tauri::command]
pub fn session_save(state: tauri::State<'_, AppState>) -> Result<String, CommandError> {
    let songs = state.songs()?;
    state.with_session(|session| Ok(session.save_in(&songs)?))
}

/// Abre una canción guardada y la deja como sesión activa.
///
/// # Errors
///
/// Falla si no existe, si no se puede leer o si su contenido no se entiende.
#[tauri::command]
pub fn session_open(
    state: tauri::State<'_, AppState>,
    slug: String,
) -> Result<SessionView, CommandError> {
    let score = state.songs()?.load(&slug)?;
    state.replace_session(Session::opened(score))
}

/// Lista las canciones guardadas.
///
/// # Errors
///
/// Falla si no se puede leer la carpeta del repertorio.
#[tauri::command]
pub fn session_list(state: tauri::State<'_, AppState>) -> Result<Vec<SongEntry>, CommandError> {
    Ok(state.songs()?.list()?)
}

/// Nombre de archivo que le tocaría a la canción abierta.
///
/// Guardar lo decide el almacén, pero la interfaz necesita saber cuál es sin tener que
/// repetir aquí las reglas del nombre.
///
/// # Errors
///
/// Falla si no hay sesión abierta.
#[tauri::command]
pub fn session_slug(state: tauri::State<'_, AppState>) -> Result<String, CommandError> {
    state.with_session(|session| Ok(crate::storage::slugify(&session.score.meta.title)))
}
