# Manual de instalación

**Cuentas Claras** se distribuye como aplicación de escritorio para Windows y
Linux y como aplicación para Android. Esta guía cubre la descarga, la
verificación, la instalación, la actualización y la desinstalación en las tres
plataformas.

La aplicación funciona completa sin conexión y sin crear una cuenta: el libro
personal (cuentas, saldos, movimientos, tasas y categorías) se guarda solo en el
dispositivo. El servidor se usa únicamente para el registro opcional y para los
gastos compartidos; nunca recibe datos del libro personal.

## 1. Qué se descarga

Cada versión se publica en la página de Releases del repositorio:

<https://github.com/CI3715/Grupo1_MakeNoMistake/releases>

| Plataforma | Archivo | Uso |
| :--- | :--- | :--- |
| Windows 10/11 de 64 bits | `cuentas-claras_<versión>_x64.msi` | Instalador del escritorio. |
| Linux de 64 bits (Debian/Ubuntu) | `cuentas-claras_<versión>_amd64.deb` | Paquete de la aplicación. |
| Android 7.0 o superior | `cuentas-claras_<versión>_universal.apk` | Aplicación para el teléfono o la tableta. |

El Release incluye además `LICENSE.md`, `THIRD-PARTY-NOTICES.md` y
`SHA256SUMS`. Los tres instaladores se compilan desde el mismo commit y la misma
etiqueta.

No hay instalador para macOS. Tampoco hace falta instalar Rust, Node.js,
PostgreSQL ni ningún otro servicio: los instaladores ya traen todo lo necesario.

## 2. Verificar la descarga

Antes de instalar, comprueba que el archivo llegó completo y no fue alterado.
Descarga también `SHA256SUMS` y colócalo en la misma carpeta que el instalador.

### Windows (PowerShell)

```powershell
Get-FileHash -Algorithm SHA256 .\cuentas-claras_<versión>_x64.msi
```

Compara el valor con la línea correspondiente de `SHA256SUMS`.

### Linux

```bash
sha256sum -c SHA256SUMS
```

Si el archivo no coincide, vuelve a descargarlo desde la página oficial del
Release y no lo instales.

### Android

```bash
sha256sum -c SHA256SUMS
```

Para comprobar además la firma del APK, con las herramientas de Android:

```bash
apksigner verify --print-certs cuentas-claras_<versión>_universal.apk
```

La huella SHA-256 del certificado debe coincidir con la publicada en
[`docs/firma-apk-android.md`](../firma-apk-android.md). Instalar siempre un APK
firmado con ese mismo certificado es lo que permite actualizar sin perder el
libro.

## 3. Instalación en Windows

Requisitos: Windows 10 u 11 de 64 bits.

1. Descarga y verifica el archivo `.msi`.
2. Abre el instalador con doble clic.
3. Si Windows pide permisos de administrador, acéptalos.
4. Sigue el asistente hasta «Instalar» y luego «Finalizar».

### Aviso de SmartScreen

El instalador no está firmado con un certificado comercial, así que Windows
puede mostrar un aviso azul con el texto **«Windows protegió tu PC»** (en inglés,
*Windows protected your PC*). Es el comportamiento esperado de SmartScreen ante
un editor desconocido; no significa que el archivo esté dañado.

Para continuar:

1. Pulsa **«Más información»** (*More info*).
2. Pulsa **«Ejecutar de todas formas»** (*Run anyway*).

Comprueba antes la suma SHA-256 del archivo: si coincide con la del Release, el
instalador es el publicado por el proyecto.

### Dónde quedan los datos

`%APPDATA%\com.cuentasclaras.desktop\cuentas_claras.db`

La base y sus archivos auxiliares (`-wal` y `-shm`) son locales. No los muevas
ni los edites con la aplicación abierta.

### Desinstalar en Windows

Configuración → Aplicaciones → Aplicaciones instaladas → **Cuentas Claras** →
Desinstalar. La carpeta de datos se conserva para no borrar el libro por error.
Si quieres eliminar también los datos, borra la carpeta indicada arriba después
de desinstalar y de haber exportado una copia de seguridad si la necesitas.

## 4. Instalación en Linux

Requisitos: distribución de 64 bits compatible con Debian, como Ubuntu 22.04 o
posterior o Debian 12 o posterior. El paquete declara sus dependencias:
`libwebkit2gtk-4.1-0` y `libgtk-3-0`.

1. Descarga y verifica el archivo `.deb`.
2. Instálalo desde la terminal, en la carpeta donde lo descargaste:

   ```bash
   sudo apt install ./cuentas-claras_<versión>_amd64.deb
   ```

   Si usas otra herramienta:

   ```bash
   sudo dpkg -i cuentas-claras_<versión>_amd64.deb
   sudo apt --fix-broken install
   ```

