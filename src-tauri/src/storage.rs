//! Guardado y carga de tablaturas en disco.
//!
//! Cada canción es un archivo JSON dentro de `songs/`, en el propio repositorio. Es una
//! decisión deliberada: al vivir en git se obtiene copia de seguridad, historial de cómo
//! evolucionó cada arreglo y publicación con un `push`, sin montar nada.
//!
//! El JSON va indentado a propósito. Ocupa algo más, pero un `git diff` de una tablatura
//! se puede leer, y eso vale mucho más que los bytes ahorrados.

use std::path::{Component, Path, PathBuf};

use kitara_core::model::Score;
pub use kitara_core::ports::SongEntry;
use serde::Serialize;

/// Carpeta donde viven las tablaturas, relativa a la raíz del repositorio.
const SONGS_DIR: &str = "songs";

/// Cuántos sufijos se prueban antes de rendirse al buscar nombre de archivo.
///
/// Si se llega al límite es que hay cientos de canciones con títulos que se reducen al
/// mismo nombre, y eso no es un caso que haya que resolver sino uno que hay que avisar.
const MAX_NAME_ATTEMPTS: u32 = 200;

/// Fallos de disco, ya en texto legible para la interfaz.
#[derive(Debug, thiserror::Error, Serialize)]
pub enum StorageError {
    /// No se pudo leer o escribir.
    #[error("no se pudo acceder a «{path}»: {reason}")]
    Io {
        /// Archivo implicado.
        path: String,
        /// Motivo del sistema.
        reason: String,
    },
    /// El archivo no existe.
    ///
    /// Va aparte de [`StorageError::Io`] porque es la única condición ante la que quien
    /// llama hace algo distinto: una canción sin progreso empieza de cero, mientras que un
    /// archivo que está y no se puede leer tiene que detener la operación.
    #[error("«{path}» no existe")]
    NotFound {
        /// Archivo que se buscaba.
        path: String,
    },
    /// El archivo no contiene una partitura válida.
    #[error("«{path}» no es una tablatura válida: {reason}")]
    Malformed {
        /// Archivo implicado.
        path: String,
        /// Motivo del análisis.
        reason: String,
    },
    /// El título no da un nombre de archivo utilizable.
    #[error("el título no sirve como nombre de archivo")]
    EmptyName,
    /// El nombre de canción pedido intenta salirse de su carpeta.
    #[error("«{name}» no es un nombre de canción válido")]
    InvalidName {
        /// Nombre rechazado.
        name: String,
    },
    /// Hay demasiadas canciones peleándose por el mismo nombre de archivo.
    #[error("ya hay demasiadas canciones llamadas parecido a «{base}»")]
    NoFreeName {
        /// Nombre base que no se pudo liberar.
        base: String,
    },
}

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

