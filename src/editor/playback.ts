/**
 * Las decisiones del reproductor, separadas de alphaTab y del DOM.
 *
 * El editor maneja a la vez tres cosas que se pisan: la reproducción normal, el bucle de
 * un compás y el paso a paso. Las reglas de cuál manda estaban repartidas en condiciones
 * sueltas dentro de `editor.ts` —«si suena y no es paso a paso y no hay bucle, no sigas»—
 * y no había forma de probarlas sin un navegador y una partitura cargada. Ahí es donde
 * salen los fallos de «le doy al play en paso a paso con bucle puesto y el cursor se va».
 *
 * Aquí son funciones puras: se les da el estado y contestan. Se pueden probar leyendo el
 * resultado, sin alphaTab.
 */

/** Qué está haciendo el reproductor ahora mismo. */
export interface PlaybackState {
  /** Si la partitura está sonando. */
  playing: boolean;
  /** Si lo que suena es un arreglo propuesto y no la partitura de la sesión. */
  previewing: boolean;
  /** Paso a paso: el compás del cursor se repite hasta que las flechas digan otra cosa. */
  stepMode: boolean;
  /** Compás que se repite en bucle, o `null` si no hay bucle. */
  loopBar: number | null;
  /** Compás al que se movió el cursor de la partitura a mano, o `null` si manda la música. */
  seekedBar: number | null;
}

/** El estado con el que arranca el editor. */
export function initialPlayback(): PlaybackState {
  return {
    playing: false,
    previewing: false,
    stepMode: false,
    loopBar: null,
    seekedBar: null,
  };
}

/**
 * Si un pulso que ha sonado debe llevarse el cursor de edición.
 *
 * Tres motivos para no seguirlo, y cada uno costó un fallo:
 *
 * 1. Escuchando un arreglo propuesto, la partitura que suena no es la de la sesión: sus
 *    compases no se corresponden con la rejilla.
 * 2. Mover el cursor de la partitura a mano también avisa de un pulso. Seguirlo arrastraba
 *    el cursor de edición al principio del compás en el que ya estaba.
 * 3. Justo después de mover el bucle todavía llegan pulsos del compás que acaba de dejar.
 */
export function shouldFollowBeat(state: PlaybackState, bar: number): boolean {
  if (state.previewing) return false;
  if (!state.playing && bar === state.seekedBar) return false;
  if (state.loopBar !== null && bar !== state.loopBar) return false;
  return true;
}

/**
 * Si hay que mover el cursor de la partitura al compás del cursor de edición.
 *
 * Con la música parada, la partitura se quedaba donde la dejó el reproductor, así que
 * recorrer los compases con el teclado no decía nada en la página. Sonando no se toca,
 * porque entonces manda alphaTab.
 */
export function shouldSeekScore(
  state: PlaybackState,
  cursorBar: number,
  readyForPlayback: boolean,
): boolean {
  if (state.playing || state.previewing || state.loopBar !== null) return false;
  if (state.seekedBar === cursorBar) return false;
  return readyForPlayback;
}

/**
 * Si un clic en la partitura debe llevar el cursor a ese compás.
 *
 * Mientras la música va suelta, alphaTab se mueve por su cuenta y el cursor sigue al pulso
 * que suena; mandarlo a otro sitio sería pelearse con él. Con bucle o paso a paso sí, que
 * ahí el compás lo elige la persona.
 */
export function shouldFollowClick(state: PlaybackState): boolean {
  return !(state.playing && !state.stepMode && state.loopBar === null);
}

/** Lo que el paso a paso hace con una tecla. */
export type StepAction = 'next' | 'previous' | 'toggle';

/**
 * Qué hace el paso a paso con una tecla, o `null` si no es suya.
 *
 * Sólo se queda las teclas desnudas: con Ctrl, Cmd, Alt o Mayúsculas de por medio son
 * atajos de otro, y robarlas rompía cosas como deshacer.
 */
export function stepAction(
  state: PlaybackState,
  event: Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'metaKey' | 'altKey' | 'shiftKey'>,
): StepAction | null {
  if (!state.stepMode) return null;
  if (event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return null;

  switch (event.key) {
    case 'ArrowRight':
      return 'next';
    case 'ArrowLeft':
      return 'previous';
    case 'Enter':
      return 'toggle';
    default:
      return null;
  }
}
