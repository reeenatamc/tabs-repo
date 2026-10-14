/**
 * Arranque de la aplicación: editor, reproductor de YouTube y guardado.
 *
 * Si el proceso se lanzó con `TABS_SELFTEST=1`, ejecuta una sesión de tecleo guionizada y
 * deja el resultado en disco: es la forma de comprobar que la captura funciona en la build
 * empaquetada sin depender de que alguien mire la ventana.
 */
import { DEFAULT_ZOOM, Editor, type SongSection } from './editor/editor';
import { isFormField } from './editor/keymap';
import { type Guide, guideHtml, mapHtml, speedsHtml } from './guide/guide';
import {
  emptyPractice,
  type Practice,
  type PracticeEntry,
  STATUS_LABEL,
  type Status,
  tempoLabel,
} from './library/practice';
import { filterSongs, type SongCard } from './library/search';
import { extractVideoId, YouTubePlayer } from './player/youtube';
import { printTex } from './print/print';
import { runSelfTest } from './selftest';

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

async function invoke<T>(command: string, args: Record<string, unknown> = {}): Promise<T> {
  const { invoke: tauriInvoke } = await import('@tauri-apps/api/core');
  return tauriInvoke<T>(command, args);
}

let editor: Editor;
let player: YouTubePlayer | null = null;
/** Extremo A del bucle. `null` mientras no se haya marcado. */
let loopStart: number | null = null;

// ─────────────────────────────────────────────────────────── Cabecera

function notify(message: string): void {
  $('saved').textContent = message;
  window.setTimeout(() => {
    if ($('saved').textContent === message) $('saved').textContent = '';
  }, 4000);
}

async function pushMeta(): Promise<void> {
  await invoke('session_set_meta', {
    title: $<HTMLInputElement>('title').value.trim() || 'Sin título',
    artist: $<HTMLInputElement>('artist').value.trim() || null,
    sourceUrl: $<HTMLInputElement>('yt-id').value.trim() || null,
    tempoBpm: Number($<HTMLInputElement>('bpm').value) || 90,
  });
}

async function save(): Promise<void> {
  try {
    await pushMeta();
    const slug = await invoke<string>('session_save');
    notify(`guardado en songs/${slug}.json`);
    await refreshLibrary();
  } catch (error) {
    notify(`⚠ ${formatError(error)}`);
  }
}

/** Todo el repertorio, tal y como lo devolvió Rust la última vez. */
let repertoire: SongCard[] = [];

/** El progreso de cada canción, por nombre de archivo. */
let progress = new Map<string, Practice>();

/** Nombre de archivo de la canción abierta. Cambia al cambiar el título. */
let openSlug = '';

/**
 * Marca o desmarca el compás como atragantado.
 *
 * Es lo que convierte «esta canción no me sale» en algo accionable: al sentarse a ensayar,
 * lo que hace falta saber es qué compases repasar, no si la canción está hecha.
 */
async function toggleTricky(bar: number): Promise<void> {
  try {
    const slug = await invoke<string>('session_slug');
    const practice = await invoke<Practice>('practice_toggle_bar', { slug, bar });
    progress.set(slug, practice);
    openSlug = slug;
    editor.showTrickyBars(practice.tricky_bars);
    notify(
      practice.tricky_bars.includes(bar)
        ? `compás ${bar + 1} marcado`
        : `compás ${bar + 1} ya no se atraganta`,
    );
  } catch (error) {
    notify(`⚠ ${formatError(error)}`);
  }
}

/** Trae el progreso de la canción abierta y se lo enseña al editor. */
async function loadProgress(): Promise<void> {
  try {
    openSlug = await invoke<string>('session_slug');
    const practice = await invoke<Practice>('practice_get', { slug: openSlug });
    progress.set(openSlug, practice);
    editor.showTrickyBars(practice.tricky_bars);
    showProgressControls(practice);
  } catch {
    // Sin progreso se sigue escribiendo igual: es información de más, no un requisito.
  }
}

