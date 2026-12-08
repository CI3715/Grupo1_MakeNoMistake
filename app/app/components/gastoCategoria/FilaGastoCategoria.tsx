'use client';

import React from 'react';
import type { FilaCategoriaGastoDto } from '../../utils/comandosPresupuestos';
import { formatearMontoTexto } from '../../utils/formato';
import {
  ETIQUETA_ESTADO,
  claseChipEstado,
  faltantesUnicas,
  textoTasaFaltante,
} from '../../utils/presupuestosVista';
import { temaCategorias } from '../../utils/temaCategorias';
import { IconoAlerta } from '../Iconos';
import { BarraAvance } from '../presupuestos/BarraAvance';

interface Props {
  fila: FilaCategoriaGastoDto;
  moneda: string;
  modoOscuro: boolean;
  /** Si la fila es la categoría elegida para ver su desglose en la gráfica. */
  seleccionada?: boolean;
  /** Si viene, la fila ofrece un botón para elegirla (el desglose se muestra aparte). */
  onSeleccionar?: () => void;
  /** `false` cuando el desglose por subcategoría se muestra en la gráfica y no en la fila. */
  mostrarSubcategorias?: boolean;
}

/**
 * Una categoría del informe de gasto: lo gastado (con sus subcategorías debajo), y si tiene
 * presupuesto, su límite, barra y estado (RF-INF-02). Las categorías archivadas se marcan. Si falta
 * una tasa dice cuál en lugar de mostrar un total incorrecto (INV-02). Solo presenta.
 */
export function FilaGastoCategoria({
  fila,
  moneda,
  modoOscuro,
  seleccionada = false,
  onSeleccionar,
  mostrarSubcategorias = true,
}: Props) {
  const tema = temaCategorias(modoOscuro);
  const faltantes = faltantesUnicas(fila.faltantes);
  const conPresupuesto =
    fila.limite !== null && fila.estado !== null && fila.porcentaje !== null;

  return (
    <li
      className={`space-y-2.5 rounded-xl border px-3 py-3 ${tema.fila} ${seleccionada ? 'ring-2 ring-purple-500' : ''}`}
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex min-w-0 flex-wrap items-center gap-2">
          <span className={`break-words text-sm font-semibold ${fila.archivada ? tema.apagado : ''}`}>
            {fila.nombre}
          </span>
          {fila.archivada && (
            <span className={`rounded-md px-2 py-0.5 text-[10px] font-bold ${tema.chipAmbar}`}>Archivada</span>
          )}
          {fila.estado !== null && (
            <span
              className={`rounded-md px-2 py-0.5 text-[10px] font-bold ${claseChipEstado(fila.estado, modoOscuro)}`}
            >
              {ETIQUETA_ESTADO[fila.estado]}
            </span>
          )}
        </div>
        <span className="text-sm font-bold">
          {fila.gastado !== null ? formatearMontoTexto(fila.gastado, moneda) : 'Sin calcular'}
        </span>
      </div>

      {conPresupuesto && fila.estado !== null && fila.porcentaje !== null && fila.limite !== null && (
        <div className="space-y-1">
          <BarraAvance
            etiqueta={`Avance de ${fila.nombre}`}
            porcentaje={fila.porcentaje}
            estado={fila.estado}
          />
          <p className={`flex flex-wrap justify-between gap-x-3 text-[11px] ${tema.textoSuave}`}>
            <span>
              Límite {formatearMontoTexto(fila.limite, moneda)} · aviso al {fila.umbral}%
            </span>
            <span className="font-semibold">{fila.porcentaje}%</span>
          </p>
          {fila.estado === 'excedido' && fila.excedido !== null && (
            <p className={`text-xs font-semibold ${tema.textoError}`}>
              Excedido por {formatearMontoTexto(fila.excedido, moneda)}.
            </p>
          )}
        </div>
      )}

      {fila.limite !== null && !conPresupuesto && faltantes.length > 0 && (
        <p className={`text-[11px] ${tema.textoSuave}`}>
          Límite {formatearMontoTexto(fila.limite, moneda)}: sin estado hasta que se pueda calcular.
        </p>
      )}

      {faltantes.length > 0 && (
        <div role="note" className={`flex items-start gap-2 rounded-lg border px-3 py-2 text-xs ${tema.avisoAmbar}`}>
          <IconoAlerta className="mt-px h-4 w-4 shrink-0" />
          <div className="space-y-0.5">
            {faltantes.map((f) => (
              <p key={`${f.origen}-${f.destino}-${f.fecha}`}>{textoTasaFaltante(f)}</p>
            ))}
            <p>Regístrala en «Tasas de Cambio» para ver el total.</p>
          </div>
        </div>
      )}

      {onSeleccionar && (
        <button
          type="button"
          aria-pressed={seleccionada}
          onClick={onSeleccionar}
          className={`rounded-lg border px-3 py-1.5 text-xs font-semibold focus:outline-none focus-visible:ring-2 focus-visible:ring-purple-500 ${
            seleccionada ? 'border-purple-500 text-purple-500' : tema.linea
          }`}
        >
          {seleccionada ? 'Desglose en la gráfica' : 'Ver desglose por subcategoría'}
        </button>
      )}

      {mostrarSubcategorias && fila.subcategorias.length > 0 && (
        <ul className={`space-y-1 border-t pt-2 ${tema.linea}`} aria-label={`Desglose de ${fila.nombre}`}>
          {fila.subcategorias.map((sub) => (
            <li key={sub.id_categoria} className="flex flex-wrap items-center justify-between gap-2 text-xs">
              <span className="flex min-w-0 flex-wrap items-center gap-2">
                <span className={`break-words ${sub.archivada ? tema.apagado : tema.textoSuave}`}>
                  › {sub.nombre}
                </span>
                {sub.archivada && (
                  <span className={`rounded-md px-1.5 py-0.5 text-[10px] font-bold ${tema.chipAmbar}`}>
                    Archivada
                  </span>
                )}
              </span>
              <span className="font-semibold">
                {sub.gastado !== null ? formatearMontoTexto(sub.gastado, moneda) : 'Sin calcular'}
              </span>
            </li>
          ))}
        </ul>
      )}
    </li>
  );
}
