//! La tonalidad: qué notas pertenecen a la pieza.

use serde::{Deserialize, Serialize};

use super::class::{PitchClass, PitchClassSet};

/// Modo de una tonalidad.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum KeyMode {
    /// Modo mayor.
    #[default]
    Major,
    /// Modo menor.
    Minor,
}

/// Armadura: número de alteraciones y modo.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct KeySignature {
    /// Alteraciones en el círculo de quintas, de -7 (siete bemoles) a 7 (siete sostenidos).
    pub fifths: i8,
    /// Mayor o menor.
    pub mode: KeyMode,
}

impl KeySignature {
    /// Tonalidad de do mayor.
    #[must_use]
    pub const fn c_major() -> Self {
        Self {
            fifths: 0,
            mode: KeyMode::Major,
        }
    }

    /// Clase de altura de la tónica.
    #[must_use]
    pub fn tonic(self) -> PitchClass {
        // Cada paso en el círculo de quintas son 7 semitonos.
        let major_tonic = PitchClass::new(0).transpose((i16::from(self.fifths) * 7 % 12) as i8);
        match self.mode {
            KeyMode::Major => major_tonic,
            // La menor relativa está 3 semitonos por debajo.
            KeyMode::Minor => major_tonic.transpose(-3),
        }
    }

    /// Conjunto de clases de altura de la escala diatónica.
    #[must_use]
    pub fn scale(self) -> PitchClassSet {
        // Intervalos de la escala mayor; para la menor natural se parte de la relativa.
        const MAJOR_STEPS: [i8; 7] = [0, 2, 4, 5, 7, 9, 11];
        let root = match self.mode {
            KeyMode::Major => self.tonic(),
            KeyMode::Minor => self.tonic().transpose(3),
        };
        let mut set = PitchClassSet::empty();
        for step in MAJOR_STEPS {
            set = set.with(root.transpose(step));
        }
        set
    }
}
