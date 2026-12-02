'use client';

import React from 'react';
import type { CategoriaNodoDto } from '../../utils/comandosCategorias';
import type { NodoArbol } from '../../utils/categoriasArbol';
import type { FormularioAbierto } from '../../types/categorias';
import { FilaCategoria } from './FilaCategoria';
import { FormularioNombreCategoria } from './FormularioNombreCategoria';

interface Props {
  nodos: NodoArbol[];
  modoOscuro: boolean;
  formulario: FormularioAbierto | null;
  errorNombre?: string;
  errorGeneral?: string;
  cargando: boolean;
  onAbrir: (formulario: FormularioAbierto) => void;
  onCerrar: () => void;
  onGuardar: (nombre: string) => void;
  onArchivar: (categoria: CategoriaNodoDto) => void;
  onEliminar: (categoria: CategoriaNodoDto) => void;
}

/** Árbol de dos niveles: cada categoría con sus subcategorías debajo. */
export function ArbolCategorias({
  nodos,
  modoOscuro,
  formulario,
  errorNombre,
  errorGeneral,
  cargando,
  onAbrir,
  onCerrar,
  onGuardar,
  onArchivar,
  onEliminar,
}: Props) {
  const renombrando = (c: CategoriaNodoDto) =>
    formulario?.modo === 'renombrar' && formulario.categoriaId === c.id;

  const fila = (c: CategoriaNodoDto, esSubcategoria: boolean) =>
    renombrando(c) ? (
      <FormularioNombreCategoria
        id={`renombrar-${c.id}`}
        modoOscuro={modoOscuro}
        etiqueta={`Nuevo nombre de «${c.nombre}»`}
        textoBoton="Guardar"
        valorInicial={c.nombre}
        errorNombre={errorNombre}
        errorGeneral={errorGeneral}
        cargando={cargando}
        onGuardar={onGuardar}
        onCancelar={onCerrar}
      />
    ) : (
      <FilaCategoria
        categoria={c}
        modoOscuro={modoOscuro}
        esSubcategoria={esSubcategoria}
        onRenombrar={() => onAbrir({ modo: 'renombrar', categoriaId: c.id })}
        onAgregarSubcategoria={() => onAbrir({ modo: 'crear', padreId: c.id })}
        onArchivar={() => onArchivar(c)}
        onEliminar={() => onEliminar(c)}
      />
    );

  return (
    <ul className="space-y-3">
      {nodos.map(({ categoria, hijas }) => (
        <li key={categoria.id} className="space-y-2">
          {fila(categoria, false)}
          {(hijas.length > 0 || (formulario?.modo === 'crear' && formulario.padreId === categoria.id)) && (
            <ul className="ml-4 space-y-2 border-l border-purple-500/30 pl-3 sm:ml-6">
              {hijas.map((h) => (
                <li key={h.id}>{fila(h, true)}</li>
              ))}
              {formulario?.modo === 'crear' && formulario.padreId === categoria.id && (
                <li>
                  <FormularioNombreCategoria
                    id={`sub-${categoria.id}`}
                    modoOscuro={modoOscuro}
                    etiqueta={`Nueva subcategoría de «${categoria.nombre}»`}
                    placeholder="Ej. Mercado"
                    textoBoton="Crear"
                    errorNombre={errorNombre}
                    errorGeneral={errorGeneral}
                    cargando={cargando}
                    onGuardar={onGuardar}
                    onCancelar={onCerrar}
                  />
                </li>
              )}
            </ul>
          )}
        </li>
      ))}
    </ul>
  );
}
