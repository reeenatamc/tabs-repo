//! Comandos de los soundfonts: listarlos y leerlos para que alphaTab los cargue.
//!
//! Los archivos no van en el repositorio, que cada quien ponga el que prefiera sin que
//! cargue con decenas de megas.

use std::path::Path;

use crate::state::{AppState, CommandError};

/// Nombres de los soundfonts disponibles en `soundfonts/`.
///
/// # Errors
///
/// Falla si no se sabe dónde está el repositorio.
#[tauri::command]
pub fn list_soundfonts(state: tauri::State<'_, AppState>) -> Result<Vec<String>, CommandError> {
    let dir = state.root_path()?.join("soundfonts");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        // Que no exista la carpeta no es un error: simplemente no hay ninguno.
        return Ok(Vec::new());
    };

    let mut names: Vec<String> = entries.flatten().filter_map(soundfont_name).collect();
    names.sort();
    Ok(names)
}

/// El nombre del archivo si es un soundfont, y nada si no lo es.
fn soundfont_name(entry: std::fs::DirEntry) -> Option<String> {
    let path = entry.path();
    let extension = path.extension()?.to_str()?.to_lowercase();
    if extension == "sf2" || extension == "sf3" {
        path.file_name()?.to_str().map(ToOwned::to_owned)
    } else {
        None
    }
}

/// Lee un soundfont de la carpeta `soundfonts/`.
///
/// # Errors
///
/// Falla si el nombre no sirve, si el archivo no existe o si no se puede leer.
#[tauri::command]
pub fn read_soundfont(
    state: tauri::State<'_, AppState>,
    name: String,
) -> Result<Vec<u8>, CommandError> {
    // Sólo el nombre del archivo: un nombre con rutas dentro podría sacar la lectura fuera
    // de la carpeta prevista, y los comandos están expuestos a todo el webview.
    let file_name = Path::new(&name)
        .file_name()
        .ok_or_else(|| CommandError::Edit("nombre de archivo inválido".to_owned()))?;

    let path = state.root_path()?.join("soundfonts").join(file_name);
    std::fs::read(&path)
        .map_err(|error| CommandError::Edit(format!("no se pudo leer «{name}»: {error}")))
}