async function refreshLibrary(): Promise<void> {
  try {
    const [songs, practised] = await Promise.all([
      invoke<SongCard[]>('session_list'),
      invoke<PracticeEntry[]>('practice_all'),
    ]);
    repertoire = songs;
    progress = new Map(practised.map((entry) => [entry.slug, entry.practice]));
    renderRepertoire();
  } catch {
    // Si el listado falla no pasa nada grave: se sigue pudiendo escribir y guardar.
  }
}

/** Pinta el repertorio filtrado por lo que se haya escrito en el buscador. */
function renderRepertoire(): void {
  const query = $<HTMLInputElement>('library-search').value;
  const found = filterSongs(repertoire, query);

  if (found.length === 0) {
    $('repertoire').innerHTML = repertoire.length
      ? '<li class="empty">Nada con eso.</li>'
      : '<li class="empty">Todavía no has guardado ninguna canción.</li>';
    return;
  }

  $('repertoire').innerHTML = found
    .map((song) => {
      const tags = song.tags.map((tag) => `<span class="tag">${escapeHtml(tag)}</span>`).join('');
      const practice = progress.get(song.slug) ?? emptyPractice();
      const tricky = practice.tricky_bars.length;
      return (
        `<li><button type="button" class="song" data-slug="${song.slug}">` +
        `<span class="song-title">${escapeHtml(song.title)}</span>` +
        `<span class="song-artist">${escapeHtml(song.artist ?? '')}</span>` +
        `<span class="song-tags">${tags}</span>` +
        `<span class="song-status status-${practice.status}">${STATUS_LABEL[practice.status]}</span>` +
        `<span class="song-tempo">${tempoLabel(practice, song.tempo_bpm)}` +
        (tricky ? ` · ${tricky} compás(es) marcado(s)` : '') +
        '</span></button></li>'
      );
    })
    .join('');
}

/**
 * Escapa lo que escribió una persona antes de meterlo en la página.
 *
 * Un título con un «&» o un «<» no debería poder romper el repertorio, y menos aún
 * ejecutarse.
 */
function escapeHtml(text: string): string {
  return text.replace(
    /[&<>"']/g,
    (char) =>
      ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[char] ?? char,
  );
}

// ─────────────────────────────────────────────────────────── Practice mode

/** Guides live next to the songs, one file per slug. Not every song has one. */
const guides = import.meta.glob<Guide>('../guides/*.json', { eager: true, import: 'default' });
let guide: Guide | null = null;
let guideAt = { bar: 0, beat: 0 };
let guideSpeed = 1;
let guideStepMode = false;
let fingeringsOn = false;
const ZOOM_MIN = 0.6;
const ZOOM_MAX = 1.8;
const ZOOM_STEP = 0.15;
const ZOOM_KEY = 'kitara.zoom';
let zoom = DEFAULT_ZOOM;

/** Changes the score size, shows it on the bar and remembers it for the next visit. */
function applyZoom(next: number): void {
  zoom = Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, Math.round(next * 100) / 100));
  editor.setZoom(zoom);
  $('zoom-reset').textContent = `${Math.round((zoom / DEFAULT_ZOOM) * 100)}%`;
  try {
    localStorage.setItem(ZOOM_KEY, String(zoom));
  } catch {
    // Private windows have no storage: the zoom just starts over next time.
  }
}
let sections: SongSection[] = [];
/** What the song map was last drawn from, so it is only redrawn when that changes. */
let mapKey = '';

type Mode = 'practice' | 'edit';
let mode: Mode = 'edit';

/** Paints the tutorial card for the bar under the cursor. */
function renderGuide(): void {
  if (mode !== 'practice') return;
  $('guide').innerHTML = guide
    ? guideHtml(guide, guideAt.bar, guideAt.beat)
    : '<p class="guide-tip">Esta canción no tiene guía.</p>';
}

/** Paints the strip of sections, one block per section of the open song. */
function renderMap(): void {
  const key = `${guideAt.bar}|${sections.map((s) => `${s.label}:${s.start}-${s.end}`).join()}`;
  if (key === mapKey) return;
  mapKey = key;
  $('map').hidden = sections.length === 0;
  $('map').innerHTML = mapHtml(sections, guideAt.bar);
}

