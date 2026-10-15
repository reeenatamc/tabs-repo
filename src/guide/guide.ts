/**
 * Practice guide: the panel that explains the bar under the cursor.
 *
 * The score says which notes to play. The guide says how: where the left hand goes, which
 * notes carry the melody, when in the bar each one lands and what is sung over it. It follows the
 * cursor, so it also follows the music while the score is playing.
 *
 * Everything here returns HTML instead of touching the DOM, so it can be tested by reading
 * the result, without a browser.
 */

export interface GuideNote {
  string: number;
  fret: number;
  /** Left-hand finger: I, M, A or Ñ. Empty for open strings and harmonics. */
  finger: string;
  melody: boolean;
  harmonic: boolean;
  vibrato: boolean;
}

export interface GuideBeat {
  /** Where the beat starts inside the bar, in sixteenths. */
  slot: number;
  notes: GuideNote[];
}

export interface GuideBar {
  step: number;
  section: string;
  mood: string;
  chord: string;
  /** First words of the line sung over this bar and its pair. */
  cue: string;
  tip: string;
  /** Tempo the bar slows down to, when it does. */
  slower: number | null;
  beats: GuideBeat[];
}

export interface Guide {
  tempo: number;
  capo: number;
  /**
   * Pulsos que tiene un compás: 4 en 4/4, 3 en 3/4, 2 en 6/8 contado a dos.
   *
   * Va en la guía y no se adivina porque el archivo lo escribe una persona y es ella la
   * que sabe cómo cuenta la pieza. Si falta, se asume 4/4, que es lo que había antes.
   */
  pulses?: number;
  bars: GuideBar[];
}

/** Practice speeds offered, as a fraction of the song tempo. */
export const SPEEDS = [0.4, 0.5, 0.6, 0.8, 1] as const;

const SPEED_NAMES = ['muy lento', 'más lento', 'lento', 'medio', 'normal'];
/** Pulsos por compás cuando la guía no lo dice, y las semicorcheas que entran en cada uno. */
const DEFAULT_PULSES = 4;
const SLOTS_PER_PULSE = 4;
const STRING_COUNT = 6;
/** The hand drawing is drawn small and shown larger, so the finger names stay readable. */
const HAND_SCALE = 1.35;
/** Fewer rows than this and the drawing stops looking like a neck. */
const MIN_ROWS = 4;

