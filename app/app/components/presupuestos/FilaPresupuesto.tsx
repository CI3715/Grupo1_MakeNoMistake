'use client';

import React from 'react';
import type { AvancePresupuestoDto, LimiteDto } from '../../utils/comandosPresupuestos';
import { formatearMontoTexto } from '../../utils/formato';
import {
  ETIQUETA_ESTADO,
  claseChipEstado,
  faltantesUnicas,
  nombreDelMes,
  textoTasaFaltante,
} from '../../utils/presupuestosVista';
import { temaCategorias } from '../../utils/temaCategorias';
import { BotonAccion } from '../social/BotonAccion';
import { IconoAlerta } from '../Iconos';
import { BarraAvance } from './BarraAvance';

interface Props {
  limite: LimiteDto;
  /** Ruta con el nombre actual de la categoría: «Alimentación › Mercado». */
  ruta: string;
  /** Avance del mes; undefined si el núcleo no lo entregó. */
  avance?: AvancePresupuestoDto;
  /** Moneda base para rotular montos cuando no hay avance. */
  monedaBase: string | null;
  modoOscuro: boolean;
  /** true mientras se pide confirmación para quitar este límite. */
  confirmandoQuitar: boolean;
  cargando: boolean;
  onCambiar: () => void;
  onPedirQuitar: () => void;
  onConfirmarQuitar: () => void;
  onCancelarQuitar: () => void;
}

/**
 * Un límite mensual con su avance (RF-PRE-01, 02 y 03): barra, estado, gastado frente al límite
 * y, si falta una tasa, cuál es en lugar de un porcentaje (INV-02). No calcula nada: muestra lo que
 * entrega el núcleo.
 */
export function FilaPresupuesto({
  limite,
  ruta,
  avance,
  monedaBase,
  modoOscuro,
  confirmandoQuitar,
  cargando,
  onCambiar,
  onPedirQuitar,
  onConfirmarQuitar,
  onCancelarQuitar,
}: Props) {
  const tema = temaCategorias(modoOscuro);
  const moneda = avance?.moneda_base ?? monedaBase ?? '';
  const faltantes = avance ? faltantesUnicas(avance.faltantes) : [];
  const calculado =
    avance !== undefined &&
    avance.estado !== null &&
    avance.gastado !== null &&
    avance.porcentaje !== null;
  const boton = `rounded-lg border px-2.5 py-1 text-[11px] font-semibold transition cursor-pointer disabled:cursor-not-allowed disabled:opacity-60 focus:outline-none focus-visible:ring-2 focus-visible:ring-purple-400 ${tema.botonSecundario}`;

  return (
    <li className={`space-y-2.5 rounded-xl border px-3 py-3 ${tema.fila}`}>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex min-w-0 flex-wrap items-center gap-2">
          <span className="break-words text-sm font-semibold">{ruta}</span>
          {avance && avance.estado !== null && (
            <span
              className={`rounded-md px-2 py-0.5 text-[10px] font-bold ${claseChipEstado(avance.estado, modoOscuro)}`}
            >
              {ETIQUETA_ESTADO[avance.estado]}
            </span>
          )}
        </div>
        <div className="flex flex-wrap gap-1.5">
          <button
            type="button"
            onClick={onCambiar}
            disabled={cargando}
            className={boton}
            aria-label={`Cambiar el límite de ${ruta}`}
          >
            Cambiar
          </button>
          <button
            type="button"
            onClick={onPedirQuitar}
            disabled={cargando}
            className={boton}
            aria-label={`Quitar el límite de ${ruta}`}
          >
            Quitar
          </button>
        </div>
      </div>

      {calculado && avance && avance.estado !== null && avance.porcentaje !== null && (
        <div className="space-y-1.5">
          <BarraAvance
            etiqueta={`Avance de ${ruta}`}
            porcentaje={avance.porcentaje}
            estado={avance.estado}
          />
          <p className="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-0.5 text-xs">
            <span>
              <strong>{formatearMontoTexto(avance.gastado, avance.moneda_base)}</strong>
              <span className={tema.textoSuave}>
                {' '}
                de {formatearMontoTexto(avance.limite, avance.moneda_base)}
              </span>
            </span>
            <span className="font-semibold">{avance.porcentaje}%</span>
          </p>
          {avance.estado === 'excedido' && avance.excedido !== null && (
            <p className={`text-xs font-semibold ${tema.textoError}`}>
              Excedido por {formatearMontoTexto(avance.excedido, avance.moneda_base)}.
            </p>
          )}
        </div>
      )}

      {avance && faltantes.length > 0 && (
        <div role="note" className={`flex items-start gap-2 rounded-lg border px-3 py-2 text-xs ${tema.avisoAmbar}`}>
          <IconoAlerta className="mt-px h-4 w-4 shrink-0" />
          <div className="space-y-0.5">
            <p className="font-semibold">No se puede calcular el avance de este mes.</p>
            {faltantes.map((f) => (
              <p key={`${f.origen}-${f.destino}-${f.fecha}`}>{textoTasaFaltante(f)}</p>
            ))}
            <p>Regístrala en «Tasas de Cambio» y el avance aparecerá aquí.</p>
          </div>
        </div>
      )}

      {!avance && (
        <p className={`text-xs ${tema.textoSuave}`}>
          El avance de este mes no está disponible por ahora. Tu límite sigue guardado.
        </p>
      )}

      <p className={`text-[11px] ${tema.textoSuave}`}>
        Límite de {formatearMontoTexto(limite.monto, moneda)} al mes · aviso al llegar al{' '}
        {limite.umbral}% · rige desde {nombreDelMes(limite.desde)}.
      </p>

      {confirmandoQuitar && (
        <div role="alertdialog" aria-label={`Quitar el límite de ${ruta}`} className={`space-y-2 rounded-lg border px-3 py-2.5 text-xs ${tema.avisoAmbar}`}>
          <p>
            ¿Quitar el límite de <strong>{ruta}</strong>? Desde este mes dejará de tener límite; los
            meses anteriores conservan el que tenían.
          </p>
          <div className="flex gap-2">
            <BotonAccion modoOscuro={modoOscuro} variante="peligro" cargando={cargando} onClick={onConfirmarQuitar}>
              Sí, quitar
            </BotonAccion>
            <BotonAccion modoOscuro={modoOscuro} variante="secundario" deshabilitado={cargando} onClick={onCancelarQuitar}>
              Cancelar
            </BotonAccion>
          </div>
        </div>
      )}
    </li>
  );
}
