/**
 * Mantiene viva la salida de audio del sistema.
 *
 * WKWebView tumba la sesión de CoreAudio de la aplicación cuando lleva un rato inactiva.
 * Desde JavaScript no hay forma de enterarse: el `AudioContext` sigue diciendo `running` y
 * el reloj de alphaTab sigue avanzando, pero no sale sonido, y `resume()` no lo recupera
 * porque desde su punto de vista nunca se suspendió. Es el fallo 291892 de WebKit, y en el
 * hilo lo confirman en macOS y en iOS.
 *
 * Lo que sí sigue funcionando en ese estado es un `<audio>` normal. Teniendo uno sonando en
 * silencio, la sesión del sistema no se duerme nunca y el sintetizador sigue oyéndose.
 *
 * Hubo antes un parche parecido que entraba por `player.output.context`, un campo privado de
 * alphaTab. Esto no toca nada de alphaTab: es un elemento aparte, y si alphaTab renombra sus
 * campos internos esto sigue igual.
 *
 * Dos detalles que parecen cosméticos y no lo son:
 *
 * - El silencio es de verdad, muestras a cero, y el volumen va al máximo. Un elemento
 *   silenciado con `muted` no sirve: WebKit puede descartarlo por completo, que es justo lo
 *   que había que evitar.
 * - Arranca con el primer gesto de la persona. Las normas de reproducción automática
 *   rechazan un `play()` que no venga de una interacción, así que se reintenta en cada
 *   gesto hasta que entra.
 */

/** Cuánto dura el fragmento que se repite. Un segundo basta y ocupa 16 kB. */
const SECONDS = 1;

/** De muestreo bajo a propósito: sólo hay ceros, y así el búfer es pequeño. */
const SAMPLE_RATE = 8000;

/** Bytes de la cabecera de un WAV PCM de 16 bits. */
const HEADER_BYTES = 44;

/**
 * Un WAV mono de 16 bits lleno de silencio.
 *
 * Se construye a mano porque no hay forma de pedirle al navegador un archivo de audio sin
 * meterlo en el repositorio, y un `data:` haría falta permitirlo en la política de
 * contenidos. Así sale un blob, que ya está permitido.
 */
export function silentWav(seconds = SECONDS, sampleRate = SAMPLE_RATE): Uint8Array {
  const samples = Math.max(1, Math.round(seconds * sampleRate));
  const bytes = new Uint8Array(HEADER_BYTES + samples * 2);
  const view = new DataView(bytes.buffer);

  const ascii = (offset: number, text: string) => {
    for (let i = 0; i < text.length; i += 1) {
      view.setUint8(offset + i, text.charCodeAt(i));
    }
  };

  ascii(0, 'RIFF');
  view.setUint32(4, bytes.length - 8, true);
  ascii(8, 'WAVE');

  ascii(12, 'fmt ');
  view.setUint32(16, 16, true); // longitud del bloque de formato
  view.setUint16(20, 1, true); // PCM sin comprimir
  view.setUint16(22, 1, true); // un canal
  view.setUint32(24, sampleRate, true);
  view.setUint32(28, sampleRate * 2, true); // bytes por segundo
  view.setUint16(32, 2, true); // bytes por muestra
  view.setUint16(34, 16, true); // bits por muestra

  ascii(36, 'data');
  view.setUint32(40, samples * 2, true);

  // Las muestras se quedan a cero: eso es el silencio.
  return bytes;
}

/** Lo que hay que saber para decidir si toca reintentar. */
export interface KeepAliveState {
  /** Si el elemento está sonando ahora mismo. */
  readonly running: boolean;
  /** Si la ventana está oculta. */
  readonly hidden: boolean;
}

/**
 * Si toca intentar arrancar el silencio.
 *
 * No se reintenta con la ventana oculta: ahí el `play()` se rechaza y sólo ensucia la
 * consola. Se vuelve a intentar al volver, que es cuando puede entrar.
 */
export function shouldStart({ running, hidden }: KeepAliveState): boolean {
  return !running && !hidden;
}

/** Un `<audio>` en silencio que no se detiene mientras la aplicación esté abierta. */
export class AudioKeepAlive {
  private element: HTMLAudioElement | null = null;

  private url: string | null = null;

  /** Empieza a escuchar gestos y arranca en cuanto se pueda. */
  start(): void {
    if (this.element) {
      return;
    }

    const wav = silentWav();
    // `slice()` da un ArrayBuffer propio: el de `wav` podría ser más grande que sus bytes.
    this.url = URL.createObjectURL(new Blob([wav.slice().buffer], { type: 'audio/wav' }));

    const element = new Audio(this.url);
    element.loop = true;
    element.volume = 1;
    element.preload = 'auto';
    this.element = element;

    window.addEventListener('pointerdown', this.resume);
    window.addEventListener('keydown', this.resume);
    document.addEventListener('visibilitychange', this.resume);
    window.addEventListener('focus', this.resume);

    this.resume();
  }

  /** Lo deja todo como estaba. */
  stop(): void {
    window.removeEventListener('pointerdown', this.resume);
    window.removeEventListener('keydown', this.resume);
    document.removeEventListener('visibilitychange', this.resume);
    window.removeEventListener('focus', this.resume);

    this.element?.pause();
    this.element = null;

    if (this.url) {
      URL.revokeObjectURL(this.url);
      this.url = null;
    }
  }

  /** Reintenta la reproducción si hace falta y se puede. */
  private readonly resume = (): void => {
    const element = this.element;
    if (!element) {
      return;
    }
    if (!shouldStart({ running: !element.paused, hidden: document.hidden })) {
      return;
    }
    // Si las normas de reproducción automática lo rechazan, entrará en el próximo gesto.
    void element.play().catch(() => undefined);
  };
}
