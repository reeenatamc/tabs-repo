//! Pruebas del guardado en disco.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{list, load, save, slugify, Slug, StorageError};
use kitara_core::model::Score;

/// Carpeta temporal propia de cada prueba, para que no se pisen entre ellas.
fn temp_root(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("kitara-test-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn el_titulo_se_convierte_en_nombre_de_archivo_legible() {
    assert_eq!(slugify("Wish You Were Here"), "wish-you-were-here");
    assert_eq!(slugify("Canción Bonita"), "cancion-bonita");
    assert_eq!(slugify("  Espacios   raros  "), "espacios-raros");
    assert_eq!(slugify("AC/DC — Thunderstruck"), "ac-dc-thunderstruck");
}

#[test]
fn un_titulo_sin_letras_no_da_nombre() {
    assert_eq!(slugify("¿¡...!?"), "");
    let root = temp_root("sin-nombre");
    let mut score = Score::new("¿¡...!?", 1);
    assert!(matches!(
        save(&root, &mut score).unwrap_err(),
        StorageError::EmptyName
    ));
}

#[test]
fn guardar_y_volver_a_cargar_conserva_la_partitura() {
    let root = temp_root("ida-y-vuelta");
    let mut score = Score::new("Blackbird", 12);
    score.meta.artist = Some("The Beatles".to_owned());
    score.meta.tempo_bpm = 96.0;

    let slug = save(&root, &mut score).unwrap();
    assert_eq!(slug, "blackbird");

    let loaded = load(&root, &slug).unwrap();
    assert_eq!(loaded.meta.title, "Blackbird");
    assert_eq!(loaded.meta.artist.as_deref(), Some("The Beatles"));
    assert_eq!(loaded.bar_count(), 12);
    assert_eq!(loaded.id, score.id, "el identificador se conserva");
}

#[test]
fn volver_a_guardar_la_misma_cancion_no_le_cambia_el_identificador() {
    // Reabrir una canción en otra sesión no la convierte en otra canción. Cuando cada
    // guardado estrenaba identificador, el archivo salía modificado en git aunque no
    // se hubiera tocado ni una nota.
    let root = temp_root("identificador-estable");
    let mut primera = Score::new("Blackbird", 4);
    let slug = save(&root, &mut primera).unwrap();

    let mut segunda = Score::new("Blackbird", 4);
    assert_ne!(
        segunda.id, primera.id,
        "cada sesión nace con su identificador"
    );

    save(&root, &mut segunda).unwrap();
    assert_eq!(
        segunda.id, primera.id,
        "al guardar se adopta el del archivo"
    );
    assert_eq!(load(&root, &slug).unwrap().id, primera.id);
}

#[test]
fn el_json_guardado_es_legible_para_git() {
    let root = temp_root("legible");
    let mut score = Score::new("Prueba", 2);
    save(&root, &mut score).unwrap();

    let json = std::fs::read_to_string(root.join("songs").join("prueba.json")).unwrap();
    assert!(
        json.lines().count() > 10,
        "el JSON va indentado para que el diff se pueda leer"
    );
}

#[test]
fn no_se_escriben_los_campos_que_estan_en_su_valor_por_defecto() {
    // Un archivo lleno de `"repeat_start": false` entierra el cambio de verdad cuando
    // se lee un `git diff`, que es justamente para lo que existen estos archivos.
    let root = temp_root("compacto");
    save(&root, &mut Score::new("Prueba", 16)).unwrap();

    let json = std::fs::read_to_string(root.join("songs").join("prueba.json")).unwrap();
    for noise in [
        "\"repeat_start\"",
        "\"free_time\"",
        "\"anacrusis\"",
        "\"double_bar\"",
        "\"subtitle\"",
        "\"album\"",
    ] {
        assert!(
            !json.contains(noise),
            "{noise} sobra cuando vale lo de siempre"
        );
    }
    assert!(
        json.contains("\"title\""),
        "lo que sí importa se sigue escribiendo"
    );
}

#[test]
fn lo_omitido_se_recupera_con_su_valor_por_defecto() {
    let root = temp_root("defectos");
    let mut score = Score::new("Prueba", 2);
    score.master_bars[1].repeat_start = true;
    save(&root, &mut score).unwrap();

    let loaded = load(&root, "prueba").unwrap();
    assert!(
        !loaded.master_bars[0].repeat_start,
        "lo omitido vuelve como falso"
    );
    assert!(
        loaded.master_bars[1].repeat_start,
        "lo que sí estaba se conserva"
    );
}

#[test]
fn se_listan_las_canciones_ordenadas_por_titulo() {
    let root = temp_root("listado");
    for title in ["Zorro", "Alba", "Manzana"] {
        save(&root, &mut Score::new(title, 1)).unwrap();
    }

    let songs = list(&root).unwrap();
    let titles: Vec<_> = songs.iter().map(|s| s.title.as_str()).collect();
    assert_eq!(titles, vec!["Alba", "Manzana", "Zorro"]);
}

#[test]
fn un_archivo_corrupto_no_tumba_el_listado() {
    let root = temp_root("corrupto");
    save(&root, &mut Score::new("Buena", 1)).unwrap();
    std::fs::write(root.join("songs").join("rota.json"), "{ esto no es json").unwrap();

    let songs = list(&root).unwrap();
    assert_eq!(songs.len(), 1, "la canción sana sigue apareciendo");
    assert_eq!(songs[0].title, "Buena");
}

#[test]
fn cargar_algo_que_no_existe_avisa_en_vez_de_reventar() {
    let root = temp_root("inexistente");
    assert!(matches!(
        load(&root, "no-existe").unwrap_err(),
        StorageError::NotFound { .. }
    ));
}

#[test]
fn dos_titulos_distintos_no_se_pisan_el_archivo() {
    // «Canción bonita» y «¡Canción, bonita!» dan el mismo nombre al quitarles los
    // signos. Antes el segundo guardado machacaba al primero, y como se adoptaba su
    // identificador, en git parecía una modificación normal.
    let root = temp_root("colision");

    let mut primera = Score::new("Canción bonita", 4);
    let slug_primera = save(&root, &mut primera).unwrap();
    assert_eq!(slug_primera, "cancion-bonita");

    let mut segunda = Score::new("¡Canción, bonita!", 8);
    let slug_segunda = save(&root, &mut segunda).unwrap();

    assert_ne!(slug_segunda, slug_primera, "la segunda estrena archivo");
    assert_ne!(segunda.id, primera.id, "y sigue siendo otra canción");

    // La primera tiene que seguir entera, con sus compases y su título.
    let recuperada = load(&root, &slug_primera).unwrap();
    assert_eq!(recuperada.meta.title, "Canción bonita");
    assert_eq!(recuperada.bar_count(), 4);
    assert_eq!(recuperada.id, primera.id);
}

#[test]
fn el_guardado_no_deja_temporales_tirados() {
    let root = temp_root("sin-temporales");
    save(&root, &mut Score::new("Blackbird", 4)).unwrap();

    let sobrantes: Vec<_> = std::fs::read_dir(root.join("songs"))
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().map_or(true, |ext| ext != "json"))
        .map(|path| path.display().to_string())
        .collect();
    assert!(sobrantes.is_empty(), "sobran archivos: {sobrantes:?}");
}

#[test]
fn un_nombre_que_se_sale_de_la_carpeta_no_se_acepta() {
    for name in [
        "../../../../tmp/robado",
        "..",
        ".",
        "",
        "a/b",
        "/etc/passwd",
        "a\\b",
        "a\0b",
    ] {
        assert!(
            matches!(Slug::new(name), Err(StorageError::InvalidName { .. })),
            "«{name:?}» debería rechazarse"
        );
    }
    assert!(Slug::new("cancion-bonita-2").is_ok());
}

#[test]
fn cargar_con_un_nombre_que_sale_de_la_carpeta_no_lee_fuera() {
    let root = temp_root("carga-fuera");
    let fuera = root.join("fuera.json");
    std::fs::write(&fuera, "{}").unwrap();

    assert!(matches!(
        load(&root, "../fuera").unwrap_err(),
        StorageError::InvalidName { .. }
    ));
}
