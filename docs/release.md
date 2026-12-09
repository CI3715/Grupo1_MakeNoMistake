# Instaladores y Release automatizado (Entrega 10)

Este documento describe cómo se generan y publican los instaladores finales de
**Cuentas Claras** con GitHub Actions, desde una etiqueta `vX.Y.Z`, y cómo se
verifica el Release. Cubre la distribución para Windows, Linux y Android
(RNF-11), la instalación sin entornos adicionales (RNF-12) y los avisos de
licencias de terceros (RNF-22).

## 1. Archivos que participan

| Archivo | Función |
| :--- | :--- |
| `.github/workflows/release.yml` | Workflow que construye `.deb`, `.msi` y `.apk`, genera los avisos y publica el Release. |
| `scripts/version-release.py` | Verifica o fija la misma versión en `package.json`, `package-lock.json`, `tauri.conf.json`, `Cargo.toml` y `Cargo.lock`. |
| `scripts/firmar-apk.sh` | Alinea y firma el APK con el keystore del equipo y comprueba la huella del certificado. |
| `scripts/generar-third-party-notices.py` | Genera `THIRD-PARTY-NOTICES.md` desde `Cargo.lock` y `package-lock.json`. |
| `scripts/generar-notas-release.sh` | Genera las notas del Release con instrucciones y nombres de archivos. |
| `docs/firma-apk-android.md` | Contrato del keystore y de los secretos de Android (deuda D-003). |
| `docs/adr/ADR-019-despliegue-servidor-produccion-render.md` | Servidor de producción con HTTPS. |

## 2. Secretos del repositorio

El workflow necesita estos secretos en **Settings → Secrets and variables →
Actions** del repositorio `CI3715/Grupo1_MakeNoMistake`:

| Secreto | Uso |
| :--- | :--- |
| `ANDROID_KEYSTORE_BASE64` | Keystore PKCS12/JKS del equipo, codificado en Base64 en una sola línea. |
| `ANDROID_KEYSTORE_PASSWORD` | Contraseña del keystore. |
| `ANDROID_KEY_ALIAS` | Alias de la clave (`cuentas-claras`). |
| `ANDROID_KEY_PASSWORD` | Contraseña de la clave privada. |

`GITHUB_TOKEN` lo proporciona GitHub Actions; no se configura a mano. Ningún
secreto se escribe en el repositorio, en los instaladores ni en los registros del
workflow. El script de firma decodifica el keystore en un directorio temporal con
permisos `0600` y lo borra al terminar.

La huella pública del certificado Android está en `docs/firma-apk-android.md` y
el workflow la comprueba después de firmar. Si no coincide, el Release falla:
una firma distinta impediría actualizar sobre una versión anterior conservando
el libro.

## 3. Preparar una versión

La etiqueta debe ser `v<mayor>.<menor>.<parche>` y coincidir con la versión del
código. Para cambiar la versión en todos los archivos de una vez:

```bash
python3 scripts/version-release.py fijar 1.0.0
python3 scripts/version-release.py actual
python3 scripts/version-release.py verificar v1.0.0
```

Si la etiqueta no coincide, el primer trabajo del workflow falla antes de
compilar y muestra qué archivo quedó desactualizado.

## 4. Publicar

```bash
git add app/package.json app/package-lock.json app/src-tauri/tauri.conf.json \
  app/src-tauri/Cargo.toml app/src-tauri/Cargo.lock
git commit -s -m "chore(release): preparar la versión 1.0.0"
git tag -a v1.0.0 -m "Cuentas Claras 1.0.0"
git push origin main
git push origin v1.0.0
```

Al empujar la etiqueta se ejecuta `.github/workflows/release.yml`:

1. **Verificar**: comprueba que `v1.0.0` coincide con los cinco archivos de versión.
2. **Linux**: compila en `ubuntu-22.04` y publica `cuentas-claras_1.0.0_amd64.deb`.
3. **Windows**: compila en `windows-latest` y publica `cuentas-claras_1.0.0_x64.msi`.
4. **Android**: instala SDK/NDK, ejecuta `tauri android init`, compila el APK
   universal, lo firma y verifica la huella del certificado; publica
   `cuentas-claras_1.0.0_universal.apk`.
5. **Avisos**: genera `THIRD-PARTY-NOTICES.md` con las dependencias de Rust y npm.
6. **Publicar**: reúne los tres instaladores, `LICENSE.md`, los avisos y
   `SHA256SUMS`; crea el GitHub Release, lo marca como *latest*, genera
   atestaciones de procedencia y vuelve a descargar los archivos para comprobar
   las sumas SHA-256.

Los tres instaladores salen del **mismo commit** y de la misma etiqueta. Los
trabajos son independientes y se ejecutan en paralelo; si cualquiera falla, no se
publica el Release.

El workflow no modifica ni despliega el servidor: el servidor de producción ya
está publicado en Render con HTTPS (ADR-019) y estas tareas solo construyen y
publican la aplicación de escritorio y el APK.

## 5. Contenido del Release

Cada Release incluye:

- `cuentas-claras_<versión>_x64.msi`
- `cuentas-claras_<versión>_amd64.deb`
- `cuentas-claras_<versión>_universal.apk`
- `LICENSE.md` (Apache 2.0)
- `THIRD-PARTY-NOTICES.md` (RNF-22)
- `SHA256SUMS` (una suma por instalador)
- Notas del Release con instrucciones de instalación y verificación.

## 6. Verificación de una descarga

Descarga los archivos del Release y comprueba las sumas:

```bash
sha256sum -c SHA256SUMS
```

