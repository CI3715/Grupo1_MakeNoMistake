'use client';

import React from 'react';
import type { EstadoPresupuesto } from '../../utils/comandosPresupuestos';

interface Props {
  /** Texto para el lector de pantalla: «Avance de Alimentación». */
  etiqueta: string;
  /** Porcentaje que calculó el núcleo (puede pasar de 100 si se excedió el límite). */
  porcentaje: number;
  estado: EstadoPresupuesto;
}

/**
 * Barra de avance de un presupuesto. Es un <progress> nativo (el relleno lo pinta el navegador,
 * sin estilos en línea) y su color sale de `data-estado` en `globals.css`. Solo recorta a 100 el
 * relleno: el porcentaje que se escribe al lado es el del núcleo.
 */
export function BarraAvance({ etiqueta, porcentaje, estado }: Props) {
  return (
    <progress
      className="barra-avance"
      data-estado={estado}
      value={Math.min(Math.max(porcentaje, 0), 100)}
      max={100}
      aria-label={`${etiqueta}: ${porcentaje}%`}
    />
  );
}