function renderPosition(): void {
  $('position').textContent = `compás ${guideAt.bar + 1} de ${editor.barCount()}`;
}

/** The speed buttons give the tempo of the song, so they are drawn when a song opens. */
function renderSpeeds(): void {
  const tempo = guide?.tempo ?? (Number($<HTMLInputElement>('bpm').value) || 90);
  $('speeds').innerHTML = speedsHtml(tempo, guideSpeed);
}

/**
 * Switches between practising and editing.
 *
 * Step mode and the slow speeds belong to practice: left on, the arrow keys would keep
 * repeating bars while writing notes.
 */
function setMode(next: Mode): void {
  mode = next;
  document.body.classList.toggle('practice', next === 'practice');
  document.body.classList.toggle('edit', next === 'edit');
  for (const button of $('mode').querySelectorAll('button')) {
    button.setAttribute('aria-pressed', String(button.dataset.mode === next));
  }
  editor.setSpeed(next === 'practice' ? guideSpeed : 1);
  if (guideStepMode) editor.setStepMode(next === 'practice');
  renderGuide();
}

/** Loads the guide of the song just opened. A song with a guide opens in practice mode. */
function showGuideFor(slug: string): void {
  guide = guides[`../guides/${slug}.json`] ?? null;
  guideSpeed = 1;
  guideStepMode = false;
  editor.setSpeed(1);
  editor.setStepMode(false);
  $('step-mode').setAttribute('aria-pressed', 'false');
  renderSpeeds();
  setMode(guide ? 'practice' : 'edit');
}

/** Abre una canción del repertorio y cierra el panel. */
async function openSong(slug: string): Promise<void> {
  try {
    await invoke('session_open', { slug });
    await editor.reload();
    showMetaOf(slug);
    await loadProgress();
    showGuideFor(slug);
    $('library').hidden = true;
    notify(`abierto ${slug}`);
  } catch (error) {
    notify(`⚠ ${formatError(error)}`);
  }
}

/**
 * Lleva a la barra superior los datos de la canción recién abierta.
 *
 * Sin esto, los campos seguían enseñando la canción anterior y el siguiente guardado la
 * escribía con aquel título: abrir una canción y guardarla la convertía en otra.
 */
function showMetaOf(slug: string): void {
  const song = repertoire.find((entry) => entry.slug === slug);
  if (!song) return;
  $<HTMLInputElement>('title').value = song.title;
  $<HTMLInputElement>('artist').value = song.artist ?? '';
  $<HTMLInputElement>('bpm').value = String(Math.round(song.tempo_bpm));
  $<HTMLInputElement>('library-tags').value = song.tags.join(', ');
}

/** Pinta los controles de progreso con lo que hay guardado. */
function showProgressControls(practice: Practice): void {
  for (const button of $('status-dial').querySelectorAll('button')) {
    button.setAttribute('aria-pressed', String(button.dataset.status === practice.status));
  }
  $<HTMLInputElement>('practice-tempo').value =
    practice.tempo_bpm > 0 ? String(Math.round(practice.tempo_bpm)) : '';
  $<HTMLInputElement>('practice-target').value =
    practice.target_bpm > 0 ? String(Math.round(practice.target_bpm)) : '';
  $('tricky-summary').textContent = practice.tricky_bars.length
    ? `se atragantan los compases ${practice.tricky_bars.map((bar) => bar + 1).join(', ')}`
    : 'ningún compás marcado';
}

/** Cambia una sola cosa del progreso y deja el resto como estaba. */
async function setProgress(change: {
  status?: Status;
  tempoBpm?: number;
  targetBpm?: number;
}): Promise<void> {
  try {
    const slug = openSlug || (await invoke<string>('session_slug'));
    const practice = await invoke<Practice>('practice_set', { slug, ...change });
    openSlug = slug;
    progress.set(slug, practice);
    showProgressControls(practice);
    editor.showTrickyBars(practice.tricky_bars);
    renderRepertoire();
  } catch (error) {
    notify(`⚠ ${formatError(error)}`);
  }
}

