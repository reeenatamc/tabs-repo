/**
 * Pruebas de las decisiones del reproductor.
 *
 * Son funciones puras a propósito: cada una es una regla que antes vivía dentro de una
 * condición de `editor.ts` y no se podía comprobar sin navegador.
 */
import assert from 'node:assert/strict';
import { describe, it } from 'node:test';

import {
  initialPlayback,
  type PlaybackState,
  shouldFollowBeat,
  shouldFollowClick,
  shouldSeekScore,
  stepAction,
} from './playback';

/** Un estado con lo que se quiera cambiar encima del inicial. */
const estado = (cambios: Partial<PlaybackState> = {}): PlaybackState => ({
  ...initialPlayback(),
  ...cambios,
});

const tecla = (key: string, mods: Record<string, boolean> = {}) =>
  ({
    key,
    ctrlKey: false,
    metaKey: false,
    altKey: false,
    shiftKey: false,
    ...mods,
  }) as KeyboardEvent;

describe('seguir lo que suena', () => {
  it('sonando, el cursor va al pulso que suena', () => {
    assert.equal(shouldFollowBeat(estado({ playing: true }), 3), true);
  });

  it('escuchando una propuesta no se sigue', () => {
    // Sus compases no se corresponden con los de la rejilla.
    assert.equal(shouldFollowBeat(estado({ playing: true, previewing: true }), 3), false);
  });

  it('parado, el compás al que se movió a mano no arrastra el cursor', () => {
    // Mover el cursor de la partitura también avisa de un pulso, y seguirlo devolvía el
    // cursor de edición al principio del compás en el que ya estaba.
    assert.equal(shouldFollowBeat(estado({ seekedBar: 5 }), 5), false);
    assert.equal(shouldFollowBeat(estado({ seekedBar: 5 }), 6), true);
  });

  it('con bucle sólo se siguen los pulsos del compás que se repite', () => {
    // Justo después de mover el bucle todavía llegan pulsos del compás anterior.
    const conBucle = estado({ playing: true, loopBar: 8 });
    assert.equal(shouldFollowBeat(conBucle, 8), true);
    assert.equal(shouldFollowBeat(conBucle, 7), false);
  });
});

describe('mover el cursor de la partitura', () => {
  it('parado se mueve al compás del cursor', () => {
    assert.equal(shouldSeekScore(estado(), 4, true), true);
  });

  it('no se mueve si el sonido todavía no está listo', () => {
    assert.equal(shouldSeekScore(estado(), 4, false), false);
  });

  it('no se repite si ya está en ese compás', () => {
    assert.equal(shouldSeekScore(estado({ seekedBar: 4 }), 4, true), false);
  });

  it('sonando, con bucle o con una propuesta, manda alphaTab', () => {
    assert.equal(shouldSeekScore(estado({ playing: true }), 4, true), false);
    assert.equal(shouldSeekScore(estado({ loopBar: 2 }), 4, true), false);
    assert.equal(shouldSeekScore(estado({ previewing: true }), 4, true), false);
  });
});

describe('clic en la partitura', () => {
  it('parado lleva el cursor a ese compás', () => {
    assert.equal(shouldFollowClick(estado()), true);
  });

  it('con la música suelta no se le quita el sitio a alphaTab', () => {
    assert.equal(shouldFollowClick(estado({ playing: true })), false);
  });

  it('con bucle o paso a paso el compás lo elige la persona', () => {
    assert.equal(shouldFollowClick(estado({ playing: true, stepMode: true })), true);
    assert.equal(shouldFollowClick(estado({ playing: true, loopBar: 3 })), true);
  });
});

describe('teclas del paso a paso', () => {
  it('apagado no se queda ninguna tecla', () => {
    assert.equal(stepAction(estado(), tecla('ArrowRight')), null);
  });

  it('encendido, las flechas cambian de compás y Intro suena', () => {
    const paso = estado({ stepMode: true });
    assert.equal(stepAction(paso, tecla('ArrowRight')), 'next');
    assert.equal(stepAction(paso, tecla('ArrowLeft')), 'previous');
    assert.equal(stepAction(paso, tecla('Enter')), 'toggle');
  });

  it('con modificadores son atajos de otro', () => {
    // Robarlas rompía cosas como deshacer o repetir el compás.
    const paso = estado({ stepMode: true });
    assert.equal(stepAction(paso, tecla('ArrowRight', { ctrlKey: true })), null);
    assert.equal(stepAction(paso, tecla('ArrowRight', { metaKey: true })), null);
    assert.equal(stepAction(paso, tecla('ArrowRight', { altKey: true })), null);
    assert.equal(stepAction(paso, tecla('Enter', { shiftKey: true })), null);
  });

  it('las demás teclas siguen su camino', () => {
    assert.equal(stepAction(estado({ stepMode: true }), tecla('h')), null);
  });
});
