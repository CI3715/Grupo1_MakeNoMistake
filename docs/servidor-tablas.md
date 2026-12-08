# Datos del servidor: tablas, campos y claves (informe, sección 4)

El servidor (`servidor/`, FastAPI + PostgreSQL; [ADR-009](adr/ADR-009-base-de-datos-del-servidor.md), [ADR-016](adr/ADR-016-postgresql-con-docker-compose-y-supabase.md), [ADR-019](adr/ADR-019-despliegue-servidor-produccion-render.md)) guarda **solo lo que ven varias personas**: usuarios, amistades, grupos, sus miembros, los gastos de grupo con sus partes y el registro de cambios que baja cada parte al libro de su dueño. Es una base relacional, así que no hay colecciones: todo son tablas.

**Lo que no está (INV-16):** no hay tablas de cuentas, saldos, movimientos, tasas, categorías ni presupuestos. El libro personal vive solo en el dispositivo (SQLite); la categoría con la que entra una parte de grupo se elige y se guarda en el libro, no en el servidor. Ninguna operación del libro personal hace HTTP: lo comprueba `app/src-tauri/tests/arquitectura.rs`.

El esquema completo está en [`servidor/esquema.py`](../servidor/esquema.py): las sentencias son idempotentes y se ejecutan al arrancar. Convenciones comunes:

- Identificadores `UUID` generados en Python.
- Dinero en `NUMERIC(14, 2)` (nunca coma flotante, RNF-08); en Python, `Decimal`.
- Instantes en `TIMESTAMPTZ` (UTC) y fechas de gasto en `DATE`.
- Los estados son `VARCHAR` con `CHECK` de valores permitidos, y las fechas de cada estado se validan con `CHECK` (no puede haber una amistad `aceptada` sin `fecha_respuesta`).
- RLS activado en **todas** las tablas de `public`, sin permisos para los roles `anon` y `authenticated` de Supabase: solo el servidor (dueño de las tablas) lee y escribe.

## Resumen

| Tabla | Propósito | Clave primaria | Índices y restricciones únicas |
|---|---|---|---|
| `usuarios` | Cuentas de las personas que usan las funciones compartidas | `id` | `lower(correo)` único, `nombre_usuario` único |
| `amistades` | Invitaciones y amistades (histórico completo) | `id` | Una amistad viva por pareja (índice parcial), por invitador, por invitado |
| `grupos` | Grupos de gastos compartidos | `id` | — |
| `miembros` | Quién pertenece a cada grupo y con qué rol | `(grupo_id, usuario_id)` | por usuario |
| `gastos` | Gastos registrados en un grupo | `id` | `(grupo_id, fecha, id)` |
| `partes_gasto` | Cuánto le toca a cada participante de un gasto | `(gasto_id, usuario_id)` | por usuario |
| `cambios` | Registro de cambios por usuario: cada parte que debe bajar a su libro | `id` | `(usuario_id, posicion)` único, `(gasto_id, usuario_id)` único, por gasto |
| `posiciones_usuario` | Contador de posiciones del registro de cambios de cada usuario | `usuario_id` | — |
| `claves_idempotencia` | Reintentos seguros del registro de gastos (`Idempotency-Key`) | `(usuario_id, clave)` | — |

## Tablas

### `usuarios`

Cuenta de una persona en el servidor (RF-SOC-01, RF-SOC-02). Solo existe para las funciones compartidas: la app funciona completa sin ella.

| Campo | Tipo | Notas |
|---|---|---|
| `id` | `UUID` PK | |
| `nombre_usuario` | `VARCHAR(30)` | En minúsculas (`CHECK`), único. Es como te encuentran tus amigos. |
| `nombre_visible` | `VARCHAR(50)` | El nombre que ven los demás. |
| `correo` | `VARCHAR(254)` | En minúsculas (`CHECK`), único por `lower(correo)`. |
| `hash_contrasena` | `TEXT` | Hash argon2; la contraseña nunca se guarda ni se devuelve. |
| `fecha_alta` | `TIMESTAMPTZ` | |

Índices: `usuarios_correo_unico (lower(correo))` y `usuarios_nombre_usuario_unico (nombre_usuario)`, que además sirven para el inicio de sesión y la búsqueda de amigos.

