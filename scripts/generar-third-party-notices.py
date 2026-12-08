#!/usr/bin/env python3
"""Genera THIRD-PARTY-NOTICES.md a partir de los archivos de bloqueo.

El archivo resultante acompaña a cada Release (RNF-22) y enumera las dependencias
de terceros que se compilan o empaquetan en Cuentas Claras:

- componentes de Rust resueltos por ``Cargo.lock`` (vía ``cargo metadata``);
- paquetes de npm de producción resueltos por ``app/package-lock.json``.

Además de la tabla de componentes, incluye los textos completos de las licencias
encontradas en los paquetes de origen, deduplicados. Los paquetes propios del
workspace (``dominio``, ``aplicacion``, ``infraestructura`` y ``app``) no
aparecen: la licencia del proyecto está en ``LICENSE.md``.

Uso:
    python3 scripts/generar-third-party-notices.py --salida THIRD-PARTY-NOTICES.md
"""

from __future__ import annotations

import argparse
import hashlib
import html
import json
import os
import re
import subprocess
import sys
from pathlib import Path
from typing import Any

RAIZ_POR_DEFECTO = Path(__file__).resolve().parent.parent
PATRON_ARCHIVO_LICENCIA = re.compile(r"(?i)^(licen[cs]e|copying|notice)")


class ErrorAvisos(Exception):
    """Error al reunir la información de las dependencias."""


