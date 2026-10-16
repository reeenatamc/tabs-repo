//! La nota: traste, cuerda y todo lo que se le hace.

use std::fmt::Write as _;

use crate::model::{Harmonic, Note, NoteTechniques, SlideIn, SlideOut};

/// Escribe una nota: `traste.cuerda` y sus efectos.
pub(super) fn write_note(out: &mut String, note: &Note) {
    if note.techniques.contains(NoteTechniques::DEAD) {
        // Una nota muerta se escribe con `x` en lugar del traste.
        let _ = write!(out, "x.{}", note.string);
    } else {
        let _ = write!(out, "{}.{}", note.fret, note.string);
    }

    let mut effects: Vec<String> = Vec::new();
    let t = note.techniques;

    if t.contains(NoteTechniques::HAMMER_PULL) {
        effects.push("h".to_owned());
    }
    if t.contains(NoteTechniques::GHOST) {
        effects.push("g".to_owned());
    }
    if t.contains(NoteTechniques::PALM_MUTE) {
        effects.push("pm".to_owned());
    }
    if t.contains(NoteTechniques::LET_RING) {
        effects.push("lr".to_owned());
    }
    if t.contains(NoteTechniques::STACCATO) {
        effects.push("st".to_owned());
    }
    if t.contains(NoteTechniques::ACCENT) {
        effects.push("ac".to_owned());
    }
    if t.contains(NoteTechniques::HEAVY_ACCENT) {
        effects.push("hac".to_owned());
    }
    if t.contains(NoteTechniques::VIBRATO) {
        effects.push("v".to_owned());
    }
    if t.contains(NoteTechniques::VIBRATO_WIDE) {
        effects.push("vw".to_owned());
    }
    if note.tie_destination {
        effects.push("t".to_owned());
    }

    if let Some(points) = &note.bend {
        let values: Vec<String> = points.iter().map(|p| p.value.to_string()).collect();
        effects.push(format!("b ({})", values.join(" ")));
    }

    if let Some(slide) = note.slide_in {
        effects.push(
            match slide {
                SlideIn::FromBelow => "sib",
                SlideIn::FromAbove => "sia",
            }
            .to_owned(),
        );
    }

    if let Some(slide) = note.slide_out {
        effects.push(
            match slide {
                SlideOut::Legato => "sl",
                SlideOut::Shift => "ss",
                SlideOut::OutUp => "sou",
                SlideOut::OutDown => "sod",
            }
            .to_owned(),
        );
    }

    if let Some(harmonic) = note.harmonic {
        effects.push(match harmonic {
            Harmonic::Natural => "nh".to_owned(),
            Harmonic::Artificial(fret) => format!("ah {fret}"),
            Harmonic::Pinch => "ph".to_owned(),
            Harmonic::Tap(fret) => format!("th {fret}"),
        });
    }

    if let Some((fret, speed)) = note.trill {
        effects.push(format!("tr {fret} {}", speed as u16));
    }

    if !effects.is_empty() {
        let _ = write!(out, "{{{}}}", effects.join(" "));
    }
}
