'use client';

import React from 'react';
import { scaleLinear } from 'd3-scale';
import { formatearMontoTexto } from '../../utils/formato';
import { textoTasaFaltante } from '../../utils/presupuestosVista';
import { IconoAlerta } from '../Iconos';
import { aEscala } from './escala';
import { TablaValores } from './TablaValores';
import { temaGraficas } from './temaGraficas';
import type { BarraGrafica, FilaTabla } from './tipos';

interface Props {
  modoOscuro: boolean;
  /** Nombre de la gráfica (lectores de pantalla y tabla). */
  titulo: string;
  barras: BarraGrafica[];
  /** Moneda que se escribe junto a cada monto (la base del informe). */
  moneda: string;
  /** Barra seleccionada; si hay `onSeleccionar`, cada fila es un botón. */
  seleccionadaId?: string | null;
  onSeleccionar?: (id: string) => void;
  /** Encabezado de la columna de valores de la tabla («Gastado»). */
  columnaValor?: string;
  /** Si alguna barra trae límite, su encabezado en la tabla («Límite»). */
  columnaLimite?: string;
  /** Si la tabla de valores exactos arranca desplegada. */
  tablaAbierta?: boolean;
}

const ALTO_PISTA = 6;

/** Avisos de una barra en una sola frase: tasas que faltan y avisos ya redactados. */
function avisosDeBarra(b: BarraGrafica): string[] {
  return [...(b.faltantes ?? []).map(textoTasaFaltante), ...(b.avisos ?? [])];
}

function textoDeAvisos(b: BarraGrafica): string | undefined {
  const avisos = avisosDeBarra(b);
  return avisos.length > 0 ? avisos.join(' ') : undefined;
}

/**
 * Barras horizontales con marca de límite (gasto por categoría y composición del patrimonio).
 * Cada fila es: nombre + monto exacto en HTML, y debajo una barra SVG de `viewBox` fijo que se
 * estira al ancho disponible (sin `style`, ADR-020). El monto de la fila ya es el valor exacto del
 * núcleo; la tabla plegable lo repite junto al límite. Una barra sin valor (falta una tasa) no se
 * dibuja y dice qué tasa falta (RF-CAM-04).
 */
export function GraficaBarras({
  modoOscuro,
  titulo,
  barras,
  moneda,
  seleccionadaId = null,
  onSeleccionar,
  columnaValor = 'Valor',
  columnaLimite = 'Límite',
  tablaAbierta = false,
}: Props) {
  const tema = temaGraficas(modoOscuro);

  // Escala 0–100 del ancho de la barra. Incluye los límites para que la marca nunca quede fuera.
  const numeros = barras.flatMap((b) => [aEscala(b.valor), aEscala(b.limite)]);
  const maximo = Math.max(0, ...numeros.filter((n): n is number => n !== null));
  const escala = scaleLinear()
    .domain([0, maximo > 0 ? maximo : 1])
    .range([0, 100])
    .clamp(true);

  const claseBarra = { normal: tema.barraNormal, cerca: tema.barraCerca, excedido: tema.barraExcedida };
  const hayLimites = barras.some((b) => b.limite !== null && b.limite !== undefined);

  const filasTabla: FilaTabla[] = barras.map((b) => {
    // La moneda va en el encabezado de la columna: así la tabla cabe a 360 px.
    const celdas = [b.etiqueta, b.valor === null ? 'Sin valor' : formatearMontoTexto(b.valor)];
    if (hayLimites) {
      celdas.push(b.limite ? formatearMontoTexto(b.limite) : '—');
    }
    return {
      clave: b.id,
      celdas,
      aviso: textoDeAvisos(b),
    };
  });

  return (
    <div className="min-w-0">
      <ul aria-label={titulo} className="space-y-1.5">
        {barras.map((b) => {
          const valor = aEscala(b.valor);
          const limite = aEscala(b.limite);
          const seleccionada = seleccionadaId === b.id;
          const contenido = (
            <>
              <span className="flex items-baseline justify-between gap-2 text-xs">
                <span className="min-w-0 truncate font-semibold">{b.etiqueta}</span>
                <span className="shrink-0 font-semibold tabular-nums">
                  {b.valor === null ? 'Sin valor' : formatearMontoTexto(b.valor, moneda)}
                </span>
              </span>
              <svg
                viewBox={`0 0 100 ${ALTO_PISTA}`}
                preserveAspectRatio="none"
                aria-hidden="true"
                focusable="false"
                className="mt-1 block h-3 w-full"
              >
                <rect x="0" y="0" width="100" height={ALTO_PISTA} className={tema.pista} />
                {valor !== null && valor > 0 && (
                  <rect
                    x="0"
                    y="0"
                    width={escala(valor)}
                    height={ALTO_PISTA}
                    className={claseBarra[b.tono ?? 'normal']}
                  />
                )}
                {limite !== null && (
                  <line
                    x1={escala(limite)}
                    x2={escala(limite)}
                    y1="0"
                    y2={ALTO_PISTA}
                    strokeWidth="2.5"
                    vectorEffect="non-scaling-stroke"
                    className={tema.limite}
                  />
                )}
              </svg>
              {(b.limite || b.detalle) && (
                <span className={`mt-1 block text-[11px] ${tema.textoSuave}`}>
                  {b.limite ? `Límite: ${formatearMontoTexto(b.limite, moneda)}` : ''}
                  {b.limite && b.detalle ? ' · ' : ''}
                  {b.detalle ?? ''}
                </span>
              )}
              {avisosDeBarra(b).length > 0 && (
                <span className={`mt-1 flex items-start gap-1.5 text-[11px] ${tema.aviso}`}>
                  <IconoAlerta className="mt-0.5 h-3 w-3 shrink-0" />
                  <span className="min-w-0">{avisosDeBarra(b).join(' ')}</span>
                </span>
              )}
            </>
          );
          return (
            <li key={b.id} className="min-w-0">
              {onSeleccionar ? (
                <button
                  type="button"
                  aria-pressed={seleccionada}
                  onClick={() => onSeleccionar(b.id)}
                  className={`block w-full min-w-0 rounded-xl px-2 py-1.5 text-left ${tema.foco} ${
                    seleccionada ? tema.seleccion : modoOscuro ? 'hover:bg-white/5' : 'hover:bg-slate-50'
                  }`}
                >
                  {contenido}
                </button>
              ) : (
                <div className="block min-w-0 px-2 py-1.5">{contenido}</div>
              )}
            </li>
          );
        })}
      </ul>
      <TablaValores
        modoOscuro={modoOscuro}
        titulo={titulo}
        columnas={
          hayLimites
            ? ['Concepto', `${columnaValor} (${moneda})`, `${columnaLimite} (${moneda})`]
            : ['Concepto', `${columnaValor} (${moneda})`]
        }
        filas={filasTabla}
        abierta={tablaAbierta}
      />
    </div>
  );
}
