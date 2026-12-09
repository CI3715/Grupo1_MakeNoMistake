'use client';

import React, { useState } from 'react';
import { Movimiento } from '../types/cuentas';

const TAMANO_PAGINA = 100;

interface Props {
  movimientos: Movimiento[];
  onCorregir: (movimiento: Movimiento) => void;
  modoOscuro?: boolean;
}

/**
 * Historial de movimientos sin desplazamiento horizontal (Entrega 10).
 *
 * Se adapta al ancho de SU contenedor (no al de la ventana) con consultas de contenedor:
 * - ancho suficiente: tabla de columnas fijas (`table-fixed`) cuyo texto largo se parte en
 *   varias líneas en lugar de ensanchar la tabla;
 * - ancho reducido (teléfono, ventana angosta): cada movimiento es una tarjeta apilada.
 * En ningún caso aparece una barra de desplazamiento horizontal.
 */
export const ListaMovimientos: React.FC<Props> = ({ movimientos, onCorregir, modoOscuro = true }) => {
  const claveLista = `${movimientos[0]?.cuenta_id ?? ''}:${movimientos.length}`;
  const [paginacion, setPaginacion] = useState({ clave: claveLista, limite: TAMANO_PAGINA });
  const limiteActual = paginacion.clave === claveLista ? paginacion.limite : TAMANO_PAGINA;
  const movimientosVisibles = movimientos.slice(0, limiteActual);
  const hayMas = movimientos.length > movimientosVisibles.length;
  const restantes = movimientos.length - movimientosVisibles.length;
  const textMuted = modoOscuro ? 'text-gray-400' : 'text-gray-500';
  const divisor = modoOscuro ? 'divide-gray-800' : 'divide-gray-200';

  const colorDeMonto = (formateado: string) => {
    const esNegativo = formateado.trim().startsWith('-');
    return esNegativo
      ? modoOscuro ? 'text-rose-400' : 'text-rose-500'
      : modoOscuro ? 'text-emerald-400' : 'text-emerald-500';
  };

  const estadoDe = (m: Movimiento) => {
    // El original corregido y su ajuste muestran el mismo estado «Corregido».
    // La referencia al original solo se deja como ayuda (title), no como texto.
    const estaCorregido = m.es_corregido || m.es_ajuste;
    const ayuda = m.es_ajuste
      ? `Ajuste que corrige el movimiento ${m.movimiento_referenciado_id ?? ''}`.trim()
      : 'Este movimiento tiene una corrección';

    if (m.es_gasto_de_grupo) {
      return (
        <span
          title="Parte de un gasto compartido en un grupo"
          className={`inline-block rounded-md px-2 py-0.5 text-[10px] font-bold ${
            modoOscuro ? 'bg-purple-900/60 text-purple-200' : 'bg-purple-100 text-purple-800'
          }`}
        >
          Gasto de grupo
        </span>
      );
    }
    if (estaCorregido) {
      return (
        <span
          title={ayuda}
          className={`inline-block rounded-md px-2 py-0.5 text-[10px] font-bold ${
            modoOscuro ? 'bg-amber-900/60 text-amber-200' : 'bg-amber-200 text-amber-900'
          }`}
        >
          Corregido
        </span>
      );
    }
    return <span className={`text-xs ${textMuted}`}>Normal</span>;
  };

  const accionDe = (m: Movimiento) =>
    m.es_gasto_de_grupo ? (
      // Un gasto de grupo no se corrige desde el libro (RF-COM-10); el núcleo también lo rechaza.
      <span className={`text-[11px] leading-tight ${textMuted}`}>Se corrige en el grupo</span>
    ) : (
      /* El botón se mantiene siempre: un movimiento (o su ajuste) se puede volver a corregir. */
      <button type="button" onClick={() => onCorregir(m)} className="btn btn-primario">
        Corregir
      </button>
    );

  return (
    <div className="@container">
      {/* Ancho amplio: tabla de columnas fijas, sin barra horizontal. */}
      <table className="hidden w-full table-fixed text-left text-xs @[40rem]:table">
        <caption className="sr-only">Historial de movimientos de la cuenta</caption>
        <colgroup>
          <col className="w-[6.25rem]" />
          <col className="w-[20%]" />
          <col />
          <col className="w-[8.5rem]" />
          <col className="w-[7rem]" />
          <col className="w-[6.5rem]" />
        </colgroup>
        <thead className={`text-[10px] uppercase tracking-wider ${textMuted}`}>
          <tr className={`border-b ${modoOscuro ? 'border-gray-800' : 'border-gray-200'}`}>
            <th scope="col" className="px-2 pb-2 pl-0 font-semibold">Fecha</th>
            <th scope="col" className="px-2 pb-2 font-semibold">Categoría</th>
            <th scope="col" className="px-2 pb-2 font-semibold">Nota</th>
            <th scope="col" className="px-2 pb-2 text-right font-semibold">Monto</th>
            <th scope="col" className="px-2 pb-2 text-center font-semibold">Estado</th>
            <th scope="col" className="px-2 pb-2 pr-0 text-right font-semibold">Acción</th>
          </tr>
        </thead>
        <tbody className={`divide-y ${divisor}`}>
          {movimientosVisibles.map((m) => (
            <tr key={m.id} className="fila-hover align-middle">
              <td className={`py-2.5 pl-0 pr-2 ${textMuted}`}>{m.fecha}</td>
              <td className="break-words px-2 py-2.5 font-medium">{m.categoria_nombre}</td>
              <td className={`break-words px-2 py-2.5 ${textMuted}`}>{m.nota || '—'}</td>
              <td className={`break-words px-2 py-2.5 text-right font-bold ${colorDeMonto(m.monto_formateado)}`}>
                {m.monto_formateado}
              </td>
              <td className="px-2 py-2.5 text-center">{estadoDe(m)}</td>
              <td className="py-2.5 pl-2 pr-0 text-right">{accionDe(m)}</td>
            </tr>
          ))}
        </tbody>
      </table>

      {/* Ancho reducido: una tarjeta apilada por movimiento. */}
      <ul className={`divide-y @[40rem]:hidden ${divisor}`}>
        {movimientosVisibles.map((m) => (
          <li key={m.id} className="flex flex-col gap-1.5 py-3 first:pt-0 last:pb-0">
            <div className="flex items-start justify-between gap-3">
              <span className="min-w-0 break-words text-sm font-semibold">{m.categoria_nombre}</span>
              <span className={`shrink-0 text-sm font-bold ${colorDeMonto(m.monto_formateado)}`}>
                {m.monto_formateado}
              </span>
            </div>
            <p className={`break-words text-xs ${textMuted}`}>
              {m.fecha}
              {m.nota ? ` · ${m.nota}` : ''}
            </p>
            <div className="flex items-center justify-between gap-3">
              {estadoDe(m)}
              {accionDe(m)}
            </div>
          </li>
        ))}
      </ul>

      {hayMas && (
        <div className="mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-gray-500/20 pt-3">
          <p className={`text-xs ${textMuted}`}>
            Mostrando {movimientosVisibles.length} de {movimientos.length} movimientos
          </p>
          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              onClick={() =>
                setPaginacion({
                  clave: claveLista,
                  limite: limiteActual + TAMANO_PAGINA,
                })
              }
              className="btn btn-primario"
            >
              Cargar {Math.min(TAMANO_PAGINA, restantes)} más
            </button>
            <button
              type="button"
              onClick={() =>
                setPaginacion({
                  clave: claveLista,
                  limite: movimientos.length,
                })
              }
              className={`rounded-xl border px-3 py-1.5 text-xs font-semibold transition cursor-pointer ${
                modoOscuro
                  ? 'border-gray-700 text-gray-200 hover:bg-white/10'
                  : 'border-gray-300 text-slate-700 hover:bg-gray-100'
              }`}
            >
              Mostrar todos
            </button>
          </div>
        </div>
      )}
    </div>
  );
};
