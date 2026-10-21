# kitara

Aplicación de escritorio para sacar música de oído: transcribir, guardar, practicar e imprimir
tablaturas, sobre un núcleo de notación musical escrito desde cero en Rust.

*[Read this in English](README.md)*

## Por qué existe

Muchas de las canciones que quiero tocar no están en tablatura en ninguna parte. Las saco a mano
mirando videos: pausar, retroceder, bajar la velocidad, anotar, repetir. Ese trabajo cuesta horas y
hasta ahora se perdía: no estaba en un Drive, ni en un repositorio, ni en ningún lado del que
pudiera recuperarlo.

Hay editores de tablatura que resuelven una parte. Podría haberlos usado, pero prefiero construir
mi propia herramienta antes que acomodarme a la de otro: se aprende más y acaba haciendo lo que
necesito en vez de lo que alguien supuso.

Y hay tres cosas que no encontré resueltas en ninguna parte:

**Ajustar la dificultad poco a poco.** Las tablaturas que circulan vienen en dos extremos: o son
versiones de principiante que aburren, o transcripciones nota por nota que no hay manera de tocar.
Falta el punto medio. Quiero pedir *un poco* más difícil y que los arreglos entren con criterio.

**Saber qué me sé de verdad.** No una lista de canciones marcadas, sino a qué velocidad me sale hoy
cada una frente a su velocidad real, y en qué compases me trabo.

**Capturar sin fricción.** El video y el editor en la misma pantalla, con bucle A-B, media
velocidad y retroceso de tres segundos a un atajo de distancia.

Visto de lejos parece un editor de texto con cuerdas dibujadas. No lo es: debajo hay un modelo de
notación musical propio, con compases, voces, tresillos y duraciones exactas, un historial de
ediciones reversibles y un motor que reescribe una pieza sin volverla impracticable. Esa parte es
la que cuesta y es la que estoy construyendo.

## Qué hace

- **Captura** desde YouTube: reproductor integrado con bucle A-B, velocidad reducida y retroceso
  rápido, junto a un editor con entrada por teclado y diapasón clicable.
- **Repertorio** propio con búsqueda, etiquetas e historial de versiones.
- **Progreso** por canción: velocidad de hoy frente a la objetivo y marcado de los compases
  problemáticos.
- **Guía del compás** mientras se practica: acorde, sección y qué hace cada mano.
- **Dificultad**: simplificar o añadir arreglos, con un validador que comprueba que lo generado se
  puede tocar.
- **Impresión** legible desde el atril, con notación estándar y diagramas de acordes opcionales.

## Cómo se escribe

Las manos no se sueltan del teclado. Los controles del video están en las teclas de función para no
chocar con la escritura de notas.

| Teclas | Qué hacen |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> | cambiar de cuerda |
| <kbd>←</kbd> <kbd>→</kbd> | moverse por pulsos |
| <kbd>espacio</kbd> | avanzar |
| <kbd>0</kbd>–<kbd>9</kbd> | traste; dos dígitos seguidos dan del 10 al 24 |
| <kbd>+</kbd> <kbd>−</kbd> <kbd>.</kbd> | figura más corta, más larga, puntillo |
| <kbd>H</kbd> <kbd>V</kbd> <kbd>P</kbd> <kbd>G</kbd> <kbd>X</kbd> <kbd>A</kbd> <kbd>L</kbd> <kbd>S</kbd> | ligado, vibrato, apagado, fantasma, muerta, acento, dejar sonar, staccato |
| <kbd>R</kbd> | silencio |
| <kbd>Retroceso</kbd> / <kbd>⇧ Retroceso</kbd> | borrar nota / quitar el pulso entero |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>S</kbd> | deshacer / guardar |
| <kbd>Ctrl</kbd>+<kbd>O</kbd> / <kbd>Ctrl</kbd>+<kbd>P</kbd> | abrir el repertorio / imprimir la hoja |
| <kbd>Intro</kbd> | sonar desde el compás en el que estás |
| <kbd>⇧</kbd>+<kbd>Intro</kbd> | repetir ese compás en bucle hasta volver a pulsar |
| <kbd>M</kbd> | metrónomo |
| <kbd>T</kbd> | marcar el compás como que se atraganta |
| clic en el mástil | escribe esa nota; el mismo traste otra vez la quita |
| <kbd>F1</kbd> <kbd>F2</kbd> <kbd>F3</kbd> <kbd>F4</kbd> | video: reproducir, −3 s, media velocidad, bucle A-B |

El bucle A-B se marca con una sola tecla: una pulsación abre, otra cierra, otra lo quita.

