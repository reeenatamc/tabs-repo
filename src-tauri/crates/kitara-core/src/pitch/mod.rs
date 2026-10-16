//! Alturas, afinaciones y conversiones entre traste y nota.
//!
//! Convenciones que se respetan en todo el proyecto:
//!
//! - Las notas MIDI van de 0 a 127, con `60 = do central (C4)`.
//! - La **cuerda 1 es la más aguda** (mi agudo en afinación estándar), igual que en
//!   alphaTab y Guitar Pro. Invertir esto es el error clásico de las aplicaciones de
//!   tablatura, así que los tipos lo hacen explícito.
//! - El **traste es relativo a la cejilla**: la altura real de una nota es
//!   `afinación[cuerda - 1] + cejilla + traste`.

pub mod class;
pub mod key;
pub mod tuning;

#[cfg(test)]
mod tests;

pub use class::{PitchClass, PitchClassSet};
pub use key::{KeyMode, KeySignature};
pub use tuning::Tuning;

/// Número de semitonos en una octava.
pub const SEMITONES_PER_OCTAVE: u8 = 12;

/// Nota MIDI más alta (G9).
const MAX_MIDI: u8 = 127;

/// Nombres de las clases de altura, con sostenidos.
const SHARP_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// Nombres de las clases de altura, con bemoles.
const FLAT_NAMES: [&str; 12] = [
    "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
];

/// Convierte una nota MIDI a notación científica, por ejemplo `"E4"`.
#[must_use]
pub fn midi_to_scientific(midi: u8) -> String {
    let class = PitchClass::from_midi(midi);
    // En notación científica, do central (MIDI 60) es C4.
    let octave = i16::from(midi) / 12 - 1;
    format!("{}{octave}", class.name_sharp())
}

/// Interpreta notación científica, por ejemplo `"E4"` o `"Bb3"`, como nota MIDI.
#[must_use]
pub fn scientific_to_midi(text: &str) -> Option<u8> {
    let mut chars = text.chars();
    let letter = chars.next()?.to_ascii_uppercase();
    let base = match letter {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };

    let rest: String = chars.collect();
    let (accidental, octave_text) = match rest.chars().next() {
        Some('#') => (1_i16, &rest[1..]),
        Some('b') => (-1_i16, &rest[1..]),
        _ => (0_i16, rest.as_str()),
    };

    let octave: i16 = octave_text.parse().ok()?;
    let value = (octave + 1) * 12 + base + accidental;
    u8::try_from(value).ok().filter(|midi| *midi <= MAX_MIDI)
}
