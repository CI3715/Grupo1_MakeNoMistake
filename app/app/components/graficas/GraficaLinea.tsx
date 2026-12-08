'use client';

import React, { useState } from 'react';
import { scaleLinear } from 'd3-scale';
import { line } from 'd3-shape';
import { formatearMontoTexto } from '../../utils/formato';
import { textoTasaFaltante } from '../../utils/presupuestosVista';
import { IconoAlerta } from '../Iconos';
import { aEscala, indiceDelMayor, indiceDelMenor } from './escala';
import { LeyendaGrafica } from './LeyendaGrafica';
import { PanelLectura } from './PanelLectura';
import { TablaValores } from './TablaValores';
import { temaGraficas } from './temaGraficas';
import type { FilaTabla, PuntoLinea } from './tipos';

interface Props {
  modoOscuro: boolean;
  titulo: string;
  /** Del cierre de mes más antiguo al más reciente. */
  puntos: PuntoLinea[];
  moneda: string;
  /** Encabezado de la columna de valores de la tabla. */
  columnaValor?: string;
  /** Si la tabla de valores exactos arranca desplegada. */
  tablaAbierta?: boolean;
}

const ANCHO = 320;
const ALTO = 140;
const MARGEN = 12;

interface Dato {
  x: number;
  y: number | null;
}

/** Avisos de un punto: las tasas que faltan y los avisos ya redactados. */
function avisosDePunto(p: PuntoLinea): string[] {
  return [...p.faltantes.map(textoTasaFaltante), ...(p.avisos ?? [])];
}

function monto(texto: string | null, moneda: string): string {
  return texto === null ? 'Sin valor' : formatearMontoTexto(texto, moneda);
}

/** Igual que `monto`, sin la moneda (que va en el encabezado de la tabla). */
function montoTabla(texto: string | null): string {
  return texto === null ? 'Sin valor' : formatearMontoTexto(texto);
}

/**
 * Línea de evolución mensual con huecos (patrimonio al cierre de cada mes). Un punto `null` (falta
 * una tasa) NO se dibuja ni se interpola: la línea se corta, el mes lleva una marca discontinua
 * con un triángulo y el panel dice qué tasa falta (RF-CAM-04). El texto de los meses va en HTML
 * bajo el SVG, en columnas de `flex-1` alineadas con cada punto; una capa de botones transparentes
 * cubre la gráfica para tocar, enfocar o pasar el cursor, sin posicionar nada con `style`.
 */
