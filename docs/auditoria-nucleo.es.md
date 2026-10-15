# Auditoría del núcleo de kitara

Revisión hecha el 14 de octubre de 2026 sobre la rama `feat/guia-compas` (`964b674`).

Alcance: lo que sobrevive al rediseño de la interfaz.

| Archivo | Líneas | Nota |
|---|---:|---:|
| `src/editor/cursor.ts` | 109 | 9 / 10 |
| `src/editor/keymap.ts` | 211 | 9 / 10 |
| `src/editor/fretboard.ts` | 84 | 9 / 10 |
| `src/guide/guide.ts` | 280 | 7,5 / 10 |
| `src-tauri/src/storage.rs` | 378 | 7 / 10 |
| `src-tauri/src/session.rs` | 780 | 6,5 / 10 |
| `src-tauri/src/practice.rs` | 220 | 6 / 10 |
| `src-tauri/src/lib.rs` | 182 | 6 / 10 |
| `src/editor/editor.ts` | 1004 | 5,5 / 10 |

**Media: 7,2 / 10.** Es código bueno, mejor que la mayoría de lo que se ve en proyectos
personales, y sobre todo mejor *documentado*: casi cada decisión rara tiene al lado el
motivo por el que se tomó, que es exactamente lo que hace que un proyecto se pueda retomar
seis meses después.

Lo que baja la nota no es desorden ni falta de oficio. Son seis sitios por donde se puede
perder trabajo tuyo sin que nada avise, y un archivo (`editor.ts`) que creció hasta ser el
único del núcleo sin una sola prueba.

## Verificación

Todo esto se ejecutó de verdad antes de escribir el informe:

```
npm run check                  → 58 pruebas, 0 fallos; biome y tsc limpios
cargo test --workspace         → 74 pruebas, 0 fallos
cargo clippy --workspace       → sin avisos
```

Nada de lo que sigue es un fallo de las pruebas. Son cosas que las pruebas no miran.

---

## Graves — por aquí se pierde trabajo

### G1. Un archivo de progreso estropeado se borra solo

`practice.rs:84`

```rust
Ok(serde_json::from_str(&json).unwrap_or_default())
```

Si el JSON de progreso de una canción se corrompe —o si un día cambias un campo del
struct y los archivos viejos dejan de encajar— esta línea no avisa: devuelve el progreso
**vacío**. Y la siguiente vez que toques cualquier cosa de esa canción, `practice_set`
guarda ese vacío encima del archivo. Los tempos medidos y los compases marcados
desaparecen para siempre.

Y no hay red: `practice/` está en `.gitignore` (línea 38), así que git no lo puede
recuperar.

**Arreglo:** que `load` devuelva el error, y que la interfaz pregunte antes de sobrescribir.
Un progreso ilegible es un problema que quieres ver, no uno que quieres que se limpie solo.

### G2. «Más difícil» puede tragarse las ediciones que hiciste mientras escuchabas

`session.rs:578-617`

`session_preview_harder` guarda la propuesta en `session.pending`. `session_accept_harder`
la coge y hace `session.score = arranged`. Entre esas dos cosas puedes haber editado la
partitura: la propuesta se calculó a partir de la versión *anterior*, y aceptarla pisa todo
lo que escribiste en medio. Sin aviso.

Peor: justo después hace `session.history = EditHistory::new()`, así que tampoco puedes
deshacerlo. Y el comentario de la función dice lo contrario de lo que hace el código:

> El cambio entra en el historial, así que se puede deshacer como cualquier otra edición.

No entra. Se borra el historial entero.

**Arreglo:** invalidar `pending` en cuanto llega cualquier `session_apply`, y meter el
arreglo como una operación más del historial en vez de reiniciarlo.

### G3. Abrir otra canción tira la que tenías sin guardar

`session.rs:135-139` y `session.rs:321-325`