La partitura suena desde donde estás trabajando, no desde el principio: quien está sacando el
compás treinta quiere oír el treinta. Mientras suena, la rejilla de escritura sigue a la música,
así que al pausar te quedas escribiendo justo donde se atascó la transcripción.

## Estado

En construcción, pero ya se puede usar para transcribir: se abre un video, se escribe con el
teclado y se guarda.

| Hito | Contenido | Estado |
|---|---|---|
| M0 | Tauri + alphaTab + YouTube | hecho |
| M1 | Modelo de datos y serialización | hecho |
| M2 | Captura rápida | hecho |
| M3 | Repertorio, progreso e impresión | hecho |
| M4 | Puntuación de dificultad | hecho |
| M5 | Motor de transformación | hecho |
| M6 | Transcripción de la melodía desde el audio | en desarrollo |
| M7 | Importar y exportar Guitar Pro y MusicXML | pendiente |

## Por dentro

El núcleo está en Rust y no sabe nada de la ventana: modelo, edición, dificultad y transformación
viven en `kitara-core`, y el disco entra por un puerto, así que la lógica se prueba sin levantar la
aplicación.

Tres decisiones que no se ven desde fuera y sostienen todo lo demás:

**Las duraciones son fracciones exactas, no decimales.** Doce corcheas de tresillo llenan un 4/4 y
cada una vale 1/12, un número que en coma flotante no existe. Con `f64` un compás puede darse por
lleno cuando no lo está. La aritmética de compases va en enteros y está probada con propiedades,
no solo con ejemplos.

**El serializador se verifica contra quien lo va a leer.** `npm run verify:alphatex` genera casos
desde Rust, los parsea con alphaTab y compara el resultado. Probar un serializador contra sus
propias suposiciones no demuestra nada.

**Cada edición es un comando reversible.** Escribir una nota, borrarla, cambiar la figura o aceptar
un arreglo más difícil son comandos con su inverso, así que deshacer no es un caso aparte. Y una
propuesta de dificultad caduca en cuanto se toca la partitura, para que aceptarla no pise lo que se
escribió mientras sonaba.

Lo siguiente es el módulo de transcripción: que la melodía del video salga en un primer borrador de
tablatura y el trabajo a mano sea corregir, no escribir de cero. Primero detección de notas sobre
el audio; la ayuda por modelo viene después, encima de ese borrador.

## Cómo está hecho

Rust y Tauri v2 para el núcleo y la ventana. TypeScript y [alphaTab](https://alphatab.net) para
dibujar la partitura, el sintetizador y la impresión.

Las tablaturas se guardan como JSON versionado en el propio repositorio: así hay copia de
seguridad, historial de cómo evolucionó cada arreglo, y publicar una es un push.

Los datos de práctica (a qué velocidad me sale hoy, qué compases se me atragantan) se quedan en
archivos JSON locales que nunca se suben. Lo que se publica es la tablatura; cómo la llevo es mío.

```
src/                 interfaz: editor, reproductor, repertorio, impresión
src-tauri/           núcleo en Rust (sesión, almacenamiento, práctica)
src-tauri/crates/    kitara-core: modelo, edición, dificultad, transformación
songs/               tablaturas en JSON
guides/              guías de compás de cada tablatura
```

## Para desarrollar

Hace falta [Rust](https://rustup.rs) y [Node.js](https://nodejs.org) 20 o superior. En Windows,
las Build Tools de Visual Studio con el SDK de Windows.

```bash
npm install
npm run tauri:dev      # la aplicación
npm run tauri:build    # el ejecutable
```

Comprobaciones antes de enviar cambios:

```bash
npm run check              # formato, tipos y pruebas del frontend
npm run verify:alphatex    # ida y vuelta del serializador contra el propio alphaTab
cd src-tauri && cargo clippy --workspace --all-targets && cargo test --workspace
```

## Contribuciones

Si transcribiste una tablatura que no existe en internet, mandarla aquí es la mejor forma de que no
se pierda: un pull request con el archivo JSON en `songs/`. También son bienvenidas las
correcciones de tablaturas existentes, las mejoras al motor de transformación y los informes de
errores. Para algo grande, mejor un issue antes.

Convención del código: identificadores en inglés, comentarios y textos de interfaz en español.

## Licencia

GPL-3.0: se puede usar, estudiar, modificar y redistribuir. Lo que pide a cambio es que
quien lo distribuya, modificado o no, publique también su código bajo la misma licencia.
Está en [LICENSE](LICENSE), y las bibliotecas que acompañan a la aplicación con su licencia
en [THIRD-PARTY.md](THIRD-PARTY.md).