export function GraficaLinea({
  modoOscuro,
  titulo,
  puntos,
  moneda,
  columnaValor = 'Valor',
  tablaAbierta = false,
}: Props) {
  const tema = temaGraficas(modoOscuro);
  const [activoId, setActivoId] = useState<string | null>(null);
  const activo = puntos.find((p) => p.id === activoId) ?? null;

  const n = Math.max(puntos.length, 1);
  const banda = ANCHO / n;
  const numeros = puntos.map((p) => aEscala(p.valor));
  const definidos = numeros.filter((v): v is number => v !== null);

  // Dominio ajustado a los datos (no obliga a incluir el cero); si todo vale lo mismo, se abre.
  const minimo = definidos.length ? Math.min(...definidos) : 0;
  const maximo = definidos.length ? Math.max(...definidos) : 1;
  const y = scaleLinear()
    .domain(minimo === maximo ? [minimo - 1, maximo + 1] : [minimo, maximo])
    .nice()
    .range([ALTO - MARGEN, MARGEN]);

  const datos: Dato[] = numeros.map((v, i) => ({
    x: (i + 0.5) * banda,
    y: v === null ? null : y(v),
  }));
  const trazado =
    line<Dato>()
      .defined((d) => d.y !== null)
      .x((d) => d.x)
      .y((d) => d.y as number)(datos) ?? '';

  // Solo para rotular los extremos con el texto exacto del dato que los tiene.
  const iMayor = indiceDelMayor(numeros);
  const iMenor = indiceDelMenor(numeros);
  const paso = Math.ceil(puntos.length / 12) || 1;

  const filasTabla: FilaTabla[] = puntos.map((p) => ({
    clave: p.id,
    celdas: [p.etiquetaLarga, montoTabla(p.valor)],
    aviso: avisosDePunto(p).length ? avisosDePunto(p).join(' ') : undefined,
  }));
  const hayHuecos = puntos.some((p) => p.valor === null);
  // Avisos de los meses sin valor, sin repetir, para que se vean sin tener que tocar cada mes.
  const avisosDeHuecos = [
    ...new Set(puntos.filter((p) => p.valor === null).flatMap(avisosDePunto)),
  ];

  return (
    <div className="min-w-0">
      <LeyendaGrafica
        modoOscuro={modoOscuro}
        elementos={[
          { nombre: 'Cierre de mes', claseMuestra: tema.muestraLinea, forma: 'linea' },
          ...(hayHuecos
            ? [{ nombre: 'Falta una tasa (no se dibuja)', claseMuestra: tema.muestraHueco, forma: 'linea' as const }]
            : []),
        ]}
      />
      <div className="relative min-w-0">
        <svg
          viewBox={`0 0 ${ANCHO} ${ALTO}`}
          aria-hidden="true"
          focusable="false"
          className="block h-auto w-full"
        >
          {[MARGEN, ALTO / 2, ALTO - MARGEN].map((py) => (
            <line
              key={py}
              x1="0"
              x2={ANCHO}
              y1={py}
              y2={py}
              strokeWidth="1"
              className={tema.cuadricula}
            />
          ))}
          {activo && (
            <rect
              x={puntos.findIndex((p) => p.id === activo.id) * banda}
              y="0"
              width={banda}
              height={ALTO}
              className={tema.bandaActiva}
            />
          )}
          {trazado && (
            <path
              d={trazado}
              fill="none"
              strokeWidth="2"
              strokeLinejoin="round"
              strokeLinecap="round"
              className={tema.linea}
            />
          )}
          {datos.map((d, i) =>
            d.y === null ? (
              <g key={puntos[i].id}>
                <line
                  x1={d.x}
                  x2={d.x}
                  y1={MARGEN}
                  y2={ALTO - MARGEN}
                  strokeWidth="1.5"
                  strokeDasharray="3 3"
                  className={tema.hueco}
                />
                <path
                  d={`M ${d.x - 5} ${ALTO - 2} L ${d.x + 5} ${ALTO - 2} L ${d.x} ${ALTO - 12} Z`}
                  className={tema.huecoRelleno}
                />
              </g>
            ) : (
              <circle key={puntos[i].id} cx={d.x} cy={d.y} r="3.5" className={tema.punto} />
            )
          )}
        </svg>
        <div role="group" aria-label={titulo} className="absolute inset-0 flex">
          {puntos.map((p) => (
            <button
              key={p.id}
              type="button"
              aria-pressed={p.id === activoId}
              aria-label={`${p.etiquetaLarga}: ${monto(p.valor, moneda)}`}
              onClick={() => setActivoId(p.id)}
              onMouseEnter={() => setActivoId(p.id)}
              onFocus={() => setActivoId(p.id)}
              className={`min-w-0 flex-1 rounded ${tema.foco}`}
            />
          ))}
        </div>
      </div>
      <div aria-hidden="true" className="mt-1 flex min-w-0">
        {puntos.map((p, i) => (
          <span key={p.id} className="min-w-0 flex-1 truncate text-center text-[10px] leading-none">
            {i % paso === 0 ? p.etiqueta : ''}
          </span>
        ))}
      </div>
      {iMayor !== -1 && (
        <p className={`mt-2 text-[11px] ${tema.textoSuave}`}>
          Más alto: {monto(puntos[iMayor].valor, moneda)} ({puntos[iMayor].etiquetaLarga}) · Más bajo:{' '}
          {monto(puntos[iMenor].valor, moneda)} ({puntos[iMenor].etiquetaLarga})
        </p>
      )}
      {avisosDeHuecos.length > 0 && (
        <div role="status" className={`mt-3 rounded-xl border p-3 text-xs ${tema.avisoAmbar}`}>
          <p className="flex items-start gap-1.5 font-semibold">
            <IconoAlerta className="mt-0.5 h-3.5 w-3.5 shrink-0" />
            <span className="min-w-0">Estos cierres no se dibujan porque falta una tasa de cambio:</span>
          </p>
          <ul className="mt-1 list-disc space-y-0.5 pl-9">
            {avisosDeHuecos.map((a) => (
              <li key={a}>{a}</li>
            ))}
          </ul>
        </div>
      )}
      <PanelLectura
        modoOscuro={modoOscuro}
        titulo={activo ? activo.etiquetaLarga : null}
        lineas={activo ? [{ etiqueta: columnaValor, valor: monto(activo.valor, moneda) }] : []}
        avisos={activo ? avisosDePunto(activo) : []}
        indicacion="Toca o pasa el cursor sobre un mes para ver su valor exacto."
      />
      <TablaValores
        modoOscuro={modoOscuro}
        titulo={titulo}
        columnas={['Cierre de mes', `${columnaValor} (${moneda})`]}
        filas={filasTabla}
        abierta={tablaAbierta}
      />
    </div>
  );
}
