//! Cómo se hace cada adorno sobre la partitura.
//!
//! Cada uno devuelve si pudo o no: un adorno que no cabe se salta en silencio, porque la
//! alternativa sería dejar la pieza a medio adornar.

use crate::model::{Beat, Duration, Note, NoteTechniques, Score, SlideOut};

use super::candidates::Candidate;
use super::plan::MoveKind;

/// Aplica un arreglo. Devuelve `false` si al final no era posible.
pub(super) fn apply_move(score: &mut Score, candidate: Candidate) -> bool {
    match candidate.kind {
        MoveKind::Legato => set_technique_on_next(score, candidate, NoteTechniques::HAMMER_PULL),
        MoveKind::Vibrato => set_technique_here(score, candidate, NoteTechniques::VIBRATO),
        MoveKind::Slide => add_slide(score, candidate),
        MoveKind::Subdivide => subdivide(score, candidate),
        MoveKind::PassingNote => add_passing_note(score, candidate),
    }
}

/// Acceso a los pulsos de un compás.
pub(super) fn beats_mut(score: &mut Score, bar: usize) -> Option<&mut Vec<Beat>> {
    score
        .tracks
        .first_mut()?
        .staves
        .first_mut()?
        .bars
        .get_mut(bar)?
        .voices
        .first_mut()
        .map(|voice| &mut voice.beats)
}

/// El ligado se marca en la nota de **destino**, que es la que se toca sin púa.
pub(super) fn set_technique_on_next(
    score: &mut Score,
    candidate: Candidate,
    technique: NoteTechniques,
) -> bool {
    let Some(beats) = beats_mut(score, candidate.bar) else {
        return false;
    };
    let Some(next) = beats.get_mut(candidate.beat + 1) else {
        return false;
    };

    let mut changed = false;
    for note in &mut next.notes {
        if !note.techniques.contains(technique) {
            note.techniques.insert(technique);
            changed = true;
        }
    }
    changed
}

pub(super) fn set_technique_here(
    score: &mut Score,
    candidate: Candidate,
    technique: NoteTechniques,
) -> bool {
    let Some(beats) = beats_mut(score, candidate.bar) else {
        return false;
    };
    let Some(beat) = beats.get_mut(candidate.beat) else {
        return false;
    };

    let mut changed = false;
    for note in &mut beat.notes {
        if !note.techniques.contains(technique) {
            note.techniques.insert(technique);
            changed = true;
        }
    }
    changed
}

pub(super) fn add_slide(score: &mut Score, candidate: Candidate) -> bool {
    let Some(beats) = beats_mut(score, candidate.bar) else {
        return false;
    };
    let Some(beat) = beats.get_mut(candidate.beat) else {
        return false;
    };

    let mut changed = false;
    for note in &mut beat.notes {
        if note.slide_out.is_none() && note.fret > 0 {
            note.slide_out = Some(SlideOut::Legato);
            changed = true;
        }
    }
    changed
}

/// Parte una nota larga en dos repeticiones de la misma altura.
///
/// No cambia ninguna altura ni la duración total del compás: sólo añade un ataque, que es
/// lo que sube la dificultad.
pub(super) fn subdivide(score: &mut Score, candidate: Candidate) -> bool {
    let halved = {
        let Some(beats) = beats_mut(score, candidate.bar) else {
            return false;
        };
        let Some(beat) = beats.get(candidate.beat) else {
            return false;
        };
        // Con puntillo la mitad no es exacta, así que ese caso se deja en paz.
        if beat.dots > 0 {
            return false;
        }
        match beat.duration {
            Duration::Whole => Duration::Half,
            Duration::Half => Duration::Quarter,
            Duration::Quarter => Duration::Eighth,
            Duration::Eighth => Duration::Sixteenth,
            _ => return false,
        }
    };

    let copy_id = score.next_beat_id();
    let note_ids: Vec<_> = (0..8).map(|_| score.next_note_id()).collect();

    let Some(beats) = beats_mut(score, candidate.bar) else {
        return false;
    };
    let Some(beat) = beats.get_mut(candidate.beat) else {
        return false;
    };

    beat.duration = halved;
    let mut copy = beat.clone();
    copy.id = copy_id;
    for (note, id) in copy.notes.iter_mut().zip(note_ids) {
        note.id = id;
    }

    beats.insert(candidate.beat + 1, copy);
    true
}

/// Rellena el salto hacia la nota siguiente con la nota intermedia.
///
/// La nota añadida sale de partir la actual por la mitad, así que el compás sigue
/// cuadrando exactamente y no hay que recolocar nada más.
pub(super) fn add_passing_note(score: &mut Score, candidate: Candidate) -> bool {
    let (halved, string, passing_fret) = {
        let Some(beats) = beats_mut(score, candidate.bar) else {
            return false;
        };
        let Some(beat) = beats.get(candidate.beat) else {
            return false;
        };
        let Some(next) = beats.get(candidate.beat + 1) else {
            return false;
        };

        if beat.dots > 0 || beat.notes.len() != 1 || next.is_rest {
            return false;
        }
        let note = &beat.notes[0];
        let Some(next_note) = next.notes.iter().find(|n| n.string == note.string) else {
            return false;
        };

        // La nota de paso va justo en medio de las dos.
        let low = note.fret.min(next_note.fret);
        let high = note.fret.max(next_note.fret);
        if high - low < 2 {
            return false;
        }
        let middle = low + (high - low) / 2;
        if middle == note.fret || middle == next_note.fret {
            return false;
        }

        let halved = match beat.duration {
            Duration::Half => Duration::Quarter,
            Duration::Quarter => Duration::Eighth,
            Duration::Eighth => Duration::Sixteenth,
            _ => return false,
        };
        (halved, note.string, middle)
    };

    let beat_id = score.next_beat_id();
    let note_id = score.next_note_id();

    let Some(beats) = beats_mut(score, candidate.bar) else {
        return false;
    };
    let Some(beat) = beats.get_mut(candidate.beat) else {
        return false;
    };
    beat.duration = halved;

    let mut passing = Beat::new(beat_id, halved);
    let mut note = Note::new(note_id, string, passing_fret);
    // La nota de paso se liga: es lo que la hace sonar como adorno y no como otra nota.
    note.techniques.insert(NoteTechniques::HAMMER_PULL);
    passing.notes.push(note);

    beats.insert(candidate.beat + 1, passing);
    true
}
