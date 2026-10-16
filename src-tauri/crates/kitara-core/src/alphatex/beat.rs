//! El pulso y sus efectos.

use std::fmt::Write as _;

use crate::model::{BrushDirection, Duration, Dynamics};

use super::names::{dynamics_name, escape};
use super::note::write_note;

/// Escribe un pulso: notas o silencio, duración y efectos.
pub(super) fn write_beat(
    out: &mut String,
    beat: &crate::model::Beat,
    current_duration: &mut Option<Duration>,
) {
    // La duración es "pegajosa": sólo se emite si cambió respecto al pulso anterior.
    if *current_duration != Some(beat.duration) {
        let _ = write!(out, ":{} ", beat.duration as u16);
        *current_duration = Some(beat.duration);
    }

    if beat.is_rest {
        out.push('r');
    } else {
        match beat.notes.len() {
            0 => out.push('r'),
            1 => write_note(out, &beat.notes[0]),
            _ => {
                out.push('(');
                for (index, note) in beat.notes.iter().enumerate() {
                    if index > 0 {
                        out.push(' ');
                    }
                    write_note(out, note);
                }
                out.push(')');
            }
        }
    }

    write_beat_effects(out, beat);
    out.push(' ');
}

/// Escribe los efectos que afectan al pulso entero.
pub(super) fn write_beat_effects(out: &mut String, beat: &crate::model::Beat) {
    let mut effects: Vec<String> = Vec::new();

    for _ in 0..beat.dots {
        effects.push("d".to_owned());
    }

    if let Some(tuplet) = beat.tuplet {
        // Los grupos habituales llevan forma corta; el resto se escribe completo.
        if tuplet.denominator == 2 && tuplet.numerator == 3 {
            effects.push("tu 3".to_owned());
        } else {
            effects.push(format!("tu {} {}", tuplet.numerator, tuplet.denominator));
        }
    }

    if beat.dynamics != Dynamics::MF {
        effects.push(format!("dy {}", dynamics_name(beat.dynamics)));
    }

    if let Some(chord) = &beat.chord {
        effects.push(format!("ch \"{}\"", escape(chord)));
    }

    if let Some(text) = &beat.text {
        effects.push(format!("txt \"{}\"", escape(text)));
    }

    let fx = &beat.effects;
    if fx.palm_mute {
        effects.push("pm".to_owned());
    }
    if fx.let_ring {
        effects.push("lr".to_owned());
    }
    if fx.tap {
        effects.push("tt".to_owned());
    }
    if let Some((direction, duration)) = fx.brush {
        let tag = match direction {
            BrushDirection::Up => "bu",
            BrushDirection::Down => "bd",
        };
        effects.push(format!("{tag} {duration}"));
    }
    if let Some((direction, duration)) = fx.arpeggio {
        let tag = match direction {
            BrushDirection::Up => "au",
            BrushDirection::Down => "ad",
        };
        effects.push(format!("{tag} {duration}"));
    }
    if let Some(direction) = fx.pick_stroke {
        effects.push(
            match direction {
                BrushDirection::Up => "su",
                BrushDirection::Down => "sd",
            }
            .to_owned(),
        );
    }
    if let Some((fret, full)) = fx.barre {
        effects.push(format!(
            "barre {fret} {}",
            if full { "full" } else { "half" }
        ));
    }
    if let Some(duration) = fx.tremolo_picking {
        effects.push(format!("tp {}", duration as u16));
    }

    if !effects.is_empty() {
        let _ = write!(out, "{{{}}}", effects.join(" "));
    }
}
