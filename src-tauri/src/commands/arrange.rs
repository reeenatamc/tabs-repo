//! Comandos del arreglo automático: proponer, aceptar y descartar.
//!
//! Nada se aplica hasta que se acepta. El criterio musical no se puede dar por bueno sin
//! oírlo, así que la propuesta se guarda a un lado y la partitura abierta no se toca.

use kitara_core::session::{ArrangementPreview, SessionView};

use crate::state::{AppState, CommandError};

/// Propone una versión más difícil sin tocar la partitura abierta.
///
/// # Errors
///
/// Falla si no hay sesión abierta.
#[tauri::command]
pub fn session_preview_harder(
    state: tauri::State<'_, AppState>,
    target_delta: f32,
) -> Result<ArrangementPreview, CommandError> {
    state.with_session(|session| Ok(session.preview_harder(target_delta)))
}

/// Acepta la propuesta y la deja como versión actual.
///
/// El cambio entra en el historial como una sustitución de la partitura entera, así que se
/// deshace con Ctrl+Z igual que cualquier otra edición.
///
/// # Errors
///
/// Falla si no hay ninguna propuesta pendiente.
#[tauri::command]
pub fn session_accept_harder(
    state: tauri::State<'_, AppState>,
) -> Result<SessionView, CommandError> {
    state.with_session(|session| {
        session.accept_pending()?;
        Ok(session.view())
    })
}

/// Descarta la propuesta pendiente.
///
/// # Errors
///
/// Falla si no hay sesión abierta.
#[tauri::command]
pub fn session_discard_harder(state: tauri::State<'_, AppState>) -> Result<(), CommandError> {
    state.with_session(|session| {
        session.discard_pending();
        Ok(())
    })
}
