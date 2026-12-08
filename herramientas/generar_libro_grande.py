#!/usr/bin/env python3
"""Genera un libro grande de Cuentas Claras para medir el rendimiento (Entrega 10).

Escribe una copia de seguridad **sin cifrar** en el formato de la versión 1
(``docs/formato-exportacion.md``), lista para importarla desde
**Copia de seguridad → Importar** o para que la lean las pruebas de rendimiento del
núcleo. Solo usa la biblioteca estándar de Python (3.9 o posterior).

Uso::

    python3 herramientas/generar_libro_grande.py --salida libro-50000.txt
    python3 herramientas/generar_libro_grande.py --movimientos 50000 --meses 12 \
        --hasta 2026-11 --semilla 42 --salida libro-50000.txt

El resultado es **determinista**: con la misma semilla y los mismos parámetros produce el
mismo archivo byte por byte, así que todo el equipo mide sobre el mismo libro.

Qué contiene (todo con decimales exactos, nunca coma flotante):

- 4 cuentas, una por moneda de fábrica (USD, VES, EUR y USDT); la moneda base es USD.
- 4 subcategorías propias (Mercado y Restaurantes en Alimentación, Gasolina y Taxi en
  Transporte) y límites de presupuesto en Alimentación, Mercado y Transporte.
- Tasas: USD→VES cada día del rango y EUR→USD y USDT→USD el día 1 de cada mes, de modo que
  todo gasto o ingreso se puede valorar en la moneda base con la tasa de su fecha.
- ``--movimientos`` movimientos repartidos en los ``--meses`` meses que terminan en
  ``--hasta``: ~85 % gastos (con nota, para que la sugerencia de categoría tenga historial)
  y ~15 % ingresos, más el salario de cada cuenta el día 1 de cada mes.
- ~2 % de los movimientos se corrigen (``MovimientoCorregido`` con su ``efecto``) y ~1 % son
  partes de gastos de grupo (``GastoDeGrupoAplicado``), que también cuentan como gasto.

``--movimientos`` cuenta todo lo que mueve saldo y no es corrección: ingresos, gastos,
salarios y partes de grupo.
"""

from __future__ import annotations

import argparse
import calendar
import json
import random
import sys
import uuid
from datetime import date, timedelta
from decimal import Decimal
from pathlib import Path
from typing import Any

DISPOSITIVO = "generador-libro-grande"

CUENTAS = [
    # (id, nombre, tipo, moneda, saldo_inicial, salario, gasto_min, gasto_max)
    ("cta-gen-usd", "Efectivo dólares", "efectivo", "USD", "500.00", "1200.00", 1, 80),
    ("cta-gen-ves", "Banco bolívares", "banco", "VES", "20000.00", "45000.00", 50, 3000),
    ("cta-gen-eur", "Cuenta en euros", "banco", "EUR", "300.00", "900.00", 1, 60),
    ("cta-gen-usdt", "Billetera USDT", "billetera_digital", "USDT", "200.00", "600.00", 1, 100),
]

SUBCATEGORIAS = [
    ("cat-gen-mercado", "Mercado", "gasto:alimentacion"),
    ("cat-gen-restaurantes", "Restaurantes", "gasto:alimentacion"),
    ("cat-gen-gasolina", "Gasolina", "gasto:transporte"),
    ("cat-gen-taxi", "Taxi", "gasto:transporte"),
]

# Límites mensuales en la moneda base (USD), vigentes desde el primer mes del rango.
LIMITES = [
    ("gasto:alimentacion", "2500.00", 80),
    ("cat-gen-mercado", "1500.00", 80),
    ("gasto:transporte", "900.00", 75),
]

