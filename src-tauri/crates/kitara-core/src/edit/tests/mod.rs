//! Pruebas de la edición, repartidas por lo que comprueban.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod historial;
mod operaciones;

use crate::model::{BeatAddr, Score};

pub(super) fn addr(bar: u32, beat: u32) -> BeatAddr {
    BeatAddr {
        track: 0,
        staff: 0,
        bar,
        voice: 0,
        beat,
    }
}

pub(super) fn score() -> Score {
    Score::new("Prueba", 4)
}
