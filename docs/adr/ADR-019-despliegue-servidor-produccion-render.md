# ADR-019: Despliegue del servidor en producción con Render y HTTPS

- **Estado:** Aceptada
- **Fecha:** 2026-12-05
- **Requerimientos y restricciones cubiertos:** RES-04, RNF-06, INV-16, ADR-002, ADR-016

## Contexto

Hasta la Entrega 9, el servidor compartido de **Cuentas Claras** (`servidor/`, Python 3.13 +
FastAPI + `uv`, ADR-002) solo se ejecutaba de forma local en `http://localhost:8000`, conectado
a PostgreSQL en Docker Compose o en Supabase (ADR-016).

La Entrega 10 exige que los instaladores finales (`.msi`, `.deb` y `.apk`) apunten a un
servidor desplegado en producción con tres condiciones no negociables:

1. **Nivel gratuito sin tarjeta de crédito obligatoria** (RES-04).
2. **Comunicación cifrada por HTTPS** (RNF-06), con certificado TLS válido y renovado
   automáticamente.
3. **Cero acoplamiento con los datos personales** (INV-16): el servidor no agrega endpoints,
   sigue gestionando únicamente identidad, amistades, grupos y gastos compartidos, y con el
   servidor apagado o inactivo todas las funciones personales e informes de la aplicación
   continúan operando con normalidad.

Además, todas las credenciales (`CUENTAS_CLARAS_DB_URL` y `CUENTAS_CLARAS_SECRETO_JWT`) deben
residir exclusivamente en los secretos del proveedor, nunca en el repositorio ni dentro de los
instaladores.

## Decisión

Se adopta **Render** (servicio web en plan `free` basado en contenedor Docker) como proveedor
de despliegue en producción del servidor FastAPI, conectado a la base **PostgreSQL gestionada
en Supabase** mediante su *Session pooler* con `sslmode=require` (ADR-016).

### Configuración adoptada

1. **Contenedor reproducible (`servidor/Dockerfile`):**
   - Parte de `ghcr.io/astral-sh/uv:python3.13-bookworm-slim` para alinear exactamente la
     versión de Python (`3.13`) y las dependencias congeladas en `servidor/uv.lock`
     (`uv sync --frozen --no-dev`).
   - Excluye `.env`, pruebas y artefactos locales mediante `servidor/.dockerignore`.
   - Ejecuta `uvicorn main:app` bajo un usuario sin privilegios (`appuser`) escuchando en el
     puerto dinámico `PORT` inyectado por Render (`--host 0.0.0.0 --port ${PORT:-8000}`).
2. **Despliegue declarativo sin secretos (`render.yaml`):**
   - Define `type: web`, `runtime: docker`, `rootDir: servidor`, `plan: free` y
     `healthCheckPath: /ping`.
   - Declara `CUENTAS_CLARAS_DB_URL` y `CUENTAS_CLARAS_SECRETO_JWT` con `sync: false` para que
     sus valores se ingresen únicamente en el almacén de secretos de Render.
3. **Terminación TLS automática (RNF-06):**
   - Render provee el endpoint público **`https://cuentas-claras-servidor.onrender.com`** con
     certificado TLS gestionado y renovación automática, y redirige tráfico HTTP hacia HTTPS.
   - Verificación en vivo: `GET https://cuentas-claras-servidor.onrender.com/ping` responde
     `HTTP/2 200` con `{"estado":"ok","mensaje":"Servidor Cuentas Claras activo","version":"0.1.0",...}`.
4. **Frontera local-first preservada (INV-16):**
   - La aplicación empaquetada configura su URL por defecto hacia
     `https://cuentas-claras-servidor.onrender.com` (en `app/src-tauri/src/ping.rs` y
     `app/src-tauri/src/sesion.rs`), pero conserva la variable de entorno `CUENTAS_CLARAS_URL`
     para pruebas locales.
   - Si el servicio se encuentra en reposo o no hay conexión, el libro local SQLite, los
     presupuestos y los tres informes funcionan sin degradación.

## Alternativas consideradas

### Koyeb (plan gratuito)
Ofrece despliegue de contenedores con HTTPS y buen rendimiento, pero su capa gratuita exige
verificación con tarjeta de crédito en la mayoría de regiones nuevas y resulta menos predecible
para cuentas estudiantiles. Se descarta frente a Render para cumplir RES-04 sin fricción.

### Fly.io
Provee máquinas ligeras y despliegue con `Dockerfile`, pero desde 2024 su plan gratuito
heredado dejó de estar disponible para cuentas nuevas y exige método de pago para operar sin
interrupciones. Se descarta por RES-04.

### Railway
Ofrece una experiencia de despliegue muy ágil, pero su nivel *Trial* se limita a un crédito
único que expira tras 30 días o al agotarse, sin un nivel gratuito permanente. Se descarta
por RES-04.

### Vercel / Cloudflare Workers (serverless)
Optimizados para JavaScript/TypeScript o funciones efímeras con límites estrictos de tiempo de
ejecución y librerías nativas (`argon2-cffi`, `psycopg` con conexiones persistentes al Session
pooler de Supabase). Adaptar el servidor FastAPI a un modelo serverless introduciría
complejidad innecesaria y desviación respecto a ADR-002. Se descartan.

## Consecuencias

### Positivas
- **Cumplimiento directo de RES-04 y RNF-06:** costo cero, HTTPS automático con certificado
  válido y verificación continua de salud sobre `GET /ping`.
- **Reproducibilidad y cohesión:** el mismo `servidor/Dockerfile` y el mismo `uv.lock`
  garantizan paridad entre desarrollo y producción, reduciendo errores de dependencias.
- **Separación limpia de responsabilidades (bajo acoplamiento):** Render solo ejecuta la capa
  de servicio sin estado (API HTTP); la persistencia compartida sigue en Supabase (ADR-016) y
  el libro financiero personal sigue 100% en SQLite en el dispositivo del usuario (ADR-006,
  INV-16).

### Limitaciones aceptadas
- **Arranque en frío (*cold start*) del plan gratuito:** Render suspende la instancia tras
  15 minutos sin tráfico; la primera petición tras un periodo de inactividad puede tardar entre
  30 y 50 segundos en responder. Este comportamiento es aceptable porque la aplicación es
  *local-first* (no bloquea el arranque ni el uso personal) y el cliente ya maneja tiempos de
  espera y errores de red de forma no bloqueante en las operaciones sociales.
