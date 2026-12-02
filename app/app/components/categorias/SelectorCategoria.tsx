'use client';

import React from 'react';
import type { SugerenciaCategoriaDto } from '../../utils/comandosCategorias';
import type { CategoriaDto } from '../../utils/tauriCommands';
import { opcionesDeCategorias } from '../../utils/categoriasArbol';
import { temaCategorias } from '../../utils/temaCategorias';

interface Props {
  id: string;
  modoOscuro: boolean;
  categorias: CategoriaDto[];
  tipo: 'gasto' | 'ingreso';
  /** Id de la categoría elegida («» si no hay). */
  valor: string;
  onCambio: (id: string) => void;
  /** Sugerencia vigente del núcleo. Solo se marca si la categoría elegida es esa misma. */
  sugerencia?: SugerenciaCategoriaDto | null;
  /** Error del campo «categoria», que se pinta debajo. */
  error?: string;
}

/**
 * Selector de categoría de los formularios de movimientos (RF-LIB-07, RF-INF-06): categorías con
 * sus subcategorías debajo («Alimentación › Mercado»), sin las archivadas. Si la categoría
 * elegida es la sugerida la marca como «Sugerida» y dice por qué; solo presenta lo que
 * entrega el núcleo.
 */
export function SelectorCategoria({
  id,
  modoOscuro,
  categorias,
  tipo,
  valor,
  onCambio,
  sugerencia = null,
  error,
}: Props) {
  const tema = temaCategorias(modoOscuro);
  const opciones = opcionesDeCategorias(categorias, tipo);
  const idError = `${id}-error`;
  const idSugerencia = `${id}-sugerencia`;
  const mostrarSugerida = sugerencia !== null && valor === sugerencia.categoria_id;

  return (
    <div>
      <label htmlFor={id} className={`block text-xs font-semibold mb-1 ${tema.textoSuave}`}>
        Categoría
      </label>
      <select
        id={id}
        value={valor}
        onChange={(e) => onCambio(e.target.value)}
        aria-invalid={error ? true : undefined}
        aria-describedby={[error ? idError : null, mostrarSugerida ? idSugerencia : null].filter(Boolean).join(' ') || undefined}
        className={`w-full border px-3 py-2 rounded-xl text-xs focus:outline-none focus:ring-1 focus:ring-purple-500 cursor-pointer ${tema.campo} ${
          error ? tema.campoError : ''
        }`}
      >
        <option value="">{opciones.length === 0 ? 'No hay categorías disponibles...' : 'Seleccione categoría...'}</option>
        {opciones.map((o) => (
          <option key={o.id} value={o.id}>
            {o.etiqueta}
          </option>
        ))}
      </select>

      {/* Región «polite»: el lector de pantalla anuncia la sugerencia cuando aparece. */}
      <div aria-live="polite">
        {mostrarSugerida && sugerencia && (
          <p id={idSugerencia} className={`mt-1.5 flex flex-wrap items-center gap-x-2 gap-y-1 text-[11px] ${tema.textoSuave}`}>
            <span className={`rounded-md px-2 py-0.5 text-[10px] font-bold uppercase tracking-wide ${tema.chip}`}>
              Sugerida
            </span>
            <span>{sugerencia.motivo}.</span>
            <span>Puedes cambiarla; no se guarda hasta que pulses «Guardar».</span>
          </p>
        )}
      </div>

      {error && (
        <p id={idError} className={`text-[11px] font-medium mt-1 ${tema.textoError}`}>
          {error}
        </p>
      )}
    </div>
  );
}
