//! La afinación del instrumento: qué nota da cada cuerda al aire.

use serde::{Deserialize, Serialize};

/// Afinación de un instrumento de cuerda.
///
/// `midi_notes[0]` es la cuerda **más aguda** (la 1ª). Guardar el orden al revés es
/// el error clásico, así que los accesos van siempre por [`Tuning::string_pitch`].
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Tuning {
    /// Notas MIDI al aire, de la cuerda más aguda a la más grave.
    pub midi_notes: Vec<u8>,
    /// Nombre legible, por ejemplo `"Drop D"`. `None` si es una afinación sin nombre.
    pub label: Option<String>,
}

impl Default for Tuning {
    fn default() -> Self {
        Self::standard()
    }
}

impl Tuning {
    /// Afinación estándar de guitarra: E4 B3 G3 D3 A2 E2.
    #[must_use]
    pub fn standard() -> Self {
        Self {
            midi_notes: vec![64, 59, 55, 50, 45, 40],
            label: Some("Estándar".to_owned()),
        }
    }

    /// Afinación en Re grave: E4 B3 G3 D3 A2 D2.
    #[must_use]
    pub fn drop_d() -> Self {
        Self {
            midi_notes: vec![64, 59, 55, 50, 45, 38],
            label: Some("Drop D".to_owned()),
        }
    }

    /// Número de cuerdas.
    #[must_use]
    pub fn string_count(&self) -> u8 {
        // Una guitarra no pasa de 12 cuerdas; el truncamiento no puede ocurrir.
        self.midi_notes.len() as u8
    }

    /// Nota MIDI de una cuerda al aire, sin cejilla.
    ///
    /// `string` es 1 para la cuerda más aguda. Devuelve `None` si la cuerda no existe.
    #[must_use]
    pub fn string_pitch(&self, string: u8) -> Option<u8> {
        if string == 0 {
            return None;
        }
        self.midi_notes.get(usize::from(string - 1)).copied()
    }

    /// Altura real que suena al pisar un traste.
    ///
    /// El traste es relativo a la cejilla, así que la cejilla se suma aquí.
    #[must_use]
    pub fn sounding_pitch(&self, string: u8, fret: u8, capo: u8) -> Option<u8> {
        let open = self.string_pitch(string)?;
        open.checked_add(capo)?.checked_add(fret)
    }

    /// Todas las posiciones `(cuerda, traste)` que producen una altura dada.
    ///
    /// Es la base del solucionador de digitaciones: una misma nota se puede tocar en
    /// varios sitios del mástil, y elegir bien es lo que hace una tablatura cómoda.
    #[must_use]
    pub fn positions_for_pitch(&self, pitch: u8, capo: u8, fret_count: u8) -> Vec<(u8, u8)> {
        let mut positions = Vec::new();
        for string in 1..=self.string_count() {
            let Some(open) = self.string_pitch(string) else {
                continue;
            };
            let base = u16::from(open) + u16::from(capo);
            if u16::from(pitch) < base {
                continue;
            }
            let fret = u16::from(pitch) - base;
            if fret <= u16::from(fret_count) {
                positions.push((string, fret as u8));
            }
        }
        positions
    }
}
