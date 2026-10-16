//! Cómo se hace cada operación, y cuál es su inversa.
//!
//! Todas comprueban antes de tocar: una edición rechazada no puede dejar la partitura a
//! medias, porque entonces el historial ya no sabría volver atrás.

use crate::model::{Beat, BeatAddr, Duration, Note, NoteTechniques, Score};

use super::command::EditCommand;
use super::error::EditError;

pub(super) fn validate_position(
    score: &Score,
    addr: BeatAddr,
    string: u8,
    fret: u8,
) -> Result<(), EditError> {
    let track = score
        .tracks
        .get(addr.track as usize)
        .ok_or(EditError::InvalidAddress(addr))?;

    let available = track.tuning.string_count();
    if string == 0 || string > available {
        return Err(EditError::InvalidString { string, available });
    }

    // El traste disponible se reduce por la cejilla: con cejilla en 3 quedan menos arriba.
    let max = track.fret_count.saturating_sub(track.capo);
    if fret > max {
        return Err(EditError::FretOutOfRange { fret, max });
    }

    Ok(())
}

/// Asegura que existe el pulso en la dirección dada, creando los que falten.
///
/// Escribir hacia delante es el gesto natural al transcribir, así que poner una nota en un
/// pulso que todavía no existe lo crea, junto con los intermedios como silencios.
pub(super) fn ensure_beat(
    score: &mut Score,
    addr: BeatAddr,
    duration: Duration,
) -> Result<&mut Beat, EditError> {
    // Los identificadores se reservan antes de tomar el préstamo mutable de la voz.
    let needed = {
        let voice = voice_at(score, addr).ok_or(EditError::InvalidAddress(addr))?;
        (addr.beat as usize + 1).saturating_sub(voice.beats.len())
    };

    let mut new_ids = Vec::with_capacity(needed);
    for _ in 0..needed {
        new_ids.push(score.next_beat_id());
    }

    let voice = voice_at_mut(score, addr).ok_or(EditError::InvalidAddress(addr))?;
    for id in new_ids {
        voice.beats.push(Beat::rest(id, duration));
    }

    voice
        .beats
        .get_mut(addr.beat as usize)
        .ok_or(EditError::InvalidAddress(addr))
}

pub(super) fn voice_at(score: &Score, addr: BeatAddr) -> Option<&crate::model::Voice> {
    score
        .tracks
        .get(addr.track as usize)?
        .staves
        .get(addr.staff as usize)?
        .bars
        .get(addr.bar as usize)?
        .voices
        .get(addr.voice as usize)
}

pub(super) fn voice_at_mut(score: &mut Score, addr: BeatAddr) -> Option<&mut crate::model::Voice> {
    score
        .tracks
        .get_mut(addr.track as usize)?
        .staves
        .get_mut(addr.staff as usize)?
        .bars
        .get_mut(addr.bar as usize)?
        .voices
        .get_mut(addr.voice as usize)
}

pub(super) fn set_note(
    score: &mut Score,
    addr: BeatAddr,
    string: u8,
    fret: u8,
) -> Result<EditCommand, EditError> {
    validate_position(score, addr, string, fret)?;

    // La figura por defecto de un pulso creado al vuelo es la negra.
    let note_id = score.next_note_id();
    let beat = ensure_beat(score, addr, Duration::Quarter)?;

    // Poner una nota deja de ser silencio automáticamente.
    beat.is_rest = false;

    let previous = beat
        .notes
        .iter()
        .find(|note| note.string == string)
        .map(|note| note.fret);

    match beat.notes.iter_mut().find(|note| note.string == string) {
        Some(existing) => existing.fret = fret,
        None => beat.notes.push(Note::new(note_id, string, fret)),
    }

    Ok(match previous {
        Some(fret) => EditCommand::SetNote { addr, string, fret },
        None => EditCommand::ClearString { addr, string },
    })
}