3. Abre **Cuentas Claras** desde el menú de aplicaciones o ejecuta `app` en una
   terminal.

### Dónde quedan los datos

`~/.local/share/com.cuentasclaras.desktop/cuentas_claras.db`

### Desinstalar en Linux

```bash
sudo apt remove cuentas-claras
```

La carpeta de datos se conserva. Para borrar también el libro, elimina
`~/.local/share/com.cuentasclaras.desktop/` después de desinstalar y de exportar
una copia de seguridad si la necesitas.

## 5. Instalación en Android

Requisitos: Android 7.0 (API 24) o superior.

1. Descarga y verifica el archivo `.apk`.
2. Abre el APK desde el explorador de archivos o desde la notificación de
   descarga.
3. Si Android bloquea la instalación, permite **«Instalar apps desconocidas»**
   para la aplicación desde la que abriste el APK (el navegador o el explorador
   de archivos). El permiso es por aplicación; puedes revocarlo después.
4. Si Play Protect muestra un aviso por ser una aplicación de origen desconocido,
   elige continuar con la instalación después de comprobar la suma SHA-256.

### Actualizar en Android

Android solo acepta la actualización si el APK nuevo tiene el mismo
`applicationId` y está firmado con el mismo certificado que el instalado. El
proyecto firma todas las versiones con el certificado cuya huella está en
[`docs/firma-apk-android.md`](../firma-apk-android.md).

Si aparece **«Aplicación no instalada»**, casi siempre se debe a que el APK
instalado se firmó con otro certificado. La única salida es desinstalar la
versión anterior —lo que borra sus datos— después de exportar una copia de
seguridad.

### Dónde quedan los datos

En el almacenamiento interno privado de la aplicación. No son accesibles para
otras aplicaciones sin permisos especiales.

### Desinstalar en Android

Mantén pulsado el icono → **Información de la app** → **Desinstalar**. Android
elimina también los datos internos de la aplicación. Exporta una copia de
seguridad desde la pantalla **Copia de seguridad** antes de desinstalar si
quieres conservar el libro.

## 6. Primer arranque

1. Abre la aplicación. En el primer arranque crea la base local y siembra las
   categorías de fábrica.
2. Crea una cuenta con su moneda y saldo inicial.
3. Registra un gasto o un ingreso y comprueba el saldo y los informes.
4. No hace falta iniciar sesión ni tener conexión para estos pasos.

Si el equipo no tiene red, las pantallas del libro personal (cuentas,
movimientos, tasas, patrimonio, presupuestos e informes) funcionan con
normalidad. Las pantallas sociales avisan de que no hay conexión, sin bloquear
el resto de la aplicación.

## 7. Actualizar

| Plataforma | Cómo actualizar |
| :--- | :--- |
| Windows | Abre el `.msi` nuevo y sigue el asistente; se instala sobre la versión anterior. |
| Linux | `sudo apt install ./cuentas-claras_<versión nueva>_amd64.deb` |
| Android | Abre el `.apk` nuevo con el mismo certificado y confirma la actualización. |

El libro se guarda fuera del programa, en la carpeta de datos indicada para cada
plataforma, así que la actualización no lo borra. Aun así, antes de cambiar de
versión conviene exportar una copia de seguridad desde la aplicación.

## 8. Problemas frecuentes

| Síntoma | Causa probable | Qué hacer |
| :--- | :--- | :--- |
| SmartScreen muestra «Windows protegió tu PC». | El instalador no tiene firma comercial. | Verifica el SHA-256, pulsa «Más información» y «Ejecutar de todas formas». |
| `apt` indica dependencias incumplidas. | Falta `libwebkit2gtk-4.1-0` o `libgtk-3-0`. | Ejecuta `sudo apt --fix-broken install` y vuelve a instalar el `.deb`. |
| Android dice «Aplicación no instalada». | El APK está firmado con otro certificado o la versión instalada es incompatible. | Instala el APK oficial; si cambió la firma, exporta una copia, desinstala y vuelve a instalar. |
| Android bloquea la instalación. | Orígenes desconocidos deshabilitados. | Autoriza esa fuente en los ajustes y vuelve a abrir el APK. |
| Las pantallas sociales no conectan. | El servidor no está disponible o no hay red. | El libro personal sigue funcionando; reintenta cuando vuelva la conexión. |
| El antivirus marca el instalador. | Falso positivo por ser un binario joven sin firma comercial. | Comprueba el SHA-256 y la procedencia del Release antes de excluirlo. |

Las comprobaciones de instalación realizadas y el guion para repetirlas en una
máquina limpia están en
[`docs/informe/pruebas-instalacion-entrega10.md`](informe/pruebas-instalacion-entrega10.md).
