# AGENTS.md

Guía para agentes de código (Claude Code, Codex, etc.) que trabajan en este repositorio.

**Cuentas Claras**: asistente de finanzas personales multimoneda, *local-first*. El código, los identificadores, los comentarios, los mensajes de error y los commits están en español; mantén ese idioma.

## Piezas del repositorio

- `app/`: aplicación de escritorio. Interfaz Next.js (React + TS, Tailwind) empaquetada con Tauri 2; núcleo en Rust en `app/src-tauri/`.
- `servidor/`: Python + FastAPI gestionado con `uv`. Hoy solo expone `GET /ping`.
- `docs/adr/`: decisiones de arquitectura. Una ADR no se edita cuando cambia la decisión: se escribe otra que la sustituye.
- `docs/persistencia-eventos-y-proyecciones.md`: diseño detallado del libro de eventos y las proyecciones.
- `docs/formato-exportacion.md`: formato del libro exportado en texto (versión 1); `herramientas/reconstruir_saldos.py` reconstruye saldos sin la app y una prueba de `aplicacion` lo compara con el núcleo (necesita Python 3.9+ y `git` para las pruebas del adaptador Git).
- `docs/servidor-tablas.md`: tablas, campos e índices del servidor (sección 4 del informe).
- `docs/deuda-tecnica.md`: deuda aceptada (p. ej. avisos conocidos de `npm audit` y `cargo audit`; no ejecutar `npm audit fix --force`).

Regla de diseño principal: el servidor **nunca** recibe cuentas, saldos, movimientos ni categorías (INV-16). La aplicación funciona completa sin red ni servidor; ninguna operación del libro personal puede hacer HTTP.

## Comandos

Aplicación (desde `app/`):

```bash
npm install
npm run tauri dev        # Next en :3000 + ventana Tauri (primera compilación de Rust: varios minutos)
npx tsc --noEmit
npm run lint
npm run build            # exportación estática a out/
```

`npm run dev` solo sirve para maquetar: `invoke` no existe fuera de la ventana de Tauri.

Núcleo de Rust (desde `app/src-tauri/`):

```bash
cargo test --workspace
cargo test -p dominio -p aplicacion          # reglas y casos de uso, sin compilar Tauri ni SQLite
cargo test -p infraestructura                # SQLite
cargo test --test arquitectura               # reglas de dependencia entre capas
cargo test --workspace <filtro>              # una prueba, p. ej. ejemplo_2_2
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo audit
```

Servidor (desde `servidor/`):

```bash
uv sync
uv run uvicorn main:app --reload --port 8000
uv run pytest                                # una prueba: uv run pytest tests/test_main.py::<nombre>
uv run ruff check . && uv run ruff format --check . && uv run mypy   # mypy en modo estricto
```

Verificación completa (desde la raíz): `bash verificar-entrega3.sh` corre fmt, clippy, pruebas, auditorías, tsc, lint y pytest, y deja la salida en `verificacion-entrega3.log`.

## Arquitectura del núcleo (Rust)

`app/src-tauri` es un workspace hexagonal (ADR-005); las dependencias apuntan hacia adentro:

- `crates/dominio`: reglas de negocio puras (monedas, montos, cuentas, movimientos, categorías de fábrica, validaciones con el campo que falla).
- `crates/aplicacion`: casos de uso (`CasosDeUso`), puertos (`puertos.rs`), modelos de lectura (`vistas.rs`) y los adaptadores de prueba en memoria (`memoria.rs`). Depende solo de `dominio`.
- `crates/infraestructura`: adaptadores reales: SQLite con `rusqlite` (`db.rs`, `repositorios.rs`), reloj, generador UUID, id de dispositivo.
- crate `app` (`src-tauri/src/`): comandos de Tauri y raíz de composición (`lib.rs` abre la base y cablea los casos de uso). Es el único que conoce a los otros tres; el `Arc<Mutex<CasosDeUso>>` vive solo aquí.

`tests/arquitectura.rs` hace cumplir con pruebas (leyendo `Cargo.toml` y `cargo tree`): `dominio`/`aplicacion` sin `rusqlite`, `tauri` ni `reqwest`; `infraestructura` sin `reqwest`; sin `f32`/`f64` para dinero; sin HTTP en los comandos; sin `UPDATE`/`DELETE` sobre la tabla `eventos`. El núcleo es síncrono: nada de `async` en dominio, aplicación ni almacenamiento (ADR-006).

### Libro de eventos y proyecciones

