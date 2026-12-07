# Sección 6 — Sugerencias (borrador de John)

## Producto

1. **Transferencias entre cuentas propias.** Hoy un movimiento solo puede ser ingreso o gasto, así que una transferencia se registra como un gasto en una cuenta y un ingreso en otra, e infla los dos lados de la evolución mensual. Proponemos un tipo `Transferencia` (un evento con cuenta de origen, cuenta de destino y tasa si cambian de moneda) que no cuente como ingreso ni gasto. El punto donde se excluiría ya está marcado: `dominio::evolucion::cuenta_en_la_evolucion`.
2. **Informes exportables.** Poder exportar a CSV la evolución mensual y el gasto por categoría, con los mismos montos que muestra la app, para quien lleva sus finanzas también en una hoja de cálculo.
3. **Comparar períodos.** Mostrar en el gasto por categoría la variación frente al mismo rango del mes o del año anterior. El núcleo ya calcula cualquier rango, así que basta con pedir dos.
4. **Avisar de tasas faltantes antes de que falten.** Hoy el informe dice qué tasa falta cuando ya hace falta. Un aviso al registrar un gasto en otra moneda sin tasa del día evitaría informes incompletos.

## Arquitectura

1. **Caché del libro proyectado (D-15).** Cada informe vuelve a leer y decodificar todo el libro (≈0,4 s con 50.000 movimientos). Guardar el estado proyectado en `CasosDeUso` e invalidarlo cuando cambie el conteo de eventos dejaría los informes en milisegundos. Hay que cubrir también las escrituras que entran por `SincronizacionSqlite`.
2. **No reconstruir las proyecciones en cada apertura (D-15).** Versionar el esquema de proyecciones y reconstruir solo cuando cambie. Abrir un libro de 50.000 movimientos tarda 3,3 s y crece con el libro.
3. **Pruebas de rendimiento en CI.** `scripts/medir-informes.sh` debería correr en cada PR que toque el núcleo, en una máquina fija. Los recorridos cuadráticos que encontramos (saldo recalculado tras cada movimiento y búsqueda lineal de la corrección) llevaban varias entregas en el código y ninguna prueba los detectaba con libros pequeños.
4. **Pruebas de tiempo en modo debug.** Las dos pruebas de 200 ms de la sugerencia fallan en debug cuando la máquina está cargada. Conviene marcarlas `#[ignore]` y correrlas en release, como `rendimiento_informes`.
5. **Un solo `package.json` en la interfaz.** Existen `app/package.json` y una copia en `app/app/package.json` con otro lock. Eso confunde (instalar en la carpeta equivocada rompe el build) y hace que Next detecte varias raíces.

## Proceso

1. **Medir antes de cada entrega con datos realistas.** El libro de 50.000 movimientos de `herramientas/generar_libro_grande.py` es determinista: todo el equipo puede medir sobre el mismo archivo y comparar números.
2. **Pruebas manuales con guion.** Los flujos que dependen del servidor desplegado (sesión, gasto de grupo que baja al libro) solo se prueban a mano; un guion como `docs/informe/pruebas-manuales-entrega10.md` con resultado anotado por entrega los hace repetibles.
3. **Revisar la deuda técnica en cada planificación.** Varias partidas siguen abiertas con su condición de disparo ya cumplida o cerca de cumplirse.

## Partidas pendientes de la deuda técnica

Según `docs/deuda-tecnica.md`:

| Partida | Qué falta | Estimación |
|---|---|---|
| D-01 | Aviso de `braces` en dependencias npm de desarrollo; esperar parche de `eslint-config-next` | 1 h |
| D-02 | 7 advertencias de `cargo audit` (sin mantenimiento / unsound) en dependencias de `keyring` y Tauri | 1,5 h |
| D-09 | Android: el APK y su firma se trabajaron en la Entrega 10 (D-003); falta verificar el pipeline de release completo | según estado |
| D-10 | `sesion.json` sin cifrar cuando no hay almacén de secretos del sistema | 3 h |
| D-11 | Pruebas contra PostgreSQL real fuera de CI y sin verificar en Windows | 2 h |
| D-12 | Sin longitud máxima de contraseña (riesgo de agotar CPU con argon2); disparo: desplegar el servidor, ya ocurrió | 1 h |
| D-13 | `opentelemetry-api` 1.45.1 vulnerable, transitiva de FastAPI; disparo: desplegar, ya ocurrió | 1 h |
| D-14 | Rutas de amistades y grupos sin esquema de respuesta en `/openapi.json` | 2 h |
| D-15 | Informes que reproyectan el libro y reconstrucción en cada apertura | 4 h |

Recomendación: pagar primero D-12 y D-13, porque el servidor ya está desplegado en Render (ADR-019) y su condición de disparo se cumplió.
