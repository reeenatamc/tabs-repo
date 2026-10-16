/**
 * Pruebas del tono de silencio que mantiene viva la salida de audio.
 *
 * Se comprueba el WAV byte a byte porque es lo único verificable sin navegador, y porque si
 * la cabecera está mal el elemento no suena, no se queja, y entonces el arreglo del fallo
 * 291892 de WebKit deja de funcionar sin que nada avise.
 */
import assert from 'node:assert/strict';
import { describe, it } from 'node:test';

import { type KeepAliveState, shouldStart, silentWav } from './keepalive';

/** Lee cuatro bytes como texto. */
const texto = (bytes: Uint8Array, desde: number): string =>
  String.fromCharCode(...bytes.slice(desde, desde + 4));

/** Lee un entero de 32 bits en little endian. */
const entero32 = (bytes: Uint8Array, desde: number): number =>
  new DataView(bytes.buffer, bytes.byteOffset).getUint32(desde, true);

/** Lee un entero de 16 bits en little endian. */
const entero16 = (bytes: Uint8Array, desde: number): number =>
  new DataView(bytes.buffer, bytes.byteOffset).getUint16(desde, true);

describe('el WAV de silencio', () => {
  it('lleva la cabecera que espera un reproductor', () => {
    const wav = silentWav(1, 8000);

    assert.equal(texto(wav, 0), 'RIFF');
    assert.equal(texto(wav, 8), 'WAVE');
    assert.equal(texto(wav, 12), 'fmt ');
    assert.equal(texto(wav, 36), 'data');
  });

  it('declara PCM mono de 16 bits', () => {
    const wav = silentWav(1, 8000);

    assert.equal(entero16(wav, 20), 1, 'PCM sin comprimir');
    assert.equal(entero16(wav, 22), 1, 'un canal');
    assert.equal(entero32(wav, 24), 8000, 'frecuencia de muestreo');
    assert.equal(entero16(wav, 34), 16, 'bits por muestra');
  });

  it('declara tamaños coherentes con lo que mide de verdad', () => {
    // Una cabecera que miente deja al reproductor leyendo basura o cortando el audio.
    const wav = silentWav(2, 8000);
    const muestras = 2 * 8000;

    assert.equal(wav.length, 44 + muestras * 2);
    assert.equal(entero32(wav, 4), wav.length - 8, 'tamaño RIFF');
    assert.equal(entero32(wav, 40), muestras * 2, 'tamaño del bloque de datos');
    assert.equal(entero32(wav, 28), 8000 * 2, 'bytes por segundo');
  });

  it('es silencio de verdad y no un elemento silenciado', () => {
    // Con `muted` WebKit puede descartar el elemento entero, que es justo lo que había que
    // evitar: entonces la sesión de audio del sistema se vuelve a dormir.
    const wav = silentWav(1, 8000);

    const muestras = wav.slice(44);
    assert.ok(
      muestras.every((byte) => byte === 0),
      'todas las muestras a cero',
    );
  });

  it('nunca sale vacío, aunque se pida una duración absurda', () => {
    const wav = silentWav(0, 8000);

    assert.ok(wav.length > 44, 'tiene al menos una muestra');
  });
});

describe('cuándo reintentar el silencio', () => {
  const estado = (cambios: Partial<KeepAliveState> = {}): KeepAliveState => ({
    running: false,
    hidden: false,
    ...cambios,
  });

  it('arranca si no está sonando y la ventana se ve', () => {
    assert.equal(shouldStart(estado()), true);
  });

  it('no hace nada si ya está sonando', () => {
    assert.equal(shouldStart(estado({ running: true })), false);
  });

  it('no lo intenta con la ventana oculta', () => {
    // Ahí el `play()` se rechaza y sólo ensucia la consola; se reintenta al volver.
    assert.equal(shouldStart(estado({ hidden: true })), false);
  });
});
