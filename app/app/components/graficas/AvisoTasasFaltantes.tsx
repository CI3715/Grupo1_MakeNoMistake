'use client';

import React from 'react';
import type { TasaFaltanteDto } from '../../utils/comandosPresupuestos';
import { faltantesUnicas, textoTasaFaltante } from '../../utils/presupuestosVista';
import { IconoAlerta } from '../Iconos';
import { temaGraficas } from './temaGraficas';

interface Props {
  modoOscuro: boolean;
  faltantes: TasaFaltanteDto[];
  /** Frase que explica por qué falta un valor en la gráfica. */
  introduccion?: string;
}

/**
 * Aviso de las tasas que faltan (RF-CAM-04): dice cuál falta (par de monedas y fecha) y que el
 * valor afectado no se dibuja. No se muestra nada si no falta ninguna.
 */
export function AvisoTasasFaltantes({
  modoOscuro,
  faltantes,
  introduccion = 'Estos valores no se dibujan porque falta una tasa de cambio:',
}: Props) {
  const tema = temaGraficas(modoOscuro);
  const unicas = faltantesUnicas(faltantes);
  if (unicas.length === 0) return null;
  return (
    <div role="status" className={`mt-3 rounded-xl border p-3 text-xs ${tema.avisoAmbar}`}>
      <p className="flex items-start gap-1.5 font-semibold">
        <IconoAlerta className="mt-0.5 h-3.5 w-3.5 shrink-0" />
        <span className="min-w-0">{introduccion}</span>
      </p>
      <ul className="mt-1 list-disc space-y-0.5 pl-9">
        {unicas.map((f) => (
          <li key={`${f.origen}-${f.destino}-${f.fecha}`}>{textoTasaFaltante(f)}</li>
        ))}
      </ul>
    </div>
  );
}