# (categoría, notas posibles, peso relativo)
GASTOS = [
    ("cat-gen-mercado", ["Mercado", "Compra semanal", "Abasto", "Frutas y verduras"], 18),
    ("cat-gen-restaurantes", ["Almuerzo", "Cena fuera", "Pizza", "Café"], 12),
    ("gasto:alimentacion", ["Panadería", "Comida"], 6),
    ("cat-gen-gasolina", ["Gasolina", "Tanqueo"], 8),
    ("cat-gen-taxi", ["Taxi", "Ride al trabajo"], 6),
    ("gasto:transporte", ["Pasaje", "Estacionamiento"], 4),
    ("gasto:servicios", ["Luz", "Internet", "Agua", "Teléfono"], 8),
    ("gasto:salud", ["Farmacia", "Consulta médica"], 5),
    ("gasto:educacion", ["Libros", "Curso en línea"], 3),
    ("gasto:entretenimiento", ["Cine", "Concierto", "Streaming"], 6),
    ("gasto:otros", ["Regalo", "Varios"], 4),
]

INGRESOS = [
    ("ingreso:ventas", ["Venta", "Trabajo independiente"], 6),
    ("ingreso:regalos", ["Regalo de cumpleaños"], 1),
    ("ingreso:otros", ["Reembolso", "Intereses"], 3),
]


def meses_del_rango(hasta: str, meses: int) -> list[tuple[int, int]]:
    """Los ``meses`` meses calendario que terminan en ``hasta`` (``AAAA-MM``), en orden."""
    anio, mes = (int(p) for p in hasta.split("-"))
    lista = []
    for _ in range(meses):
        lista.append((anio, mes))
        mes -= 1
        if mes == 0:
            anio, mes = anio - 1, 12
    return list(reversed(lista))


def centavos(valor: int) -> str:
    """Monto en centavos como texto decimal con 2 decimales (``1234`` → ``"12.34"``)."""
    return str((Decimal(valor) / 100).quantize(Decimal("0.01")))


class Libro:
    """Acumula los eventos con un ``momento_registro`` creciente."""

    def __init__(self, rng: random.Random) -> None:
        self.rng = rng
        self.eventos: list[dict[str, Any]] = []
        self.segundo = 0

    def nuevo_id(self) -> str:
        return str(uuid.UUID(int=self.rng.getrandbits(128), version=4))

    def agregar(self, tipo: str, dia: date, datos: dict[str, Any], id_evento: str | None = None) -> None:
        # Un segundo distinto por evento dentro del día, para que el orden sea el de escritura.
        self.segundo += 1
        h, resto = divmod(self.segundo % 86400, 3600)
        m, s = divmod(resto, 60)
        self.eventos.append(
            {
                "id": id_evento or self.nuevo_id(),
                "tipo": tipo,
                "momento_registro": f"{dia.isoformat()}T{h:02d}:{m:02d}:{s:02d}Z",
                "dispositivo_origen": DISPOSITIVO,
                "datos": datos,
            }
        )

    def movimiento(self, dia: date, cuenta: tuple[Any, ...], tipo: str, monto: str, categoria: str, nota: str) -> str:
        id_mov = self.nuevo_id()
        self.agregar(
            "MovimientoRegistrado",
            dia,
            {
                "categoria_id": categoria,
                "cuenta_id": cuenta[0],
                "fecha": dia.isoformat(),
                "id": id_mov,
                "id_categoria": categoria,
                "id_cuenta": cuenta[0],
                "id_movimiento": id_mov,
                "moneda": cuenta[3],
                "monto": monto,
                "nota": nota,
                "tipo": "ingreso" if tipo == "ingreso" else "egreso",
                "tipo_dominio": tipo,
            },
        )
        return id_mov


def elegir(rng: random.Random, opciones: list[tuple[str, list[str], int]]) -> tuple[str, str]:
    categoria, notas, _ = rng.choices(opciones, weights=[o[2] for o in opciones])[0]
    return categoria, rng.choice(notas)


