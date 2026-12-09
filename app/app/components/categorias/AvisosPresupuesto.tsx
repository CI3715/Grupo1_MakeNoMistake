'use client';

import React from 'react';
import type { AvisoPresupuestoDto } from '../../utils/comandosCategorias';
import { formatearMontoTexto } from '../../utils/formato';
import { IconoAlerta, IconoCruz } from '../Iconos';

interface Props {
  avisos: AvisoPresupuestoDto[];
  modoOscuro: boolean;
  onCerrar: (indice: number) => void;
}

/**
 * Avisos de presupuesto dentro de la aplicación (RF-PRE-03): uno al cruzar el umbral y otro al
 * superar el límite, con el monto excedido. Los calcula el núcleo y llegan en la respuesta del
 * registro (una sola vez por cruce); aquí solo se muestran. No bloquean nada: no son un
 * diálogo, no tapan la pantalla ni piden confirmación; el gasto ya está registrado.
 */
export function AvisosPresupuesto({ avisos, modoOscuro, onCerrar }: Props) {
  if (avisos.length === 0) return null;

  // Fondo opaco de alto contraste: estos avisos flotan sobre el contenido y no deben transparentarse.
  const claseExcedido = modoOscuro
    ? 'border-rose-500/80 bg-[#2b0f18] text-rose-100'
    : 'border-rose-400 bg-rose-50 text-rose-950';
  const claseUmbral = modoOscuro
    ? 'border-amber-500/80 bg-[#2a1d0b] text-amber-100'
    : 'border-amber-400 bg-amber-50 text-amber-950';

  return (
    <div
      role="region"
      aria-label="Avisos de presupuesto"
      className="pointer-events-none fixed bottom-4 right-4 z-[70] flex w-[min(24rem,calc(100vw-2rem))] flex-col gap-2"
    >
      {avisos.map((a, i) => {
        const excedido = a.tipo === 'limite';
        return (
          <div
            key={`${a.tipo}-${a.categoria}-${i}`}
            role={excedido ? 'alert' : 'status'}
            className={`pointer-events-auto flex items-start gap-2 rounded-xl border px-3.5 py-3 text-xs shadow-2xl ${
              excedido ? claseExcedido : claseUmbral
            }`}
          >
            <IconoAlerta className="mt-px h-4 w-4 shrink-0" />
            <div className="min-w-0 flex-1 space-y-0.5">
              <p className="font-bold">
                {excedido ? `Superaste el límite de ${a.categoria}` : `Cerca del límite de ${a.categoria}`}
              </p>
              {excedido && a.excedido !== null ? (
                <p>
                  Te pasaste por <strong>{formatearMontoTexto(a.excedido, a.moneda)}</strong> este mes (llevas{' '}
                  {formatearMontoTexto(a.gastado, a.moneda)} de {formatearMontoTexto(a.limite, a.moneda)}).
                </p>
              ) : (
                <p>
                  Llegaste al {a.umbral}% de tu límite este mes: llevas {formatearMontoTexto(a.gastado, a.moneda)} de{' '}
                  {formatearMontoTexto(a.limite, a.moneda)}.
                </p>
              )}
              <p className="opacity-80">El gasto se registró igual.</p>
            </div>
            <button
              type="button"
              onClick={() => onCerrar(i)}
              aria-label="Cerrar aviso"
              className="rounded-md p-1 cursor-pointer hover:bg-black/10 focus:outline-none focus-visible:ring-2 focus-visible:ring-purple-400"
            >
              <IconoCruz className="h-3.5 w-3.5" />
            </button>
          </div>
        );
      })}
    </div>
  );
}
