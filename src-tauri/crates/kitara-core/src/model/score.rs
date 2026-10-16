//! La partitura entera y su cabecera.

use serde::{Deserialize, Serialize};

use super::{
    Bar, Beat, BeatAddr, BeatId, MasterBar, NoteId, Section, SyncPoint, Track, SCHEMA_VERSION,
};

// ─────────────────────────────────────────────────────────── Partitura

/// Una partitura completa.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Score {
    /// Versión del esquema con el que se serializó.
    pub schema_version: u32,
    /// Identificador único y estable de la canción.
    pub id: uuid::Uuid,
    /// Metadatos: título, artista, origen.
    pub meta: ScoreMeta,
    /// Datos por compás compartidos por todas las pistas.
    pub master_bars: Vec<MasterBar>,
    /// Pistas instrumentales.
    pub tracks: Vec<Track>,
    /// Secciones lógicas (Intro, Verso, Coro…).
    pub sections: Vec<Section>,
    /// Puntos de sincronía con un vídeo o audio externo.
    #[serde(default)]
    pub sync_points: Vec<SyncPoint>,
    /// Siguiente identificador libre. Garantiza que los ids no se repitan.
    #[serde(default)]
    pub next_id: u64,
}

impl Score {
    /// Crea una partitura vacía con una pista de guitarra y el número de compases indicado.
    #[must_use]
    pub fn new(title: impl Into<String>, bar_count: u32) -> Self {
        let mut score = Self {
            schema_version: SCHEMA_VERSION,
            id: uuid::Uuid::new_v4(),
            meta: ScoreMeta {
                title: title.into(),
                ..ScoreMeta::default()
            },
            master_bars: Vec::new(),
            tracks: vec![Track::default()],
            sections: Vec::new(),
            sync_points: Vec::new(),
            next_id: 1,
        };
        for index in 0..bar_count {
            score.master_bars.push(MasterBar {
                index,
                ..MasterBar::default()
            });
        }
        for track in &mut score.tracks {
            for staff in &mut track.staves {
                staff.bars = (0..bar_count).map(|_| Bar::default()).collect();
            }
        }
        score.assign_missing_ids();
        score
    }

    /// Reserva un identificador de pulso nuevo.
    pub fn next_beat_id(&mut self) -> BeatId {
        let id = BeatId(self.next_id);
        self.next_id += 1;
        id
    }

    /// Reserva un identificador de nota nuevo.
    pub fn next_note_id(&mut self) -> NoteId {
        let id = NoteId(self.next_id);
        self.next_id += 1;
        id
    }

    /// Asigna identificadores a los pulsos y notas que aún no lo tengan.
    ///
    /// Se llama tras deserializar o importar, donde los ids pueden venir a cero.
    pub fn assign_missing_ids(&mut self) {
        let mut next = self.next_id.max(1);
        for track in &mut self.tracks {
            for staff in &mut track.staves {
                for bar in &mut staff.bars {
                    for voice in &mut bar.voices {
                        for beat in &mut voice.beats {
                            if beat.id.0 == 0 {
                                beat.id = BeatId(next);
                                next += 1;
                            }
                            for note in &mut beat.notes {
                                if note.id.0 == 0 {
                                    note.id = NoteId(next);
                                    next += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        self.next_id = next;
    }

    /// Número de compases de la partitura.
    #[must_use]
    pub fn bar_count(&self) -> u32 {
        // Una partitura no llega a 4 mil millones de compases.
        self.master_bars.len() as u32
    }

    /// Devuelve el pulso en una dirección concreta, si existe.
    #[must_use]
    pub fn beat_at(&self, addr: BeatAddr) -> Option<&Beat> {
        self.tracks
            .get(addr.track as usize)?
            .staves
            .get(addr.staff as usize)?
            .bars
            .get(addr.bar as usize)?
            .voices
            .get(addr.voice as usize)?
            .beats
            .get(addr.beat as usize)
    }

    /// Devuelve el pulso en una dirección concreta para modificarlo, si existe.
    pub fn beat_at_mut(&mut self, addr: BeatAddr) -> Option<&mut Beat> {
        self.tracks
            .get_mut(addr.track as usize)?
            .staves
            .get_mut(addr.staff as usize)?
            .bars
            .get_mut(addr.bar as usize)?
            .voices
            .get_mut(addr.voice as usize)?
            .beats
            .get_mut(addr.beat as usize)
    }

    /// Recorre todos los pulsos junto con su dirección.
    pub fn iter_beats(&self) -> impl Iterator<Item = (BeatAddr, &Beat)> {
        self.tracks.iter().enumerate().flat_map(move |(t, track)| {
            track.staves.iter().enumerate().flat_map(move |(s, staff)| {
                staff.bars.iter().enumerate().flat_map(move |(b, bar)| {
                    bar.voices.iter().enumerate().flat_map(move |(v, voice)| {
                        voice.beats.iter().enumerate().map(move |(i, beat)| {
                            let addr = BeatAddr {
                                track: t as u32,
                                staff: s as u32,
                                bar: b as u32,
                                voice: v as u32,
                                beat: i as u32,
                            };
                            (addr, beat)
                        })
                    })
                })
            })
        })
    }
}

/// Metadatos de una partitura.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct ScoreMeta {
    /// Título de la canción.
    pub title: String,
    /// Subtítulo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// Intérprete o grupo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    /// Álbum.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub album: Option<String>,
    /// Autor de la letra.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    /// Autor de la música.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music: Option<String>,
    /// Quien transcribió la tablatura.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tab_author: Option<String>,
    /// Enlace del vídeo de YouTube del que se transcribió. Sirve de atribución.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    /// Pulsaciones por minuto de la grabación original.
    pub tempo_bpm: f32,
    /// Etiquetas para encontrarla en el repertorio: estilo, técnica, para quién es.
    ///
    /// Viven con la canción y no en un índice aparte: al publicar la tablatura, la
    /// etiqueta va con ella y sigue significando lo mismo en otro ordenador.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// Limpia una lista de etiquetas: sin espacios de sobra, en minúsculas y sin repetidas.
///
/// Las etiquetas se escriben a mano, y a mano se escriben mal: «Fingerstyle», «fingerstyle»
/// y « fingerstyle » son la misma etiqueta y en el repertorio tienen que caer juntas.
#[must_use]
pub fn normalize_tags(tags: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut clean: Vec<String> = Vec::new();
    for tag in tags {
        let tag = tag.trim().to_lowercase();
        if tag.is_empty() || clean.contains(&tag) {
            continue;
        }
        clean.push(tag);
    }
    clean
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tag_tests {
    use super::normalize_tags;

    #[test]
    fn las_etiquetas_se_limpian_antes_de_guardarse() {
        let tags =
            normalize_tags(["  Fingerstyle ", "fingerstyle", "", "   ", "Blues"].map(String::from));
        assert_eq!(
            tags,
            vec!["fingerstyle", "blues"],
            "sin repetidas ni vacías"
        );
    }
}