/** Guarda las etiquetas de la canción abierta. */
async function applyTags(): Promise<void> {
  const tags = $<HTMLInputElement>('library-tags')
    .value.split(',')
    .map((tag) => tag.trim())
    .filter(Boolean);
  try {
    await invoke('session_set_tags', { tags });
    notify(tags.length ? `etiquetas: ${tags.join(', ')}` : 'sin etiquetas');
  } catch (error) {
    notify(`⚠ ${formatError(error)}`);
  }
}

/** Gives the keyboard back to the score after a button press. */
function releaseFocus(): void {
  (document.activeElement as HTMLElement | null)?.blur();
}

// ─────────────────────────────────────────────────────────── Sonido

/**
 * Rellena el selector de bancos de sonido con lo que haya en `soundfonts/`.
 *
 * Si la carpeta está vacía el selector no aparece: no tiene sentido enseñar una lista
 * vacía, y el banco que trae alphaTab funciona sin configurar nada.
 */
async function refreshSoundFonts(): Promise<void> {
  const select = $<HTMLSelectElement>('soundfont');
  try {
    const files = await invoke<string[]>('list_soundfonts');
    if (files.length === 0) {
      select.hidden = true;
      return;
    }
    select.hidden = false;
    select.innerHTML =
      '<option value="">Sonido de serie</option>' +
      files
        .map((file) => `<option value="${file}">${file.replace(/\.(sf2|sf3)$/i, '')}</option>`)
        .join('');
  } catch {
    select.hidden = true;
  }
}

async function applySoundFont(name: string): Promise<void> {
  if (!name) return;
  try {
    const bytes = await invoke<number[]>('read_soundfont', { name });
    editor.loadSoundFont(new Uint8Array(bytes));
    notify(`sonido: ${name}`);
  } catch (error) {
    notify(`⚠ ${formatError(error)}`);
  }
}

/**
 * Prepara la hoja para el atril y abre el diálogo de impresión.
 *
 * La partitura que se imprime es la de la sesión, no la última guardada: se imprime para
 * tocar lo que se acaba de escribir.
 */
async function printSheet(): Promise<void> {
  notify('preparando la hoja…');
  try {
    const { pages } = await printTex(editor.currentTex());
    notify(`hoja de ${pages} página${pages === 1 ? '' : 's'}`);
  } catch (error) {
    notify(`⚠ ${formatError(error)}`);
  }
}

// ─────────────────────────────────────────────────────────── Arreglos

interface AppliedMove {
  move_id: string;
  bar: number;
  description: string;
  delta: number;
}

interface ArrangementPreview {
  arrangement: {
    before: number;
    after: number;
    moves: AppliedMove[];
    untouched_ratio: number;
  };
  tex: string;
}

/** Objetivo de dificultad seleccionado en el panel, en tanto por uno. */
let target = 0.15;

async function previewHarder(): Promise<void> {
  const panel = $('panel');
  panel.hidden = false;
  $('moves').innerHTML = '<li>Buscando dónde meter los arreglos…</li>';

  try {
    const preview = await invoke<ArrangementPreview>('session_preview_harder', {
      targetDelta: target,
    });
    const { before, after, moves, untouched_ratio } = preview.arrangement;

    $('before-score').textContent = before.toFixed(0);
    $('after-score').textContent = after.toFixed(0);
    const percent = before > 0 ? ((after - before) / before) * 100 : 0;
    $('delta-label').textContent =
      `+${percent.toFixed(0)} % · queda intacto el ${(untouched_ratio * 100).toFixed(0)} %`;

    $('moves').innerHTML = moves.length
      ? moves
          .map(
            (move) =>
              `<li><span class="bar-ref">compás ${move.bar}</span>` +
              `<span class="what">${move.description.replace(/,\s*compás \d+$/, '')}</span>` +
              `<span class="delta">+${move.delta.toFixed(1)}</span></li>`,
          )
          .join('')
      : '<li>No encontré dónde meter arreglos sin desfigurar la canción.</li>';

    // Se muestra la propuesta en la partitura para poder escucharla antes de decidir.
    editor.showPreview(preview.tex);
  } catch (error) {
    $('moves').innerHTML = `<li>⚠ ${formatError(error)}</li>`;
  }
}

