//! Modelo canónico de una partitura.
//!
//! Jerarquía: [`Score`] → [`Track`] → [`Staff`] → [`Bar`] → [`Voice`] → [`Beat`] → [`Note`],
//! con los datos comunes a todas las pistas en [`MasterBar`].
//!
//! Cuatro decisiones estructurales que hay que respetar:
//!
//! 1. **Separación entre [`MasterBar`] y [`Bar`].** El compás, la tonalidad, el tempo y las
//!    repeticiones son globales por índice de compás; las notas viven en el [`Bar`] de cada
//!    pista. Sin esta separación, las partituras de varias pistas se desincronizan al editar.
//! 2. **La cuerda 1 es la más aguda** (ver [`crate::pitch`]).
//! 3. **Cada [`Beat`] y [`Note`] lleva un identificador estable.** El motor de transformación,
//!    el deshacer y el validador direccionan elementos concretos; hacerlo por posición se rompe
//!    en cuanto una transformación inserta o quita un pulso.
//! 4. **El traste es relativo a la cejilla.**

pub mod beat;
pub mod ids;
pub mod note;
pub mod rhythm;
pub mod score;
pub mod structure;
pub mod track;

#[cfg(test)]
mod tests;

pub use beat::{Beat, BeatEffects, BrushDirection, Dynamics};
pub use ids::{BeatAddr, BeatId, NoteId};
pub use note::{BendPoint, Harmonic, Note, NoteTechniques, Provenance, SlideIn, SlideOut};
pub use rhythm::{Duration, Fraction, Tuplet};
pub use score::{normalize_tags, Score, ScoreMeta};
pub use structure::{
    MasterBar, Section, SectionKind, SectionMarker, SyncPoint, TempoChange, TimeSignature,
    TripletFeel,
};
pub use track::{Bar, Staff, Track, Voice};

/// Versión del esquema serializado. Se incrementa ante cambios incompatibles.
pub const SCHEMA_VERSION: u32 = 1;

/// Ayuda a omitir las banderas apagadas al serializar.
///
/// Los archivos de canción se leen en un `git diff`, así que escribir decenas de
/// `"repeat_start": false` por compás sólo sirve para enterrar el cambio de verdad.
#[allow(clippy::trivially_copy_pass_by_ref)]
pub(super) fn is_false(value: &bool) -> bool {
    !*value
}

/// Igual que [`is_false`], para los contadores que casi siempre valen cero.
#[allow(clippy::trivially_copy_pass_by_ref)]
pub(super) fn is_zero_u8(value: &u8) -> bool {
    *value == 0
}
