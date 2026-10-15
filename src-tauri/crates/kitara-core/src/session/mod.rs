//! La sesión de edición: una partitura abierta, su historial y la propuesta pendiente.
//!
//! Vive en el núcleo y no en la cáscara porque no necesita nada de Tauri ni del disco: lo
//! que hace falta para guardar lo pide por un puerto ([`crate::ports::SongStore`]). Eso es
//! lo que permite probar cada regla sin montar una aplicación y sin carpetas temporales,
//! incluidos los caminos de error, que son los que pierden trabajo.
//!
//! Los errores salen tal como los dan el historial y el almacén. La cáscara los traduce a
//! lo que muestra la interfaz: aquí no se sabe cómo se presentan.

pub mod bar;
pub mod view;

#[cfg(test)]
mod tests;

use crate::alphatex::to_alphatex;
use crate::edit::{EditCommand, EditError, EditHistory};
use crate::model::{normalize_tags, Score};
use crate::ports::{SongStore, StoreError};

pub use view::{ArrangementPreview, BarView, BeatSummary, NoteSummary, SessionView};

/// Fallos de una operación sobre la sesión.
///
/// La cáscara los traduce a lo que muestra la interfaz: aquí no se sabe cómo se presentan.
#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    /// No había ninguna propuesta de arreglo que aceptar.
    #[error("no hay ninguna propuesta que aceptar")]
    NothingPending,
    /// La edición no se pudo aplicar.
    #[error("{0}")]
    Edit(#[from] EditError),
}

/// Una partitura abierta con todo lo necesario para editarla.
pub struct Session {
    /// La partitura que se está editando.
    pub score: Score,
    /// Operaciones hechas, para deshacer y rehacer.
    pub history: EditHistory,
    /// Versión adornada propuesta, todavía sin aceptar.
    pub pending: Option<Score>,
    /// Si hay cambios que no se han guardado todavía.
    pub dirty: bool,
}

/// Los datos de cabecera que se quieren cambiar. Lo que llega en `None` no se toca.
///
/// Van en un struct y no en cuatro parámetros sueltos porque cuatro `Option` seguidos del
/// mismo tipo se intercambian sin que el compilador diga nada.
#[derive(Default, Debug, Clone, PartialEq)]
pub struct MetaChange {
    /// Título de la canción.
    pub title: Option<String>,
    /// Intérprete.
    pub artist: Option<String>,
    /// De dónde se sacó.
    pub source_url: Option<String>,
    /// Tempo de la grabación original.
    pub tempo_bpm: Option<f32>,
}

impl Session {
    /// Abre una partitura como sesión nueva: sin historial, sin propuesta y sin cambios.
    #[must_use]
    pub fn opened(score: Score) -> Self {
        Self {
            score,
            history: EditHistory::new(),
            pending: None,
            dirty: false,
        }
    }

    /// Lo que necesita la interfaz para pintarse.
    #[must_use]
    pub fn view(&self) -> SessionView {
        SessionView {
            tex: to_alphatex(&self.score),
            title: self.score.meta.title.clone(),
            bar_count: self.score.bar_count(),
            can_undo: self.history.can_undo(),
            can_redo: self.history.can_redo(),
            is_dirty: self.dirty,
        }
    }

    /// Marca que la partitura cambió.
    ///
    /// Además tira la propuesta de arreglo que hubiera pendiente: se calculó sobre la
    /// versión de antes de esta edición, así que aceptarla ahora pisaría lo que se acaba de
    /// escribir sin que nadie se entere.
    fn touched(&mut self) {
        self.dirty = true;
        self.pending = None;
    }

    /// Aplica una operación de edición.
    ///
    /// # Errors
    ///
    /// Falla si la operación no es válida.
    pub fn apply(&mut self, command: &EditCommand) -> Result<(), EditError> {
        self.history.apply(&mut self.score, command)?;
        self.touched();
        Ok(())
    }

    /// Aplica varias operaciones como un solo paso de deshacer.
    ///
    /// # Errors
    ///
    /// Igual que [`Session::apply`].
    pub fn apply_batch(&mut self, commands: Vec<EditCommand>) -> Result<(), EditError> {
        self.apply(&EditCommand::Batch { commands })
    }

    /// Deshace la última operación.
    ///
    /// # Errors
    ///
    /// Falla si la inversa no se puede aplicar.
    pub fn undo(&mut self) -> Result<(), EditError> {
        self.history.undo(&mut self.score)?;
        self.touched();
        Ok(())
    }

