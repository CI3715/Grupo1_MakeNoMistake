#!/usr/bin/env bash
# Mide los informes con un libro de 50.000 movimientos (Entrega 10, John - pasos 2 y 6).
#
# Ejecutar desde cualquier carpeta del repositorio:   bash scripts/medir-informes.sh
#
# Qué hace: compila en modo release y corre la prueba `rendimiento_informes`, que genera
# el libro con `herramientas/generar_libro_grande.py` (determinista, semilla 42), lo
# importa en un SQLite temporal con el mismo cableado que la app y mide gasto por
# categoría, evolución mensual y avance de presupuestos de un año. Falla si alguno tarda
# 1 segundo o más. Imprime los tiempos.
#
# Para guardar también el libro y compartirlo con el equipo (por ejemplo, para importarlo
# en la app instalada desde Copia de seguridad → Importar):
#   python3 herramientas/generar_libro_grande.py --salida libro-50000.txt
#
# Requisitos: Rust (cargo) y Python 3.9+. No usa red ni el servidor.

set -eu
export PATH="$HOME/.cargo/bin:$PATH"
RAIZ="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

cd "$RAIZ/app/src-tauri"
cargo test --release -p infraestructura --test rendimiento_informes -- --ignored --nocapture
