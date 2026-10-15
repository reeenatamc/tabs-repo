# Maquetas

Exploraciones de interfaz en HTML suelto, fuera de la aplicación. Sirven para
decidir una pantalla antes de tocar `src/`, no son parte del producto.

- `home-arco.html` — el HOME: el logo manuscrito arriba y las piezas colgadas de
  un arco debajo, inclinadas con la tangente de la curva. Se recorre con el
  ratón, la rueda o las flechas, y con Intro el arco se cierra en baraja. Cada
  tarjeta es la miniatura de su tablatura, con la franja de secciones arriba y
  el porcentaje de velocidad abajo.

  El arco **da la vuelta**: es un anillo, así que siempre hay piezas a los dos
  lados de la cima. Sin eso todas caían al mismo lado y se veía cojo.

  La curva es una **parábola, no una circunferencia**. Con un círculo, abrir la
  curva a lo ancho la aplana también a lo alto, y no se puede tener a la vez
  tarjetas muy separadas y una caída pronunciada. Los tres mandos están juntos
  al principio del script y van en proporción a la ventana:

  | mando   | qué hace                                  |
  |---------|-------------------------------------------|
  | `AIRE`  | separación entre tarjetas ÷ ancho         |
  | `CAIDA` | cuánto se hunden las de los bordes ÷ alto |
  | `MEDIA` | a qué distancia se mide esa caída ÷ ancho |

  La inclinación no es un cuarto mando: sale sola de la tangente de la curva.

  Arriba a la derecha, con el ratón encima, está el par Blanco / Marino.

  El logo va centrado en el hueco entre el borde de arriba y la cima del arco,
  con `top: calc(25% - var(--cima) / 2)` y `translateY(-50%)`: `--cima` es la
  media altura de la tarjeta del centro ya aumentada, así que si cambia el
  tamaño de las tarjetas el logo se recoloca solo.

## Cómo verlas

Los módulos de JavaScript no cargan con `file://`, hay que servirlas:

```bash
cd docs/mockups && python3 -m http.server 4321
# http://localhost:4321/home-arco.html
```

## Dependencias locales

`vendor/` no está en git (son 1,6 MB regenerables). Antes de abrir las maquetas:

```bash
mkdir -p docs/mockups/vendor && cd docs/mockups/vendor
curl -LO https://rsms.me/inter/font-files/InterVariable.woff2
curl -L -o three.module.js https://unpkg.com/three@0.169.0/build/three.module.js
```

Y la manuscrita del logo. Es **Arizonia**, de Google Fonts, con licencia OFL,
que permite vender la aplicación:

```bash
cd docs/mockups/vendor
UA="Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 Chrome/120.0"
url=$(curl -sfA "$UA" "https://fonts.googleapis.com/css2?family=Arizonia&display=swap" \
      | grep -o 'https://[^)]*\.woff2' | tail -1)
curl -sfL -o Arizonia.woff2 "$url"
```

El `tail -1` no es casual: la hoja de Google trae varios `@font-face`, uno por
subconjunto de caracteres, y el primero es un subconjunto diminuto sin las
letras normales. El último es el latino completo.

Se descargan en vez de usar un CDN porque la CSP de Tauri es `'self'`: solo un
archivo local puede acabar dentro de la aplicación.