    /// Rehace la última operación deshecha.
    ///
    /// # Errors
    ///
    /// Falla si la operación no se puede volver a aplicar.
    pub fn redo(&mut self) -> Result<(), EditError> {
        self.history.redo(&mut self.score)?;
        self.touched();
        Ok(())
    }

    /// Cambia los datos de cabecera.
    pub fn set_meta(&mut self, change: MetaChange) {
        let meta = &mut self.score.meta;
        if let Some(title) = change.title {
            meta.title = title;
        }
        if let Some(artist) = change.artist {
            meta.artist = Some(artist);
        }
        if let Some(url) = change.source_url {
            meta.source_url = Some(url);
        }
        if let Some(tempo) = change.tempo_bpm {
            meta.tempo_bpm = tempo;
        }
        self.touched();
    }

    /// Pone las etiquetas de la canción.
    pub fn set_tags(&mut self, tags: Vec<String>) {
        self.score.meta.tags = normalize_tags(tags);
        self.touched();
    }

    /// Cambia el programa General MIDI de la pista.
    pub fn set_instrument(&mut self, program: u8) {
        if let Some(track) = self.score.tracks.first_mut() {
            track.midi_program = program;
        }
        self.touched();
    }

    /// Guarda la partitura y devuelve el nombre con el que quedó.
    ///
    /// # Errors
    ///
    /// Falla si el título no da un nombre válido o si no se puede escribir.
    pub fn save_in(&mut self, songs: &dyn SongStore) -> Result<String, StoreError> {
        let slug = songs.save(&mut self.score)?;
        // Sólo cuando el guardado ha ido bien. Si falla, la interfaz tiene que seguir
        // avisando de que hay cambios sin guardar, que es lo único que impide cerrar y
        // perder la transcripción.
        self.dirty = false;
        Ok(slug)
    }

    /// Guarda a un lado una versión adornada, sin aplicarla.
    pub fn offer(&mut self, arranged: Score) {
        self.pending = Some(arranged);
    }

    /// Propone una versión más difícil sin tocar la partitura abierta.
    ///
    /// No se aplica nada hasta que se acepta: la persona tiene que poder escucharla y
    /// descartarla, porque el criterio musical no se puede dar por bueno sin oírlo.
    pub fn preview_harder(&mut self, target_delta: f32) -> ArrangementPreview {
        let options = crate::transform::Options {
            target_delta,
            ..crate::transform::Options::default()
        };
        let (arranged, arrangement) = crate::transform::embellish(&self.score, options);
        let tex = to_alphatex(&arranged);
        // Se guarda a un lado para poder aceptarla sin recalcular.
        self.offer(arranged);
        ArrangementPreview { arrangement, tex }
    }

    /// Descarta la propuesta de arreglo pendiente.
    pub fn discard_pending(&mut self) {
        self.pending = None;
    }

    /// Deja la propuesta pendiente como versión actual.
    ///
    /// El cambio entra en el historial como una sustitución de la partitura entera, así que
    /// se deshace igual que cualquier otra edición.
    ///
    /// # Errors
    ///
    /// Falla si no hay propuesta o si la sustitución no se puede aplicar.
    pub fn accept_pending(&mut self) -> Result<(), SessionError> {
        let arranged = self.pending.take().ok_or(SessionError::NothingPending)?;
        self.history.apply(
            &mut self.score,
            &EditCommand::ReplaceScore {
                score: Box::new(arranged),
            },
        )?;
        self.dirty = true;
        Ok(())
    }

    /// Dificultad de la partitura abierta, de 0 a 100.
    #[must_use]
    pub fn difficulty(&self) -> f32 {
        crate::difficulty::evaluate(&self.score).score
    }

    /// Estado del compás que pide la interfaz para pintar la rejilla.
    #[must_use]
    pub fn bar_view(&self, bar: u32) -> BarView {
        let signature = self
            .score
            .master_bars
            .get(bar as usize)
            .map(|master| master.time_signature)
            .unwrap_or_default();

        let capacity = bar::capacity(signature);
        let written = bar::written(&self.score, bar);

        BarView {
            beats: bar::beat_summaries(&self.score, bar),
            numerator: signature.numerator,
            denominator: signature.denominator,
            is_full: written >= capacity,
            filled: bar::ratio(written, capacity),
        }
    }
}
