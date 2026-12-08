#!/usr/bin/env bash
# Firma y verifica un APK de release de Cuentas Claras usando el keystore del equipo
# almacenado en los secretos del repositorio (Entrega 10, deuda D-003).
#
# Uso:
#   bash scripts/firmar-apk.sh <ruta_apk_sin_firmar> <ruta_apk_firmado>
#
# Variables de entorno requeridas (nunca se imprimen ni se guardan en el código):
#   ANDROID_KEYSTORE_BASE64   Contenido del keystore PKCS12/JKS codificado en Base64
#   ANDROID_KEYSTORE_PASSWORD Contraseña del almacén (keystore)
#   ANDROID_KEY_ALIAS         Alias de la clave privada dentro del keystore
#   ANDROID_KEY_PASSWORD      Contraseña de la clave privada
#
# Variable opcional:
#   ANDROID_CERT_SHA256_ESPERADA  Huella SHA-256 del certificado del equipo. Si se
#                                 define, la firma se rechaza cuando no coincide;
#                                 así una actualización no rompe el libro del usuario.
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "Uso: $0 <ruta_apk_sin_firmar> <ruta_apk_firmado>" >&2
  exit 1
fi

APK_ENTRADA="$1"
APK_SALIDA="$2"

if [ ! -f "$APK_ENTRADA" ]; then
  echo "Error: no existe el APK de entrada: $APK_ENTRADA" >&2
  exit 1
fi

for var in ANDROID_KEYSTORE_BASE64 ANDROID_KEYSTORE_PASSWORD ANDROID_KEY_ALIAS ANDROID_KEY_PASSWORD; do
  if [ -z "${!var:-}" ]; then
    echo "Error: falta la variable de entorno obligatoria $var." >&2
    exit 1
  fi
done

# Localizar build-tools de Android (zipalign y apksigner)
SDK_DIR="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
if [ -z "$SDK_DIR" ] || [ ! -d "$SDK_DIR/build-tools" ]; then
  echo "Error: ANDROID_HOME o ANDROID_SDK_ROOT no apunta a un SDK de Android válido." >&2
  exit 1
fi

BUILD_TOOLS_DIR="$(find "$SDK_DIR/build-tools" -mindepth 1 -maxdepth 1 -type d | sort -V | tail -n 1)"
ZIPALIGN="$BUILD_TOOLS_DIR/zipalign"
APKSIGNER="$BUILD_TOOLS_DIR/apksigner"

if [ ! -x "$ZIPALIGN" ] || [ ! -x "$APKSIGNER" ]; then
  echo "Error: no se encontraron zipalign y apksigner en $BUILD_TOOLS_DIR." >&2
  exit 1
fi

# Directorio temporal con limpieza garantizada al salir
TMP_DIR="$(mktemp -d)"
limpiar() {
  rm -rf "$TMP_DIR"
}
trap limpiar EXIT INT TERM

KEYSTORE_TMP="$TMP_DIR/release.jks"
APK_ALINEADO="$TMP_DIR/aligned.apk"

# Decodificar keystore en Base64 (compatible con GNU y BSD base64)
if base64 --help 2>&1 | grep -q -- '--decode'; then
  printf '%s' "$ANDROID_KEYSTORE_BASE64" | tr -d '\r\n' | base64 --decode >"$KEYSTORE_TMP"
else
  printf '%s' "$ANDROID_KEYSTORE_BASE64" | tr -d '\r\n' | base64 -D >"$KEYSTORE_TMP"
fi
chmod 600 "$KEYSTORE_TMP"

mkdir -p "$(dirname "$APK_SALIDA")"

echo "1) Alineando APK con zipalign..."
"$ZIPALIGN" -f -p 4 "$APK_ENTRADA" "$APK_ALINEADO"

echo "2) Firmando APK con apksigner (v2 + v3; minSdk 24)..."
"$APKSIGNER" sign \
  --ks "$KEYSTORE_TMP" \
  --ks-key-alias "$ANDROID_KEY_ALIAS" \
  --ks-pass env:ANDROID_KEYSTORE_PASSWORD \
  --key-pass env:ANDROID_KEY_PASSWORD \
  --out "$APK_SALIDA" \
  "$APK_ALINEADO"

echo "3) Verificando firma del APK resultante..."
VERIFICACION="$("$APKSIGNER" verify --verbose --print-certs "$APK_SALIDA")"
printf '%s\n' "$VERIFICACION"

# Normaliza una huella SHA-256 para compararla sin depender del formato:
# apksigner la imprime sin separadores y en minúsculas, y el equipo la define
# con dos puntos y en mayúsculas. Se ignoran ':', espacios y mayúsculas.
normalizar_huella() {
  printf '%s' "$1" | tr -d '[:space:]:' | tr '[:lower:]' '[:upper:]'
}

HUELLA_ESPERADA="${ANDROID_CERT_SHA256_ESPERADA:-}"
if [ -n "$HUELLA_ESPERADA" ]; then
  HUELLA="$(printf '%s\n' "$VERIFICACION" | sed -n 's/.*certificate SHA-256 digest: //p' | head -n 1)"
  if [ -z "$HUELLA" ]; then
    echo "Error: no se encontró la huella SHA-256 del certificado en la salida de apksigner." >&2
    exit 1
  fi
  if [ "$(normalizar_huella "$HUELLA")" != "$(normalizar_huella "$HUELLA_ESPERADA")" ]; then
    echo "Error: la huella SHA-256 del certificado no coincide con la del equipo." >&2
    echo "  esperada: $HUELLA_ESPERADA" >&2
    echo "  obtenida: $HUELLA" >&2
    echo "Instalar esta versión sobre una anterior no conservaría el libro." >&2
    exit 1
  fi
  echo "4) Huella del certificado verificada: $HUELLA"
fi

echo "APK firmado y verificado correctamente en: $APK_SALIDA"
