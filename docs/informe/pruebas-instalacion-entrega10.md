# Pruebas de instalación de la Entrega 10

Comprueban que los instaladores publicados en el Release se pueden verificar,
instalar y usar en una máquina limpia, sin Rust, Node.js ni bases de datos, y
que la actualización conserva el libro. Complementan las
[pruebas manuales](pruebas-manuales-entrega10.md) y el
[manual de instalación](../manual-instalacion.md).

## 1. Entornos

| Entorno | Versión | Uso |
| :--- | :--- | :--- |
| Verificación de artefactos | Debian 13 (trixie), x86_64, `gh`, `dpkg-deb`, `sha256sum` | Sumas SHA-256, metadatos y contenido de los paquetes. |
| Linux de instalación | Debian/Ubuntu de 64 bits con `libwebkit2gtk-4.1-0` y `libgtk-3-0` | Instalación, arranque sin red y actualización del `.deb`. |
| Windows de instalación | Windows 10 u 11 de 64 bits, sin Rust ni Node.js | Instalación del `.msi`, aviso de SmartScreen y actualización. |
| Android de instalación | Android 7.0 o superior | Instalación del `.apk`, aviso de orígenes desconocidos y actualización con la misma firma. |

Release verificado: `v0.1.0`
(<https://github.com/CI3715/Grupo1_MakeNoMistake/releases/tag/v0.1.0>), anterior
a la etiqueta final. Repetir la tabla con los archivos de la etiqueta definitiva.

## 2. Resultados de la verificación de artefactos

| ID | Caso | Comprobación | Resultado |
| :--- | :--- | :--- | :--- |
| P-01 | Descargar `SHA256SUMS` y el `.deb`. | `sha256sum -c SHA256SUMS` sobre el `.deb`. | **Pasa**. Suma `717ed41b6e8f5b2798e2fdfae1bcfebc77589b9f120fe552de79498744b8b4e7`. |
| P-02 | Inspeccionar el `.deb` sin instalarlo. | `dpkg-deb -f` y `dpkg-deb -c`. | **Pasa**. Paquete `cuentas-claras` 0.1.0 amd64; depende de `libwebkit2gtk-4.1-0` y `libgtk-3-0`; incluye binario, iconos y lanzador de escritorio. |
| P-03 | Descargar el `.msi` y comprobar su suma. | `sha256sum` contra `SHA256SUMS`. | **Pasa**. Suma `9a494b068c15800597823f5723532ec422dbffc2aa1dbe7e8c6f5052d757b189`. |
| P-04 | Comprobar el `.apk` y su firma. | `sha256sum` y `apksigner verify --print-certs`. | **Pasa**. Suma `691847c88db2c90f6f45ac054402c9d47e0f2970861adf57b19046f64a982b01`; firma v2 + v3, un firmante, huella `96fe0ed8fe74fd1462a8ad651cacd58ef23e6f60d42cfe7741e53e6eab8485ba` (coincide con `docs/firma-apk-android.md`). |

La comprobación de la firma del APK requiere las herramientas de Android
(`apksigner`), no la máquina de instalación.

## 3. Resultados de instalación y uso

| ID | Caso | Pasos | Resultado esperado | Resultado |
| :--- | :--- | :--- | :--- | :--- |
| P-05 | Instalar el `.deb` en Linux limpio. | `sudo apt install ./cuentas-claras_<versión>_amd64.deb`; abrir desde el menú. | Instala sin compilar y abre la ventana. | **Pendiente**: el entorno de verificación no tiene `libwebkit2gtk-4.1-0`; no se puede ejecutar la interfaz. |
| P-06 | Primer arranque sin red. | Desconectar la red, abrir la app, crear una cuenta y un movimiento. | Crea el libro local; cuentas, movimientos e informes funcionan; las pantallas sociales avisan sin bloquear. | **Pendiente**. |
| P-07 | Informe de patrimonio con el comando nuevo. | Abrir **Patrimonio**, elegir «Por moneda» y la evolución mensual. | La composición y la línea de cierres muestran montos; si falta una tasa, se avisa y no se muestra un total incorrecto. | **Pendiente** (requiere P-05). |
| P-08 | Instalar el `.msi` en Windows limpio. | Abrir el instalador; en SmartScreen, «Más información» → «Ejecutar de todas formas». | Instala y abre la app; los datos quedan en `%APPDATA%\com.cuentasclaras.desktop\`. | **Pendiente**: no hay una máquina Windows disponible en este entorno. |
| P-09 | Instalar el `.apk` en Android. | Habilitar orígenes desconocidos, abrir el APK, confirmar el aviso de Play Protect. | Instala y abre la app; los datos quedan en el almacenamiento interno. | **Pendiente**: no hay un dispositivo Android disponible en este entorno. |
| P-10 | Actualizar conservando el libro. | Con la versión anterior instalada y un movimiento registrado, instalar el instalador nuevo sobre ella y abrir la app. | El movimiento y el libro siguen ahí. En Android, la actualización exige el mismo certificado. | **Pendiente** en las tres plataformas. |
| P-11 | Desinstalar. | Desinstalar desde cada plataforma. | Windows y Linux conservan la carpeta de datos; Android borra los datos internos. | **Pendiente**. |

## 4. Guion para completar P-05 a P-11

Anotar fecha, versión (etiqueta y commit), sistema operativo y resultado de cada
paso. Usar una máquina o dispositivo sin Rust, Node.js ni PostgreSQL.

### Linux

1. Descargar el `.deb`, `SHA256SUMS` y comprobar la suma.
2. Instalar con `apt` y abrir **Cuentas Claras** desde el menú.
3. Sin red, crear una cuenta en USD con saldo 100,00 y registrar un gasto de
   12,30.
4. Abrir **Patrimonio**: comprobar la composición por cuenta y por moneda y la
   evolución mensual. Añadir una cuenta en otra moneda sin tasa y comprobar que
   el cierre dice qué tasa falta y no muestra total.
5. Cerrar, reabrir y confirmar que los datos siguen ahí.
6. Instalar el `.deb` de la versión nueva sobre la anterior y comprobar que el
   movimiento sigue.
7. Desinstalar con `apt remove` y confirmar que la carpeta
   `~/.local/share/com.cuentasclaras.desktop/` se conserva.

### Windows

1. Descargar el `.msi` y comprobar su suma con `Get-FileHash`.
2. Abrir el instalador y recorrer SmartScreen como se describe en el manual.
3. Repetir los pasos 3 a 5 de Linux.
4. Instalar el `.msi` nuevo sobre el anterior y comprobar que el libro sigue.
5. Desinstalar desde Configuración y confirmar que
   `%APPDATA%\com.cuentasclaras.desktop\` se conserva.

### Android

1. Descargar el `.apk` y comprobar la suma y, si es posible, la firma con
   `apksigner`.
2. Habilitar la instalación desde esa fuente y abrir el APK.
3. Repetir los pasos 3 a 5 de Linux, incluido el informe de patrimonio.
4. Instalar el APK nuevo con el mismo certificado y comprobar que el libro
   sigue.
5. Exportar una copia de seguridad, desinstalar y confirmar que Android borra
   los datos internos.

## 5. Criterio de cierre

La Entrega 10 se considera verificada en instalación cuando P-01 a P-11 pasan en
las tres plataformas. Mientras alguna fila siga pendiente, el manual de
instalación describe el procedimiento, pero no se afirma que esa plataforma se
haya probado en una máquina limpia.
