'use client';

import React from 'react';
import { IconoAlerta } from '../Iconos';
import { temaGraficas } from './temaGraficas';
import type { LineaLectura } from './tipos';

interface Props {
  modoOscuro: boolean;
  /** Elemento leído («noviembre de 2026»); `null` si todavía no se eligió ninguno. */
  titulo: string | null;
  lineas: LineaLectura[];
  /** Avisos del elemento (tasas que faltan). */
  avisos?: string[];
  /** Texto cuando no hay elemento elegido. */
  indicacion: string;
}

/**
 * Lectura del valor exacto del elemento que se toca, se enfoca o está bajo el cursor. Reemplaza al
 * tooltip flotante, que exigiría posicionarse con `style` (la CSP no lo admite, ADR-020). Es una
 * región `aria-live`, así que un lector de pantalla anuncia el cambio.
 */
export function PanelLectura({ modoOscuro, titulo, lineas, avisos = [], indicacion }: Props) {
  const tema = temaGraficas(modoOscuro);
  const claseTono = { positivo: tema.positivo, negativo: tema.negativo, neutro: '' } as const;
  return (
    <div
      aria-live="polite"
      className={`mt-3 min-w-0 rounded-xl border p-3 text-xs ${tema.interior}`}
    >
      {titulo === null ? (
        <p className={tema.textoSuave}>{indicacion}</p>
      ) : (
        <>
          <p className="font-semibold">{titulo}</p>
          <dl className="mt-1.5 space-y-1">
            {lineas.map((l) => (
              <div key={l.etiqueta} className="flex items-baseline justify-between gap-3">
                <dt className={tema.textoSuave}>{l.etiqueta}</dt>
                <dd className={`text-right font-semibold tabular-nums ${claseTono[l.tono ?? 'neutro']}`}>
                  {l.valor}
                </dd>
              </div>
            ))}
          </dl>
          {avisos.map((a) => (
            <p key={a} className={`mt-2 flex items-start gap-1.5 ${tema.aviso}`}>
              <IconoAlerta className="mt-0.5 h-3.5 w-3.5 shrink-0" />
              <span className="min-w-0">{a}</span>
            </p>
          ))}
        </>
      )}
    </div>
  );
}