def generar(movimientos: int, meses: int, hasta: str, semilla: int) -> list[dict[str, Any]]:
    rng = random.Random(semilla)
    libro = Libro(rng)
    rango = meses_del_rango(hasta, meses)
    primer_dia = date(rango[0][0], rango[0][1], 1)
    ultimo_dia = date(rango[-1][0], rango[-1][1], calendar.monthrange(*rango[-1])[1])
    dias = (ultimo_dia - primer_dia).days + 1
    inicio = primer_dia - timedelta(days=1)

    for id_cta, nombre, tipo, moneda, saldo, *_ in CUENTAS:
        libro.agregar(
            "CuentaCreada",
            inicio,
            {"id": id_cta, "moneda": moneda, "nombre": nombre, "saldo_inicial": saldo, "tipo": tipo},
        )
    for id_cat, nombre, padre in SUBCATEGORIAS:
        libro.agregar(
            "CategoriaCreada",
            inicio,
            {
                "id": id_cat,
                "id_categoria": id_cat,
                "nombre": nombre,
                "tipo": "egreso",
                "es_fabrica": False,
                "id_padre": padre,
            },
        )
    desde = f"{rango[0][0]:04d}-{rango[0][1]:02d}"
    for id_cat, monto, umbral in LIMITES:
        libro.agregar(
            "LimiteDefinido", inicio, {"id_categoria": id_cat, "monto": monto, "umbral": umbral, "desde": desde}
        )

    # Tasas: USD→VES diaria (sube 0.05 por día) y EUR/USDT→USD el día 1 de cada mes.
    tasas_por_dia: dict[date, list[dict[str, Any]]] = {}
    for n in range(dias):
        dia = primer_dia + timedelta(days=n)
        valor = (Decimal("36.50") + Decimal("0.05") * n).quantize(Decimal("0.01"))
        tasas_por_dia.setdefault(dia, []).append(
            {"origen": "USD", "destino": "VES", "valor": str(valor), "fuente": "BCV"}
        )
    for i, (anio, mes) in enumerate(rango):
        dia = date(anio, mes, 1)
        eur = (Decimal("1.05") + Decimal("0.005") * i).quantize(Decimal("0.0001"))
        tasas_por_dia[dia].append({"origen": "EUR", "destino": "USD", "valor": str(eur), "fuente": "BCE"})
        tasas_por_dia[dia].append({"origen": "USDT", "destino": "USD", "valor": "0.9990", "fuente": "Binance"})

    # Salarios: uno por cuenta y por mes.
    salarios = {(anio, mes) for anio, mes in rango}
    restantes = movimientos - len(salarios) * len(CUENTAS)
    if restantes < 0:
        raise ValueError("Se piden menos movimientos que los salarios del rango.")

    # Reparto de los movimientos restantes por día, de forma uniforme.
    por_dia = [restantes // dias + (1 if n < restantes % dias else 0) for n in range(dias)]
    gastos_para_corregir: list[tuple[date, tuple[Any, ...], str, int]] = []

    for n in range(dias):
        dia = primer_dia + timedelta(days=n)
        for t in tasas_por_dia.get(dia, []):
            libro.agregar(
                "TasaRegistrada",
                dia,
                {
                    "fecha": dia.isoformat(),
                    "fuente": t["fuente"],
                    "id": libro.nuevo_id(),
                    "moneda_destino": t["destino"],
                    "moneda_origen": t["origen"],
                    "valor": t["valor"],
                },
            )
        if dia.day == 1:
            for cuenta in CUENTAS:
                libro.movimiento(dia, cuenta, "ingreso", cuenta[5], "ingreso:salario", "Salario")
        for _ in range(por_dia[n]):
            cuenta = rng.choice(CUENTAS)
            sorteo = rng.random()
            if sorteo < 0.01:
                # Parte de un gasto de grupo: el id del evento es el del servidor de grupos.
                id_srv = libro.nuevo_id()
                monto = centavos(rng.randint(cuenta[6] * 100, cuenta[7] * 100))
                libro.agregar(
                    "GastoDeGrupoAplicado",
                    dia,
                    {
                        "concepto": "Viaje con amigos · Hotel",
                        "fecha": dia.isoformat(),
                        "id_categoria": "gasto:entretenimiento",
                        "id_cuenta": cuenta[0],
                        "id_evento_servidor": id_srv,
                        "id_gasto": f"gasto-{id_srv[:8]}",
                        "id_grupo": "grupo-generado",
                        "incluye_redondeo": False,
                        "moneda": cuenta[3],
                        "monto": monto,
                    },
                    id_evento=id_srv,
                )
            elif sorteo < 0.15:
                categoria, nota = elegir(rng, INGRESOS)
                monto = centavos(rng.randint(cuenta[6] * 300, cuenta[7] * 650))
                libro.movimiento(dia, cuenta, "ingreso", monto, categoria, nota)
            else:
                categoria, nota = elegir(rng, GASTOS)
                monto_c = rng.randint(cuenta[6] * 100, cuenta[7] * 100)
                id_mov = libro.movimiento(dia, cuenta, "gasto", centavos(monto_c), categoria, nota)
                if rng.random() < 0.025:
                    gastos_para_corregir.append((dia, cuenta, id_mov, monto_c))
        # Las correcciones se registran el mismo día, después de sus originales.
        for dia_c, cuenta, id_mov, monto_c in gastos_para_corregir:
            correcto = max(1, monto_c + rng.randint(-monto_c // 4, monto_c // 4))
            if correcto == monto_c:
                correcto += 1
            libro.agregar(
                "MovimientoCorregido",
                dia_c,
                {
                    # efecto = lo que la corrección suma al saldo: anterior − correcto en un gasto.
                    "efecto": centavos(monto_c - correcto),
                    "id_ajuste": f"{id_mov}-corregido",
                    "id_movimiento_original": id_mov,
                    "moneda": cuenta[3],
                    "monto_correcto": centavos(correcto),
                },
            )
        gastos_para_corregir.clear()

    return libro.eventos


def a_texto(eventos: list[dict[str, Any]], exportado: str) -> str:
    lineas = [f"# cuentas-claras-respaldo version=1 exportado={exportado} eventos={len(eventos)}"]
    for e in eventos:
        lineas.append(json.dumps(e, ensure_ascii=False, separators=(",", ":"), sort_keys=False))
    return "\n".join(lineas) + "\n"


def main(argv: list[str] | None = None) -> int:
    p = argparse.ArgumentParser(description="Genera un libro grande de Cuentas Claras (copia sin cifrar).")
    p.add_argument("--movimientos", type=int, default=50_000, help="movimientos que mueven saldo (50000)")
    p.add_argument("--meses", type=int, default=12, help="meses calendario del rango (12)")
    p.add_argument("--hasta", default="2026-11", help="último mes del rango, AAAA-MM (2026-11)")
    p.add_argument("--semilla", type=int, default=42, help="semilla del generador (42)")
    p.add_argument("--salida", type=Path, required=True, help="archivo de salida")
    a = p.parse_args(argv)
    if a.meses < 1 or a.movimientos < 1:
        p.error("--meses y --movimientos deben ser positivos")
    try:
        eventos = generar(a.movimientos, a.meses, a.hasta, a.semilla)
    except ValueError as e:
        print(f"error: {e}", file=sys.stderr)
        return 2
    anio, mes = (int(x) for x in a.hasta.split("-"))
    ultimo = calendar.monthrange(anio, mes)[1]
    exportado = f"{anio:04d}-{mes:02d}-{ultimo:02d}T23:59:59Z"
    # newline="\n": el formato exige \n también en Windows.
    with a.salida.open("w", encoding="utf-8", newline="\n") as f:
        f.write(a_texto(eventos, exportado))
    print(f"{a.salida}: {len(eventos)} eventos, {a.movimientos} movimientos, {a.meses} meses hasta {a.hasta}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
