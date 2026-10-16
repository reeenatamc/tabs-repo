# Bibliotecas de terceros

kitara se distribuye con estas obras, que conservan su propia licencia. Ninguna
obliga a liberar el código de kitara; las condiciones de cada una se respetan
tal cual.

## alphaTab — MPL-2.0

Renderizado de partituras, sintetizador e impresión.
Copyright © Daniel Kuschny y colaboradores.
https://alphatab.net

La MPL-2.0 obliga a publicar los cambios hechos **dentro de los archivos de
alphaTab**. El código de kitara es trabajo aparte y no queda afectado. Si algún
día se parchea alphaTab, ese parche se publica.

## Sonivox GM Soundfont — Apache-2.0

Banco de sonidos del sintetizador.
Copyright © 2004-2006 Sonic Network Inc.

## Bravura — SIL Open Font License 1.1

Tipografía de notación musical.
Copyright © 2015 Steinberg Media Technologies GmbH, con nombre reservado
«Bravura».

La OFL permite incluirla en un programa; lo que restringe es distribuir la
tipografía por separado.

## Tauri, Rust y el resto de dependencias

Licencias MIT y Apache-2.0. El detalle exacto, versión a versión, sale de:

```bash
cd src-tauri && cargo tree --format '{p} {l}'
npm ls --all
```
