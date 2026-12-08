'use client';

import React from 'react';
import { temaGraficas } from './temaGraficas';
import type { FilaTabla } from './tipos';

interface Props {
  modoOscuro: boolean;
  /** Nombre de la tabla para lectores de pantalla (la gráfica a la que acompaña). */
  titulo: string;
  /** Encabezados; el primero es el concepto y los demás, valores. */
  columnas: string[];
  filas: FilaTabla[];
  /** Si la tabla arranca desplegada. */
  abierta?: boolean;
}

/**
 * Tabla con los valores exactos de una gráfica, plegable bajo ella (ADR-020). Muestra los textos
 * que entregó el núcleo, ya con formato local; no calcula nada. Si la tabla es más ancha que la
 * pantalla, se desplaza dentro de su propio recuadro y la página no desborda (RNF-19).
 */
export function TablaValores({ modoOscuro, titulo, columnas, filas, abierta = false }: Props) {
  const tema = temaGraficas(modoOscuro);
  return (
    <details open={abierta} className="mt-3 min-w-0">
      <summary
        className={`cursor-pointer text-xs font-semibold ${tema.textoEnlace} ${tema.foco} rounded`}
      >
        Ver tabla de valores exactos
      </summary>
      <div className={`mt-2 overflow-x-auto rounded-xl border ${tema.linea}`}>
        <table className="w-full min-w-0 border-collapse text-xs">
          <caption className="sr-only">{titulo}</caption>
          <thead className={tema.cabeceraTabla}>
            <tr>
              {columnas.map((c, i) => (
                <th
                  key={c}
                  scope="col"
                  className={`px-2 py-2 font-semibold ${i === 0 ? 'text-left' : 'text-right'}`}
                >
                  {c}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {filas.map((fila) => (
              <tr key={fila.clave} className={`border-t ${tema.linea}`}>
                {fila.celdas.map((celda, i) =>
                  i === 0 ? (
                    <th key={i} scope="row" className="px-2 py-1.5 text-left font-medium">
                      {celda}
                      {fila.aviso && (
                        <span className={`mt-0.5 block text-[11px] font-normal ${tema.aviso}`}>
                          {fila.aviso}
                        </span>
                      )}
                    </th>
                  ) : (
                    <td key={i} className="px-2 py-1.5 text-right tabular-nums whitespace-nowrap">
                      {celda}
                    </td>
                  )
                )}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </details>
  );
}