- La fuente de verdad es la tabla `eventos` (inmutable por triggers; `guardar` es idempotente por `id` y devuelve `ResultadoGuardado::YaExistia`). Tipos: `CuentaCreada`, `CategoriaCreada`, `MovimientoRegistrado`, `MovimientoCorregido`, `MonedaCreada`, `TasaRegistrada`, `TasaEliminada` y `MonedaBaseCambiada`, con su carga en JSON.
- `cuentas`, `categorias`, `movimientos`, `monedas_propias`, `tasas` y `moneda_base` son **proyecciones** (caché derivada). Eliminar una tasa marca la fila como `eliminada`; nunca hay `UPDATE`/`DELETE` sobre `eventos`. `BaseDatos::persistente` crea el esquema, aplica migraciones, siembra las categorías de fábrica como eventos y **reconstruye las proyecciones en cada apertura**.
- La decodificación JSON vive en `aplicacion::codec` y la traducción a filas en `aplicacion::proyector`; ambos adaptadores (memoria y SQLite) usan ese mismo código. `aplicacion::contrato::bateria_contrato_repositorio` se ejecuta contra los dos para garantizar que producen lo mismo. Un tipo de evento nuevo o un cambio de proyección debe tocar codec, proyector, `memoria.rs`, `repositorios.rs`/`db.rs` y la batería de contrato.
- Los movimientos nunca se editan ni se borran (INV-04). Una corrección es un `MovimientoCorregido` que referencia al original (`reemplaza_a`), y el original pasa a `estado = 'corregido'`. Solo cuentan los movimientos vigentes.
- El saldo siempre se calcula desde los movimientos (INV-05): `saldo_actual = saldo_inicial + ingresos − egresos`. `saldo_inicial` es inmutable.
- Las categorías de fábrica tienen IDs canónicos del dominio (`gasto:alimentacion`, `ingreso:salario`, …). Las bases antiguas guardaron `cat-fabrica-<tipo>-<slug>`; `aplicacion::categorias` los traduce al proyectar sin reescribir eventos.

### Sugerencia de categoría (Entrega 9)

- El motor vive en `dominio::sugerencias` y el diccionario de fábrica en `dominio::diccionario`. No es un evento ni una proyección: se calcula al vuelo y no se guarda. `CasosDeUso::sugerir_categoria` arma el historial solo con gastos vigentes, manuales y con nota (deja fuera ingresos, correcciones y partes de grupo), y decide en este orden: coincidencia exacta de nota, palabras significativas en común y diccionario. Si nada coincide devuelve `None`; nunca adivina `gasto:otros`.
- La consulta se cachea en `CasosDeUso.indice_sugerencias` (catálogo de categorías + gastos con nota). Se arma una sola vez desde las proyecciones (`listar_categorias` y `gastos_con_nota`) y se descarta al guardar cualquier evento (`guardar_evento`/`guardar_lote`), por donde pasan todas las escrituras del libro. Así el motor no vuelve a leer ni decodificar el libro en cada pulsación. Los dos adaptadores implementan `gastos_con_nota` (SQL en `repositorios.rs`, vector en `memoria.rs`) y la batería de contrato exige que coincidan.
- El desempate es determinista: más usos, luego el uso más reciente y, por último, `categoria_id` ascendente. Si la persona creó una subcategoría con el nombre de la palabra clave y sigue activa, se prefiere esa; si no, la categoría padre.

### Informes (Entregas 9 y 10)

- `dominio::informes` calcula el gasto por categoría con desglose por subcategoría; `dominio::evolucion` calcula ingresos, gastos y neto de cada mes (12 meses hacia atrás por defecto). Cada movimiento se valora con la tasa de su fecha y, si falta una, el resultado dice cuál falta y deja el total en `None` (nunca muestra un total incorrecto). Las transferencias no cuentan; hoy el libro no tiene ese tipo de movimiento, y si se agrega se descarta en `evolucion::cuenta_en_la_evolucion`.
- Los dos usan `evolucion::efectos_por_movimiento` (correcciones indexadas por movimiento) y `evolucion::Valorador` (la tasa de cada par moneda-fecha se busca una sola vez). No recorras las correcciones ni las tasas por cada movimiento: con 50.000 movimientos eso vuelve cuadrático el informe.
- Comandos: `gasto_por_categoria`, `avance_presupuestos_del_mes` y `evolucion_mensual` en `src/informes.rs`; en TypeScript, `utils/comandosPresupuestos.ts` y `utils/comandosInformes.ts`.
- Rendimiento: `herramientas/generar_libro_grande.py` genera un libro de 50.000 movimientos (copia de seguridad sin cifrar, determinista) y `bash scripts/medir-informes.sh` mide los informes de un año contra SQLite en `--release` (deben tardar menos de 1 s). Al proyectar lotes en SQLite (`repositorios.rs`), usa `proyectar_evento_diferido` con `SaldosPendientes`: recalcular el saldo tras cada movimiento es cuadrático. Resultados en `docs/rendimiento-informes.md`.

### Dinero

