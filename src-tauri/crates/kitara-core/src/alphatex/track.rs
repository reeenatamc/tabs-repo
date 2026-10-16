//! La pista y sus compases.
//!
//! Aquí se decide qué metadatos se repiten en cada compás y cuáles sólo cuando cambian:
//! alphaTex arrastra el último valor, así que repetir una indicación de compás que no ha
//! cambiado ensucia la salida y se nota al leerla en un `git diff`.

use std::fmt::Write as _;

use crate::model::{Duration, Score, TimeSignature, Track, TripletFeel};
use crate::pitch::midi_to_scientific;

use super::beat::write_beat;
use super::names::{escape, key_name, trim_float, triplet_feel_name};

/// Escribe una pista con su afinación y todos sus compases.
pub(super) fn write_track(out: &mut String, score: &Score, track: &Track, index: usize) {
    // La primera pista puede omitir la cabecera si es la única, pero escribirla siempre
    // hace el resultado más predecible y más fácil de depurar.
    let _ = writeln!(
        out,
        "\\track \"{}\" \"{}\" {{instrument {} }}",
        escape(&track.name),
        escape(&track.short_name),
        track.midi_program
    );

    for staff in &track.staves {
        let mut flags = Vec::new();
        if staff.show_standard {
            flags.push("score");
        }
        if staff.show_tabs {
            flags.push("tabs");
        }
        let _ = writeln!(out, "\\staff {{{}}}", flags.join(" "));

        let tuning: Vec<String> = track
            .tuning
            .midi_notes
            .iter()
            .copied()
            .map(midi_to_scientific)
            .collect();
        let _ = writeln!(out, "\\tuning {}", tuning.join(" "));

        if track.capo > 0 {
            let _ = writeln!(out, "\\capo {}", track.capo);
        }

        // Cuántas voces hay que emitir: AlphaTex las escribe una detrás de otra.
        let voice_count = staff
            .bars
            .iter()
            .map(|bar| bar.voices.len())
            .max()
            .unwrap_or(1);

        for voice_index in 0..voice_count {
            if voice_index > 0 {
                let _ = writeln!(out, "\\voice");
            }
            write_voice(out, score, staff, voice_index, index);
        }
    }
}

/// Escribe todos los compases de una voz concreta.
pub(super) fn write_voice(
    out: &mut String,
    score: &Score,
    staff: &crate::model::Staff,
    voice_index: usize,
    _track_index: usize,
) {
    // La duración se arrastra entre pulsos y entre compases; se emite sólo al cambiar.
    let mut current_duration: Option<Duration> = None;

    for (bar_index, bar) in staff.bars.iter().enumerate() {
        let mut bar_text = String::new();

        // Los metadatos del compás salen de MasterBar, que es común a todas las pistas.
        if let Some(master) = score.master_bars.get(bar_index) {
            write_bar_metadata(&mut bar_text, master, bar_index, score);
        }

        let beats = bar
            .voices
            .get(voice_index)
            .map_or(&[][..], |voice| voice.beats.as_slice());

        if beats.is_empty() {
            // Un compás vacío no es "nada": es un compás de silencio. Si se escribe como
            // una barra suelta, alphaTab lo descarta y la partitura pierde compases.
            let signature = score
                .master_bars
                .get(bar_index)
                .map_or(TimeSignature::default(), |master| master.time_signature);
            write_full_bar_rest(&mut bar_text, signature, &mut current_duration);
        } else {
            for beat in beats {
                write_beat(&mut bar_text, beat, &mut current_duration);
            }
        }

        let _ = write!(out, "{bar_text}|");
        // Un salto por compás mantiene el resultado legible y los diffs pequeños.
        out.push('\n');
    }
}

/// Rellena un compás vacío con silencios que suman exactamente su duración.
///
/// Se escriben tantos silencios como indique el numerador, con la figura del denominador:
/// en 4/4 salen cuatro silencios de negra, en 6/8 seis de corchea. Así el compás siempre
/// queda exacto sea cual sea la indicación.
pub(super) fn write_full_bar_rest(
    out: &mut String,
    signature: TimeSignature,
    current_duration: &mut Option<Duration>,
) {
    let duration = Duration::from_denominator(signature.denominator);

    if *current_duration != Some(duration) {
        let _ = write!(out, ":{} ", duration as u16);
        *current_duration = Some(duration);
    }

    for _ in 0..signature.numerator.max(1) {
        out.push_str("r ");
    }
}

/// Escribe los cambios de compás, tonalidad, tempo y repeticiones.
pub(super) fn write_bar_metadata(
    out: &mut String,
    master: &crate::model::MasterBar,
    bar_index: usize,
    score: &Score,
) {
    let previous = bar_index
        .checked_sub(1)
        .and_then(|i| score.master_bars.get(i));

    // La indicación de compás sólo se escribe cuando cambia.
    let signature_changed =
        previous.map_or(true, |prev| prev.time_signature != master.time_signature);
    if signature_changed {
        let _ = write!(
            out,
            "\\ts {} {} ",
            master.time_signature.numerator, master.time_signature.denominator
        );
    }

    let key_changed = previous.map_or(true, |prev| prev.key_signature != master.key_signature);
    if key_changed {
        let _ = write!(out, "\\ks {} ", key_name(master.key_signature));
    }

    if let Some(tempo) = &master.tempo {
        let _ = write!(out, "\\tempo {} ", trim_float(tempo.bpm));
    }

    let feel_changed = previous.map_or(master.triplet_feel != TripletFeel::None, |prev| {
        prev.triplet_feel != master.triplet_feel
    });
    if feel_changed {
        let _ = write!(out, "\\tf {} ", triplet_feel_name(master.triplet_feel));
    }

    if let Some(section) = &master.section {
        match &section.marker {
            Some(marker) => {
                let _ = write!(
                    out,
                    "\\section \"{}\" \"{}\" ",
                    escape(marker),
                    escape(&section.text)
                );
            }
            None => {
                let _ = write!(out, "\\section \"{}\" ", escape(&section.text));
            }
        }
    }

    if master.repeat_start {
        out.push_str("\\ro ");
    }
    if master.repeat_count > 0 {
        let _ = write!(out, "\\rc {} ", master.repeat_count);
    }
    if master.free_time {
        out.push_str("\\ft ");
    }
    if master.anacrusis {
        out.push_str("\\ac ");
    }
}
