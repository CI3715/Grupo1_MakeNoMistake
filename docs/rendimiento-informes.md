# Rendimiento de los informes con 50.000 movimientos (Entrega 10)

Objetivo: con un libro de **50.000 movimientos**, cada informe de **un año** responde en **menos de 1 segundo**, sin red y sin servidor.

## El libro de prueba

[`herramientas/generar_libro_grande.py`](../herramientas/generar_libro_grande.py) escribe una copia de seguridad **sin cifrar** en el [formato de exportación versión 1](formato-exportacion.md). Solo usa la biblioteca estándar de Python 3.9+ y es **determinista**: con la misma semilla y los mismos parámetros produce el mismo archivo byte por byte, así que todo el equipo mide sobre el mismo libro.

```bash
python3 herramientas/generar_libro_grande.py --salida libro-50000.txt
# Parámetros (valores por defecto): --movimientos 50000 --meses 12 --hasta 2026-11 --semilla 42
```

Con los valores por defecto genera 51.444 eventos (unos 25 MB):

- 4 cuentas, una por moneda de fábrica (USD, VES, EUR, USDT); moneda base USD.
- 4 subcategorías propias y límites de presupuesto en Alimentación, Mercado y Transporte.
- Tasas USD→VES diarias y EUR→USD y USDT→USD mensuales: todo movimiento se puede valorar con la tasa de su fecha.
- 50.000 movimientos en 12 meses (diciembre de 2025 a noviembre de 2026): ~85 % gastos con nota, ~15 % ingresos y el salario de cada cuenta cada mes; ~2 % de los gastos corregidos y ~1 % partes de gastos de grupo.

Se importa en la app desde **Copia de seguridad → Importar** (sin frase de paso), y `herramientas/reconstruir_saldos.py` lo lee sin la app.

## Cómo se mide

```bash
bash scripts/medir-informes.sh
# o, desde app/src-tauri:
cargo test --release -p infraestructura --test rendimiento_informes -- --ignored --nocapture
```

La prueba [`rendimiento_informes.rs`](../app/src-tauri/crates/infraestructura/tests/rendimiento_informes.rs) genera el libro, lo importa en un SQLite temporal con el mismo cableado que `src/lib.rs`, cierra y reabre la base (como al iniciar la app) y mide cada informe tres veces. **Falla si alguno tarda 1 s o más.** Es `#[ignore]` porque los tiempos solo valen compilando con optimizaciones (`--release`).

## Resultados

Linux (WSL 2) sobre un disco de Windows (`/mnt/c`), compilación `--release`. Se anota la primera ejecución, que es la que ve la persona al abrir la pantalla.

| Operación | Antes | Después |
|---|---:|---:|
| Abrir el libro (reconstruir proyecciones) | 260 s | **3,3 s** |
| Importar la copia de 50.000 movimientos | — (no terminaba en un tiempo razonable) | **4,9 s** |
| Gasto por categoría, 12 meses | 1,7 s | **0,43 s** |
| Gasto por categoría, 12 meses, una cuenta | 1,3 s | **0,41 s** |
| Evolución mensual, 12 meses | 1,1 s | **0,51 s** (0,43 s las siguientes) |
| Evolución mensual, 12 meses, una cuenta | 1,2 s | **0,44 s** |
| Avance de presupuestos del mes | 1,1 s | **0,45 s** |

«Antes» es la rama `main` al empezar la Entrega 10 (la evolución mensual ya con su implementación de un solo recorrido).

## Qué se optimizó

1. **Saldos al proyectar un lote** (`infraestructura/src/repositorios.rs`). Al proyectar cada movimiento se recalculaba el saldo de su cuenta leyendo **todos** sus movimientos: proyectar un lote de *n* movimientos costaba O(*n²*). La reconstrucción al abrir, la importación y la sincronización ahora anotan las cuentas tocadas (`SaldosPendientes`) y recalculan cada una **una sola vez** al final, en la misma transacción. El catálogo de monedas se lee una vez por lote (y otra vez tras una `MonedaCreada`) en lugar de una vez por evento. Un evento suelto (`guardar`) sigue recalculando en el momento.
2. **Correcciones al proyectar el libro** (`aplicacion/src/casos_de_uso.rs`, `proyectar_libro`). Cada `MovimientoCorregido` buscaba su original recorriendo la lista de movimientos: con ~1.000 correcciones y 50.000 movimientos eran unos 0,9 s por consulta. Ahora un `HashMap` da la posición de cada movimiento.
3. **Recorrido de los informes** (`dominio/src/evolucion.rs` e `informes.rs`). Un solo recorrido de los movimientos; los efectos de las correcciones se suman una vez por movimiento (`efectos_por_movimiento`) en lugar de recorrer todas las correcciones por cada gasto, y la tasa de cada par (moneda, fecha) se busca una sola vez (`Valorador`); con 50.000 movimientos hay pocos cientos de pares distintos. Una prueba comprueba que el `Valorador` da exactamente lo mismo que la valoración de presupuestos.

Las reglas no cambiaron: decimales exactos, la tasa de la fecha de cada movimiento, redondeo único al mostrar y aviso de tasa faltante. Toda la batería existente sigue pasando.

## Qué queda

Los ~0,4 s que quedan en cada informe son, sobre todo, leer y decodificar los 51.444 eventos del libro en cada consulta (`proyectar_libro`). Si el libro crece mucho más, el siguiente paso es guardar en `CasosDeUso` el estado ya proyectado e invalidarlo al escribir, como ya se hace con el índice de sugerencias. Abrir el libro tarda unos 3 s con 50.000 movimientos porque las proyecciones se reconstruyen en cada apertura. Las dos partidas están en [`deuda-tecnica.md`](deuda-tecnica.md) (D-15).