- Nunca coma flotante (INV-03): `rust_decimal` en dominio y aplicación. En SQLite, `saldo_inicial`, `saldo_actual` y `movimientos.monto` son INTEGER en **unidades mínimas** de la moneda de la cuenta (`monto × 10^decimales`; centavos para las monedas de fábrica). `tasas.valor` es INTEGER con escala fija 10^8. Las conversiones exactas viven en `aplicacion::unidades` y nunca redondean en silencio. `docs/persistencia-eventos-y-proyecciones.md` todavía describe esas columnas como TEXT.
- El catálogo de monedas es dinámico: las 4 de fábrica (`Moneda::catalogo`) más las propias (`MonedaCreada`, validadas por `dominio::crear_moneda`). `Moneda::por_codigo`, `Cuenta::crear` y `registrar_movimiento` solo conocen las de fábrica; el código de la aplicación usa `Moneda::por_codigo_en`, `Cuenta::crear_con_monedas` y `registrar_movimiento_con_monedas` con el catálogo completo (`proyector::catalogo_completo`). Los decimales de una moneda nunca cambian, porque fijan la escala de los montos guardados.
- Los montos cruzan la frontera Rust ↔ interfaz como **texto ya formateado**. La interfaz no suma ni resta: muestra lo que devuelve el núcleo.

### Comandos de Tauri

- `src/cuentas.rs` y `src/movimientos.rs` solo traducen DTO ↔ casos de uso; no contienen reglas de negocio. Los DTO están en `src/dto.rs` y los errores se devuelven como `ErroresDto` (lista de `{ campo, mensaje }` en español, sin trazas técnicas).
- Los tipos TypeScript equivalentes están en `app/app/utils/tauriCommands.ts`; mantenlos sincronizados con `dto.rs`. Un comando nuevo también debe registrarse en `generate_handler!` en `src/lib.rs`.
- `src/movimientos.rs` expone `sugerir_categoria` (`{ datos: { nota } }` → `SugerenciaCategoriaDto | null`), que la interfaz ya consume desde `app/app/utils/comandosCategorias.ts` y `useSugerenciaCategoria.ts`. `origen` vale `historial_exacto`, `historial_palabras` o `diccionario`.
- `src/tasas.rs` (Entrega 4: tasas, moneda base, monedas propias, patrimonio) es **provisional**: responde con datos fijos en memoria. Los eventos y proyecciones ya existen y `CasosDeUso::crear_moneda` también, pero los comandos de ese archivo todavía no los usan.
- Sincronización del libro (Entrega 8): el puerto `aplicacion::transporte` tiene adaptadores de carpeta (`transporte_carpeta.rs`) y Git (`transporte_git.rs`, usa el programa `git` y recibe las credenciales del almacén de secretos por variables de entorno). Los dos pasan `contrato_transporte::bateria_contrato_transporte`.
- Prueba de extremo a extremo (Entrega 8, ESC-03 y ESC-04): `crates/infraestructura/tests/dos_instalaciones_extremo_a_extremo.rs` reproduce el flujo de la sección 2.8 con dos instalaciones (carpeta de datos y SQLite propios, cifrado real) contra una carpeta y un repositorio Git reales, en los dos órdenes de sincronización. `bash scripts/sync-test.sh` la ejecuta junto con los contratos del transporte (necesita `git`). Decisión del puerto: `docs/adr/ADR-018-puerto-transporte-sincronizacion.md`; verificación completa: `bash verificar-entrega8.sh`.
- `src/ping.rs` y `src/sesion.rs` usan `reqwest`; la URL del servidor se toma de `CUENTAS_CLARAS_URL` (por defecto `http://localhost:8000`).

## Interfaz (Next.js)

- Lee `app/AGENTS.md`: la versión de Next.js (16) tiene cambios incompatibles con lo que puedas conocer; consulta `app/node_modules/next/dist/docs/` antes de escribir código de Next.
- `output: "export"`: no hay rutas de API, componentes de servidor ni server actions, porque la app instalada no tiene un servidor Node.
- La carpeta `app/app/` es intencional (proyecto `app` + App Router `app`).
- Sin estilos en línea: ningún atributo `style` ni bloque `<style>` (la CSP de producción no admite `'unsafe-inline'` en estilos y `npm run lint` lo prohíbe con `react/forbid-dom-props`). Los estilos van en clases de Tailwind o en `app/app/globals.css`; los campos de formulario usan la clase global `.campo` (con `.campo-borde-fuerte` para el borde claro más marcado) y los colores salen de variables CSS según `data-tema` del contenedor raíz. Para un valor dinámico (p. ej. una barra de avance) usa un elemento nativo (`<progress>`) o clases por estado, no `style`. `bash scripts/verificar-sin-estilos-en-linea.sh --build` lo comprueba también en `app/out/` tras compilar.
- La especificación prohíbe la telemetría (RNF-02): `npx next telemetry disable` una vez por máquina.

## Datos locales

La base es `cuentas_claras.db` en el `app_data_dir` de Tauri (en Linux, `~/.local/share/com.cuentasclaras.desktop/`). Para empezar de cero, cierra la app y borra el `.db` y sus `-wal`/`-shm`.

## Contribución

- Todo entra por pull request con revisión; los commits llevan firma DCO (`git commit -s`).
- Antes del PR deben pasar todas las comprobaciones de la pieza modificada.
