# Firma del instalador Android (`.apk`) — Entrega 10 (D-003)

Este documento define el contrato entre el keystore del equipo y el workflow de
GitHub Actions (`release.yml`) para firmar el instalador `.apk` de **Cuentas Claras**
sin almacenar claves ni contraseñas en el repositorio ni en el instalador.

## 1. Certificado del equipo

- **Formato:** PKCS12 (`.jks`), RSA 4096 bits, `SHA256withRSA`, validez de 10.000 días.
- **Alias:** `cuentas-claras`
- **Huella pública SHA-256 del certificado:**
  `96:FE:0E:D8:FE:74:FD:14:62:A8:AD:65:1C:AC:D5:8E:F2:3E:6F:60:D4:2C:FE:77:41:E5:3E:6E:AB:84:85:BA`

Usar siempre el mismo certificado garantiza que instalar una versión nueva de
Cuentas Claras sobre una anterior en Android **conserve intacto el libro local del
usuario** (`cuentas_claras.db`), requisito de la Entrega 10 (secciones 2.2 y 2.4).

## 2. Secretos en GitHub Actions

Las claves y contraseñas viven únicamente en **Settings → Secrets and variables →
Actions** del repositorio `CI3715/Grupo1_MakeNoMistake`:

| Secreto | Descripción |
| :--- | :--- |
| `ANDROID_KEYSTORE_BASE64` | Contenido del archivo keystore codificado en Base64 (una sola línea). |
| `ANDROID_KEYSTORE_PASSWORD` | Contraseña del almacén del keystore. |
| `ANDROID_KEY_ALIAS` | Alias de la clave privada (`cuentas-claras`). |
| `ANDROID_KEY_PASSWORD` | Contraseña de la clave privada. |

## 3. Uso en el workflow de GitHub Actions (`release.yml`)

Después de generar el APK sin firmar con `cargo tauri android build --apk`, el
workflow invoca `scripts/firmar-apk.sh`, que:

1. Valida las 4 variables de entorno sin imprimir ningún valor.
2. Decodifica el keystore en un directorio temporal con permisos `0600` y lo
   borra automáticamente al terminar (`trap EXIT`).
3. Alinea el paquete con `zipalign -f -p 4`.
4. Firma el APK con `apksigner sign` pasando las contraseñas por entorno (`env:`),
   nunca como argumentos visibles en la línea de comandos.
5. Verifica la firma y el certificado resultante con `apksigner verify --verbose`.
6. Si se define `ANDROID_CERT_SHA256_ESPERADA`, compara la huella SHA-256 del
   certificado con la de la sección 1 y aborta si no coincide. El workflow de
   release pasa la huella esperada, de modo que un keystore equivocado no puede
   publicar un APK que rompa la actualización. La comparación ignora los dos
   puntos, los espacios y las mayúsculas, porque `apksigner` imprime la huella
   sin separadores y en minúsculas.

Ejemplo de paso en `release.yml`:

```yaml
- name: Firmar y verificar APK de release
  env:
    ANDROID_KEYSTORE_BASE64: ${{ secrets.ANDROID_KEYSTORE_BASE64 }}
    ANDROID_KEYSTORE_PASSWORD: ${{ secrets.ANDROID_KEYSTORE_PASSWORD }}
    ANDROID_KEY_ALIAS: ${{ secrets.ANDROID_KEY_ALIAS }}
    ANDROID_KEY_PASSWORD: ${{ secrets.ANDROID_KEY_PASSWORD }}
    ANDROID_CERT_SHA256_ESPERADA: "96:FE:0E:D8:FE:74:FD:14:62:A8:AD:65:1C:AC:D5:8E:F2:3E:6F:60:D4:2C:FE:77:41:E5:3E:6E:AB:84:85:BA"
  run: |
    APK_SIN_FIRMAR="$(find app/src-tauri/gen/android/app/build/outputs/apk/universal/release -name '*-unsigned.apk' | head -n 1)"
    bash scripts/firmar-apk.sh "$APK_SIN_FIRMAR" "dist/cuentas-claras-${GITHUB_REF_NAME}.apk"
```

## 4. Verificación manual de un APK del Release

Cualquier integrante puede comprobar que un `.apk` publicado está firmado con el
certificado oficial del equipo comparando su huella SHA-256 con la de la sección 1:

```bash
apksigner verify --print-certs cuentas-claras-v1.0.0.apk
```
