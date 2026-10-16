//! Del título al nombre de archivo, y la comprobación de que es un nombre y no una ruta.
//!
//! `Path::join` no quita los `..` ni las barras, así que un nombre como `../../tmp/robado`
//! salía de la carpeta prevista: al leer abría un JSON de cualquier sitio y al guardar
//! escribía fuera. Los comandos están expuestos a todo el webview, que también ejecuta
//! contenido de terceros, así que la comprobación vive en el tipo y no en cada llamada.

use std::path::{Component, Path, PathBuf};

use super::error::StorageError;

/// Nombre de archivo ya comprobado, sin extensión.
///
/// Es el único camino para formar la ruta de una canción o de su progreso. `Path::join`
/// no quita los `..` ni las barras, así que un nombre como `../../tmp/robado` salía de la
/// carpeta prevista: al leer abría un JSON de cualquier sitio y al guardar escribía fuera.
/// Los comandos están expuestos a todo el webview, que también ejecuta contenido de
/// terceros, así que la comprobación vive en el tipo y no en cada llamada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Slug(String);

impl Slug {
    /// Acepta sólo un nombre que sea un único componente de ruta normal.
    pub(crate) fn new(name: &str) -> Result<Self, StorageError> {
        let mut components = Path::new(name).components();
        let single = matches!(
            (components.next(), components.next()),
            (Some(Component::Normal(only)), None) if only == name
        );
        // La barra invertida sólo separa en Windows, pero un nombre con ella no debe
        // pasar en ninguna plataforma: el mismo repositorio se abre en las dos.
        if !single || name.contains(['\\', '\0']) {
            return Err(StorageError::InvalidName {
                name: name.to_owned(),
            });
        }
        Ok(Self(name.to_owned()))
    }

    /// Ruta del archivo JSON de este nombre dentro de `dir`.
    pub(crate) fn file_in(&self, dir: &Path) -> PathBuf {
        dir.join(format!("{}.json", self.0))
    }
}

/// Convierte un título en un nombre de archivo seguro y legible.
///
/// Se quitan los acentos y todo lo que no sea alfanumérico, y los espacios pasan a
/// guiones: `"Wish You Were Here"` da `wish-you-were-here`. Que el nombre siga siendo
/// reconocible importa, porque estos archivos se leen en un `git log`.
#[must_use]
pub fn slugify(title: &str) -> String {
    let mut slug = String::with_capacity(title.len());
    let mut last_was_dash = true; // evita empezar con guion

    for character in title.chars() {
        let plain = deaccent(character);
        if plain.is_ascii_alphanumeric() {
            slug.push(plain.to_ascii_lowercase());
            last_was_dash = false;
        } else if !last_was_dash {
            slug.push('-');
            last_was_dash = true;
        }
    }

    while slug.ends_with('-') {
        slug.pop();
    }
    slug
}

/// Sustituye una vocal acentuada por su equivalente sin acento.
fn deaccent(character: char) -> char {
    match character {
        'á' | 'à' | 'ä' | 'â' | 'Á' | 'À' | 'Ä' | 'Â' => 'a',
        'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' | 'Ó' | 'Ò' | 'Ö' | 'Ô' => 'o',
        'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
        'ñ' | 'Ñ' => 'n',
        other => other,
    }
}
