# Sección individual — Ángel Pacheco (20-10479)

> Extensión calibrada para respetar el límite máximo de **2 páginas** al integrarse en `docs/informe-final.pdf`.

## Experiencia y contribución al proyecto

A lo largo de las diez entregas de **Cuentas Claras** asumí un rol transversal centrado en la **capa de aplicación y dominio en Rust**, la **verificación y seguridad del servidor FastAPI**, la **criptografía local** y el **despliegue en producción y firma de distribución Android**. Mi trabajo se enfocó en traducir los requerimientos funcionales y no funcionales en casos de uso verificables, contratos claros entre subsistemas y comprobaciones automatizadas de calidad.

| Entrega | Contribución principal (módulos, funciones y documentos) | Evidencia (PRs y commits en `main`) |
| :---: | :--- | :--- |
| **1** | Pruebas automatizadas de `/ping` con `pytest`, configuración de calidad del servidor (`ruff`, `mypy --strict`) y autoría de `docs/adr/ADR-003-herramientas-de-calidad-servidor.md`. | **PR #3** (`6a7578a`, `aff23cb`, `f1d73df`) |
| **2** | Implementación inicial de la capa de aplicación (`crates/aplicacion`: puertos, `CasosDeUso`, adaptador en memoria y pruebas de invariantes) y resolución de integración de SQLite con `main`. | **PR #15**, **PR #23** (`5d015e0`, `a577e84`) |
| **3** | Casos de uso de movimientos, correcciones inmutables, categorías de fábrica, cálculo de saldos desde el libro de eventos, proyecciones y soporte `monto_vigente` para la interfaz. | **PR #31**, **PR #36** (`5235134`, `8fe0f62`, `9998ded`) |
| **4** | Casos de uso de tasas de cambio, monedas propias, moneda base y consolidación patrimonial (`en_moneda_base`), además de saneamiento de `fmt`, `clippy` y auditoría. | **PR #50**, **PR #52** (`759cec8`, `39248f1`, `5f8802c`, `f65b365`) |
| **5** | Dependencia de autenticación Bearer JWT y ruta protegida `GET /usuarios/yo`; pruebas de seguridad, criptografía e INV-16; corrección de ciclo de vida del servidor. | **PR #74** (`55eae6f`, `af99cbc`, `311f904`, `cd8b79a`) |
| **6** | Motor y endpoints de división exacta de gastos compartidos, rutas de amistades, búsqueda, grupos y control de acceso `404` uniforme; pruebas basadas en propiedades (`Hypothesis`) e íconos SVG en la UI. | **PR #96**, **PR #106** (`26dfffa`, `ab47f6b`, `840241d`, `9e47876`, `0fbf102`) |
| **7** | Pruebas de aislamiento/adopción de libro por usuario y cola *offline* con reintentos (`infraestructura`), guarda anti-`TRUNCATE` sobre Supabase en `servidor/tests/`, pruebas de criterios de Entrega 7 y alineación de OpenAPI/Next 16.4.6. | **PR #114**, **PR #120** (`0df5289`, `99e8347`, `60c1038`, `1c9eacf`, `2bf29e2`, `3fa3158`) |
| **8** | Derivación de claves con **Argon2id** y cifrado autenticado **AES-256-GCM** para copias y lotes (`infraestructura`), puerto `AlmacenSecretos` (memoria y `keyring`), pruebas de integridad/privacidad y autoría de `docs/adr/ADR-017-cifrado-con-frase-de-paso.md`. | **PR #131** (`db71ee1`, `474a309`, `56e456a`, `d6b287b`) |
| **9** | Motor de presupuestos mensuales en `dominio` y `aplicacion`: resolución de límites vigentes, valoración multimoneda exacta por fecha con reporte de tasa faltante, estados y avisos no bloqueantes en `CasosDeUso`. | **PR #143** (`88cc456`, `327f390`, `7b3dd05`, `4ef35f2`, `a46439c`) |
| **10** | Despliegue del servidor en producción en **Render** con HTTPS (`servidor/Dockerfile`, `render.yaml`, `docs/adr/ADR-019-despliegue-servidor-produccion-render.md`), *keystore* Android y secretos de CI (`scripts/firmar-apk.sh`, `docs/firma-apk-android.md`), URL HTTPS de producción en `ping.rs` y `sesion.rs`, ícono oficial multiplataforma para escritorio/web/Android, redacción de la Sección 2 y aportes del informe final, y revisión de interfaz/APK. | **PR #149**, **PR #155** (`6de2895`, `068252b`, `2dae9e7`, `66b521f`, `9f98033`) |

## Qué aprendí

1. **La arquitectura hexagonal paga su costo desde el primer día si el compilador la refuerza:** construir los casos de uso (*objetos control*) sobre puertos en `aplicacion` (ADR-005) permitió diseñar y refactorizar reglas complejas —libro inmutable de eventos, consolidación patrimonial y presupuestos multimoneda— en segundos con adaptadores en memoria, sabiendo que la batería de contrato garantizaba el mismo comportamiento en SQLite.
2. **Pruebas más allá de los casos felices:** redactar pruebas basadas en propiedades con `Hypothesis` (Entrega 6) y pruebas de alteración de bytes en el contenedor AEAD (Entrega 8) mostró cómo convertir invariantes del dominio (suma exacta de partes, balance cero, rechazo ante alteración mínima o frase incorrecta) en especificaciones ejecutables.
3. **Seguridad y operación como decisiones de diseño, no parches finales:** trabajar en `AlmacenSecretos`, la guarda sobre Supabase, la firma del APK con secretos en GitHub Actions y el despliegue TLS en Render evidenció la importancia de separar secretos de configuración, diseñar para fallos de red (*cold start*, cola *offline* e idempotencia) y documentar las concesiones en ADRs.
4. **Valor de la gestión de la configuración disciplinada:** commits atómicos con firma DCO, scripts de verificación reproducibles y Pull Requests pequeños redujeron conflictos de integración y facilitaron rastrear regresiones en un repositorio multi-lenguaje (Rust, TypeScript y Python).

## Qué haría distinto

1. **Activar un *build* multiplataforma en CI más temprano:** postergar la deuda D-09 (compilación Android y pipeline de Release) hasta la Entrega 10 concentró riesgos de SDK/NDK, firma del APK y compatibilidad de dependencias en la última semana; hoy configuraría una compilación de humo en CI desde la Entrega 4 o 5.
2. **Declarar modelos de respuesta OpenAPI desde la creación de cada ruta:** en la Entrega 6 se priorizó entregar y probar los endpoints sociales usando `JSONResponse` manual, originando la deuda D-14; declarar `response_model` y `responses` en FastAPI desde el inicio habría mantenido `/openapi.json` y `openapi.yaml` alineados sin excepciones en el comparador.
3. **Validar latencia y *cold start* contra preproducción antes del cierre:** probar el cliente contra un despliegue gratuito real en una entrega intermedia habría revelado antes la necesidad de ajustar los *timeouts* de `ping.rs` y `sesion.rs` y comunicar mejor el estado de espera al usuario.
