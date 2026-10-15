//! Lo que el dominio necesita de un almacén, sin saber qué hay detrás.
//!
//! La sesión llamaba a las funciones de disco directamente. Eso obliga a cada prueba a
//! montar una carpeta temporal y, sobre todo, deja sin probar lo que pasa cuando el
//! guardado falla: no se le puede pedir al disco que se llene a propósito. Ese camino sin
//! probar es el del fallo que borraba el progreso en silencio.
//!
//! Aquí se describe lo que hace falta y nada más. Las pruebas pasan un almacén de mentira
//! que falla cuando conviene; la aplicación pasa el que escribe archivos.

use serde::Serialize;
use thiserror::Error;

use crate::model::Score;
use crate::practice::Practice;

/// Fallos de un almacén, contados en canciones y no en archivos.
///
/// Las tres primeras variantes existen porque el dominio hace algo distinto con cada una, y
/// la diferencia importa: dar por vacío lo que está corrupto es lo que hacía desaparecer el
/// progreso de práctica sin avisar. Una canción que no está puede empezar de cero; una que
/// está y no se entiende tiene que detener la operación y decirlo.
#[derive(Debug, Error, Serialize, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// No hay ninguna canción guardada con ese nombre.
    #[error("«{song}» no está guardada")]
    Missing {
        /// Nombre pedido.
        song: String,
    },
    /// Está guardada, pero su contenido no se entiende.
    ///
    /// Nunca se trata como si no existiera: eso perdería lo que hubiera dentro.
    #[error("«{song}» está guardada pero no se entiende: {reason}")]
    Damaged {
        /// Nombre de la canción.
        song: String,
        /// Qué se encontró en su lugar.
        reason: String,
    },
    /// La operación no se pudo completar.
    #[error("no se pudo guardar «{song}»: {reason}")]
    Failed {
        /// Nombre de la canción.
        song: String,
        /// Motivo que dio el almacén.
        reason: String,
    },
    /// El título no da un nombre con el que guardar.
    #[error("«{title}» no sirve como nombre")]
    Unnameable {
        /// Título rechazado.
        title: String,
    },
}

/// Leer y guardar canciones.
pub trait SongStore {
    /// Lee una canción por su nombre.
    ///
    /// # Errors
    ///
    /// [`StoreError::Missing`] si no está, [`StoreError::Damaged`] si está y no se entiende.
    fn load(&self, song: &str) -> Result<Score, StoreError>;

    /// Guarda la canción y devuelve el nombre con el que quedó.
    ///
    /// La recibe mutable porque guardar le fija la identidad: si todavía no tenía una, se la
    /// pone a partir del título.
    ///
    /// # Errors
    ///
    /// [`StoreError::Unnameable`] si el título no sirve, [`StoreError::Failed`] si no se
    /// pudo escribir.
    fn save(&self, score: &mut Score) -> Result<String, StoreError>;

    /// Lista el repertorio.
    ///
    /// # Errors
    ///
    /// [`StoreError::Failed`] si no se puede consultar.
    fn list(&self) -> Result<Vec<SongEntry>, StoreError>;
}

/// Resumen de una canción guardada, para listarlas sin cargarlas enteras.
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[derive(Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct SongEntry {
    /// Nombre con el que está guardada.
    pub slug: String,
    /// Título de la canción.
    pub title: String,
    /// Intérprete, si se anotó.
    pub artist: Option<String>,
    /// Número de compases.
    pub bar_count: u32,
    /// Etiquetas de la canción.
    pub tags: Vec<String>,
    /// Tempo de la grabación original.
    pub tempo_bpm: f32,
}

/// Leer y guardar el progreso de práctica.
///
/// Va aparte de [`SongStore`] porque son dos cosas con vidas distintas: la tablatura se
/// publica y el progreso es de quien la toca. Un almacén puede saber de una y no de la otra.
pub trait PracticeStore {
    /// Lee el progreso de una canción.
    ///
    /// Una canción sin progreso no es un error: es una que todavía no se ha ensayado, y eso
    /// se representa con el progreso vacío. Un progreso que existe y no se entiende sí lo
    /// es, y nunca se da por vacío: eso lo borraría.
    ///
    /// # Errors
    ///
    /// [`StoreError::Damaged`] si está guardado y no se entiende.
    fn load(&self, song: &str) -> Result<Practice, StoreError>;

    /// Guarda el progreso de una canción.
    ///
    /// # Errors
    ///
    /// [`StoreError::Failed`] si no se pudo escribir.
    fn save(&self, song: &str, practice: &Practice) -> Result<(), StoreError>;

    /// Devuelve el progreso de todas las canciones que tengan alguno.
    ///
    /// # Errors
    ///
    /// [`StoreError::Failed`] si no se puede consultar.
    fn list(&self) -> Result<Vec<PracticeEntry>, StoreError>;
}

/// Progreso de una canción, con la canción a la que pertenece.
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[derive(Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct PracticeEntry {
    /// Nombre con el que está guardada la canción.
    pub slug: String,
    /// Su progreso.
    pub practice: Practice,
}
