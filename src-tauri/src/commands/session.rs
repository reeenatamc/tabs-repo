//! Comandos de edición: lo que la interfaz pide mientras se transcribe.
//!
//! Cada uno es un adaptador: desempaqueta los argumentos, llama a un método de
//! [`kitara_core::session::Session`] y devuelve la vista. Las reglas no están aquí, para
//! poder probarlas sin montar una aplicación.

use kitara_core::edit::EditCommand;
use kitara_core::model::Score;
use kitara_core::session::{BarView, MetaChange, Session, SessionView};

use crate::state::{AppState, CommandError};

/// Abre una partitura nueva y la deja como sesión activa.
///
/// # Errors
///
/// Falla si el estado compartido quedó corrupto por un pánico previo.
#[tauri::command]
pub fn session_new(
    state: tauri::State<'_, AppState>,
    title: String,
    bar_count: u32,
    tempo_bpm: f32,
) -> Result<SessionView, CommandError> {
    let mut score = Score::new(title, bar_count.max(1));
    score.meta.tempo_bpm = tempo_bpm;
    state.replace_session(Session::opened(score))
}

/// Devuelve el estado actual sin modificar nada.
///
/// # Errors
///
/// Falla si no hay sesión abierta.
#[tauri::command]
pub fn session_view(state: tauri::State<'_, AppState>) -> Result<SessionView, CommandError> {
    state.with_session(|session| Ok(session.view()))
}

/// Aplica una operación de edición.
///
/// # Errors
///
/// Falla si no hay sesión o si la operación no es válida.
#[tauri::command]
pub fn session_apply(
    state: tauri::State<'_, AppState>,
    command: EditCommand,
) -> Result<SessionView, CommandError> {
    state.with_session(|session| {
        session.apply(&command)?;
        Ok(session.view())
    })
}

/// Aplica varias operaciones como un solo paso de deshacer.
///
/// # Errors
///
/// Falla si no hay sesión o si alguna operación no es válida.
#[tauri::command]
pub fn session_apply_batch(
    state: tauri::State<'_, AppState>,
    commands: Vec<EditCommand>,
) -> Result<SessionView, CommandError> {
    state.with_session(|session| {
        session.apply_batch(commands)?;
        Ok(session.view())
    })
}

/// Deshace la última operación.
///
/// # Errors
///
/// Falla si no hay sesión o si no hay nada que deshacer.
#[tauri::command]
pub fn session_undo(state: tauri::State<'_, AppState>) -> Result<SessionView, CommandError> {
    state.with_session(|session| {
        session.undo()?;
        Ok(session.view())
    })
}

/// Rehace la última operación deshecha.
///
/// # Errors
///
/// Falla si no hay sesión o si no hay nada que rehacer.
#[tauri::command]
pub fn session_redo(state: tauri::State<'_, AppState>) -> Result<SessionView, CommandError> {
    state.with_session(|session| {
        session.redo()?;
        Ok(session.view())
    })
}

/// Estado de un compás, para pintar la rejilla de escritura.
///
/// # Errors
///
/// Falla si no hay sesión abierta.
#[tauri::command]
pub fn session_bar_notes(
    state: tauri::State<'_, AppState>,
    bar: u32,
) -> Result<BarView, CommandError> {
    state.with_session(|session| Ok(session.bar_view(bar)))
}

/// Cambia los datos de cabecera de la canción.
///
/// Lo que no se manda no se toca: la interfaz cambia una cosa cada vez y no tiene por qué
/// reenviar el resto para no borrarlo sin querer. Los cuatro llegan sueltos porque es la
/// forma que espera el frontend; se agrupan aquí.
///
/// # Errors
///
/// Falla si no hay sesión abierta.
#[tauri::command]
pub fn session_set_meta(
    state: tauri::State<'_, AppState>,
    title: Option<String>,
    artist: Option<String>,
    source_url: Option<String>,
    tempo_bpm: Option<f32>,
) -> Result<SessionView, CommandError> {
    state.with_session(|session| {
        session.set_meta(MetaChange {
            title,
            artist,
            source_url,
            tempo_bpm,
        });
        Ok(session.view())
    })
}

/// Pone las etiquetas de la canción.
///
/// # Errors
///
/// Falla si no hay sesión abierta.
#[tauri::command]
pub fn session_set_tags(
    state: tauri::State<'_, AppState>,
    tags: Vec<String>,
) -> Result<SessionView, CommandError> {
    state.with_session(|session| {
        session.set_tags(tags);
        Ok(session.view())
    })
}

/// Cambia el instrumento de la pista.
///
/// # Errors
///
/// Falla si no hay sesión abierta.
#[tauri::command]
pub fn session_set_instrument(
    state: tauri::State<'_, AppState>,
    program: u8,
) -> Result<SessionView, CommandError> {
    state.with_session(|session| {
        session.set_instrument(program);
        Ok(session.view())
    })
}

/// Dificultad de la partitura abierta, de 0 a 100.
///
/// # Errors
///
/// Falla si no hay sesión abierta.
#[tauri::command]
pub fn session_difficulty(state: tauri::State<'_, AppState>) -> Result<f32, CommandError> {
    state.with_session(|session| Ok(session.difficulty()))
}