### `amistades`

Una fila por **intento** de amistad (RF-SOC-03 a RF-SOC-05, INV-10). `pendiente` es una invitación; pasa a `aceptada` solo cuando responde el invitado. Rechazar o eliminar no borra la fila: queda el histórico.

| Campo | Tipo | Notas |
|---|---|---|
| `id` | `UUID` PK | |
| `invitador_id`, `invitado_id` | `UUID` FK → `usuarios` | Distintos entre sí (`CHECK`). |
| `estado` | `VARCHAR(10)` | `pendiente`, `aceptada`, `rechazada` o `eliminada`. |
| `fecha_invitacion` | `TIMESTAMPTZ` | |
| `fecha_respuesta`, `fecha_baja` | `TIMESTAMPTZ` nulos | Coherentes con el estado (`CHECK`). |

Índices:

- `amistades_pareja_activa`: **único y parcial** sobre `(least(invitador_id, invitado_id), greatest(…))` con `estado IN ('pendiente', 'aceptada')`. Impide dos amistades vivas entre la misma pareja, se invite en el sentido que se invite, y permite un intento nuevo después de un rechazo o una baja.
- `amistades_por_invitador (invitador_id)` y `amistades_por_invitado (invitado_id)`: listar mis amistades e invitaciones.

### `grupos`

Un grupo de gastos compartidos (RF-COM-01).

| Campo | Tipo | Notas |
|---|---|---|
| `id` | `UUID` PK | |
| `nombre` | `VARCHAR(80)` | No vacío (`CHECK`). |
| `descripcion` | `VARCHAR(500)` nulo | |
| `moneda` | `VARCHAR(3)` | Código ISO (`CHECK ^[A-Z]{3}$`); todos los gastos del grupo están en esta moneda. |
| `actividad`, `fecha_actividad` | nulos | Para qué es el grupo (un viaje, una cena). |
| `creado_por` | `UUID` FK → `usuarios` | |
| `fecha_creacion` | `TIMESTAMPTZ` | |

### `miembros`

Pertenencia a un grupo (RF-COM-02, INV-17). Solo un miembro `aceptado` ve los gastos y los balances; rechazar una invitación borra la fila.

| Campo | Tipo | Notas |
|---|---|---|
| `grupo_id` | `UUID` FK → `grupos` | PK compuesta `(grupo_id, usuario_id)`. |
| `usuario_id` | `UUID` FK → `usuarios` | |
| `rol` | `VARCHAR(13)` | `administrador` o `miembro`. |
| `estado` | `VARCHAR(9)` | `invitado` o `aceptado`. |
| `invitado_por` | `UUID` FK → `usuarios`, nulo | |
| `fecha_invitacion`, `fecha_respuesta` | `TIMESTAMPTZ` | `fecha_respuesta` solo si está `aceptado` (`CHECK`). |

Índice `miembros_por_usuario (usuario_id)`: «mis grupos». La PK cubre «miembros de un grupo».

### `gastos`

Un gasto registrado en un grupo (RF-COM-04, RF-COM-05, RF-COM-08).

| Campo | Tipo | Notas |
|---|---|---|
| `id` | `UUID` PK | |
| `grupo_id` | `UUID` FK → `grupos` | |
| `concepto` | `VARCHAR(200)` | No vacío. |
| `monto` | `NUMERIC(14, 2)` | Mayor que cero. |
| `fecha` | `DATE` | |
| `pagador_id` | `UUID` | FK compuesta `(grupo_id, pagador_id)` → `miembros`: el pagador es miembro del grupo. |
| `regla` | `VARCHAR(11)` | `iguales`, `porcentajes` o `montos`. |
| `registrado_por` | `UUID` | FK compuesta `(grupo_id, registrado_por)` → `miembros`. |
| `fecha_registro` | `TIMESTAMPTZ` | |

Índice `gastos_por_grupo (grupo_id, fecha, id)`: listar los gastos de un grupo en orden y calcular balances. Que el pagador y quien registra estén `aceptado` lo comprueba el caso de uso (una FK no filtra por columna).

### `partes_gasto`

La parte exacta de cada participante de un gasto (INV-07, ADR-013).