async function keepHarder(): Promise<void> {
  try {
    await invoke('session_accept_harder');
    await editor.reload();
    $('panel').hidden = true;
    notify('versión más difícil aplicada');
  } catch (error) {
    notify(`⚠ ${formatError(error)}`);
  }
}

async function discardHarder(): Promise<void> {
  try {
    await invoke('session_discard_harder');
  } catch {
    // Descartar nunca debe bloquear el cierre del panel.
  }
  await editor.reload();
  $('panel').hidden = true;
}

// ─────────────────────────────────────────────────────────── YouTube

async function loadVideo(): Promise<void> {
  const raw = $<HTMLInputElement>('yt-id').value.trim();
  const videoId = extractVideoId(raw);
  if (!videoId) {
    $('yt-status').textContent = 'No reconozco ese enlace.';
    return;
  }

  player?.destroy();
  loopStart = null;
  $('yt-status').textContent = 'Cargando…';

  // YT.Player reemplaza el elemento que recibe, así que se le da un hijo desechable.
  const host = $('yt-host');
  host.innerHTML = '';
  const mount = document.createElement('div');
  host.appendChild(mount);

  player = new YouTubePlayer(mount, {
    onError: (_code, message) => {
      $('yt-status').textContent = `⚠ ${message}`;
    },
    onTime: (seconds) => {
      const loop = player?.getLoop();
      $('yt-status').textContent =
        `${format(seconds)} / ${format(player?.getDuration() ?? 0)}` +
        `   ${player?.getPlaybackRate() ?? 1}×` +
        (loop ? `   bucle ${format(loop.start)}–${format(loop.end)}` : '');
    },
  });

  try {
    await player.load(videoId);
    $('yt-status').textContent = 'Listo.';
  } catch (error) {
    $('yt-status').textContent = `⚠ ${formatError(error)}`;
  }
}

/**
 * Marca los extremos del bucle con una sola tecla.
 *
 * La primera pulsación fija el principio, la segunda el final y arranca el bucle, la
 * tercera lo quita. Al transcribir se repite un fragmento decenas de veces, y tener que
 * apuntar dos tiempos a mano cada vez sería insufrible.
 */
function toggleLoop(): void {
  if (!player) return;

  if (player.getLoop()) {
    player.setLoop(null);
    loopStart = null;
    return;
  }

  if (loopStart === null) {
    loopStart = player.getCurrentTime();
    $('yt-status').textContent = `bucle desde ${format(loopStart)} — pulsa otra vez para cerrar`;
    return;
  }

  const end = player.getCurrentTime();
  if (end > loopStart) {
    player.setLoop({ start: loopStart, end });
  }
  loopStart = null;
}

function format(seconds: number): string {
  const minutes = Math.floor(seconds / 60);
  const rest = Math.floor(seconds % 60);
  return `${minutes}:${String(rest).padStart(2, '0')}`;
}

function formatError(error: unknown): string {
  if (typeof error === 'string') return error;
  if (error && typeof error === 'object') {
    const values = Object.values(error as Record<string, unknown>);
    if (values.length === 1 && typeof values[0] === 'string') return values[0];
    return JSON.stringify(error);
  }
  return String(error);
}

// ─────────────────────────────────────────────────────────── Arranque

