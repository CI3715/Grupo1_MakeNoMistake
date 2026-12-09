# ADR-020: Librería de gráficas: `d3-scale` y `d3-shape` con SVG propio en React

- **Estado:** Aceptada
- **Fecha:** 2026-12-07
- **Requerimientos y restricciones cubiertos:** RF-INF-01, RF-INF-02, RF-INF-03, RNF-02, RNF-03, RNF-09, RNF-19, RNF-20, RNF-22, RES-06, ADR-004

## Contexto

La Entrega 10 agrega tres informes con gráficas (patrimonio, gasto por categoría y evolución
mensual). La especificación exige que la librería de gráficas **vaya incluida en la aplicación**
y no se cargue desde internet, y que su elección se justifique en una ADR. Además, el repositorio
impone restricciones que descartan muchas librerías habituales:

1. **Sin conexión (RNF-02, RNF-03).** Nada se descarga en tiempo de ejecución: ni scripts, ni
   fuentes, ni hojas de estilo desde un CDN.
2. **CSP sin estilos en línea.** `app/src-tauri/tauri.conf.json` fija `"style-src": "'self'"`, sin
   `'unsafe-inline'`. `scripts/verificar-sin-estilos-en-linea.sh --build` y la regla
   `react/forbid-dom-props` de ESLint prohíben `style=`, `<style>` y `dangerouslySetInnerHTML`
   en el código fuente y en el HTML exportado a `app/out/`. La librería tampoco debe agregar
   etiquetas `<style>` ni atributos `style` mediante JavaScript al ejecutarse.
3. **El dinero no se calcula en la interfaz (RES-06, RNF-08).** Los montos llegan del núcleo
   como texto ya formateado. La interfaz solo puede convertir un monto a número para escalar
   ejes y dibujar barras o líneas, nunca para sumar, restar ni mostrar.
4. **Licencia (RNF-22).** El proyecto es Apache 2.0 (`LICENSE.md`); cada dependencia debe
   aparecer en `THIRD-PARTY-NOTICES` con una licencia compatible.
5. **Pantallas desde 360 px (RNF-19)** y con valores exactos al tocar o pasar el cursor, o en
   una tabla bajo la gráfica. Un tooltip posicionado con coordenadas exige `style`, así que el
   diseño debe resolver la lectura de valores sin él.
6. **Interfaz sin estado global (Guía Técnica §1.1).** Estado local por pantalla; nada de Redux,
   Zustand ni React Query.

## Decisión

Se adopta **`d3-scale`** y **`d3-shape`** (con sus tipos `@types/d3-scale` y `@types/d3-shape`)
como únicas dependencias de gráficas, y las gráficas se dibujan como **SVG propio en componentes
React** con clases de Tailwind (`fill-*`, `stroke-*`) y atributos SVG puros.

- `d3-scale` aporta las escalas lineales (de monto a posición) y el redondeo del dominio.
- `d3-shape` aporta el generador de línea, que admite **huecos** (`defined`): un mes sin tasa
  corta la línea en lugar de interpolar un valor inventado.
- Ambas son funciones puras de cálculo sobre números y cadenas de trazado. No acceden al DOM, no
  crean elementos ni escriben estilos, de modo que **no pueden** inyectar `<style>` ni atributos
  `style` en tiempo de ejecución. Toda la superficie que puede violar la CSP es código del
  repositorio, que revisan ESLint y el script de verificación.

Los componentes viven en `app/app/components/graficas/`:

| Componente | Uso |
| ----- | ----- |
| `GraficaBarras` | Barras horizontales con marca de límite (gasto por categoría, composición del patrimonio). |
| `GraficaBarrasAgrupadas` | Ingresos y gastos de cada mes con la marca del neto (evolución mensual). |
| `GraficaLinea` | Línea con huecos (evolución mensual del patrimonio). |
| `TablaValores` | Tabla accesible con los valores exactos, bajo cada gráfica. |
| `PanelLectura` | Lectura del valor exacto del elemento tocado, enfocado o bajo el cursor. |

Reglas de implementación:

1. **Los textos exactos son los del núcleo.** Cada componente recibe el monto como texto
   (`"1250.50"`) y lo muestra con `formatearMontoTexto`. El número que sale de `Number(texto)`
   solo entra a la escala.
