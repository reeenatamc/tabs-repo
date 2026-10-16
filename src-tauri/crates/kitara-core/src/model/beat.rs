//! El pulso: un ataque simultáneo de notas, con su duración y sus efectos.

use serde::{Deserialize, Serialize};

use super::{is_false, is_zero_u8, BeatId, Duration, Fraction, Note, Provenance, Tuplet};

/// Un pulso: un ataque simultáneo de cero o más notas, con su duración.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Beat {
    /// Identificador estable.
    pub id: BeatId,
    /// Figura rítmica.
    pub duration: Duration,
    /// Número de puntillos.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub dots: u8,
    /// Grupo irregular al que pertenece, por ejemplo un tresillo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tuplet: Option<Tuplet>,
    /// Es un silencio.
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_rest: bool,
    /// Notas que suenan. Vacío si es silencio.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<Note>,
    /// Matiz dinámico.
    #[serde(default, skip_serializing_if = "Dynamics::is_default")]
    pub dynamics: Dynamics,
    /// Efectos que afectan al pulso entero.
    #[serde(default, skip_serializing_if = "BeatEffects::is_empty")]
    pub effects: BeatEffects,
    /// Cifrado del acorde mostrado encima, por ejemplo `"Am7"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chord: Option<String>,
    /// Texto libre sobre el pulso.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// De qué transformación salió este pulso, si salió de alguna.
    #[serde(default)]
    pub provenance: Option<Provenance>,
}

impl Beat {
    /// Crea un silencio con la figura indicada.
    #[must_use]
    pub fn rest(id: BeatId, duration: Duration) -> Self {
        Self {
            is_rest: true,
            ..Self::new(id, duration)
        }
    }

    /// Crea un pulso vacío con la figura indicada.
    #[must_use]
    pub fn new(id: BeatId, duration: Duration) -> Self {
        Self {
            id,
            duration,
            dots: 0,
            tuplet: None,
            is_rest: false,
            notes: Vec::new(),
            dynamics: Dynamics::MF,
            effects: BeatEffects::default(),
            chord: None,
            text: None,
            provenance: None,
        }
    }

    /// Duración del pulso en redondas, teniendo en cuenta puntillos y grupos irregulares.
    ///
    /// Se calcula con enteros para evitar los errores de redondeo que harían fallar la
    /// comprobación de que un compás está bien relleno.
    #[must_use]
    pub fn duration_in_whole_notes(&self) -> Fraction {
        let mut value = Fraction::new(1, u64::from(self.duration as u16));
        // Cada puntillo añade la mitad de lo que lleve acumulado.
        let mut extra = value;
        for _ in 0..self.dots {
            extra = extra.half();
            value = value + extra;
        }
        if let Some(tuplet) = self.tuplet {
            value = value.scale(u64::from(tuplet.denominator), u64::from(tuplet.numerator));
        }
        value
    }
}

/// Matiz dinámico.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[allow(missing_docs, clippy::doc_markdown)]
pub enum Dynamics {
    PPP,
    PP,
    P,
    MP,
    /// Matiz por defecto: la mayoría de las notas no llevan indicación.
    #[default]
    MF,
    F,
    FF,
    FFF,
}

/// Efectos aplicados al pulso completo.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct BeatEffects {
    /// Apagado con la palma.
    pub palm_mute: bool,
    /// Dejar sonar las cuerdas.
    pub let_ring: bool,
    /// Rasgueo hacia arriba o hacia abajo, con su duración en pulsos MIDI.
    pub brush: Option<(BrushDirection, u16)>,
    /// Arpegiado, con su duración en pulsos MIDI.
    pub arpeggio: Option<(BrushDirection, u16)>,
    /// Golpe de púa hacia arriba o hacia abajo.
    pub pick_stroke: Option<BrushDirection>,
    /// Cejilla con el índice: traste y si es completa.
    pub barre: Option<(u8, bool)>,
    /// Trémolo de púa, con la figura de repetición.
    pub tremolo_picking: Option<Duration>,
    /// Nota tocada con tapping.
    pub tap: bool,
}

impl BeatEffects {
    /// ¿No hay ningún efecto activo? Sirve para no escribirlos cuando están vacíos.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}

impl Dynamics {
    /// ¿Es el matiz por defecto?
    #[must_use]
    pub fn is_default(&self) -> bool {
        matches!(self, Self::MF)
    }
}

/// Dirección de un rasgueo o arpegiado.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrushDirection {
    /// De la cuerda grave a la aguda.
    Up,
    /// De la cuerda aguda a la grave.
    Down,
}