pub(super) fn clear_string(
    score: &mut Score,
    addr: BeatAddr,
    string: u8,
) -> Result<EditCommand, EditError> {
    let beat = score
        .beat_at_mut(addr)
        .ok_or(EditError::InvalidAddress(addr))?;

    let position = beat
        .notes
        .iter()
        .position(|note| note.string == string)
        .ok_or(EditError::NothingToRemove)?;

    let removed = beat.notes.remove(position);

    // Un pulso sin notas es un silencio: si no, el serializador tendría que adivinarlo.
    if beat.notes.is_empty() {
        beat.is_rest = true;
    }

    Ok(EditCommand::SetNote {
        addr,
        string,
        fret: removed.fret,
    })
}

pub(super) fn set_duration(
    score: &mut Score,
    addr: BeatAddr,
    duration: Duration,
    dots: u8,
) -> Result<EditCommand, EditError> {
    let beat = ensure_beat(score, addr, duration)?;
    let inverse = EditCommand::SetDuration {
        addr,
        duration: beat.duration,
        dots: beat.dots,
    };
    beat.duration = duration;
    beat.dots = dots;
    Ok(inverse)
}

pub(super) fn set_rest(
    score: &mut Score,
    addr: BeatAddr,
    is_rest: bool,
) -> Result<EditCommand, EditError> {
    let beat = ensure_beat(score, addr, Duration::Quarter)?;
    let inverse = EditCommand::SetRest {
        addr,
        is_rest: beat.is_rest,
    };
    beat.is_rest = is_rest;
    if is_rest {
        beat.notes.clear();
    }
    Ok(inverse)
}

pub(super) fn set_technique(
    score: &mut Score,
    addr: BeatAddr,
    string: u8,
    technique: u32,
    on: bool,
) -> Result<EditCommand, EditError> {
    let flags = NoteTechniques::from_bits_truncate(technique);
    let beat = score
        .beat_at_mut(addr)
        .ok_or(EditError::InvalidAddress(addr))?;
    let note = beat
        .notes
        .iter_mut()
        .find(|note| note.string == string)
        .ok_or(EditError::NothingToRemove)?;

    let was_on = note.techniques.contains(flags);
    note.techniques.set(flags, on);

    Ok(EditCommand::SetTechnique {
        addr,
        string,
        technique,
        on: was_on,
    })
}

pub(super) fn insert_beat(
    score: &mut Score,
    addr: BeatAddr,
    duration: Duration,
) -> Result<EditCommand, EditError> {
    let id = score.next_beat_id();
    let voice = voice_at_mut(score, addr).ok_or(EditError::InvalidAddress(addr))?;

    let position = (addr.beat as usize).min(voice.beats.len());
    voice.beats.insert(position, Beat::rest(id, duration));

    Ok(EditCommand::RemoveBeat { addr })
}

pub(super) fn remove_beat(score: &mut Score, addr: BeatAddr) -> Result<EditCommand, EditError> {
    let voice = voice_at_mut(score, addr).ok_or(EditError::InvalidAddress(addr))?;

    let position = addr.beat as usize;
    if position >= voice.beats.len() {
        return Err(EditError::NothingToRemove);
    }

    let removed = voice.beats.remove(position);

    // Reponer el pulso exige devolverlo con sus notas, así que la inversa es un lote:
    // primero se inserta el hueco y luego se rellena.
    let mut commands = vec![EditCommand::InsertBeat {
        addr,
        duration: removed.duration,
    }];
    if removed.duration != Duration::Quarter || removed.dots > 0 {
        commands.push(EditCommand::SetDuration {
            addr,
            duration: removed.duration,
            dots: removed.dots,
        });
    }
    for note in &removed.notes {
        commands.push(EditCommand::SetNote {
            addr,
            string: note.string,
            fret: note.fret,
        });
        if !note.techniques.is_empty() {
            commands.push(EditCommand::SetTechnique {
                addr,
                string: note.string,
                technique: note.techniques.bits(),
                on: true,
            });
        }
    }
    if removed.is_rest {
        commands.push(EditCommand::SetRest {
            addr,
            is_rest: true,
        });
    }

    Ok(EditCommand::Batch { commands })
}