2. **Sin ejes numéricos calculados.** No se generan marcas de eje con montos redondeados por la
   interfaz; las referencias de «máximo» y «mínimo» muestran el texto exacto del dato que lo
   tiene.
3. **Sin posicionamiento por coordenadas en HTML.** Las barras y líneas son SVG con `viewBox`;
   el texto va en HTML. Las zonas táctiles son botones en filas o columnas de `flex-1`, y la
   lectura del valor aparece en un panel fijo bajo la gráfica, no en un tooltip flotante.
4. **Dato faltante, dato no dibujado.** Un valor `null` (falta una tasa) no se dibuja; el mes
   queda marcado y el panel y la tabla dicen qué tasa falta (RF-CAM-04).
5. **Tema.** Los colores salen de `temaGraficas(modoOscuro)`, que solo devuelve clases literales
   de Tailwind.

## Alternativas consideradas

| Alternativa | Licencia | Motivo del descarte |
| ----- | ----- | ----- |
| **Chart.js** (canvas) | MIT | Ajusta el `style` del `<canvas>` por JavaScript al redimensionarlo (la CSP no bloquea ese acceso por CSSOM, pero rompe la regla del repositorio). El tooltip y los valores quedan dibujados como píxeles, sin texto accesible, y el modo oscuro exige leer colores desde JavaScript. |
| **Recharts** (SVG sobre React) | MIT | Emite atributos `style` en sus contenedores y en el tooltip posicionado; con la exportación estática el HTML compilado los traería y `--build` fallaría. |
| **ECharts / ApexCharts** | Apache 2.0 / MIT | Mucho más pesadas que lo que necesitan tres gráficas simples y con estilos y tooltips posicionados con `style`. |
| **visx** (SVG sobre D3) | MIT | Es el enfoque más cercano al elegido, pero agrega más paquetes y componentes con `style` propio para ejes y tooltips que no se necesitan. |
| **SVG propio sin dependencias** | n/a | Obligaría a reimplementar escalas, redondeo de dominios y el trazado con huecos, que `d3-scale` y `d3-shape` ya resuelven y mantienen. |

## Consecuencias

- **Sin conexión y sin telemetría.** Las dos librerías se empaquetan con la aplicación desde
  `app/package.json`; no hay CDN ni recursos externos.
- **Licencia.** `d3-scale` 4.0.2 y `d3-shape` 3.2.0, y todas sus dependencias (`d3-array`,
  `d3-color`, `d3-format`, `d3-interpolate`, `d3-path`, `d3-time`, `d3-time-format` e
  `internmap`), declaran licencia **ISC** en su `package.json`: permisiva y compatible con
  Apache 2.0. Los tipos `@types/d3-*` (MIT) son solo de desarrollo y no se distribuyen. Al
  regenerar `THIRD-PARTY-NOTICES` con `scripts/generar-third-party-notices.py` (que lee
  `app/package-lock.json`) las librerías de ejecución deben aparecer ahí.
- **Peso.** Empaquetando solo lo que usan los componentes (`scaleLinear` y `line`), con esbuild
  y minificado, `d3-scale` + `d3-shape` suman unos **23 KB (9 KB comprimidos con gzip)**. Es una
  medición aislada: el peso real dentro de la aplicación se confirma con `npm run build`.
- **Verificación en ejecución.** Los cinco componentes se cargaron en Chromium con la CSP de
  producción (`style-src 'self'`, sin `unsafe-inline`): 0 violaciones de CSP, 0 elementos con
  atributo `style` y 0 etiquetas `<style>` en el DOM tras usarlos (clic, cursor y teclado), en
  modo claro y oscuro a 360 px. Esa prueba se repite en la aplicación de Tauri antes de cerrar.
- **Mantenimiento.** Cada tipo de gráfica es código propio y hay que mantenerlo y probarlo. A
  cambio, el control sobre accesibilidad, 360 px, modo oscuro y CSP es total.
- **Una gráfica nueva** (por ejemplo, de tarta) no viene incluida: se escribe como otro
  componente del mismo módulo, con las mismas reglas.
- **`d3-scale` 4 y `d3-shape` 3 son solo ESM.** Funcionan con Next y `moduleResolution: bundler`
  (ADR-004); no se pueden `require` desde scripts CommonJS.