`session_new` y `session_open` hacen `*guard = Some(session)` directamente. No existe en
ninguna parte una marca de «esto tiene cambios sin guardar»: `SessionView` lleva `can_undo`
y `can_redo`, pero no un `is_dirty`. Así que si estás sacando un tema, te acuerdas de mirar
otro, y lo abres desde el repertorio: lo que llevabas transcrito ya no está, y no hay
pregunta de confirmación posible porque nadie sabe que había algo que perder.

**Arreglo:** un `dirty: bool` en `Session`, que se ponga en `true` en `session_apply` y en
`false` en `session_save`, expuesto en `SessionView`. Es el cambio más pequeño de esta lista
y el que más disgustos evita.

### G4. El plan B para no perder una transcripción es el que la pierde

`lib.rs:49-68`

El comentario de la función dice:

> 3. Como último recurso, la carpeta de datos del usuario: es mejor guardar en un sitio
>    poco elegante que perder una transcripción.

Y el código hace:

```rust
std::env::temp_dir().join("kitara")
```

La carpeta temporal no es la carpeta de datos del usuario: macOS la limpia. El último
recurso pensado para no perder nada es exactamente el que lo borra, y encima en silencio,
porque la app funciona con normalidad y guarda sin quejarse.

**Arreglo:** usar la ruta de datos de la app que ya da Tauri (`app.path().app_data_dir()`),
que es lo que el comentario prometía.

### G5. Guardar no es atómico

`storage.rs:138` y `practice.rs:98`

```rust
std::fs::write(&path, json)
```

`fs::write` primero vacía el archivo y después escribe. Si se corta la luz, se queda sin
batería o se llena el disco a mitad, el archivo de la canción queda truncado: no es el
nuevo ni el viejo, es basura. No hay copia previa.

**Arreglo:** escribir en `<slug>.json.tmp` y hacer `fs::rename` encima. El `rename` sí es
atómico; o está entero el anterior o está entero el nuevo.

### G6. Dos títulos distintos pueden reclamar el mismo archivo

`storage.rs:119-144`

El nombre del archivo sale de `slugify(título)`, que tira todo lo que no sea alfanumérico.
`"Canción bonita"` y `"¡Canción, bonita!"` dan las dos `cancion-bonita`. Guardar la segunda
sobrescribe la primera, y como `save` adopta el `id` del archivo que encuentra
(líneas 129-131), el resultado parece intencionado: git ve una modificación normal, no un
archivo nuevo pisando a otro.

Y por el otro lado: si le cambias el título a una canción, el nuevo slug crea un archivo
nuevo y el viejo se queda ahí. Acabas con la misma pieza dos veces en el repertorio.

**Arreglo:** antes de guardar, comprobar si el archivo que toca pertenece a otro `id`, y si
es así añadir un sufijo. Y en `session_set_meta`, cuando cambia el título, renombrar el
archivo en vez de dejar huérfano el anterior.

---

## Medios — fallan o estorban, pero no borran nada

### M1. El `slug` llega del frontend sin limpiar y puede salirse de su carpeta

`storage.rs:152`, `practice.rs:80` y `practice.rs:93`

```rust
let path = songs_dir(root)?.join(format!("{slug}.json"));
```

`Path::join` no quita los `..`; los deja y luego el sistema los resuelve. Comprobado:

```
slug "../../../../tmp/robado"  ->  .../kitara/songs/../../../../tmp/robado.json
```

En `storage::load` eso lee un JSON de donde sea. En `practice::save` **escribe**, que es
peor: `practice_set` con el slug adecuado puede dejar un archivo de progreso encima de una
tablatura.

Hoy no es explotable desde la interfaz, porque los slugs que se mandan vienen del listado
del disco o de `session_slug`. Pero los 29 comandos están expuestos al webview entero, y
dentro del webview corre YouTube (`script-src` lo permite en `tauri.conf.json:27`).

Lo llamativo es que ya sabías del problema y lo resolviste en un sitio: `read_soundfont`
(`session.rs:549-553`) saca el `file_name()` precisamente por esto, con el comentario
explicándolo. Falta aplicar lo mismo en los otros tres.