/// Carpeta de canciones, creándola si hace falta.
fn songs_dir(root: &Path) -> Result<PathBuf, StorageError> {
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{list, load, save, slugify, Slug, StorageError};
    use kitara_core::model::Score;

    /// Carpeta temporal propia de cada prueba, para que no se pisen entre ellas.
    fn temp_root(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("kitara-test-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn el_titulo_se_convierte_en_nombre_de_archivo_legible() {
        assert_eq!(slugify("Wish You Were Here"), "wish-you-were-here");
        assert_eq!(slugify("Canción Bonita"), "cancion-bonita");
        assert_eq!(slugify("  Espacios   raros  "), "espacios-raros");
        assert_eq!(slugify("AC/DC — Thunderstruck"), "ac-dc-thunderstruck");
    }

    #[test]
    fn un_titulo_sin_letras_no_da_nombre() {
        assert_eq!(slugify("¿¡...!?"), "");
        let root = temp_root("sin-nombre");
        let mut score = Score::new("¿¡...!?", 1);
        assert!(matches!(
            save(&root, &mut score).unwrap_err(),
            StorageError::EmptyName
        ));
    }

    #[test]
    fn guardar_y_volver_a_cargar_conserva_la_partitura() {
        let root = temp_root("ida-y-vuelta");
        let mut score = Score::new("Blackbird", 12);
        score.meta.artist = Some("The Beatles".to_owned());
        score.meta.tempo_bpm = 96.0;

        let slug = save(&root, &mut score).unwrap();
        assert_eq!(slug, "blackbird");

        let loaded = load(&root, &slug).unwrap();
        assert_eq!(loaded.meta.title, "Blackbird");
        assert_eq!(loaded.meta.artist.as_deref(), Some("The Beatles"));
        assert_eq!(loaded.bar_count(), 12);
        assert_eq!(loaded.id, score.id, "el identificador se conserva");
    }

    #[test]
    fn volver_a_guardar_la_misma_cancion_no_le_cambia_el_identificador() {
        // Reabrir una canción en otra sesión no la convierte en otra canción. Cuando cada
        // guardado estrenaba identificador, el archivo salía modificado en git aunque no
        // se hubiera tocado ni una nota.
        let root = temp_root("identificador-estable");
        let mut primera = Score::new("Blackbird", 4);
        let slug = save(&root, &mut primera).unwrap();

        let mut segunda = Score::new("Blackbird", 4);
        assert_ne!(
            segunda.id, primera.id,
            "cada sesión nace con su identificador"
        );

        save(&root, &mut segunda).unwrap();
        assert_eq!(
            segunda.id, primera.id,
            "al guardar se adopta el del archivo"
        );
        assert_eq!(load(&root, &slug).unwrap().id, primera.id);
    }

    #[test]
    fn el_json_guardado_es_legible_para_git() {
        let root = temp_root("legible");
        let mut score = Score::new("Prueba", 2);
        save(&root, &mut score).unwrap();

        let json = std::fs::read_to_string(root.join("songs").join("prueba.json")).unwrap();
        assert!(
            json.lines().count() > 10,
            "el JSON va indentado para que el diff se pueda leer"
        );
    }

    #[test]
    fn no_se_escriben_los_campos_que_estan_en_su_valor_por_defecto() {
        // Un archivo lleno de `"repeat_start": false` entierra el cambio de verdad cuando
        // se lee un `git diff`, que es justamente para lo que existen estos archivos.
        let root = temp_root("compacto");
        save(&root, &mut Score::new("Prueba", 16)).unwrap();

        let json = std::fs::read_to_string(root.join("songs").join("prueba.json")).unwrap();
        for noise in [
            "\"repeat_start\"",
            "\"free_time\"",
            "\"anacrusis\"",
            "\"double_bar\"",
            "\"subtitle\"",
            "\"album\"",
        ] {
            assert!(
                !json.contains(noise),
                "{noise} sobra cuando vale lo de siempre"
            );
        }
        assert!(
            json.contains("\"title\""),
            "lo que sí importa se sigue escribiendo"
        );
    }

    #[test]
    fn lo_omitido_se_recupera_con_su_valor_por_defecto() {
        let root = temp_root("defectos");
        let mut score = Score::new("Prueba", 2);
        score.master_bars[1].repeat_start = true;
        save(&root, &mut score).unwrap();

        let loaded = load(&root, "prueba").unwrap();
        assert!(
            !loaded.master_bars[0].repeat_start,
            "lo omitido vuelve como falso"
        );
        assert!(
            loaded.master_bars[1].repeat_start,
            "lo que sí estaba se conserva"
        );
    }

    #[test]
    fn se_listan_las_canciones_ordenadas_por_titulo() {
        let root = temp_root("listado");
        for title in ["Zorro", "Alba", "Manzana"] {
            save(&root, &mut Score::new(title, 1)).unwrap();
        }

        let songs = list(&root).unwrap();
        let titles: Vec<_> = songs.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(titles, vec!["Alba", "Manzana", "Zorro"]);
    }

    #[test]
    fn un_archivo_corrupto_no_tumba_el_listado() {
        let root = temp_root("corrupto");
        save(&root, &mut Score::new("Buena", 1)).unwrap();
        std::fs::write(root.join("songs").join("rota.json"), "{ esto no es json").unwrap();

        let songs = list(&root).unwrap();
        assert_eq!(songs.len(), 1, "la canción sana sigue apareciendo");
        assert_eq!(songs[0].title, "Buena");
    }

    #[test]
    fn cargar_algo_que_no_existe_avisa_en_vez_de_reventar() {
        let root = temp_root("inexistente");
        assert!(matches!(
            load(&root, "no-existe").unwrap_err(),
            StorageError::NotFound { .. }
        ));
    }

    #[test]
    fn dos_titulos_distintos_no_se_pisan_el_archivo() {
        // «Canción bonita» y «¡Canción, bonita!» dan el mismo nombre al quitarles los
        // signos. Antes el segundo guardado machacaba al primero, y como se adoptaba su
        // identificador, en git parecía una modificación normal.
        let root = temp_root("colision");

        let mut primera = Score::new("Canción bonita", 4);
        let slug_primera = save(&root, &mut primera).unwrap();
        assert_eq!(slug_primera, "cancion-bonita");

        let mut segunda = Score::new("¡Canción, bonita!", 8);
        let slug_segunda = save(&root, &mut segunda).unwrap();

        assert_ne!(slug_segunda, slug_primera, "la segunda estrena archivo");
        assert_ne!(segunda.id, primera.id, "y sigue siendo otra canción");

        // La primera tiene que seguir entera, con sus compases y su título.
        let recuperada = load(&root, &slug_primera).unwrap();
        assert_eq!(recuperada.meta.title, "Canción bonita");
        assert_eq!(recuperada.bar_count(), 4);
        assert_eq!(recuperada.id, primera.id);
    }

    #[test]
    fn el_guardado_no_deja_temporales_tirados() {
        let root = temp_root("sin-temporales");
        save(&root, &mut Score::new("Blackbird", 4)).unwrap();

        let sobrantes: Vec<_> = std::fs::read_dir(root.join("songs"))
            .unwrap()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().map_or(true, |ext| ext != "json"))
            .map(|path| path.display().to_string())
            .collect();
        assert!(sobrantes.is_empty(), "sobran archivos: {sobrantes:?}");
    }

    #[test]
    fn un_nombre_que_se_sale_de_la_carpeta_no_se_acepta() {
        for name in [
            "../../../../tmp/robado",
            "..",
            ".",
            "",
            "a/b",
            "/etc/passwd",
            "a\\b",
            "a\0b",
        ] {
            assert!(
                matches!(Slug::new(name), Err(StorageError::InvalidName { .. })),
                "«{name:?}» debería rechazarse"
            );
        }
        assert!(Slug::new("cancion-bonita-2").is_ok());
    }

    #[test]
    fn cargar_con_un_nombre_que_sale_de_la_carpeta_no_lee_fuera() {
        let root = temp_root("carga-fuera");
        let fuera = root.join("fuera.json");
        std::fs::write(&fuera, "{}").unwrap();

        assert!(matches!(
            load(&root, "../fuera").unwrap_err(),
            StorageError::InvalidName { .. }
        ));
    }
}