def _version_del_proyecto(raiz: Path) -> str:
    try:
        datos = json.loads((raiz / "app" / "package.json").read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ErrorAvisos(f"No se pudo leer app/package.json: {error}") from error
    version = datos.get("version")
    if not isinstance(version, str) or not version:
        raise ErrorAvisos("app/package.json no declara una versión.")
    return version


def _commit_actual(raiz: Path) -> str:
    if os.environ.get("GITHUB_SHA"):
        return os.environ["GITHUB_SHA"]
    try:
        return subprocess.run(
            ["git", "rev-parse", "HEAD"],
            cwd=raiz,
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return "desconocido"


def _escapar_celda(valor: str) -> str:
    return " ".join(valor.replace("|", "\\|").split())


def _textos_de_licencia(directorio: Path | None) -> list[tuple[str, str]]:
    """Devuelve (huella, texto) de los LICENSE/COPYING/NOTICE de un paquete."""
    if directorio is None:
        return []
    try:
        archivos = sorted(directorio.iterdir())
    except OSError:
        return []

    textos: list[tuple[str, str]] = []
    for archivo in archivos:
        if not archivo.is_file() or not PATRON_ARCHIVO_LICENCIA.match(archivo.name):
            continue
        try:
            texto = archivo.read_text(encoding="utf-8", errors="replace").strip()
        except OSError:
            continue
        if not texto or len(texto) > 200_000:
            continue
        huella = hashlib.sha256(texto.encode("utf-8")).hexdigest()
        textos.append((huella, texto))
    return textos


def _repositorio_npm(raiz: Path, clave: str) -> str:
    ruta = raiz / "app" / clave / "package.json"
    try:
        datos = json.loads(ruta.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return ""
    repositorio = datos.get("repository")
    if isinstance(repositorio, dict):
        repositorio = repositorio.get("url")
    if not isinstance(repositorio, str):
        repositorio = datos.get("homepage") if isinstance(datos.get("homepage"), str) else ""
    return repositorio or ""


def dependencias_rust(raiz: Path) -> list[dict[str, Any]]:
    manifiesto = raiz / "app" / "src-tauri" / "Cargo.toml"
    try:
        proceso = subprocess.run(
            [
                "cargo",
                "metadata",
                "--format-version",
                "1",
                "--locked",
                "--manifest-path",
                str(manifiesto),
            ],
            cwd=raiz / "app" / "src-tauri",
            check=True,
            capture_output=True,
            text=True,
        )
    except FileNotFoundError as error:
        raise ErrorAvisos(
            "No se encontró cargo. Instala Rust para generar los avisos de terceros."
        ) from error
    except subprocess.CalledProcessError as error:
        detalle = (error.stderr or "").strip().splitlines()
        pista = detalle[-1] if detalle else "error desconocido"
        raise ErrorAvisos(f"cargo metadata falló: {pista}") from error

    metadata = json.loads(proceso.stdout)
    paquetes: dict[tuple[str, str], dict[str, Any]] = {}
    for paquete in metadata.get("packages", []):
        # source None identifica los crates propios (workspace o ruta local).
        if not paquete.get("source"):
            continue
        nombre = paquete.get("name") or ""
        version = paquete.get("version") or ""
        if not nombre or not version:
            continue
        manifiesto_rust = paquete.get("manifest_path")
        paquetes[(nombre, version)] = {
            "nombre": nombre,
            "version": version,
            "licencia": paquete.get("license") or "ver LICENSE del paquete",
            "repositorio": paquete.get("repository") or "",
            "directorio": Path(manifiesto_rust).parent if manifiesto_rust else None,
        }
    return [paquetes[clave] for clave in sorted(paquetes)]


def dependencias_npm(raiz: Path) -> list[dict[str, Any]]:
    ruta = raiz / "app" / "package-lock.json"
    try:
        bloqueo = json.loads(ruta.read_text(encoding="utf-8"))
    except FileNotFoundError as error:
        raise ErrorAvisos(f"No existe {ruta}.") from error
    except json.JSONDecodeError as error:
        raise ErrorAvisos(f"{ruta} no es JSON válido: {error}") from error

    paquetes: dict[tuple[str, str], dict[str, Any]] = {}
    for clave, datos in bloqueo.get("packages", {}).items():
        if not clave or datos.get("dev") or datos.get("link"):
            continue
        if not clave.startswith("node_modules/"):
            continue
        nombre = clave.rsplit("node_modules/", maxsplit=1)[-1]
        version = datos.get("version") or ""
        if not nombre or not version:
            continue
        directorio = raiz / "app" / clave
        paquetes[(nombre, version)] = {
            "nombre": nombre,
            "version": version,
            "licencia": datos.get("license") or "ver LICENSE del paquete",
            "repositorio": _repositorio_npm(raiz, clave),
            "directorio": directorio if directorio.is_dir() else None,
        }
    return [paquetes[clave] for clave in sorted(paquetes)]


def _tabla(paquetes: list[dict[str, Any]], textos: dict[str, str]) -> list[str]:
    lineas = [
        "| Componente | Versión | Licencia | Texto(s) | Repositorio |",
        "| --- | --- | --- | --- | --- |",
    ]
    for paquete in paquetes:
        enlaces = ", ".join(
            f"[{textos[huella]}](#{textos[huella].lower()})"
            for huella in sorted(set(paquete["textos"]), key=lambda valor: textos[valor])
        )
        lineas.append(
            "| {nombre} | {version} | {licencia} | {textos} | {repositorio} |".format(
                nombre=_escapar_celda(paquete["nombre"]),
                version=_escapar_celda(paquete["version"]),
                licencia=_escapar_celda(paquete["licencia"]),
                textos=enlaces or "—",
                repositorio=_escapar_celda(paquete["repositorio"]) or "—",
            )
        )
    return lineas


def generar(raiz: Path, version: str, commit: str) -> str:
    rust = dependencias_rust(raiz)
    npm = dependencias_npm(raiz)

    textos: dict[str, dict[str, Any]] = {}
    for paquete in [*rust, *npm]:
        paquete["textos"] = []
        for huella, texto in _textos_de_licencia(paquete["directorio"]):
            if huella in paquete["textos"]:
                continue
            entrada = textos.setdefault(huella, {"texto": texto, "usos": 0})
            entrada["usos"] += 1
            paquete["textos"].append(huella)

    def _clave_texto(elemento: tuple[str, dict[str, Any]]) -> tuple[str, str]:
        primera = next(
            (linea.strip() for linea in elemento[1]["texto"].splitlines() if linea.strip()),
            "",
        )
        return (primera.lower(), elemento[0])

    identificadores = {
        huella: f"L{indice:03d}"
        for indice, (huella, _) in enumerate(sorted(textos.items(), key=_clave_texto), start=1)
    }

    lineas = [
        "# THIRD-PARTY-NOTICES",
        "",
        f"**Proyecto:** Cuentas Claras {version}",
        f"**Commit:** `{commit}`",
        "",
        "Cuentas Claras se distribuye bajo la Apache License 2.0 (ver `LICENSE.md`).",
        "Este archivo enumera las dependencias de terceros incluidas o enlazadas en los",
        "instaladores publicados, con su versión y la licencia declarada por cada proyecto.",
        "Al final se incluyen los textos completos de las licencias encontradas en los",
        "paquetes de origen, deduplicados.",
        "",
        "## Resumen",
        "",
        f"- Componentes de Rust: **{len(rust)}**",
        f"- Paquetes de npm de producción: **{len(npm)}**",
        f"- Textos de licencia distintos: **{len(textos)}**",
        "",
        "## Dependencias de Rust",
        "",
        "Resueltas desde `app/src-tauri/Cargo.lock`. Se excluyen los crates propios del",
        "workspace (`app`, `dominio`, `aplicacion` e `infraestructura`).",
        "",
        *_tabla(rust, identificadores),
        "",
        "## Dependencias de npm",
        "",
        "Resueltas desde `app/package-lock.json`. Se incluyen solo las dependencias de",
        "producción (las de desarrollo no se distribuyen con la aplicación).",
        "",
        *_tabla(npm, identificadores),
        "",
        "## Textos de licencia",
        "",
        "Cada texto aparece una sola vez. La columna «Texto(s)» de las tablas indica qué",
        "texto corresponde a cada componente.",
        "",
    ]

    if textos:
        for huella, _ in sorted(textos.items(), key=_clave_texto):
            identificador = identificadores[huella]
            entrada = textos[huella]
            lineas.extend(
                [
                    f"### {identificador}",
                    "",
                    f"Usado por {entrada['usos']} componente(s).",
                    "",
                    "<pre>",
                    html.escape(entrada["texto"]),
                    "</pre>",
                    "",
                ]
            )
    else:
        lineas.extend(
            [
                "No se encontraron archivos `LICENSE`, `COPYING` o `NOTICE` en los paquetes",
                "descargados. Ejecuta `npm ci` y `cargo fetch` antes de generar este archivo",
                "para incluirlos.",
                "",
            ]
        )

    return "\n".join(lineas)


def main() -> int:
    parser = argparse.ArgumentParser(description="Genera THIRD-PARTY-NOTICES.md.")
    parser.add_argument(
        "--raiz",
        type=Path,
        default=RAIZ_POR_DEFECTO,
        help="Raíz del repositorio (por defecto, la del script).",
    )
    parser.add_argument(
        "--salida",
        type=Path,
        default=Path("THIRD-PARTY-NOTICES.md"),
        help="Archivo de salida (por defecto THIRD-PARTY-NOTICES.md).",
    )
    parser.add_argument("--version", help="Versión del proyecto (por defecto, app/package.json).")
    parser.add_argument("--commit", help="Commit del release (por defecto, GITHUB_SHA o HEAD).")
    argumentos = parser.parse_args()

    raiz = argumentos.raiz.resolve()
    salida = argumentos.salida
    if not salida.is_absolute():
        salida = raiz / salida

    try:
        version = argumentos.version or _version_del_proyecto(raiz)
        commit = argumentos.commit or _commit_actual(raiz)
        contenido = generar(raiz, version, commit)
    except ErrorAvisos as error:
        print(f"Error: {error}", file=sys.stderr)
        return 1

    salida.parent.mkdir(parents=True, exist_ok=True)
    salida.write_text(contenido + "\n", encoding="utf-8")
    print(f"THIRD-PARTY-NOTICES generado en {salida}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