### M2. `is_full` tira la precisión que el comentario de arriba dice que hace falta

`session.rs:254-281`

El comentario es correcto y el motivo está bien explicado:

> Se suma con aritmética racional exacta: con puntillos y tresillos, comparar en coma
> flotante daría respuestas erráticas justo en el borde, que es donde importa.

Pero dos líneas después la suma exacta se convierte a `f64`, se divide y se compara contra
`1.0`. La `Fraction` hizo su trabajo y se tira a la basura justo en la comparación que
importa. `filled` sí tiene que ser `f64` (es un porcentaje para pintar); `is_full` no:
debería ser `filled >= capacity` comparando fracciones.

### M3. El panel de ritmo sólo sabe de 4/4

`guide.ts:52-53`

```ts
const PULSES = 4;
const SLOTS_PER_PULSE = 4;
```

`rhythmHtml` dibuja siempre cuatro cajas de cuatro semicorcheas, sin mirar la indicación de
compás —que de hecho no recibe—. Un compás de 3/4 sale con una caja de sobra y uno de 6/8
sale mal del todo. Y cualquier nota con `slot >= 16` simplemente no se dibuja: el bucle no
llega, y nada avisa.

### M4. `editor.ts` es el archivo más complicado y el único sin pruebas

1004 líneas, 19 campos mutables (`playing`, `previewing`, `stepMode`, `loopBar`,
`seekedBar`, `resumeCursor`…) y las reglas que los combinan repartidas en condiciones como
`editor.ts:326` o `editor.ts:820`. Ahí es donde viven los bugs de «le doy a play en modo
paso a paso con bucle puesto y el cursor se va».

El resto del núcleo está bien cubierto: `cursor`, `keymap`, `fretboard`, `search`,
`practice` y `guide` suman 58 pruebas. `Editor` tiene cero. Es justo al revés de lo que
convendría.

No hace falta montar un navegador: casi todo el enredo es una máquina de estados que se
puede sacar a un módulo propio y probar con objetos normales.

### M5. `innerHTML` con texto sin escapar

`editor.ts:923`, `editor.ts:964` y `editor.ts:881`

`renderStatus` mete `this.status` en `innerHTML`, y `this.status` puede contener
`this.lastError`, que es texto que viene de Rust y puede llevar dentro el título de una
canción o una ruta. Un título con `<` rompe la barra de estado.

El CSP (`tauri.conf.json:25-29`) no permite script en línea, así que no es un agujero de
seguridad grave: es defacement, no ejecución. Lo que molesta es la incoherencia: `guide.ts`
tiene su `escapeHtml` y lo usa en los diez sitios donde toca, y `editor.ts` no escapa en
ninguno. Dos reglas distintas en el mismo proyecto es lo que hace que la próxima vez se
elija la mala.

### M6. Los colores están escritos dos veces

`editor.ts:69-76`

```ts
const SCORE_COLORS = { main: '#eaf2fb', soft: '#93a8c1', staff: '#3b5984', ... };
```

Los mismos valores están en `styles.css` en `:root`. Cambias el tema en el CSS y la
partitura se queda con los colores viejos. Importa ahora justamente porque vas a rehacer la
interfaz: si el rediseño toca el CSS, alphaTab no se va a enterar.

**Arreglo:** leerlos con `getComputedStyle(document.documentElement).getPropertyValue('--…')`
al arrancar, y volver a llamar a `updateSettings()` cuando cambie el tema.

### M7. El código está en dos idiomas

`session.rs`, `storage.rs`, `practice.rs` y `cursor.ts`, `keymap.ts`, `fretboard.ts` están
documentados en español. `guide.ts` entero y la mitad de `editor.ts` están en inglés, a
veces alternando dentro del mismo archivo:

```ts
/** Pulsos que caben en el compás actual según su indicación. */
private slots = 4;
...
/** Bar the score cursor was last moved to by hand, or `null` if playback owns it. */
private seekedBar: number | null = null;
```

