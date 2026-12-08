'use client';

import React, { useState } from 'react';
import { scaleLinear } from 'd3-scale';
import { formatearMontoTexto } from '../../utils/formato';
import { textoTasaFaltante } from '../../utils/presupuestosVista';
import { IconoAlerta } from '../Iconos';
import { aEscala, dominioConCero, tonoDelMonto } from './escala';
import { LeyendaGrafica } from './LeyendaGrafica';
import { PanelLectura } from './PanelLectura';
import { TablaValores } from './TablaValores';
import { temaGraficas } from './temaGraficas';
import type { FilaTabla, GrupoMensual, LineaLectura } from './tipos';

interface Props {
  modoOscuro: boolean;
  titulo: string;
  /** Del mes más antiguo al más reciente. */
  grupos: GrupoMensual[];
  moneda: string;
  /** Si la tabla de valores exactos arranca desplegada. */
  tablaAbierta?: boolean;
}

/** Medidas del `viewBox` de cada columna. El ancho real lo da el `flex-1` de la columna. */
const ANCHO_COLUMNA = 24;
const ALTO_COLUMNA = 120;
const MARGEN = 4;

function monto(texto: string | null, moneda: string): string {
  return texto === null ? 'Sin valor' : formatearMontoTexto(texto, moneda);
}

/** Igual que `monto`, sin la moneda (que va en el encabezado de la tabla). */
function montoTabla(texto: string | null): string {
  return texto === null ? 'Sin valor' : formatearMontoTexto(texto);
}

/**
 * Barras agrupadas de ingresos y gastos de cada mes, con una marca para el neto (evolución
 * mensual). Cada mes es un botón con su propia columna SVG; al tocarlo, enfocarlo o pasar el
 * cursor, el `PanelLectura` muestra los valores exactos del núcleo. Un valor `null` no se dibuja
 * y el mes lleva un triángulo de aviso (RF-CAM-04). Las escalas incluyen el cero porque el neto
 * puede ser negativo.
 */
export function GraficaBarrasAgrupadas({
  modoOscuro,
  titulo,
  grupos,
  moneda,
  tablaAbierta = false,
}: Props) {
  const tema = temaGraficas(modoOscuro);
  const [activoId, setActivoId] = useState<string | null>(null);
  const activo = grupos.find((g) => g.id === activoId) ?? null;

  const [bajo, alto] = dominioConCero(
    grupos.flatMap((g) => [aEscala(g.ingresos), aEscala(g.gastos), aEscala(g.neto)])
  );
  const y = scaleLinear()
    .domain([bajo, alto])
    .range([ALTO_COLUMNA - MARGEN, MARGEN]);
  const y0 = y(0);

  /** Rectángulo de una barra desde el cero hasta su valor (sirve para positivos y negativos). */
  function barra(texto: string | null) {
    const v = aEscala(texto);
    if (v === null || v === 0) return null;
    const yv = y(v);
    return { y: Math.min(yv, y0), alto: Math.abs(yv - y0) };
  }

  const lineasActivo: LineaLectura[] = activo
    ? [
        { etiqueta: 'Ingresos', valor: monto(activo.ingresos, moneda) },
        { etiqueta: 'Gastos', valor: monto(activo.gastos, moneda) },
        { etiqueta: 'Neto', valor: monto(activo.neto, moneda), tono: tonoDelMonto(activo.neto) },
      ]
    : [];

  const filasTabla: FilaTabla[] = grupos.map((g) => ({
    clave: g.id,
    celdas: [g.etiquetaLarga, montoTabla(g.ingresos), montoTabla(g.gastos), montoTabla(g.neto)],
    aviso: g.faltantes.length ? g.faltantes.map(textoTasaFaltante).join(' ') : undefined,
  }));

  return (
    <div className="min-w-0">
      <LeyendaGrafica
        modoOscuro={modoOscuro}
        elementos={[
          { nombre: 'Ingresos', claseMuestra: tema.muestraIngresos, forma: 'cuadro' },
          { nombre: 'Gastos', claseMuestra: tema.muestraGastos, forma: 'cuadro' },
          { nombre: 'Neto del mes', claseMuestra: tema.muestraNeto, forma: 'linea' },
        ]}
      />
      <div role="group" aria-label={titulo} className="flex min-w-0 gap-0.5">
        {grupos.map((g) => {
          const ingresos = barra(g.ingresos);
          const gastos = barra(g.gastos);
          const neto = aEscala(g.neto);
          const esActivo = g.id === activoId;
          const lectura = `${g.etiquetaLarga}: ingresos ${monto(g.ingresos, moneda)}, gastos ${monto(
            g.gastos,
            moneda
          )}, neto ${monto(g.neto, moneda)}`;
          return (
            <button
              key={g.id}
              type="button"
              aria-pressed={esActivo}
              aria-label={lectura}
              onClick={() => setActivoId(g.id)}
              onMouseEnter={() => setActivoId(g.id)}
              onFocus={() => setActivoId(g.id)}
              className={`flex min-w-0 flex-1 flex-col items-center rounded-lg py-1 ${tema.foco} ${
                esActivo ? tema.seleccion : ''
              }`}
            >
              <svg
                viewBox={`0 0 ${ANCHO_COLUMNA} ${ALTO_COLUMNA}`}
                preserveAspectRatio="none"
                aria-hidden="true"
                focusable="false"
                className="block h-36 w-full"
              >
                <line
                  x1="0"
                  x2={ANCHO_COLUMNA}
                  y1={y0}
                  y2={y0}
                  strokeWidth="1"
                  vectorEffect="non-scaling-stroke"
                  className={tema.cero}
                />
                {ingresos && (
                  <rect x="3" width="8" y={ingresos.y} height={ingresos.alto} className={tema.ingresos} />
                )}
                {gastos && (
                  <rect x="13" width="8" y={gastos.y} height={gastos.alto} className={tema.gastos} />
                )}
                {neto !== null && (
                  <line
                    x1="1"
                    x2={ANCHO_COLUMNA - 1}
                    y1={y(neto)}
                    y2={y(neto)}
                    strokeWidth="3"
                    vectorEffect="non-scaling-stroke"
                    className={tema.neto}
                  />
                )}
              </svg>
              <span className="mt-1 block w-full truncate text-center text-[10px] leading-none">
                {g.etiqueta}
              </span>
              {g.faltantes.length > 0 ? (
                <IconoAlerta className={`mt-0.5 h-3 w-3 ${tema.aviso}`} />
              ) : (
                <span aria-hidden="true" className="mt-0.5 block h-3 w-3" />
              )}
            </button>
          );
        })}
      </div>
      <PanelLectura
        modoOscuro={modoOscuro}
        titulo={activo ? activo.etiquetaLarga : null}
        lineas={lineasActivo}
        avisos={activo ? activo.faltantes.map(textoTasaFaltante) : []}
        indicacion="Toca o pasa el cursor sobre un mes para ver sus valores exactos."
      />
      <TablaValores
        modoOscuro={modoOscuro}
        titulo={titulo}
        columnas={['Mes', `Ingresos (${moneda})`, `Gastos (${moneda})`, `Neto (${moneda})`]}
        filas={filasTabla}
        abierta={tablaAbierta}
      />
    </div>
  );
}