async function main(): Promise<void> {
  if (!('__TAURI_INTERNALS__' in window)) {
    $('status').textContent = 'Abre la aplicación con `npm run tauri:dev`.';
    return;
  }

  // Con un panel abierto el teclado es del panel, no de la partitura. Se pregunta por
  // los paneles que haya, no por una lista escrita a mano que se olvida de actualizar.
  editor = new Editor({
    scoreHost: $('score'),
    gridHost: $('grid'),
    statusHost: $('status'),
    fretboardHost: $('fretboard'),
    isSuspended: () =>
      Array.from(document.querySelectorAll<HTMLElement>('.panel')).some((panel) => !panel.hidden),
    onToggleTricky: (bar) => void toggleTricky(bar),
    onPosition: (bar, beat) => {
      guideAt = { bar, beat };
      renderGuide();
      renderMap();
      renderPosition();
    },
    onSections: (found) => {
      sections = found;
      renderMap();
    },
    onPlaying: (playing) => {
      $('play').textContent = playing ? '❚❚' : '▶';
    },
    onMetronome: (on) => {
      $('metronome').setAttribute('aria-pressed', String(on));
    },
  });
  await editor.start('Sin título', 16, 90);
  const savedZoom = Number(localStorage.getItem(ZOOM_KEY));
  if (savedZoom && savedZoom !== DEFAULT_ZOOM) applyZoom(savedZoom);
  renderSpeeds();

  $('save').addEventListener('click', () => void save());
  $('mode').addEventListener('click', (event) => {
    const button = (event.target as HTMLElement).closest<HTMLElement>('[data-mode]');
    if (button?.dataset.mode) setMode(button.dataset.mode as Mode);
    releaseFocus();
  });
  // On press, not on click: the map is redrawn while the music plays, and a button replaced
  // between press and release never gets its click.
  $('map').addEventListener('pointerdown', (event) => {
    const block = (event.target as HTMLElement).closest<HTMLElement>('[data-bar]');
    if (block?.dataset.bar) editor.goToBar(Number(block.dataset.bar));
  });

  $('bar-prev').addEventListener('click', () => editor.goToBar(guideAt.bar - 1));
  $('bar-next').addEventListener('click', () => editor.goToBar(guideAt.bar + 1));
  $('play').addEventListener('click', () => editor.togglePlayback());
  $('step-mode').addEventListener('click', () => {
    guideStepMode = !guideStepMode;
    editor.setStepMode(guideStepMode);
    $('step-mode').setAttribute('aria-pressed', String(guideStepMode));
  });
  $('speeds').addEventListener('click', (event) => {
    const button = (event.target as HTMLElement).closest<HTMLElement>('[data-speed]');
    if (!button?.dataset.speed) return;
    guideSpeed = Number(button.dataset.speed);
    editor.setSpeed(guideSpeed);
    renderSpeeds();
  });
  $('metronome').addEventListener('click', () => editor.toggleMetronome());
  $('fingers').addEventListener('click', () => {
    fingeringsOn = !fingeringsOn;
    editor.setFingerings(fingeringsOn);
    $('fingers').setAttribute('aria-pressed', String(fingeringsOn));
  });
  $('zoom-out').addEventListener('click', () => applyZoom(zoom - ZOOM_STEP));
  $('zoom-in').addEventListener('click', () => applyZoom(zoom + ZOOM_STEP));
  $('zoom-reset').addEventListener('click', () => applyZoom(DEFAULT_ZOOM));
  document.addEventListener('keydown', (event) => {
    if (!event.metaKey && !event.ctrlKey) return;
    if (event.key === '+' || event.key === '=') applyZoom(zoom + ZOOM_STEP);
    else if (event.key === '-') applyZoom(zoom - ZOOM_STEP);
    else if (event.key === '0') applyZoom(DEFAULT_ZOOM);
    else return;
    event.preventDefault();
  });
  // A button that keeps the focus would be clicked again by the Intro or Space that follows.
  document.querySelector('.transport')?.addEventListener('click', releaseFocus);

  const library = $('library');
  const openLibrary = async (show: boolean) => {
    library.hidden = !show;
    if (!show) return;
    await refreshLibrary();
    $<HTMLInputElement>('library-search').focus();
    $<HTMLInputElement>('library-search').select();
  };

  $('library-open').addEventListener('click', () => void openLibrary(true));
  $('library-close').addEventListener('click', () => void openLibrary(false));
  library.addEventListener('click', (event) => {
    if (event.target === library) void openLibrary(false);
  });
  $('library-search').addEventListener('input', renderRepertoire);
  $('repertoire').addEventListener('click', (event) => {
    const button = (event.target as HTMLElement).closest<HTMLElement>('[data-slug]');
    if (button?.dataset.slug) void openSong(button.dataset.slug);
  });
  $('library-tags').addEventListener('change', () => void applyTags());
  $('status-dial').addEventListener('click', (event) => {
    const button = (event.target as HTMLElement).closest<HTMLElement>('[data-status]');
    if (button?.dataset.status) void setProgress({ status: button.dataset.status as Status });
  });
  $('practice-tempo').addEventListener('change', (event) => {
    void setProgress({ tempoBpm: Number((event.target as HTMLInputElement).value) || 0 });
  });
  $('practice-target').addEventListener('change', (event) => {
    void setProgress({ targetBpm: Number((event.target as HTMLInputElement).value) || 0 });
  });

  $('yt-load').addEventListener('click', () => void loadVideo());
  $('yt-play').addEventListener('click', () => player?.toggle());
  $('yt-rewind').addEventListener('click', () => player?.rewind(3));
  $('yt-slow').addEventListener('click', () => player?.setPlaybackRate(0.5));
  $('yt-075').addEventListener('click', () => player?.setPlaybackRate(0.75));
  $('yt-normal').addEventListener('click', () => player?.setPlaybackRate(1));
  $('yt-loop').addEventListener('click', toggleLoop);

  $('instrument').addEventListener('change', async (event) => {
    const program = Number((event.target as HTMLSelectElement).value);
    try {
      await invoke('session_set_instrument', { program });
      await editor.reload();
    } catch (error) {
      notify(`⚠ ${formatError(error)}`);
    }
  });
  $('soundfont').addEventListener('change', (event) => {
    void applySoundFont((event.target as HTMLSelectElement).value);
  });

  $('harder').addEventListener('click', () => void previewHarder());
  $('panel-keep').addEventListener('click', () => void keepHarder());
  $('panel-cancel').addEventListener('click', () => void discardHarder());
  $('panel-listen').addEventListener('click', () => editor.play());
  $('dial').addEventListener('click', (event) => {
    const button = (event.target as HTMLElement).closest('button');
    if (!button?.dataset.target) return;
    target = Number(button.dataset.target);
    for (const other of $('dial').querySelectorAll('button')) {
      other.setAttribute('aria-pressed', String(other === button));
    }
    void previewHarder();
  });

  const help = $('help');
  const toggleHelp = (show?: boolean) => {
    help.hidden = show === undefined ? !help.hidden : !show;
  };
  $('help-open').addEventListener('click', () => toggleHelp(true));
  $('help-close').addEventListener('click', () => toggleHelp(false));
  help.addEventListener('click', (event) => {
    // Pulsar fuera de la tarjeta cierra: es lo que espera cualquiera.
    if (event.target === help) toggleHelp(false);
  });

  // Atajos del reproductor y de ventana, que no chocan con la escritura de notas.
  window.addEventListener('keydown', (event) => {
    if (event.ctrlKey || event.metaKey) {
      if (event.key.toLowerCase() === 's') {
        event.preventDefault();
        void save();
      }
      if (event.key.toLowerCase() === 'o') {
        event.preventDefault();
        void openLibrary($('library').hidden);
      }
      if (event.key.toLowerCase() === 'p') {
        // El diálogo del sistema se lleva el teclado, así que esto tiene que ir antes de
        // que el navegador imprima por su cuenta: lo suyo sería la ventana entera.
        event.preventDefault();
        void printSheet();
      }
      return;
    }

    // La ayuda se abre con «?», pero un interrogante escrito en el título es un
    // interrogante y no un atajo.
    if (event.key === '?' && !isFormField(event.target)) {
      event.preventDefault();
      toggleHelp();
      return;
    }
    if (event.key === 'Escape') {
      toggleHelp(false);
      $('panel').hidden = true;
      library.hidden = true;
      // Salir de un campo devuelve el teclado a la partitura, que es donde se escribe.
      if (isFormField(event.target)) (event.target as HTMLElement).blur();
      return;
    }

    switch (event.key) {
      case 'F1':
        event.preventDefault();
        player?.toggle();
        break;
      case 'F2':
        event.preventDefault();
        player?.rewind(3);
        break;
      case 'F3':
        event.preventDefault();
        player?.setPlaybackRate(player.getPlaybackRate() === 1 ? 0.5 : 1);
        break;
      case 'F4':
        event.preventDefault();
        toggleLoop();
        break;
      default:
        break;
    }
  });

  await refreshLibrary();
  await refreshSoundFonts();
  await loadProgress();

  // Opens straight into a song: `VITE_OPEN_SONG=slug npm run tauri:dev`.
  const firstSong = import.meta.env.VITE_OPEN_SONG as string | undefined;
  if (firstSong) await openSong(firstSong);

  if (await invoke<boolean>('is_selftest')) {
    await runSelfTest(editor, (report) => invoke('save_diagnostics', { report }));
  }
}

