//! Comandos del progreso de práctica.
//!
//! El progreso vive en archivos aparte de las canciones, en `practice/`, porque es lo
//! único que cambia cada día: separarlo deja el `git log` de las tablaturas legible.

use crate::practice::{Change, Practice, PracticeEntry, Status};
use crate::state::{AppState, CommandError};

/// Lee el progreso de una canción. Si no tiene, devuelve uno vacío.
///
/// # Errors
///
/// Falla si el archivo existe pero no se puede leer o entender.
#[tauri::command]
pub fn practice_get(
    state: tauri::State<'_, AppState>,
    slug: String,
) -> Result<Practice, CommandError> {
    Ok(crate::practice::load(&state.root_path()?, &slug)?)
}

/// Cambia el estado o los tempos de una canción y devuelve el progreso resultante.
///
/// Lo que no se manda no se toca: la interfaz cambia una cosa cada vez y no tiene por qué
/// reenviar el resto para no borrarlo sin querer.
///
/// # Errors
///
/// Falla si el progreso no se puede leer o escribir.
#[tauri::command]
pub fn practice_set(
    state: tauri::State<'_, AppState>,
    slug: String,
    status: Option<Status>,
    tempo_bpm: Option<f32>,
    target_bpm: Option<f32>,
) -> Result<Practice, CommandError> {
    let change = Change {
        status,
        tempo_bpm,
        target_bpm,
    };
    Ok(crate::practice::update(&state.root_path()?, &slug, change)?)
}

/// Marca o desmarca un compás como atragantado.
///
/// # Errors
///
/// Falla si el progreso no se puede leer o escribir.
#[tauri::command]
pub fn practice_toggle_bar(
    state: tauri::State<'_, AppState>,
    slug: String,
    bar: u32,
) -> Result<Practice, CommandError> {
    Ok(crate::practice::toggle_bar(
        &state.root_path()?,
        &slug,
        bar,
    )?)
}

/// Devuelve el progreso de todas las canciones que tengan alguno.
///
/// # Errors
///
/// Falla si no se puede leer la carpeta de progreso.
#[tauri::command]
pub fn practice_all(state: tauri::State<'_, AppState>) -> Result<Vec<PracticeEntry>, CommandError> {
    Ok(crate::practice::load_all(&state.root_path()?)?)
}
