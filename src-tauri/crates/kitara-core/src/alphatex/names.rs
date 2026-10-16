//! Cómo se escriben los nombres que espera alphaTex.
//!
//! Son traducciones de un valor del modelo a la palabra exacta que entiende el formato.
//! Están juntas porque se cambian juntas: si alphaTex renombra algo, es aquí.

use crate::model::{Dynamics, TripletFeel};

/// Nombre de la tonalidad tal como lo espera AlphaTex.
pub(super) fn key_name(key: crate::pitch::KeySignature) -> String {
    use crate::pitch::KeyMode;
    // AlphaTex acepta el nombre de la tónica; el modo menor lleva sufijo.
    let tonic = key.tonic();
    let name = match key.mode {
        KeyMode::Major => tonic.name_flat().to_owned(),
        KeyMode::Minor => format!("{}m", tonic.name_flat()),
    };
    name
}

pub(super) fn triplet_feel_name(feel: TripletFeel) -> &'static str {
    match feel {
        TripletFeel::None => "none",
        TripletFeel::Triplet8th => "triplet8th",
        TripletFeel::Triplet16th => "triplet16th",
        TripletFeel::Dotted8th => "dotted8th",
        TripletFeel::Dotted16th => "dotted16th",
    }
}

pub(super) fn dynamics_name(dynamics: Dynamics) -> &'static str {
    match dynamics {
        Dynamics::PPP => "ppp",
        Dynamics::PP => "pp",
        Dynamics::P => "p",
        Dynamics::MP => "mp",
        Dynamics::MF => "mf",
        Dynamics::F => "f",
        Dynamics::FF => "ff",
        Dynamics::FFF => "fff",
    }
}

/// Escapa las comillas para que no rompan una cadena de AlphaTex.
pub(super) fn escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Formatea un número quitando los decimales que no aportan.
pub(super) fn trim_float(value: f32) -> String {
    if (value.fract()).abs() < f32::EPSILON {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}
