'use client';

import React from 'react';
import { temaGraficas } from './temaGraficas';

export interface ElementoLeyenda {
  nombre: string;
  /** Clase `bg-*` de la muestra (de `temaGraficas`). */
  claseMuestra: string;
  /** `cuadro` para barras; `linea` para el neto, el límite o una línea. */
  forma: 'cuadro' | 'linea';
}

interface Props {
  modoOscuro: boolean;
  elementos: ElementoLeyenda[];
}

/** Leyenda de una gráfica: una muestra de color y su nombre. Las muestras son elementos HTML. */
export function LeyendaGrafica({ modoOscuro, elementos }: Props) {
  const tema = temaGraficas(modoOscuro);
  return (
    <ul className={`mb-3 flex flex-wrap gap-x-4 gap-y-1 text-xs ${tema.textoSuave}`}>
      {elementos.map((e) => (
        <li key={e.nombre} className="flex items-center gap-1.5">
          <span
            aria-hidden="true"
            className={`inline-block ${e.forma === 'cuadro' ? 'h-2.5 w-2.5 rounded-sm' : 'h-0.5 w-4'} ${e.claseMuestra}`}
          />
          {e.nombre}
        </li>
      ))}
    </ul>
  );
}