En Windows:

```powershell
Get-FileHash -Algorithm SHA256 .\cuentas-claras_1.0.0_x64.msi
```

Si el Release publica atestaciones de procedencia:

```bash
gh attestation verify cuentas-claras_1.0.0_amd64.deb \
  --repo CI3715/Grupo1_MakeNoMistake
```

Para el APK:

```bash
apksigner verify --print-certs cuentas-claras_1.0.0_universal.apk
```

La huella SHA-256 del certificado debe coincidir con la de
`docs/firma-apk-android.md`. Instalar siempre el APK firmado con ese mismo
certificado es lo que permite actualizar conservando el libro.

## 7. Instalación en una máquina limpia

El procedimiento detallado, con el aviso de SmartScreen, la verificación de las
sumas y la actualización en cada plataforma, está en
[`docs/manual-instalacion.md`](manual-instalacion.md). Los resultados de las
pruebas de instalación y el guion para repetirlas están en
[`docs/informe/pruebas-instalacion-entrega10.md`](informe/pruebas-instalacion-entrega10.md).

| Plataforma | Comando o acción | Dónde quedan los datos |
| :--- | :--- | :--- |
| Windows | Abrir el `.msi` y seguir el asistente. Si aparece SmartScreen por no estar firmado comercialmente, «Más información» → «Ejecutar de todas formas». | `%APPDATA%\com.cuentasclaras.desktop\` |
| Linux | `sudo apt install ./cuentas-claras_<versión>_amd64.deb` | `~/.local/share/com.cuentasclaras.desktop/` |
| Android | Abrir el `.apk` con la instalación de orígenes desconocidos habilitada. | Almacenamiento interno de la aplicación |

La máquina de prueba no debe tener Rust, Node, bases de datos ni otros servicios.
La aplicación debe arrancar, crear el libro local y funcionar sin conexión. El
servidor desplegado se usa solo para sesión, amistades, grupos y gastos
compartidos; nunca recibe cuentas, saldos, movimientos ni categorías (INV-16).

Para comprobar la actualización:

1. Instala una versión anterior y registra un movimiento.
2. Instala el nuevo instalador sobre la anterior.
3. Abre la aplicación y confirma que el movimiento y el libro siguen ahí.

En Android, la actualización exige el mismo `applicationId` y el mismo
certificado de firma.

## 8. Compilaciones manuales (sin GitHub Actions)

### Linux

```bash
cd app
npm ci
npm run tauri -- build --bundles deb --ci
ls src-tauri/target/release/bundle/deb
```

### Windows

En una máquina Windows con Rust y Node:

```powershell
cd app
npm ci
npm run tauri -- build --bundles msi --ci
```

El `.msi` queda en `src-tauri\target\release\bundle\msi`. Tauri descarga WiX
automáticamente. No es posible generar un `.msi` válido desde Linux.

### Android

Requiere JDK 17, SDK y NDK de Android, y los targets de Rust para Android:

```bash
cd app
npm ci
npm run tauri -- android init --ci
npm run tauri -- android build --apk --ci
```

El APK sin firmar queda bajo `src-tauri/gen/android/app/build/outputs/apk/`.
Para firmarlo:

```bash
bash scripts/firmar-apk.sh <apk-sin-firmar> dist/cuentas-claras.apk
```

El CLI de Tauri 2.12 genera el proyecto con `compileSdk`/`targetSdk` 37, AGP
9.3.1 y NDK `29.0.13846066`. La API 37 se publica con la notación nueva de
versión menor (`platforms;android-37.0`, `37.1` y `37.2`), así que el workflow
instala `platforms;android-37.2`, `build-tools;36.0.0` (el valor por defecto de
AGP 9.3.1) y ese NDK, y añade `compileSdkMinor = 2` al proyecto generado para
compilar contra `android-37.2`. `targetSdk` se queda en 37 porque AGP 9.3 solo
admite la API mayor.

AGP 9.3.1 está probado hasta la API 37.1 y avisa, sin fallar, al compilar
contra la 37.2; la resolución de `android-37.2` y el procesado de recursos se
verificaron en local con Gradle 9.6.1. Si se actualiza el CLI de Tauri, hay que
revisar esas versiones en el proyecto Android generado.

En Android, `reqwest` se compila con `rustls` (`ring` y raíces de webpki)
porque no hay OpenSSL del sistema que cross-compilar; en escritorio se
mantiene `native-tls`. La diferencia se declara por target en
`app/src-tauri/Cargo.toml`.

## 9. Generar los avisos localmente

```bash
(cd app && npm ci --ignore-scripts)
cargo fetch --locked --manifest-path app/src-tauri/Cargo.toml
python3 scripts/generar-third-party-notices.py \
  --salida THIRD-PARTY-NOTICES.md \
  --version 1.0.0
```

El archivo incluye todas las dependencias externas de Rust y las dependencias de
producción de npm, con versión, licencia y repositorio, más los textos completos de
las licencias encontradas en los paquetes de origen. Los crates propios del
workspace no se listan porque están cubiertos por `LICENSE.md`.

## 10. Limitaciones conocidas

- El `.msi` no está firmado con un certificado comercial; Windows puede mostrar
  SmartScreen. Se documenta en las notas del Release.
- No se publica en Google Play ni en Microsoft Store (fuera de alcance).
- Las claves de firma dependen de los secretos del repositorio. Si se pierden, no
  se pueden publicar actualizaciones de Android que conserven el libro.
- La compilación de Windows y Android se valida en GitHub Actions, no en el
  entorno Linux de desarrollo.
