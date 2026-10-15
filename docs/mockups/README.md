# Maquetas

Exploraciones de interfaz en HTML suelto, fuera de la aplicación. Sirven para
decidir una pantalla antes de tocar `src/`, no son parte del producto.

- `home-arco.html` — el HOME: las piezas colgadas de un arco, inclinadas con la
  tangente; se recorre con el ratón, la rueda o las flechas, y con Intro el arco
  se cierra en baraja. Cada tarjeta es la miniatura de su tablatura, con la
  franja de secciones arriba y el porcentaje de velocidad abajo.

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

Se descargan en vez de usar un CDN porque la CSP de Tauri es `'self'`: solo un
archivo local puede acabar dentro de la aplicación.
