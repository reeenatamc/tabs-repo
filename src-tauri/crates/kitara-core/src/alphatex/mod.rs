//! Serialización del modelo canónico a AlphaTex.
//!
//! alphaTab **lee** AlphaTex pero no lo escribe: el exportador existió antes de la versión
//! 0.98 y se retiró. Por eso este serializador vive aquí.
//!
//! AlphaTex es **transporte hacia el renderizador**, no formato de almacenamiento. Lo que
//! no sabe expresar —identificadores estables, procedencia de los arreglos— se queda en el
//! JSON, que es la fuente de verdad.
//!
//! Estructura del documento: metadatos, luego `.`, luego los compases separados por `|`.
//! La duración se fija con `:4` y **se arrastra** hasta que se cambie, así que sólo se
//! escribe cuando varía.

pub mod beat;
pub mod names;
pub mod note;
pub mod track;

#[cfg(test)]
mod tests;

use std::fmt::Write as _;

use crate::model::Score;

use names::{escape, trim_float};
use track::write_track;

/// Convierte una partitura completa a AlphaTex.
#[must_use]
pub fn to_alphatex(score: &Score) -> String {
    let mut out = String::with_capacity(1024);
    write_metadata(&mut out, score);

    for (index, track) in score.tracks.iter().enumerate() {
        write_track(&mut out, score, track, index);
    }

    out
}

/// Escribe la cabecera con los metadatos de la canción.
fn write_metadata(out: &mut String, score: &Score) {
    let meta = &score.meta;
    write_meta_line(out, "title", Some(&meta.title));
    write_meta_line(out, "subtitle", meta.subtitle.as_deref());
    write_meta_line(out, "artist", meta.artist.as_deref());
    write_meta_line(out, "album", meta.album.as_deref());
    write_meta_line(out, "words", meta.words.as_deref());
    write_meta_line(out, "music", meta.music.as_deref());
    write_meta_line(out, "tab", meta.tab_author.as_deref());

    if meta.tempo_bpm > 0.0 {
        let _ = writeln!(out, "\\tempo {}", trim_float(meta.tempo_bpm));
    }
}

fn write_meta_line(out: &mut String, tag: &str, value: Option<&str>) {
    if let Some(value) = value.filter(|v| !v.is_empty()) {
        let _ = writeln!(out, "\\{tag} \"{}\"", escape(value));
    }
}
