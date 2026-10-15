//! El estado que la aplicación comparte entre comandos, y el error que ve la interfaz.
//!
//! Es lo único que sabe de candados. Las reglas viven en [`kitara_core::session`], que no
//! necesita saber que hay varios hilos: aquí se toma el candado, se le presta la sesión y se
//! traduce lo que salga.

use std::path::PathBuf;
use std::sync::Mutex;

use kitara_core::session::Session;

use crate::files::{FilePractice, FileSongs};

/// Estado compartido de la aplicación.
#[derive(Default)]
pub struct AppState {
    session: Mutex<Option<Session>>,
    /// Raíz del repositorio donde viven las tablaturas.
    root: Mutex<Option<PathBuf>>,
}

/// Fallos que devuelven los comandos, ya en forma de texto para mostrar en la interfaz.
///
/// Se llama así y no `SessionError` porque es el error de la frontera con el frontend, no
/// el de la sesión: el de la sesión vive en el núcleo y éste lo envuelve.
#[derive(Debug, thiserror::Error, serde::Serialize)]
pub enum CommandError {
    /// No hay ninguna partitura abierta.
    #[error("no hay ninguna partitura abierta")]
    NoSession,
    /// La operación falló.
    #[error("{0}")]
    Edit(String),
    /// El estado compartido quedó envenenado por un pánico previo.
    #[error("el estado de la sesión quedó corrupto: {0}")]
    Poisoned(String),
}

impl From<kitara_core::edit::EditError> for CommandError {
    fn from(error: kitara_core::edit::EditError) -> Self {
        Self::Edit(error.to_string())
    }
}

impl From<kitara_core::session::SessionError> for CommandError {
    fn from(error: kitara_core::session::SessionError) -> Self {
        Self::Edit(error.to_string())
    }
}

impl From<kitara_core::ports::StoreError> for CommandError {
    fn from(error: kitara_core::ports::StoreError) -> Self {
        Self::Edit(error.to_string())
    }
}

impl From<crate::storage::StorageError> for CommandError {
    fn from(error: crate::storage::StorageError) -> Self {
        Self::Edit(error.to_string())
    }
}

impl AppState {
    /// Fija la carpeta del repositorio donde se guardan las canciones.
    ///
    /// Si otro hilo entró en pánico con el candado tomado, se recupera igualmente: aquí se
    /// sobrescribe el valor entero, así que no puede quedar a medias. Descartar el aviso en
    /// silencio dejaba `root` sin fijar y todo guardado posterior fallaba con «no se sabe
    /// dónde guardar», sin rastro del motivo.
    pub fn set_root(&self, root: PathBuf) {
        let mut guard = self
            .root
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *guard = Some(root);
        // Sin esto, `root_path` seguiría rechazando el candado aunque el valor ya esté bien.
        self.root.clear_poison();
    }

    /// La raíz del repositorio, si ya se sabe cuál es.
    ///
    /// # Errors
    ///
    /// Falla si no se ha fijado o si el candado quedó envenenado.
    pub fn root_path(&self) -> Result<PathBuf, CommandError> {
        self.root
            .lock()
            .map_err(|error| CommandError::Poisoned(error.to_string()))?
            .clone()
            .ok_or_else(|| CommandError::Edit("no se sabe dónde guardar".to_owned()))
    }

    /// El almacén de canciones apuntando a la raíz configurada.
    ///
    /// # Errors
    ///
    /// Falla si todavía no se sabe dónde está el repositorio.
    pub fn songs(&self) -> Result<FileSongs, CommandError> {
        Ok(FileSongs::new(self.root_path()?))
    }

    /// El almacén de progreso apuntando a la raíz configurada.
    ///
    /// # Errors
    ///
    /// Falla si todavía no se sabe dónde está el repositorio.
    pub fn practice(&self) -> Result<FilePractice, CommandError> {
        Ok(FilePractice::new(self.root_path()?))
    }

    /// Deja una sesión como la activa y devuelve su estado.
    ///
    /// Crear una canción y abrir una guardada hacían el mismo baile con el candado, cada
    /// una por su cuenta.
    ///
    /// # Errors
    ///
    /// Falla si el candado quedó envenenado por un pánico previo.
    pub fn replace_session(
        &self,
        session: Session,
    ) -> Result<kitara_core::session::SessionView, CommandError> {
        let view = session.view();
        let mut guard = self
            .session
            .lock()
            .map_err(|error| CommandError::Poisoned(error.to_string()))?;
        *guard = Some(session);
        Ok(view)
    }

    /// Ejecuta una operación sobre la sesión abierta.
    ///
    /// # Errors
    ///
    /// [`CommandError::NoSession`] si no hay partitura abierta, o lo que devuelva la
    /// operación.
    pub fn with_session<T>(
        &self,
        action: impl FnOnce(&mut Session) -> Result<T, CommandError>,
    ) -> Result<T, CommandError> {
        let mut guard = self
            .session
            .lock()
            .map_err(|error| CommandError::Poisoned(error.to_string()))?;
        let session = guard.as_mut().ok_or(CommandError::NoSession)?;
        action(session)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{AppState, CommandError};

    #[test]
    fn sin_sesion_las_operaciones_avisan_en_vez_de_reventar() {
        let state = AppState::default();
        let error = state.with_session(|_| Ok(())).unwrap_err();
        assert!(matches!(error, CommandError::NoSession));
    }

    #[test]
    fn fijar_la_raiz_con_el_candado_envenenado_no_se_pierde_en_silencio() {
        let state = std::sync::Arc::new(AppState::default());
        let envenenador = std::sync::Arc::clone(&state);
        let _ = std::thread::spawn(move || {
            let _guard = envenenador.root.lock().unwrap();
            panic!("pánico provocado a propósito para envenenar el candado");
        })
        .join();

        state.set_root(std::path::PathBuf::from("/tmp/kitara-prueba"));

        assert_eq!(
            state.root_path().unwrap(),
            std::path::PathBuf::from("/tmp/kitara-prueba"),
            "la raíz se fija aunque el candado estuviera envenenado"
        );
    }
}
