# Aporte a la sección 5 — Desafíos del proyecto y cómo los superamos (Ángel)

1. **Integridad de las fronteras arquitectónicas frente a entregas semanales (acoplamiento accidental).**
   *Problema:* Al integrar funcionalidades transversales como el cifrado (Entrega 8), los presupuestos (Entrega 9) y la URL de producción HTTPS (Entrega 10), existía el riesgo constante de introducir dependencias prohibidas en `dominio`/`aplicacion`, literales de red fuera de los módulos autorizados o lógica de negocio en la interfaz.
   *Qué se intentó:* Revisiones manuales en Pull Requests, insuficientes para detectar dependencias transitivas o referencias accidentales (por ejemplo, una prueba con un literal `https://` colocada en `src/sesion/pruebas.rs` en lugar de `src/sesion.rs`).
   *Qué funcionó:* Apoyarse en el workspace de Cargo (ADR-005) y en la suite automatizada `tests/arquitectura.rs`, junto con `clippy -D warnings` y los scripts `verificar-entrega*.sh` antes de cada fusión. Convertir las restricciones arquitectónicas (INV-03, INV-16, RNF-01) en pruebas ejecutables sostuvo un bajo acoplamiento verificable.

2. **Exactitud monetaria multimoneda y manejo de tasas faltantes en división de gastos y presupuestos.**
   *Problema:* Tanto el reparto de gastos compartidos en el servidor (Entrega 6) como la valoración histórica de gastos en moneda base para presupuestos (Entrega 9) exigían exactitud al céntimo (INV-03, INV-07, RNF-08) y prohibían mostrar cifras silenciosamente incorrectas cuando faltara una tasa de cambio (RF-CAM-04).
   *Qué se intentó:* Ejemplos manuales de casos nominales, que no cubrían bordes sutiles en el reparto de residuos ni tasas con fecha posterior al gasto o eliminadas.
   *Qué funcionó:* Modelar todos los montos con `Decimal` (`rust_decimal` en Rust y `Decimal`/`NUMERIC(14, 2)` en Python/PostgreSQL), complementar las pruebas unitarias con **pruebas basadas en propiedades (`Hypothesis`)** sobre invariantes de suma exacta y balance cero, y devolver estados explícitos de tasa faltante en lugar de ceros o aproximaciones.

3. **Protección de la base compartida en Supabase frente a pruebas de integración destructivas.**
   *Problema:* Al adoptar una base PostgreSQL compartida en Supabase (Entrega 7, ADR-016), ejecutar localmente `pytest` contra la cadena equivocada podía vaciar tablas compartidas con `TRUNCATE`.
   *Qué se intentó:* Documentar en el README qué variable de entorno usar para pruebas locales (`CUENTAS_CLARAS_DB_URL_PRUEBAS`).
   *Qué funcionó:* Incorporar la salvaguarda automatizada `verificar_no_supabase` en el arnés de pruebas del servidor (commits `0df5289` y `99e8347`), que inspecciona la URL antes de cualquier limpieza y aborta si apunta a Supabase, respaldada por sus propias pruebas.

4. **Despliegue gratuito con HTTPS, arranque en frío (*cold start*) y firma segura del APK Android.**
   *Problema:* Desplegar el servidor sin costo (RES-04) con TLS válido (RNF-06) implicaba el reposo automático de instancias gratuitas (~30–50 s de arranque en frío), mientras que la firma del `.apk` en GitHub Actions (D-003) exigía proteger el *keystore* sin subir claves al repositorio y validar la huella SHA-256 en CI.
   *Qué se intentó:* Mantener los *timeouts* originales del cliente (`5 s` en `ping.rs` y `20 s` en `sesion.rs`), que fallaban ante un *cold start* de Render sumado al *hashing* Argon2id y la latencia a Supabase; y comparar directamente la huella de `apksigner` (minúsculas sin `:`) contra el formato de `keytool` (mayúsculas con `:`).
   *Qué funcionó:* Empaquetar el servidor con `servidor/Dockerfile` y `render.yaml` (ADR-019), ampliar los *timeouts* del cliente (`45 s` y `60 s`) conservando `CUENTAS_CLARAS_URL` para desarrollo local, cargar el *keystore* PKCS12 en Base64 en GitHub Actions Secrets con respaldo privado del equipo, y normalizar las huellas en `scripts/firmar-apk.sh` con limpieza segura de temporales (`trap`).

5. **Coordinación de integraciones paralelas en un equipo de cinco personas.**
   *Problema:* Al avanzar en paralelo dominio, aplicación, persistencia, servidor e interfaz (especialmente en las Entregas 2, 3, 5 y 6), las diferencias en firmas de puertos, nombres de campos o contratos OpenAPI provocaban conflictos de fusión de última hora.
   *Qué se intentó:* Integrar ramas largas al cierre de la semana directamente sobre `main`.
   *Qué funcionó:* Acordar primero los contratos (rasgos en `aplicacion::puertos`, especificación `servidor/openapi.yaml` y vectores compartidos), escribir catálogos de pruebas ejecutables por adelantado para guiar la implementación e integrar mediante Pull Requests pequeños y verificados por capas.
