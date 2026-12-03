#!/usr/bin/env bash
# Comprueba que la interfaz no usa estilos en línea (Entrega 9, T1/T4), porque la CSP de producción
# (app/src-tauri/tauri.conf.json) no admite 'unsafe-inline' en estilos.
#
#   bash scripts/verificar-sin-estilos-en-linea.sh          # revisa el código fuente
#   bash scripts/verificar-sin-estilos-en-linea.sh --build  # además revisa app/out/ (tras `npm run build`)
set -u
RAIZ="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FUENTE="$RAIZ/app/app"
fallos=0

echo "1) Código fuente: atributos style={...} y bloques <style> en .tsx"
if grep -rnE --include='*.tsx' '(^|[[:space:]])style=|<style[ >]|dangerouslySetInnerHTML' "$FUENTE" --exclude-dir=node_modules; then
  echo "   FALLO: hay estilos en línea (arriba)."; fallos=1
else
  echo "   OK: ninguno."
fi

echo "2) CSP de producción: style-src sin 'unsafe-inline'"
LINEA="$(grep -m1 '"style-src"' "$RAIZ/app/src-tauri/tauri.conf.json")"
if echo "$LINEA" | grep -q "unsafe-inline"; then
  echo "   FALLO: la CSP de producción admite 'unsafe-inline': $LINEA"; fallos=1
else
  echo "   OK: $LINEA"
fi

if [ "${1:-}" = "--build" ]; then
  echo "3) Salida compilada (app/out): atributos style=\"...\" y etiquetas <style> en el HTML"
  SALIDA="$RAIZ/app/out"
  if [ ! -d "$SALIDA" ]; then
    echo "   FALLO: no existe $SALIDA; corre antes 'npm run build' en app/."; fallos=1
  elif grep -rnoE --include='*.html' '<[a-zA-Z][^>]*[[:space:]]style="[^"]*"|<style[ >]' "$SALIDA" | head -20 | grep .; then
    echo "   FALLO: el HTML exportado trae estilos en línea (arriba)."; fallos=1
  else
    echo "   OK: el HTML exportado no trae estilos en línea."
  fi
fi

[ "$fallos" -eq 0 ] && echo "Sin estilos en línea." || echo "Hay estilos en línea."
exit "$fallos"
