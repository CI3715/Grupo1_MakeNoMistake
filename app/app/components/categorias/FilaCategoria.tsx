'use client';

import React from 'react';
import type { CategoriaNodoDto } from '../../utils/comandosCategorias';
import { temaCategorias } from '../../utils/temaCategorias';
import { IconoAlerta } from '../Iconos';

interface Props {
  categoria: CategoriaNodoDto;
  modoOscuro: boolean;
  /** true en una subcategoría (segundo nivel): no admite subcategorías propias. */
  esSubcategoria: boolean;
  onRenombrar: () => void;
  onAgregarSubcategoria: () => void;
  onArchivar: () => void;
  onEliminar: () => void;
}

/** Una fila del árbol: nombre, marcas y acciones. Solo presenta; las reglas las aplica el dominio. */
export function FilaCategoria({
  categoria,
  modoOscuro,
  esSubcategoria,
  onRenombrar,
  onAgregarSubcategoria,
  onArchivar,
  onEliminar,
}: Props) {
  const tema = temaCategorias(modoOscuro);
  const boton = `rounded-lg border px-2.5 py-1 text-[11px] font-semibold transition cursor-pointer focus:outline-none focus-visible:ring-2 focus-visible:ring-purple-400 ${tema.botonSecundario}`;
  const nombre = categoria.nombre;

  return (
    <div className={`rounded-xl border px-3 py-2.5 ${tema.fila}`}>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex min-w-0 flex-wrap items-center gap-2">
          <span className={`text-sm font-semibold break-words ${categoria.archivada ? tema.apagado : ''}`}>{nombre}</span>
          {categoria.de_fabrica && (
            <span className={`rounded-md px-2 py-0.5 text-[10px] font-bold ${tema.chip}`}>De fábrica</span>
          )}
          {categoria.archivada && (
            <span className={`rounded-md px-2 py-0.5 text-[10px] font-bold ${tema.chipAmbar}`}>Archivada</span>
          )}
        </div>

        <div className="flex flex-wrap gap-1.5">
          {!categoria.archivada && (
            <button type="button" onClick={onRenombrar} className={boton} aria-label={`Renombrar ${nombre}`}>
              Renombrar
            </button>
          )}
          {!categoria.archivada && !esSubcategoria && (
            <button
              type="button"
              onClick={onAgregarSubcategoria}
              className={boton}
              aria-label={`Agregar una subcategoría a ${nombre}`}
            >
              + Subcategoría
            </button>
          )}
          {!categoria.archivada && (
            <button type="button" onClick={onArchivar} className={boton} aria-label={`Archivar ${nombre}`}>
              Archivar
            </button>
          )}
          <button type="button" onClick={onEliminar} className={boton} aria-label={`Eliminar ${nombre}`}>
            Eliminar
          </button>
        </div>
      </div>

      {categoria.nombre_repetido && (
        <p
          className={`mt-2 flex items-start gap-1.5 rounded-lg border px-2.5 py-1.5 text-[11px] ${tema.avisoAmbar}`}
          role="note"
        >
          <IconoAlerta className="mt-px h-3.5 w-3.5 shrink-0" />
          <span>
            Hay otra categoría llamada «{nombre}» en este nivel (se creó sin conexión en otro dispositivo). Se
            conservaron las dos: archiva una de ellas.
          </span>
        </p>
      )}
    </div>
  );
}
