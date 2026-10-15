//! Cómo va cada canción: lo que se sabe tocar y lo que todavía no.
//!
//! Una lista de canciones marcadas como «hechas» no dice nada. Lo que hace falta saber al
//! sentarse a ensayar es a qué velocidad sale hoy una pieza frente a la que debería, y qué
//! compases son los que siguen tropezando: eso es lo que decide qué se ensaya.
//!
//! Aquí está qué es el progreso y qué se puede hacer con él. Dónde se guarda lo decide la
//! cáscara, que cumple [`crate::ports::PracticeStore`].

use serde::{Deserialize, Serialize};

use crate::ports::{PracticeStore, StoreError};

/// En qué punto está una canción.
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    /// Todavía se está sacando de la grabación.
    #[default]
    Sacando,
    /// Ya está escrita entera y toca ensayarla.
    Ensayando,
    /// Sale a tempo y de memoria.
    Lista,
}

/// El progreso de una canción.
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Practice {
    /// En qué punto está.
    pub status: Status,
    /// A qué velocidad sale hoy. Cero mientras no se haya medido.
    pub tempo_bpm: f32,
    /// A qué velocidad tiene que salir. Cero significa «la de la grabación».
    pub target_bpm: f32,
    /// Compases que siguen tropezando, en orden y sin repetir.
    pub tricky_bars: Vec<u32>,
}

impl Practice {
    /// Marca o desmarca un compás como atragantado.
    ///
    /// La misma tecla pone y quita: un compás deja de atragantarse de un día para otro y
    /// tener que buscar dónde se desmarca haría que nadie lo desmarcara nunca.
    pub fn toggle_bar(&mut self, bar: u32) {
        if let Some(at) = self.tricky_bars.iter().position(|&marked| marked == bar) {
            self.tricky_bars.remove(at);
        } else {
            self.tricky_bars.push(bar);
            self.tricky_bars.sort_unstable();
        }
    }
}

/// Lo que se quiere cambiar del progreso. Lo que llega en `None` no se toca.
///
/// La interfaz cambia una cosa cada vez y no tiene por qué reenviar el resto para no
/// borrarlo sin querer.
#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub struct Change {
    /// Nuevo estado de estudio.
    pub status: Option<Status>,
    /// Tempo al que se consigue tocar.
    pub tempo_bpm: Option<f32>,
    /// Tempo al que se quiere llegar.
    pub target_bpm: Option<f32>,
}

/// Aplica unos cambios al progreso de una canción y lo deja guardado.
///
/// Los tempos negativos se recortan a cero: llegan de un campo de texto de la interfaz.
///
/// # Errors
///
/// Falla si el progreso no se puede leer o no se puede escribir.
pub fn update(
    store: &dyn PracticeStore,
    song: &str,
    change: Change,
) -> Result<Practice, StoreError> {
    let mut practice = store.load(song)?;

    if let Some(status) = change.status {
        practice.status = status;
    }
    if let Some(tempo) = change.tempo_bpm {
        practice.tempo_bpm = tempo.max(0.0);
    }
    if let Some(target) = change.target_bpm {
        practice.target_bpm = target.max(0.0);
    }

    store.save(song, &practice)?;
    Ok(practice)
}

/// Marca o desmarca un compás como atragantado y lo deja guardado.
///
/// # Errors
///
/// Falla si el progreso no se puede leer o no se puede escribir.
pub fn toggle_bar(store: &dyn PracticeStore, song: &str, bar: u32) -> Result<Practice, StoreError> {
    let mut practice = store.load(song)?;
    practice.toggle_bar(bar);
    store.save(song, &practice)?;
    Ok(practice)
}

#[cfg(test)]
mod tests;
