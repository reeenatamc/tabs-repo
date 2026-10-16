//! Por qué falló una operación de disco.
//!
//! Son fallos del medio, no del dominio: hablan de rutas y de lo que dijo el sistema. El
//! adaptador los traduce a [`kitara_core::ports::StoreError`], que habla de canciones.

use serde::Serialize;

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
