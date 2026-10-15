//! kitara — capturador, repositorio e impresor de tablaturas.
//!
//! Aquí viven el arranque de la aplicación, la resolución de dónde guardar las
//! tablaturas y el arnés de autocomprobación. El arnés escribe su informe en disco para
//! poder verificar la build empaquetada sin depender de mirar la ventana.

pub mod commands;
pub mod files;
pub mod practice;
pub mod state;
pub mod storage;

use std::path::PathBuf;

use tauri::Manager;

/// Averigua dónde guardar las tablaturas.
///
/// El objetivo es escribir dentro del repositorio, para que las canciones queden
/// versionadas en git. Se busca en este orden:
///
/// 1. La variable `KITARA_REPO_ROOT`, que permite fijarlo explícitamente.
/// 2. Subiendo desde el ejecutable hasta encontrar una carpeta con `src-tauri`, que es
///    como se ve el repositorio cuando la app corre desde `target/release`.
/// 3. Como último recurso, la carpeta de datos de la aplicación.
///
/// El tercer caso antes caía en la carpeta temporal del sistema, y eso era justo lo
/// contrario de lo que pretendía: macOS la limpia cada tanto, así que el plan para no
/// perder una transcripción era el que acababa borrándola, y encima sin avisar.
///
/// # Errors
///
/// Falla si no se puede averiguar ni crear la carpeta de datos de la aplicación.
fn resolve_repo_root(app: &tauri::AppHandle) -> Result<PathBuf, tauri::Error> {
    if let Ok(explicit) = std::env::var("KITARA_REPO_ROOT") {
        let path = PathBuf::from(explicit);
        if path.is_dir() {
            return Ok(path);
        }
    }

    if let Ok(exe) = std::env::current_exe() {
        let mut current = exe.parent();
        while let Some(dir) = current {
            if dir.join("src-tauri").is_dir() {
                return Ok(dir.to_path_buf());
            }
            current = dir.parent();
        }
    }

    let data = app.path().app_data_dir()?;
    std::fs::create_dir_all(&data)?;
    Ok(data)
}

/// Indica si el proceso se lanzó en modo autocomprobación (`KITARA_SELFTEST=1`).
#[tauri::command]
#[must_use]
fn is_selftest() -> bool {
    std::env::var("KITARA_SELFTEST").is_ok_and(|value| value == "1")
}

/// Ruta donde el arnés deja su informe, junto al ejecutable en curso.
fn diagnostics_path() -> PathBuf {
    std::env::temp_dir().join("kitara-m0-diagnostics.json")
}

/// Guarda el informe de diagnóstico del arnés M0 y devuelve dónde lo dejó.
///
/// # Errors
///
/// Devuelve error si el archivo no se puede escribir.
#[tauri::command]
fn save_diagnostics(report: &str) -> Result<String, String> {
    let path = diagnostics_path();
    std::fs::write(&path, report).map_err(|e| format!("no se pudo escribir el informe: {e}"))?;
    Ok(path.display().to_string())
}

/// Arranca la aplicación de escritorio.
///
/// # Panics
///
/// Entra en pánico si Tauri no consigue inicializar la ventana o el contexto,
/// situación irrecuperable en la que no hay nada mejor que hacer que abortar.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
// Único `expect` permitido del proyecto: si la ventana no arranca no hay app,
// y no existe nada más útil que hacer que abortar con un mensaje claro.
#[allow(clippy::expect_used)]
pub fn run() {
    tauri::Builder::default()
        .manage(state::AppState::default())
        .setup(|app| {
            // La raíz se resuelve aquí y no antes del builder porque la carpeta de datos
            // de la aplicación solo la sabe Tauri una vez que hay contexto.
            let root = resolve_repo_root(app.handle())?;
            app.state::<state::AppState>().set_root(root);

            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            save_diagnostics,
            is_selftest,
            commands::session::session_new,
            commands::session::session_view,
            commands::session::session_apply,
            commands::session::session_apply_batch,
            commands::session::session_undo,
            commands::session::session_redo,
            commands::session::session_bar_notes,
            commands::library::session_save,
            commands::library::session_open,
            commands::library::session_list,
            commands::session::session_set_meta,
            commands::arrange::session_preview_harder,
            commands::arrange::session_accept_harder,
            commands::arrange::session_discard_harder,
            commands::session::session_difficulty,
            commands::session::session_set_instrument,
            commands::session::session_set_tags,
            commands::library::session_slug,
            commands::practice::practice_get,
            commands::practice::practice_set,
            commands::practice::practice_toggle_bar,
            commands::practice::practice_all,
            commands::soundfonts::list_soundfonts,
            commands::soundfonts::read_soundfont,
        ])
        .run(tauri::generate_context!())
        .expect("no se pudo inicializar la aplicación Tauri");
}

#[cfg(test)]
mod tests {
    use super::diagnostics_path;

    #[test]
    fn la_ruta_del_informe_es_absoluta() {
        assert!(diagnostics_path().is_absolute());
    }
}