Para el objetivo de que puedas leer tu propio código y meter mano, esto es un estorbo real,
no una cuestión de gusto. Las partes nuevas se escribieron en inglés y las viejas en
español, y ahora no hay regla.

### M8. Los escuchadores de teclado no se quitan nunca

`editor.ts:256` y `editor.ts:259`

`start()` hace `window.addEventListener('keydown', …)` y no existe ningún `destroy()`. Hoy
da igual: `main.ts:569` crea un solo `Editor` y `main.ts:594` lo arranca una vez. Pero en
cuanto el rediseño monte y desmonte pantallas, cada vuelta añade otro escuchador y cada
tecla se aplica dos veces. Es el tipo de bug que cuesta media tarde encontrar.

### M9. Las guías entran sin comprobar su forma

`main.ts:172`

```ts
const guides = import.meta.glob<Guide>('../guides/*.json', { eager: true, import: 'default' });
```

El `<Guide>` es una promesa al compilador, no una comprobación. Un JSON de guía con un
campo mal escrito pasa, y `guideHtml` pinta `undefined` en el panel en vez de decir que la
guía está mal.

---

## Menores

- **`editor.ts:943`** — `beatsPerPulse()` saca el tiempo fuerte dividiendo el número de
  notas entre los pulsos del compás, sin mirar las figuras. Un compás con negras y corcheas
  mezcladas marca como fuertes columnas que no lo son, y eso es justo la referencia rítmica
  para la que existe la marca.
- **`editor.ts:619-623`** — cada dígito de un traste de dos cifras es su propio paso de
  deshacer. Escribes `12`, haces Ctrl+Z y te queda un `1`.
- **`cursor.ts:67-70`** — pasado el último compás, `beat` crece sin límite, y `renderGrid`
  (`editor.ts:892`) añade una columna vacía por cada flecha derecha.
- **`guide.ts:48-50`** — `SPEEDS` y `SPEED_NAMES` son dos arrays paralelos. Si uno cambia de
  longitud, el botón imprime `undefined` y nada falla.
- **`lib.rs:44` y `lib.rs:74`** — `TABS_REPO_ROOT` y `TABS_SELFTEST` siguen con el nombre de
  antes del cambio a kitara.
- **`lib.rs:26-37`** — `ping`, `new_score` y `render_alphatex` son del hito M0, ya no se usan
  (la partitura vive en Rust) y siguen expuestos al webview. El doc del módulo también sigue
  diciendo «Hito M0».
- **`storage.rs:189`** — el comentario cita Rust 1.82 para `is_none_or`; `Cargo.toml:45` fija
  1.77.2, así que es correcto. Vale revisar si ese mínimo sigue haciendo falta.
- **`storage.rs:178`** — `list()` parsea entera cada canción para mostrar el repertorio. Con
  siete da igual; con doscientas se nota al abrir.
- **`session.rs:28-32`** — `set_root` se come el error si el candado está envenenado y deja
  `root` sin poner, con lo que todo guardado posterior dice «no se sabe dónde guardar» sin
  explicar por qué.

---

## Qué arreglaría primero

Por relación entre lo que evita y lo que cuesta:

1. **G3** (marca de sin guardar) — media hora, y es la que te va a morder antes.
2. **G1** (progreso que se borra solo) — diez minutos: quitar el `unwrap_or_default`.
3. **G5** (guardado atómico) — veinte minutos, y protege los dos archivos.
4. **G2** (`pending` caducado) — media hora.
5. **M1** (limpiar el `slug`) — quince minutos, copiando lo que ya hace `read_soundfont`.
6. **G4** (carpeta de datos en vez de la temporal) — veinte minutos.
7. **M4** (sacar la máquina de estados de `editor.ts` y probarla) — es la grande, y conviene
   hacerla *durante* el rediseño, no antes: parte de ese archivo se va a reescribir igual.

G6, M2, M3 y el resto pueden esperar sin riesgo.
