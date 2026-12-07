#!/usr/bin/env python3
"""Consulta, fija y verifica la versión de Cuentas Claras para una publicación.

La versión de la aplicación vive en cuatro archivos que deben avanzar juntos:

- ``app/package.json`` y ``app/package-lock.json`` (versión de npm)
- ``app/src-tauri/tauri.conf.json`` (versión del paquete Tauri)
- ``app/src-tauri/Cargo.toml`` y ``app/src-tauri/Cargo.lock`` (crate ``app``)

La etiqueta de Git debe ser ``v<mayor>.<menor>.<parche>`` y coincidir exactamente
con esos archivos; el workflow de release aborta si algo no coincide.

Uso:
    python3 scripts/version-release.py actual
    python3 scripts/version-release.py verificar v1.0.0
    python3 scripts/version-release.py fijar 1.0.0
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path
from typing import Callable

RAIZ_POR_DEFECTO = Path(__file__).resolve().parent.parent

PATRON_VERSION = re.compile(r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$")
PATRON_ETIQUETA = re.compile(r"^v((?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*))$")


class ErrorVersion(Exception):
    """Error de configuración de la versión, con un mensaje para la persona."""


def _leer_json(ruta: Path) -> dict:
    try:
        return json.loads(ruta.read_text(encoding="utf-8"))
    except FileNotFoundError as error:
        raise ErrorVersion(f"No existe el archivo {ruta}") from error
    except json.JSONDecodeError as error:
        raise ErrorVersion(f"El archivo {ruta} no es JSON válido: {error}") from error


def _leer_texto(ruta: Path) -> str:
    try:
        return ruta.read_text(encoding="utf-8")
    except FileNotFoundError as error:
        raise ErrorVersion(f"No existe el archivo {ruta}") from error


def _version_cargo_toml(texto: str, ruta: Path) -> str:
    seccion = re.search(r"(?ms)^\[package\]\s*$(.*?)(?=^\[|\Z)", texto)
    if seccion is None:
        raise ErrorVersion(f"El archivo {ruta} no tiene una sección [package].")
    version = re.search(r'(?m)^version\s*=\s*"([^"]+)"\s*$', seccion.group(1))
    if version is None:
        raise ErrorVersion(f"El archivo {ruta} no declara version en [package].")
    return version.group(1)


def versiones(raiz: Path) -> dict[str, str]:
    """Devuelve cada ubicación con la versión que declara."""
    paquete = _leer_json(raiz / "app" / "package.json")
    bloqueo = _leer_json(raiz / "app" / "package-lock.json")
    tauri = _leer_json(raiz / "app" / "src-tauri" / "tauri.conf.json")
    cargo = _leer_texto(raiz / "app" / "src-tauri" / "Cargo.toml")
    cargo_lock = _leer_texto(raiz / "app" / "src-tauri" / "Cargo.lock")

    lock_raiz = bloqueo.get("version")
    lock_paquete = bloqueo.get("packages", {}).get("", {}).get("version")
    app_lock = re.search(
        r'(?ms)^\[\[package\]\]\nname = "app"\nversion = "([^"]+)"', cargo_lock
    )

    return {
        "app/package.json": str(paquete.get("version", "")),
        "app/package-lock.json": str(lock_raiz or ""),
        'app/package-lock.json (packages[""])': str(lock_paquete or ""),
        "app/src-tauri/tauri.conf.json": str(tauri.get("version", "")),
        "app/src-tauri/Cargo.toml": _version_cargo_toml(cargo, raiz / "app" / "src-tauri" / "Cargo.toml"),
        'app/src-tauri/Cargo.lock (package "app")': app_lock.group(1) if app_lock else "",
    }


def _reemplazar_json(texto: str, ruta: Path, version: str) -> str:
    nuevo, cambios = re.subn(
        r'("version"\s*:\s*)"[^"]+"', rf'\g<1>"{version}"', texto, count=1
    )
    if cambios != 1:
        raise ErrorVersion(f"No se encontró la versión en {ruta}.")
    return nuevo


def _reemplazar_package_lock(texto: str, ruta: Path, version: str) -> str:
    nuevo, cambios = re.subn(
        r'(?m)^(\s*"version"\s*:\s*)"[^"]+"(,?)$',
        rf'\g<1>"{version}"\g<2>',
        texto,
        count=1,
    )
    if cambios != 1:
        raise ErrorVersion(f"No se encontró la versión raíz en {ruta}.")

    patron_paquete = re.compile(
        r'("packages"\s*:\s*\{\s*"":\s*\{\s*"name"\s*:\s*"app"\s*,\s*"version"\s*:\s*)"[^"]+"'
    )
    nuevo, cambios = patron_paquete.subn(rf'\g<1>"{version}"', nuevo, count=1)
    if cambios != 1:
        raise ErrorVersion(f"No se encontró la versión del paquete app en {ruta}.")
    return nuevo


def _reemplazar_cargo_toml(texto: str, ruta: Path, version: str) -> str:
    seccion = re.search(r"(?ms)^\[package\]\s*$(.*?)(?=^\[|\Z)", texto)
    if seccion is None:
        raise ErrorVersion(f"El archivo {ruta} no tiene una sección [package].")
    bloque = seccion.group(1)
    nuevo_bloque, cambios = re.subn(
        r'(?m)^version\s*=\s*"[^"]+"\s*$',
        f'version = "{version}"',
        bloque,
        count=1,
    )
    if cambios != 1:
        raise ErrorVersion(f"El archivo {ruta} no declara version en [package].")
    inicio, fin = seccion.span(1)
    return texto[:inicio] + nuevo_bloque + texto[fin:]


def _reemplazar_cargo_lock(texto: str, ruta: Path, version: str) -> str:
    nuevo, cambios = re.subn(
        r'(?ms)(^\[\[package\]\]\nname = "app"\nversion = ")[^"]+(")',
        rf'\g<1>{version}\g<2>',
        texto,
        count=1,
    )
    if cambios != 1:
        raise ErrorVersion(f"No se encontró el paquete app en {ruta}.")
    return nuevo


def fijar(raiz: Path, version: str) -> list[str]:
    if PATRON_VERSION.fullmatch(version) is None:
        raise ErrorVersion(
            f"La versión «{version}» no tiene el formato mayor.menor.parche (por ejemplo 1.0.0)."
        )

    archivos: list[tuple[Path, Callable[[str, Path, str], str]]] = [
        (raiz / "app" / "package.json", _reemplazar_json),
        (raiz / "app" / "package-lock.json", _reemplazar_package_lock),
        (raiz / "app" / "src-tauri" / "tauri.conf.json", _reemplazar_json),
        (raiz / "app" / "src-tauri" / "Cargo.toml", _reemplazar_cargo_toml),
        (raiz / "app" / "src-tauri" / "Cargo.lock", _reemplazar_cargo_lock),
    ]

    cambiados: list[str] = []
    for ruta, reemplazar in archivos:
        texto = ruta.read_text(encoding="utf-8")
        nuevo = reemplazar(texto, ruta, version)
        if nuevo != texto:
            ruta.write_text(nuevo, encoding="utf-8")
            cambiados.append(str(ruta.relative_to(raiz)))
    return cambiados


def verificar(raiz: Path, etiqueta: str) -> str:
    coincidencia = PATRON_ETIQUETA.fullmatch(etiqueta)
    if coincidencia is None:
        raise ErrorVersion(
            f"La etiqueta «{etiqueta}» no tiene el formato v<mayor>.<menor>.<parche> (por ejemplo v1.0.0)."
        )
    esperada = coincidencia.group(1)
    declaradas = versiones(raiz)
    distintas = {
        ubicacion: valor
        for ubicacion, valor in declaradas.items()
        if valor != esperada
    }
    if distintas:
        lineas = "\n".join(
            f"  {ubicacion}: {valor or '(vacío)'}" for ubicacion, valor in distintas.items()
        )
        raise ErrorVersion(
            f"La etiqueta {etiqueta} no coincide con la versión declarada en el código.\n"
            f"{lineas}\n\n"
            f"Antes de etiquetar, ejecuta:\n"
            f"  python3 scripts/version-release.py fijar {esperada}\n"
        )
    return esperada


def main() -> int:
    parser = argparse.ArgumentParser(description="Versión de Cuentas Claras para el release.")
    parser.add_argument(
        "--raiz",
        type=Path,
        default=RAIZ_POR_DEFECTO,
        help="Raíz del repositorio (por defecto, la del script).",
    )
    subcomandos = parser.add_subparsers(dest="comando", required=True)

    subcomandos.add_parser("actual", help="Muestra la versión declarada y sus ubicaciones.")

    verificar_parser = subcomandos.add_parser(
        "verificar", help="Comprueba que una etiqueta vX.Y.Z coincida con el código."
    )
    verificar_parser.add_argument("etiqueta")

    fijar_parser = subcomandos.add_parser(
        "fijar", help="Escribe la versión en todos los archivos."
    )
    fijar_parser.add_argument("version")

    argumentos = parser.parse_args()
    raiz = argumentos.raiz.resolve()

    try:
        if argumentos.comando == "actual":
            for ubicacion, valor in versiones(raiz).items():
                print(f"{ubicacion}: {valor or '(vacío)'}")
        elif argumentos.comando == "verificar":
            version = verificar(raiz, argumentos.etiqueta)
            print(f"Versión verificada: {version}")
        elif argumentos.comando == "fijar":
            cambiados = fijar(raiz, argumentos.version)
            if cambiados:
                print(f"Versión fijada en {argumentos.version}:")
                for ruta in cambiados:
                    print(f"  {ruta}")
            else:
                print(f"La versión ya era {argumentos.version}; no se modificó ningún archivo.")
    except ErrorVersion as error:
        print(f"Error: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