function escapeHtml(text: string): string {
  return text.replace(
    /[&<>"']/g,
    (char) =>
      ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[char] ?? char,
  );
}

/**
 * Frets the hand drawing has to show for a bar.
 *
 * Harmonics are left out when the bar also has fretted notes far away from them: the hand
 * is where the fingers press, and stretching the drawing to fret 12 would hide that.
 */
export function fretWindow(bar: GuideBar): { low: number; high: number } {
  const notes = bar.beats.flatMap((beat) => beat.notes).filter((note) => note.fret > 0);
  const pressed = notes.filter((note) => !note.harmonic);
  const frets = (pressed.length > 0 ? pressed : notes).map((note) => note.fret);
  if (frets.length === 0) return { low: 1, high: MIN_ROWS };

  let low = Math.min(...frets);
  if (low <= 2) low = 1;
  const high = Math.max(...frets, low + MIN_ROWS - 1);
  return { low, high };
}

/** The neck seen from the front: string 6 on the left, string 1 on the right. */
export function handSvg(bar: GuideBar, activeBeat: number): string {
  const { low, high } = fretWindow(bar);
  const rows = high - low + 1;
  const gap = 26;
  const row = 30;
  const left = 38;
  const top = 24;
  const width = left + gap * (STRING_COUNT - 1) + 18;
  const height = top + rows * row + 8;
  const x = (string: number) => left + (STRING_COUNT - string) * gap;
  const y = (fret: number) => top + (fret - low) * row + row / 2;
  const parts: string[] = [];

  for (let string = 1; string <= STRING_COUNT; string += 1) {
    parts.push(
      `<line class="neck-line" x1="${x(string)}" y1="${top}" x2="${x(string)}" y2="${top + rows * row}"/>`,
    );
  }
  for (let index = 0; index <= rows; index += 1) {
    const nut = index === 0 && low === 1 ? ' nut' : '';
    parts.push(
      `<line class="neck-line${nut}" x1="${x(6)}" y1="${top + index * row}" x2="${x(1)}" y2="${top + index * row}"/>`,
    );
  }
  for (let fret = low; fret <= high; fret += 1) {
    parts.push(`<text class="fret-number" x="${left - 16}" y="${y(fret) + 4}">${fret}</text>`);
  }

  const active = new Set<string>();
  for (const note of bar.beats[activeBeat]?.notes ?? []) active.add(`${note.string}:${note.fret}`);

  // One mark per place on the neck, even when the bar plays it several times.
  const places = new Map<string, GuideNote>();
  for (const note of bar.beats.flatMap((beat) => beat.notes)) {
    const key = `${note.string}:${note.fret}`;
    const seen = places.get(key);
    places.set(key, {
      ...note,
      finger: note.finger || seen?.finger || '',
      melody: note.melody || (seen?.melody ?? false),
    });
  }

  // Barre: the index finger on several strings of the same fret.
  const barres = new Map<number, number[]>();
  for (const note of places.values()) {
    if (note.finger !== 'I' || note.harmonic) continue;
    barres.set(note.fret, [...(barres.get(note.fret) ?? []), note.string]);
  }
  for (const [fret, strings] of barres) {
    if (strings.length < 2 || fret < low || fret > high) continue;
    parts.push(
      `<line class="barre" x1="${x(Math.max(...strings))}" y1="${y(fret)}" x2="${x(Math.min(...strings))}" y2="${y(fret)}"/>`,
    );
  }

  for (const [key, note] of places) {
    const classes = [note.melody ? 'melody' : 'backing'];
    if (active.has(key)) classes.push('now');
    const cx = x(note.string);

    if (note.fret === 0) {
      parts.push(`<circle class="open ${classes.join(' ')}" cx="${cx}" cy="${top - 11}" r="5.5"/>`);
      continue;
    }
    if (note.fret < low || note.fret > high) continue;
    const cy = y(note.fret);
    if (note.harmonic) {
      parts.push(
        `<path class="harmonic ${classes.join(' ')}" d="M${cx} ${cy - 10}L${cx + 10} ${cy}L${cx} ${cy + 10}L${cx - 10} ${cy}Z"/>`,
      );
      continue;
    }
    parts.push(
      `<circle class="finger ${classes.join(' ')}" cx="${cx}" cy="${cy}" r="11"/>` +
        `<text class="finger-name" x="${cx}" y="${cy + 4}">${escapeHtml(note.finger)}</text>`,
    );
  }

  return (
    `<svg class="hand" viewBox="0 0 ${width} ${height}" width="${width * HAND_SCALE}" height="${height * HAND_SCALE}"` +
    ` role="img" aria-label="posición de la mano izquierda">${parts.join('')}</svg>`
  );
}

/**
 * When to play: one box per beat of the bar, each with four sixteenths.
 *
 * A dot is a note, big when it carries the melody, with the string number under it. The box
 * and the dot that sound now are marked.
 *
 * Los pulsos salen de la guía, no de un 4 fijo: un compás de 3/4 salía con una caja de
 * sobra y uno de 6/8 salía mal del todo. Y si alguna nota cae más allá de lo que cabría en
 * esos pulsos, se añaden cajas hasta cubrirla; antes el bucle no llegaba y la nota
 * simplemente no se dibujaba, sin que nada avisara.
 */
export function rhythmHtml(bar: GuideBar, activeBeat: number, pulses = DEFAULT_PULSES): string {
  const bySlot = new Map(bar.beats.map((beat) => [beat.slot, beat.notes]));
  const now = bar.beats[activeBeat]?.slot ?? -1;
  const boxes: string[] = [];

  const highest = bar.beats.reduce((top, beat) => Math.max(top, beat.slot), -1);
  const needed = Math.ceil((highest + 1) / SLOTS_PER_PULSE);
  const total = Math.max(1, pulses, needed);

  for (let pulse = 0; pulse < total; pulse += 1) {
    const slots: string[] = [];
    for (let k = 0; k < SLOTS_PER_PULSE; k += 1) {
      const slot = pulse * SLOTS_PER_PULSE + k;
      const notes = bySlot.get(slot);
      const kind = notes ? (notes.some((n) => n.melody) ? 'melody' : 'backing') : 'none';
      const strings = (notes ?? [])
        .map((n) => n.string)
        .sort((a, b) => a - b)
        .join('<br>');
      slots.push(
        `<span class="slot${slot === now ? ' now' : ''}"><i class="dot ${kind}"></i>` +
          `<small>${strings}</small></span>`,
      );
    }
    const here = now >= pulse * SLOTS_PER_PULSE && now < (pulse + 1) * SLOTS_PER_PULSE;
    boxes.push(
      `<div class="beat-box${here ? ' now' : ''}"><b>${pulse + 1}</b>` +
        `<div class="slots">${slots.join('')}</div></div>`,
    );
  }

  return (
    '<div class="guide-rhythm"><h3>Cuándo tocar</h3>' +
    `<div class="beat-boxes">${boxes.join('')}</div>` +
    '<p>Cada caja es un golpe del pie: 1, 2, 3, 4. Cada bolita es una nota, de izquierda a derecha.' +
    ' Las azules grandes son la melodía. El número de abajo es la cuerda que pulsas.</p></div>'
  );
}

/** The speed buttons of the practice bar, labelled with the tempo each one gives. */
export function speedsHtml(tempo: number, speed: number): string {
  return SPEEDS.map((ratio, index) => {
    const on = Math.abs(ratio - speed) < 0.01;
    return (
      `<button type="button" data-speed="${ratio}" aria-pressed="${on}">` +
      `${Math.round(tempo * ratio)}<small>${SPEED_NAMES[index]}</small></button>`
    );
  }).join('');
}

/** A named stretch of the song, in bars: `start` is the first one, `end` is past the last. */
export interface MapSection {
  label: string;
  start: number;
  end: number;
}

/** Which color a section gets on the map, from its name. */
export function sectionKind(label: string): 'verse' | 'chorus' | 'bridge' | 'plain' {
  if (label.startsWith('Estrofa')) return 'verse';
  if (label.startsWith('Coro')) return 'chorus';
  if (label === 'Puente') return 'bridge';
  return 'plain';
}

/**
 * The strip of sections under the top bar. Each block is as wide as the section is long,
 * and the one the cursor is in shows how far along it is.
 */
export function mapHtml(sections: MapSection[], currentBar: number): string {
  return sections
    .map((section) => {
      const here = currentBar >= section.start && currentBar < section.end;
      const length = section.end - section.start;
      const done = here ? ((currentBar - section.start + 1) / length) * 100 : 0;
      return (
        `<button type="button" class="${sectionKind(section.label)}${here ? ' here' : ''}"` +
        ` style="flex-grow:${length}" data-bar="${section.start}">` +
        `${escapeHtml(section.label)}<small>${section.start + 1} a ${section.end}</small>` +
        `${here ? `<i style="width:${done}%"></i>` : ''}</button>`
      );
    })
    .join('');
}

/** The whole panel for one bar. */
export function guideHtml(guide: Guide, barIndex: number, beatIndex: number): string {
  const bar = guide.bars[barIndex];
  if (!bar) return '<p class="guide-tip">Este compás no tiene guía.</p>';

  const mood = bar.slower ? `${bar.mood}, frena a ${bar.slower}` : bar.mood;
  const cue = bar.cue
    ? `<p class="guide-cue"><span>Aquí se canta</span>${escapeHtml(bar.cue)}</p>`
    : '<p class="guide-cue"><span>Sin letra</span></p>';

  return (
    `<div class="guide-head"><span class="guide-step">Paso ${bar.step}</span>` +
    `<span class="guide-where">${escapeHtml(bar.section)}</span>` +
    `<span class="guide-mood${bar.mood.includes('fuerte') ? ' loud' : ''}">${escapeHtml(mood)}</span></div>` +
    cue +
    `<div class="guide-hand">${handSvg(bar, beatIndex)}<div><p class="guide-chord">${escapeHtml(bar.chord)}</p>` +
    '<ul class="guide-legend"><li><b class="melody"></b>melodía</li>' +
    '<li><b class="backing"></b>acompañamiento</li></ul></div></div>' +
    `<p class="guide-tip">${escapeHtml(bar.tip)}</p>` +
    rhythmHtml(bar, beatIndex, guide.pulses)
  );
}

/**
 * Comprueba que un JSON suelto sea de verdad una guía.
 *
 * Las guías entran por `import.meta.glob`, que las tipa como `Guide` sin comprobar nada:
 * es una promesa al compilador, no una verificación. Un archivo con un campo mal escrito
 * pasaba y el panel pintaba `undefined` en medio del tutorial en vez de decir que la guía
 * está mal. Se valida sólo lo que se lee al pintar; lo que falte y tenga valor razonable
 * por defecto se rellena.
 */
export function parseGuide(raw: unknown): Guide | null {
  if (typeof raw !== 'object' || raw === null) return null;
  const guide = raw as Record<string, unknown>;
  if (!Array.isArray(guide.bars)) return null;

  const bars: GuideBar[] = [];
  for (const entry of guide.bars) {
    if (typeof entry !== 'object' || entry === null) return null;
    const bar = entry as Record<string, unknown>;
    if (!Array.isArray(bar.beats)) return null;

    const beats: GuideBeat[] = [];
    for (const item of bar.beats) {
      if (typeof item !== 'object' || item === null) return null;
      const beat = item as Record<string, unknown>;
      if (typeof beat.slot !== 'number' || !Array.isArray(beat.notes)) return null;

      const notes: GuideNote[] = [];
      for (const found of beat.notes) {
        if (typeof found !== 'object' || found === null) return null;
        const note = found as Record<string, unknown>;
        if (typeof note.string !== 'number' || typeof note.fret !== 'number') return null;
        notes.push({
          string: note.string,
          fret: note.fret,
          finger: typeof note.finger === 'string' ? note.finger : '',
          melody: note.melody === true,
          harmonic: note.harmonic === true,
          vibrato: note.vibrato === true,
        });
      }
      beats.push({ slot: beat.slot, notes });
    }

    bars.push({
      step: typeof bar.step === 'number' ? bar.step : bars.length + 1,
      section: typeof bar.section === 'string' ? bar.section : '',
      mood: typeof bar.mood === 'string' ? bar.mood : '',
      chord: typeof bar.chord === 'string' ? bar.chord : '',
      cue: typeof bar.cue === 'string' ? bar.cue : '',
      tip: typeof bar.tip === 'string' ? bar.tip : '',
      slower: typeof bar.slower === 'number' ? bar.slower : null,
      beats,
    });
  }

  return {
    tempo: typeof guide.tempo === 'number' ? guide.tempo : 0,
    capo: typeof guide.capo === 'number' ? guide.capo : 0,
    pulses: typeof guide.pulses === 'number' ? guide.pulses : undefined,
    bars,
  };
}