| Campo | Tipo | Notas |
|---|---|---|
| `gasto_id` | `UUID` FK → `gastos` (`ON DELETE CASCADE`) | PK compuesta `(gasto_id, usuario_id)`. |
| `usuario_id` | `UUID` FK → `usuarios` | |
| `monto` | `NUMERIC(14, 2)` | Mayor o igual que cero, con el centavo de redondeo ya aplicado si le tocó. |
| `lleva_residuo` | `BOOLEAN` | Para mostrar «incluye 0,01 de redondeo». |
| `porcentaje` | `SMALLINT` nulo | Solo con la regla `porcentajes`, en centésimas de punto (`3333` = 33,33 %). |

Índice `partes_por_usuario (usuario_id)`: balances y partes de una persona.

### `cambios`

Registro de cambios de cada usuario (Entrega 7; RF-COM-10, INV-13, INV-15, [ADR-015](adr/ADR-015-registro-de-cambios-e-idempotencia.md)). Un evento por participante de un gasto: es lo que la app baja con `GET /cambios` y convierte en un gasto en el libro de esa persona. **Solo crece**: el disparador `cambios_inmutables` rechaza `UPDATE` y `DELETE`.

| Campo | Tipo | Notas |
|---|---|---|
| `id` | `UUID` PK | UUIDv5 de `(gasto_id, usuario_id)`: estable, así el libro ignora el evento si baja dos veces. |
| `usuario_id` | `UUID` FK → `usuarios` | Dueño del evento. |
| `posicion` | `BIGINT` | Consecutiva por usuario (> 0): es el cursor de `GET /cambios`. |
| `grupo_id`, `nombre_grupo` | | Para armar el concepto «Grupo · Gasto» sin otra consulta. |
| `gasto_id`, `concepto`, `fecha` | | |
| `moneda`, `monto`, `incluye_redondeo` | | La parte de esa persona. |
| `creado_en` | `TIMESTAMPTZ` | |

Restricciones e índices:

- `UNIQUE (usuario_id, posicion)`: un cursor sin huecos ni repetidos; el mismo índice sirve para leer «lo que viene después de la posición N».
- `UNIQUE (gasto_id, usuario_id)`: un solo evento por parte.
- FK compuesta `(gasto_id, usuario_id)` → `partes_gasto`: solo recibe el evento quien tiene parte en el gasto (INV-17).
- `cambios_por_gasto (gasto_id)`: comprobaciones de la FK compuesta.

### `posiciones_usuario`

Último número de posición usado en el registro de cambios de cada usuario. Es un contador **por usuario**, no global, para que un cursor no pueda saltarse un evento confirmado después. Se incrementa dentro de la transacción del gasto con `INSERT … ON CONFLICT DO UPDATE`, que bloquea la fila.

| Campo | Tipo | Notas |
|---|---|---|
| `usuario_id` | `UUID` PK, FK → `usuarios` | |
| `ultima_posicion` | `BIGINT` | ≥ 0. |

### `claves_idempotencia`

Hace seguro reintentar `POST /grupos/{id}/gastos` (RNF-17, ESC-09): la misma clave con el mismo cuerpo devuelve el gasto ya creado; con otro cuerpo, un error.

| Campo | Tipo | Notas |
|---|---|---|
| `usuario_id` | `UUID` FK → `usuarios` | PK compuesta `(usuario_id, clave)`: la clave es de cada usuario. |
| `clave` | `VARCHAR(128)` | El encabezado `Idempotency-Key` (8 a 128 caracteres). |
| `huella_cuerpo` | `VARCHAR(64)` | SHA-256 en hexadecimal del cuerpo canónico (incluida la lista ordenada de participantes). |
| `gasto_id` | `UUID` FK → `gastos` | El gasto que creó la primera petición. |
| `creado_en` | `TIMESTAMPTZ` | |

## Relaciones

```text
usuarios ─┬─< amistades (invitador_id, invitado_id)
          ├─< miembros >── grupos ──< gastos ──< partes_gasto
          │                              │            │
          ├─< cambios ───────────────────┘────────────┘  (FK compuesta a partes_gasto)
          ├── posiciones_usuario
          └─< claves_idempotencia ── gastos
```
