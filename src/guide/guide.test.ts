/**
 * Tests for the practice guide. Pure functions, run with `node --test`.
 */
import assert from 'node:assert/strict';
import { describe, it } from 'node:test';

import {
  fretWindow,
  type Guide,
  type GuideBar,
  type GuideNote,
  guideHtml,
  handSvg,
  mapHtml,
  rhythmHtml,
  sectionKind,
  speedsHtml,
} from './guide';

function note(string: number, fret: number, extra: Partial<GuideNote> = {}): GuideNote {
  return { string, fret, finger: '', melody: false, harmonic: false, vibrato: false, ...extra };
}

function bar(beats: GuideBar['beats'], extra: Partial<GuideBar> = {}): GuideBar {
  return {
    step: 1,
    section: 'Coro 1',
    mood: 'fuerte',
    chord: 'Do',
    cue: '',
    tip: 'Cejilla en el traste 8.',
    slower: null,
    beats,
    ...extra,
  };
}

describe('guide', () => {
  it('shows at least four frets, starting where the hand is', () => {
    const high = bar([
      { slot: 0, notes: [note(1, 8, { finger: 'I' }), note(3, 11, { finger: 'Ñ' })] },
    ]);
    assert.deepEqual(fretWindow(high), { low: 8, high: 11 });

    const low = bar([{ slot: 0, notes: [note(4, 2, { finger: 'M' }), note(6, 0)] }]);
    assert.deepEqual(fretWindow(low), { low: 1, high: 4 });
  });

  it('keeps the window on the pressed notes when the bar ends in harmonics', () => {
    const ending = bar([
      { slot: 0, notes: [note(5, 2, { finger: 'I' })] },
      { slot: 12, notes: [note(1, 12, { harmonic: true })] },
    ]);
    assert.deepEqual(fretWindow(ending), { low: 1, high: 4 });
  });

  it('draws a barre when the index finger holds several strings', () => {
    const barred = bar([
      { slot: 0, notes: [note(1, 8, { finger: 'I', melody: true }), note(6, 8, { finger: 'I' })] },
    ]);
    const svg = handSvg(barred, 0);
    assert.match(svg, /class="barre"/);
    assert.match(svg, /class="finger melody now"/);
  });

  it('puts one dot per note in the box of its beat, with the string under it', () => {
    const mixed = bar([
      { slot: 0, notes: [note(1, 0, { melody: true }), note(5, 0)] },
      { slot: 6, notes: [note(3, 2, { finger: 'A' })] },
      { slot: 15, notes: [note(2, 1, { melody: true })] },
    ]);
    const html = rhythmHtml(mixed, 1);
    assert.match(html, /Cuándo tocar/);
    assert.equal(html.match(/class="beat-box( now)?"/g)?.length, 4);
    assert.equal(html.match(/class="slot( now)?"/g)?.length, 16);
    assert.equal(html.match(/class="dot melody"/g)?.length, 2);
    assert.equal(html.match(/class="dot backing"/g)?.length, 1);
    assert.equal(html.match(/class="dot none"/g)?.length, 13);
    // Both strings of a chord are listed, lowest number first.
    assert.match(html, /<small>1<br>5<\/small>/);
  });

  it('marks the box and the dot that sound now', () => {
    const playing = bar([
      { slot: 0, notes: [note(6, 0)] },
      { slot: 6, notes: [note(3, 2, { finger: 'A' })] },
    ]);
    const html = rhythmHtml(playing, 1);
    assert.equal(html.match(/class="beat-box now"><b>2<\/b>/g)?.length, 1);
    assert.equal(html.match(/class="beat-box now"/g)?.length, 1);
    assert.equal(html.match(/class="slot now"/g)?.length, 1);
    assert.match(html, /class="slot now"><i class="dot backing"><\/i><small>3<\/small>/);
  });

  it('marks nothing as sounding when the bar has no such beat', () => {
    const html = rhythmHtml(bar([{ slot: 0, notes: [note(6, 0)] }]), 5);
    assert.doesNotMatch(html, /now/);
  });

  it('has no speed buttons in the panel, they live in the practice bar', () => {
    const guide: Guide = { tempo: 100, capo: 2, bars: [bar([{ slot: 0, notes: [note(6, 0)] }])] };
    const html = guideHtml(guide, 0, 0);
    assert.match(html, /Cuándo tocar/);
    assert.doesNotMatch(html, /data-speed|Paso a paso/);
    assert.doesNotMatch(html, /guide-count/);
  });

  it('says so when the bar has no guide', () => {
    const guide: Guide = { tempo: 100, capo: 2, bars: [] };
    assert.match(guideHtml(guide, 3, 0), /no tiene guía/);
  });

  it('labels the speeds with the tempo they give', () => {
    const html = speedsHtml(100, 0.6);
    assert.match(html, /data-speed="0.6" aria-pressed="true">60<small>lento/);
    assert.match(html, /data-speed="1" aria-pressed="false">100<small>normal/);
    assert.equal(html.match(/data-speed/g)?.length, 5);
  });

  it('sizes the map blocks by bars and marks the section the cursor is in', () => {
    const sections = [
      { label: 'Intro', start: 0, end: 4 },
      { label: 'Estrofa 1', start: 4, end: 12 },
      { label: 'Coro 1', start: 12, end: 20 },
    ];
    const html = mapHtml(sections, 6);
    assert.match(html, /style="flex-grow:4" data-bar="0"/);
    assert.match(
      html,
      /class="verse here" style="flex-grow:8" data-bar="4">Estrofa 1<small>5 a 12<\/small><i style="width:37.5%">/,
    );
    assert.match(html, /class="chorus" style="flex-grow:8" data-bar="12">/);
    assert.equal(html.match(/class="[a-z ]*here/g)?.length, 1);
    assert.equal(sectionKind('Puente'), 'bridge');
    assert.equal(sectionKind('Final'), 'plain');
  });
});
