#!/usr/bin/env bash
# Genera las notas de un GitHub Release de Cuentas Claras.
#
# Uso: bash scripts/generar-notas-release.sh <etiqueta> <version> <commit>
# Ejemplo: bash scripts/generar-notas-release.sh v1.0.0 1.0.0 "$(git rev-parse HEAD)"
set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "Uso: $0 <etiqueta> <version> <commit>" >&2
  exit 1
fi

ETIQUETA="$1"
VERSION="$2"
COMMIT="$3"

cat <<EOF
# Cuentas Claras $VERSION

Release generado automáticamente desde la etiqueta \`$ETIQUETA\` y el commit
\`$COMMIT\`, con el mismo código fuente para las tres plataformas.

## Instaladores

| Plataforma | Archivo | Requisitos |
| --- | --- | --- |
| Windows | \`cuentas-claras_${VERSION}_x64.msi\` | Windows 10 o posterior |
| Linux | \`cuentas-claras_${VERSION}_amd64.deb\` | Ubuntu o Debian con gestor de paquetes |
| Android | \`cuentas-claras_${VERSION}_universal.apk\` | Android reciente, APK firmado con el keystore del equipo |

## Instalación

- **Windows:** abre el \`.msi\` y sigue el asistente. Si Windows pide confirmación de
  administrador (UAC), acéptala: es el comportamiento normal de un instalador
  \`.msi\`. Si aparece el aviso de SmartScreen por no estar firmado con un
  certificado comercial, elige «Más información» y «Ejecutar de todas formas».
- **Linux:** \`sudo apt install ./cuentas-claras_${VERSION}_amd64.deb\`. La aplicación
  aparece en el menú de aplicaciones.
- **Android:** habilita la instalación de aplicaciones de origen desconocido para el
  navegador o gestor de archivos y abre el \`.apk\`. El APK está firmado con el
  keystore del equipo (huella en \`docs/firma-apk-android.md\`).

Instalar una versión nueva sobre una anterior conserva el libro local del usuario.
En Linux los datos viven en \`~/.local/share/com.cuentasclaras.desktop/\`; en Windows en
\`%APPDATA%\\com.cuentasclaras.desktop\\\`; en Android en el almacenamiento interno de la
aplicación.

## Servidor

La aplicación usa el servidor compartido desplegado en
https://cuentas-claras-servidor.onrender.com con HTTPS. Las funciones personales y
los informes siguen funcionando sin conexión y con el servidor apagado.

## Verificación

El Release incluye:

- \`LICENSE.md\`: licencia Apache 2.0 del proyecto.
- \`THIRD-PARTY-NOTICES.md\`: dependencias de terceros y sus licencias (RNF-22).
- \`SHA256SUMS\`: suma SHA-256 de cada instalador.

Comprueba las descargas desde la carpeta donde están los archivos:

\`\`\`bash
sha256sum -c SHA256SUMS
\`\`\`

En Windows puedes comparar con \`Get-FileHash -Algorithm SHA256 <archivo>\`. Si el
repositorio publica atestaciones de procedencia, también puedes ejecutar:

\`\`\`bash
gh attestation verify cuentas-claras_${VERSION}_amd64.deb --repo CI3715/Grupo1_MakeNoMistake
\`\`\`

## Contenido del release

- \`cuentas-claras_${VERSION}_x64.msi\`
- \`cuentas-claras_${VERSION}_amd64.deb\`
- \`cuentas-claras_${VERSION}_universal.apk\`
- \`LICENSE.md\`
- \`THIRD-PARTY-NOTICES.md\`
- \`SHA256SUMS\`

Los instaladores se construyeron en GitHub Actions desde el mismo commit y no
incluyen claves ni secretos. El libro personal nunca se envía al servidor (INV-16).
EOF
