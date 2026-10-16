//! Las doce notas sin octava, y conjuntos de ellas.
//!
//! Sin octava porque para saber si una nota pertenece a una escala da igual en qué altura
//! suene: un do es un do en cualquier cuerda.

use serde::{Deserialize, Serialize};

use super::{FLAT_NAMES, SEMITONES_PER_OCTAVE, SHARP_NAMES};

/// Clase de altura: la nota sin octava, de 0 (do) a 11 (si).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PitchClass(u8);

impl PitchClass {
    /// Crea una clase de altura, plegando al rango 0..12.
    #[must_use]
    pub const fn new(value: u8) -> Self {
        Self(value % SEMITONES_PER_OCTAVE)
    }

    /// Clase de altura de una nota MIDI.
    #[must_use]
    pub const fn from_midi(midi: u8) -> Self {
        Self(midi % SEMITONES_PER_OCTAVE)
    }

    /// Valor numérico, de 0 a 11.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }

    /// Nombre con sostenidos, por ejemplo `"C#"`.
    #[must_use]
    pub fn name_sharp(self) -> &'static str {
        SHARP_NAMES[self.0 as usize]
    }

    /// Nombre con bemoles, por ejemplo `"Db"`.
    #[must_use]
    pub fn name_flat(self) -> &'static str {
        FLAT_NAMES[self.0 as usize]
    }

    /// Transporta la clase de altura por un número de semitonos con signo.
    #[must_use]
    pub const fn transpose(self, semitones: i8) -> Self {
        let raw = (self.0 as i16 + semitones as i16).rem_euclid(SEMITONES_PER_OCTAVE as i16);
        Self(raw as u8)
    }
}

/// Conjunto de clases de altura, representado como máscara de 12 bits.
///
/// Sirve para escalas y para las notas de un acorde, que es lo que consultan las
/// transformaciones al decidir si una nota añadida encaja.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PitchClassSet(u16);

impl PitchClassSet {
    /// Conjunto vacío.
    #[must_use]
    pub const fn empty() -> Self {
        Self(0)
    }

    /// Construye el conjunto a partir de clases de altura sueltas.
    #[must_use]
    pub fn from_classes(classes: &[PitchClass]) -> Self {
        let mut set = Self::empty();
        for &class in classes {
            set = set.with(class);
        }
        set
    }

    /// Devuelve el conjunto con una clase de altura añadida.
    #[must_use]
    pub const fn with(self, class: PitchClass) -> Self {
        Self(self.0 | (1 << class.0))
    }

    /// ¿Contiene esta clase de altura?
    #[must_use]
    pub const fn contains(self, class: PitchClass) -> bool {
        self.0 & (1 << class.0) != 0
    }

    /// ¿Contiene la clase de altura de esta nota MIDI?
    #[must_use]
    pub const fn contains_midi(self, midi: u8) -> bool {
        self.contains(PitchClass::from_midi(midi))
    }

    /// Número de clases distintas en el conjunto.
    #[must_use]
    pub const fn len(self) -> u32 {
        self.0.count_ones()
    }

    /// ¿Está vacío?
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Unión de dos conjuntos.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Transporta el conjunto entero por un número de semitonos con signo.
    #[must_use]
    pub fn transposed(self, semitones: i8) -> Self {
        let mut result = Self::empty();
        for value in 0..SEMITONES_PER_OCTAVE {
            let class = PitchClass::new(value);
            if self.contains(class) {
                result = result.with(class.transpose(semitones));
            }
        }
        result
    }

    /// Itera las clases de altura contenidas, de grave a aguda.
    pub fn iter(self) -> impl Iterator<Item = PitchClass> {
        (0..SEMITONES_PER_OCTAVE)
            .map(PitchClass::new)
            .filter(move |&c| self.contains(c))
    }
}
