//! Pruebas del progreso en disco.
//!
//! Aquí sí hacen falta carpetas temporales: lo que se comprueba es el archivo, no la regla.
//! Las reglas se prueban en [`kitara_core::practice`] con un almacén en memoria.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use kitara_core::ports::{PracticeStore, StoreError};
use kitara_core::practice::{Practice, Status};

use super::FilePractice;

fn almacen(name: &str) -> FilePractice {
    let dir = std::env::temp_dir().join(format!("kitara-practice-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    FilePractice::new(dir)
}

fn carpeta(store: &FilePractice) -> std::path::PathBuf {
    store.root().join("practice")
}

#[test]
fn una_cancion_sin_ensayar_no_es_un_error() {
    let store = almacen("sin-ensayar");
    let practice = store.load("blackbird").unwrap();

    assert_eq!(practice.status, Status::Sacando);
    assert_eq!(
        practice.tricky_bars,
        [] as [u32; 0],
        "sin compases marcados"
    );
}

#[test]
fn el_progreso_va_y_vuelve() {
    let store = almacen("ida-y-vuelta");
    let mut practice = Practice {
        status: Status::Ensayando,
        tempo_bpm: 72.0,
        target_bpm: 96.0,
        tricky_bars: Vec::new(),
    };
    practice.toggle_bar(12);
    practice.toggle_bar(3);

    store.save("blackbird", &practice).unwrap();
    let leido = store.load("blackbird").unwrap();

    assert_eq!(leido.status, Status::Ensayando);
    assert!((leido.tempo_bpm - 72.0).abs() < f32::EPSILON);
    assert_eq!(leido.tricky_bars, [3, 12], "los compases quedan en orden");
}

#[test]
fn se_listan_todas_las_que_tienen_progreso() {
    let store = almacen("listado");
    store.save("blackbird", &Practice::default()).unwrap();
    store.save("little-wing", &Practice::default()).unwrap();
    std::fs::write(carpeta(&store).join("rota.json"), "{ esto no es json").unwrap();

    let todas = store.list().unwrap();

    let slugs: Vec<&str> = todas.iter().map(|entry| entry.slug.as_str()).collect();
    assert_eq!(slugs, ["blackbird", "little-wing"], "la rota se salta");
}

#[test]
fn un_progreso_ilegible_no_se_convierte_en_vacio() {
    // Devolver el vacío hacía que el siguiente guardado lo escribiera encima, y los tempos
    // medidos y los compases marcados se perdían sin que nada avisara.
    let store = almacen("ilegible");
    store.save("blackbird", &Practice::default()).unwrap();
    std::fs::write(carpeta(&store).join("blackbird.json"), "{ roto").unwrap();

    assert!(
        matches!(store.load("blackbird"), Err(StoreError::Damaged { .. })),
        "un progreso roto se distingue de uno que no existe"
    );
}

#[test]
fn el_guardado_no_deja_temporales_tirados() {
    let store = almacen("sin-temporales");
    let mut practice = Practice::default();
    practice.toggle_bar(4);
    store.save("blackbird", &practice).unwrap();

    let sobrantes: Vec<String> = std::fs::read_dir(carpeta(&store))
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().map_or(true, |ext| ext != "json"))
        .map(|path| path.display().to_string())
        .collect();

    assert!(sobrantes.is_empty(), "sobran archivos: {sobrantes:?}");
}

#[test]
fn un_nombre_que_sale_de_la_carpeta_no_escribe_fuera() {
    // Los comandos están expuestos a todo el webview, que también ejecuta contenido de
    // terceros. `Path::join` no quita los `..`.
    let store = almacen("escape");
    std::fs::create_dir_all(store.root()).unwrap();

    let resultado = store.save("../robado", &Practice::default());

    assert!(matches!(resultado, Err(StoreError::Unnameable { .. })));
    assert!(
        !store.root().join("robado.json").exists(),
        "no debe escribir fuera de practice/"
    );
    assert!(matches!(
        store.load("../robado"),
        Err(StoreError::Unnameable { .. })
    ));
}
