'use client';

import React, { useEffect } from 'react';
import type { CategoriaNodoDto } from '../../utils/comandosCategorias';
import type { ModoDialogoCategoria } from '../../types/categorias';
import { temaCategorias } from '../../utils/temaCategorias';
import { BotonAccion } from '../social/BotonAccion';
import { IconoAlerta } from '../Iconos';

interface Props {
  modo: ModoDialogoCategoria;
  categoria: CategoriaNodoDto;
  /** Mensaje del núcleo cuando algo se rechazó. */
  mensaje?: string;
  cargando: boolean;
  modoOscuro: boolean;
  onConfirmarArchivar: () => void;
  onConfirmarEliminar: () => void;
  onCerrar: () => void;
}

/**
 * Confirma archivar o eliminar. Si el dominio rechaza la eliminación porque la categoría tuvo
 * movimientos o presupuesto (RF-LIB-07), la misma ventana ofrece archivarla.
 */
export function DialogoCategoria({
  modo,
  categoria,
  mensaje,
  cargando,
  modoOscuro,
  onConfirmarArchivar,
  onConfirmarEliminar,
  onCerrar,
}: Props) {
  const tema = temaCategorias(modoOscuro);

  useEffect(() => {
    const alTeclear = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onCerrar();
    };
    window.addEventListener('keydown', alTeclear);
    return () => window.removeEventListener('keydown', alTeclear);
  }, [onCerrar]);

  const titulo =
    modo === 'archivar'
      ? `Archivar «${categoria.nombre}»`
      : modo === 'eliminar'
        ? `Eliminar «${categoria.nombre}»`
        : modo === 'rechazada'
          ? `No se puede eliminar «${categoria.nombre}»`
          : 'No se pudo completar la acción';

  return (
    <div className="fixed inset-0 z-[60] flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm">
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby="dialogo-categoria-titulo"
        className={`w-full max-w-md rounded-2xl border p-6 shadow-xl ${tema.tarjeta}`}
      >
        <h3 id="dialogo-categoria-titulo" className="mb-2 flex items-center gap-2 text-lg font-bold">
          {(modo === 'rechazada' || modo === 'error') && <IconoAlerta className="h-5 w-5 shrink-0 text-amber-500" />}
          <span>{titulo}</span>
        </h3>

        {modo === 'archivar' && (
          <p className={`text-xs ${tema.neutro}`}>
            Dejará de ofrecerse (con sus subcategorías) para movimientos nuevos y en las sugerencias. Sus
            movimientos conservan la categoría y siguen apareciendo en los informes.
          </p>
        )}
        {modo === 'eliminar' && (
          <p className={`text-xs ${tema.neutro}`}>
            Solo se puede eliminar una categoría que nunca tuvo movimientos ni presupuesto. Si los tuvo, podrás
            archivarla en su lugar.
          </p>
        )}
        {(modo === 'rechazada' || modo === 'error') && (
          <p role="alert" className={`text-xs ${tema.neutro}`}>
            {mensaje}
          </p>
        )}

        <div className="flex flex-wrap justify-end gap-3 pt-4">
          <BotonAccion modoOscuro={modoOscuro} variante="secundario" deshabilitado={cargando} onClick={onCerrar}>
            {modo === 'error' ? 'Cerrar' : 'Cancelar'}
          </BotonAccion>
          {modo === 'eliminar' && (
            <BotonAccion modoOscuro={modoOscuro} variante="peligro" cargando={cargando} onClick={onConfirmarEliminar}>
              Eliminar
            </BotonAccion>
          )}
          {(modo === 'archivar' || modo === 'rechazada') && (
            <BotonAccion modoOscuro={modoOscuro} cargando={cargando} onClick={onConfirmarArchivar}>
              Archivar
            </BotonAccion>
          )}
        </div>
      </div>
    </div>
  );
}
