//! Pruebas de alturas, tonalidades y afinaciones.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{
    midi_to_scientific, scientific_to_midi, KeyMode, KeySignature, PitchClass, PitchClassSet,
    Tuning,
};

#[test]
fn la_cuerda_uno_es_la_mas_aguda() {
    let tuning = Tuning::standard();
    assert_eq!(
        tuning.string_pitch(1),
        Some(64),
        "la 1ª cuerda es mi agudo (E4)"
    );
    assert_eq!(
        tuning.string_pitch(6),
        Some(40),
        "la 6ª cuerda es mi grave (E2)"
    );
    assert!(tuning.string_pitch(1).unwrap() > tuning.string_pitch(6).unwrap());
}

#[test]
fn la_cuerda_cero_no_existe() {
    assert_eq!(Tuning::standard().string_pitch(0), None);
    assert_eq!(Tuning::standard().string_pitch(7), None);
}

#[test]
fn la_cejilla_sube_la_altura_que_suena() {
    let tuning = Tuning::standard();
    // 6ª cuerda al aire sin cejilla: mi grave.
    assert_eq!(tuning.sounding_pitch(6, 0, 0), Some(40));
    // Con cejilla en el 3, la misma cuerda al aire suena un sol.
    assert_eq!(tuning.sounding_pitch(6, 0, 3), Some(43));
    // El traste es relativo a la cejilla y se suma encima.
    assert_eq!(tuning.sounding_pitch(6, 2, 3), Some(45));
}

#[test]
fn una_altura_se_puede_tocar_en_varios_sitios() {
    let tuning = Tuning::standard();
    // Mi agudo (E4, MIDI 64): 1ª al aire, 2ª traste 5, 3ª traste 9...
    let positions = tuning.positions_for_pitch(64, 0, 22);
    assert!(positions.contains(&(1, 0)));
    assert!(positions.contains(&(2, 5)));
    assert!(positions.contains(&(3, 9)));
}

#[test]
fn no_se_proponen_trastes_fuera_del_mastil() {
    let tuning = Tuning::standard();
    // Una nota muy aguda sólo cabe en las cuerdas agudas con pocos trastes.
    let positions = tuning.positions_for_pitch(88, 0, 22);
    assert!(positions.iter().all(|&(_, fret)| fret <= 22));
}

#[test]
fn ida_y_vuelta_de_notacion_cientifica() {
    for midi in 21..=108_u8 {
        let text = midi_to_scientific(midi);
        assert_eq!(scientific_to_midi(&text), Some(midi), "falló con {text}");
    }
}

#[test]
fn se_interpretan_los_bemoles() {
    assert_eq!(scientific_to_midi("Bb3"), Some(58));
    assert_eq!(scientific_to_midi("A#3"), Some(58));
    assert_eq!(scientific_to_midi("E4"), Some(64));
}

#[test]
fn la_escala_de_do_mayor_no_tiene_alteraciones() {
    let scale = KeySignature::c_major().scale();
    for name in ["C", "D", "E", "F", "G", "A", "B"] {
        let class = scientific_to_midi(&format!("{name}4")).unwrap();
        assert!(
            scale.contains_midi(class),
            "{name} debería estar en do mayor"
        );
    }
    // Fa sostenido no pertenece a do mayor.
    assert!(!scale.contains_midi(scientific_to_midi("F#4").unwrap()));
}

#[test]
fn sol_mayor_tiene_fa_sostenido() {
    let key = KeySignature {
        fifths: 1,
        mode: KeyMode::Major,
    };
    assert_eq!(
        key.tonic(),
        PitchClass::new(7),
        "la tónica de sol mayor es sol"
    );
    assert!(key
        .scale()
        .contains_midi(scientific_to_midi("F#4").unwrap()));
    assert!(!key.scale().contains_midi(scientific_to_midi("F4").unwrap()));
}

#[test]
fn la_menor_comparte_notas_con_do_mayor() {
    let a_minor = KeySignature {
        fifths: 0,
        mode: KeyMode::Minor,
    };
    assert_eq!(
        a_minor.tonic(),
        PitchClass::new(9),
        "la tónica de la menor es la"
    );
    assert_eq!(a_minor.scale(), KeySignature::c_major().scale());
}

#[test]
fn el_conjunto_de_alturas_transporta() {
    let set = PitchClassSet::from_classes(&[PitchClass::new(0), PitchClass::new(4)]);
    let up = set.transposed(2);
    assert!(up.contains(PitchClass::new(2)));
    assert!(up.contains(PitchClass::new(6)));
    assert_eq!(up.len(), 2);
}

/// Tónica de cada tonalidad mayor y menor por número de alteraciones.
#[test]
fn la_tonica_sigue_el_circulo_de_quintas() {
    // (alteraciones, tónica mayor, tónica menor)
    let keys = [
        (-7, 11, 8),
        (-6, 6, 3),
        (-5, 1, 10),
        (-4, 8, 5),
        (-3, 3, 0),
        (-2, 10, 7),
        (-1, 5, 2),
        (0, 0, 9),
        (1, 7, 4),
        (2, 2, 11),
        (3, 9, 6),
        (4, 4, 1),
        (5, 11, 8),
        (6, 6, 3),
        (7, 1, 10),
    ];
    for (fifths, major, minor) in keys {
        let tonic = |mode| KeySignature { fifths, mode }.tonic();
        assert_eq!(
            tonic(KeyMode::Major),
            PitchClass::new(major),
            "{fifths} mayor"
        );
        assert_eq!(
            tonic(KeyMode::Minor),
            PitchClass::new(minor),
            "{fifths} menor"
        );
    }
}

#[test]
fn fa_mayor_tiene_si_bemol() {
    let key = KeySignature {
        fifths: -1,
        mode: KeyMode::Major,
    };
    let scale = key.scale();
    assert!(scale.contains_midi(scientific_to_midi("Bb3").unwrap()));
    assert!(!scale.contains_midi(scientific_to_midi("B3").unwrap()));
    assert_eq!(scale.len(), 7);
}

#[test]
fn la_notacion_cientifica_respeta_los_extremos() {
    assert_eq!(scientific_to_midi("C-1"), Some(0));
    assert_eq!(scientific_to_midi("G9"), Some(127));
    assert_eq!(scientific_to_midi("G#9"), None);
    assert_eq!(scientific_to_midi("H4"), None);
    assert_eq!(scientific_to_midi("E"), None);
    assert_eq!(midi_to_scientific(60), "C4");
    assert_eq!(midi_to_scientific(0), "C-1");
}