void main();

// TEMP-DIAG: registro temporal del audio, se quita al terminar el diagnóstico
void (async () => {
  const alphaTab = await import('@coderline/alphatab');
  const lines: string[] = [];
  const stamp = () => new Date().toISOString().slice(11, 23);
  for (const level of ['debug', 'log', 'info', 'warn', 'error'] as const) {
    const original = console[level].bind(console);
    console[level] = (...args: unknown[]) => {
      lines.push(
        `${stamp()} ${level} ${args.map((a) => (a instanceof Error ? `${a.message} ${a.stack}` : String(a))).join(' ')}`.slice(
          0,
          400,
        ),
      );
      original(...args);
    };
  }
  window.addEventListener('error', (e) =>
    lines.push(`${stamp()} onerror ${e.message} ${e.filename}:${e.lineno}`),
  );
  window.addEventListener('unhandledrejection', (e) =>
    lines.push(`${stamp()} rejection ${String(e.reason)}`),
  );
  window.addEventListener('keydown', (e) => lines.push(`${stamp()} key ${e.key}`), true);
  alphaTab.Logger.logLevel = alphaTab.LogLevel.Debug;
  // Tras un rato en segundo plano macOS corta la salida de audio de la ventana: el contexto
  // dice "running" y el reloj avanza, pero no sale sonido, y suspender y reanudar no lo
  // recupera. Se mantiene viva la salida con un tono inaudible desde el primer gesto.
  let keepAlive = false;
  const startKeepAlive = () => {
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const p = (editor as any)?.api?.player;
    const ctx = (p?.output ?? p?._output ?? p?._instance?.output ?? p?.instance?.output)?.context as
      | AudioContext
      | undefined;
    if (!ctx || keepAlive) return;
    keepAlive = true;
    const oscillator = ctx.createOscillator();
    const gain = ctx.createGain();
    gain.gain.value = 0.0005;
    oscillator.frequency.value = 30;
    oscillator.connect(gain).connect(ctx.destination);
    oscillator.start();
    lines.push(`${stamp()} tono de mantenimiento encendido, ctx=${ctx.state}`);
  };
  window.addEventListener('keydown', startKeepAlive);
  window.addEventListener('click', startKeepAlive);
  setInterval(() => {
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const api = (editor as any)?.api;
    const p = api?.player;
    const out = p?.output ?? p?._output ?? p?._instance?.output ?? p?.instance?.output;
    const ctx = out?.context;
    lines.push(
      `${stamp()} estado player=${api?.playerState} tick=${api?.tickPosition} listo=${api?.isReadyForPlayback} vol=${api?.masterVolume} ` +
        `ctx=${ctx?.state} t=${ctx?.currentTime?.toFixed?.(2)} worklet=${Boolean(out?._worklet)} foco=${document.hasFocus()} visible=${document.visibilityState} ` +
        `claves=${p ? Object.keys(p).slice(0, 12).join(',') : '-'}`,
    );
    void invoke('save_diagnostics', { report: lines.slice(-400).join('\n') });
  }, 2000);
})();
