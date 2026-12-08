'use client';

import React, { useState } from 'react';
import type { MesEvolucionDto } from '../../utils/comandosInformes';
import { fechaHoyLocal, formatearMontoTexto } from '../../utils/formato';
import { nombreDelMes, textoTasaFaltante } from '../../utils/presupuestosVista';
import { temaCategorias } from '../../utils/temaCategorias';
import { useEvolucionMensual } from '../../utils/useEvolucionMensual';
import { BotonAccion } from '../social/BotonAccion';
import { EncabezadoPantalla } from '../social/EncabezadoPantalla';
import { EstadoCargando } from '../social/EstadoCargando';
import { Tarjeta } from '../social/Tarjeta';
import { IconoAlerta } from '../Iconos';

interface Props {
  modoOscuro: boolean;
  /** Sube tras sincronizar el libro: se vuelve a leer. */
  versionDatos?: number;
}

/**
 * Escala de las barras: SOLO presentación. Convierte el texto que envió el núcleo en un número
 * para saber qué tan larga dibujar cada barra frente al mes más alto. Ningún monto que se muestra
 * sale de aquí: los textos en pantalla son los del núcleo, sin sumar ni restar (INV-03).
 */
function largoBarra(monto: string | null, maximo: number): number {
  if (monto === null || maximo <= 0) return 0;
  const valor = Number(monto);
  return Number.isFinite(valor) && valor > 0 ? Math.round((valor / maximo) * 100) : 0;
}

function maximoDeLasBarras(meses: MesEvolucionDto[]): number {
  return meses.reduce((max, m) => {
    const i = m.ingresos === null ? 0 : Number(m.ingresos);
    const g = m.gastos === null ? 0 : Number(m.gastos);
    return Math.max(max, Number.isFinite(i) ? i : 0, Number.isFinite(g) ? g : 0);
  }, 0);
}

/** «2026-11» → «nov. 2026» para la columna estrecha de la tabla. */
function mesCorto(mes: string): string {
  const nombre = nombreDelMes(mes);
  const m = /^(\p{L}+) de (\d{4})$/u.exec(nombre);
  return m ? `${m[1].slice(0, 3)}. ${m[2]}` : mes;
}

/**
 * Evolución mensual (Entrega 10): ingresos, gastos y neto de cada uno de los 12 meses que terminan
 * en el mes elegido (por defecto el en curso), en moneda base, de todas las cuentas o de una. Las
 * transferencias no cuentan. Cada movimiento se valora con la tasa de su fecha; si falta una, el
 * mes dice cuál y no muestra un neto incorrecto (INV-02). Solo presenta: el cálculo es del núcleo.
 * Funciona sin sesión y sin red (RNF-03).
 */
export function PantallaEvolucionMensual({ modoOscuro, versionDatos = 0 }: Props) {
  const tema = temaCategorias(modoOscuro);
  // El mes en curso se fija al abrir la pantalla (el render no debe leer el reloj).
  const [mesEnCurso] = useState(() => fechaHoyLocal().slice(0, 7));
  const [hastaMes, setHastaMes] = useState(mesEnCurso);
  const [cuentaId, setCuentaId] = useState('');
  const { evolucion, cuentas, cargando, error, reintentar } = useEvolucionMensual(
    hastaMes,
    cuentaId,
    versionDatos
  );

  const claseCampo = `w-full min-w-0 border px-3 py-2 rounded-xl text-xs focus:outline-none focus:ring-1 focus:ring-purple-500 ${tema.campo}`;
  const moneda = evolucion?.moneda_base ?? '';
  const maximo = evolucion ? maximoDeLasBarras(evolucion.meses) : 0;
  // El signo lo decide el núcleo: solo se mira si el texto empieza por «-».
  const claseNeto = (neto: string | null) =>
    neto === null ? tema.apagado : neto.startsWith('-') ? tema.negativo : tema.positivo;
  const mesesConFaltantes = evolucion ? evolucion.meses.filter((m) => m.faltantes.length > 0) : [];

  return (
    <div className="space-y-5">
      <EncabezadoPantalla
        modoOscuro={modoOscuro}
        titulo="Evolución mensual"
        subtitulo={
          evolucion
            ? `Ingresos, gastos y neto de ${nombreDelMes(evolucion.desde_mes)} a ${nombreDelMes(evolucion.hasta_mes)}, en ${evolucion.moneda_base}`
            : 'Ingresos, gastos y neto de los últimos 12 meses, en moneda base'
        }
      />

      <Tarjeta modoOscuro={modoOscuro} titulo="Filtros">
        <div className="grid gap-3 sm:grid-cols-2">
          <div>
            <label htmlFor="evolucion-hasta" className={`mb-1 block text-xs font-semibold ${tema.textoSuave}`}>
              Hasta el mes
            </label>
            <input
              id="evolucion-hasta"
              type="month"
              value={hastaMes}
              onChange={(e) => e.target.value && setHastaMes(e.target.value)}
              className={claseCampo}
            />
          </div>
          <div>
            <label htmlFor="evolucion-cuenta" className={`mb-1 block text-xs font-semibold ${tema.textoSuave}`}>
              Cuenta
            </label>
            <select
              id="evolucion-cuenta"
              value={cuentaId}
              onChange={(e) => setCuentaId(e.target.value)}
              className={`${claseCampo} cursor-pointer`}
            >
              <option value="">Todas las cuentas</option>
              {cuentas.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.nombre} · {c.moneda}
                </option>
              ))}
            </select>
          </div>
        </div>
        {hastaMes !== mesEnCurso && (
          <div className="mt-3">
            <BotonAccion modoOscuro={modoOscuro} variante="secundario" onClick={() => setHastaMes(mesEnCurso)}>
              Volver al mes en curso
            </BotonAccion>
          </div>
        )}
      </Tarjeta>

      {error && (
        <div role="alert" className={`space-y-3 rounded-2xl border p-4 text-xs ${tema.avisoError}`}>
          <p>{error}</p>
          <BotonAccion modoOscuro={modoOscuro} variante="secundario" onClick={reintentar}>
            Reintentar
          </BotonAccion>
        </div>
      )}

      {!error && cargando && evolucion === null && (
        <EstadoCargando modoOscuro={modoOscuro} que="la evolución mensual" />
      )}

      {evolucion !== null && !error && (
        <div className="space-y-4" aria-busy={cargando || undefined}>
          <div className="grid gap-3 sm:grid-cols-3">
            {(
              [
                ['Ingresos del período', evolucion.total_ingresos, ''],
                ['Gastos del período', evolucion.total_gastos, ''],
                ['Neto del período', evolucion.total_neto, claseNeto(evolucion.total_neto)],
              ] as const
            ).map(([titulo, valor, clase]) => (
              <div key={titulo} className={`rounded-2xl border px-4 py-3 ${tema.tarjeta}`}>
                <p className={`text-xs font-semibold ${tema.textoSuave}`}>{titulo}</p>
                <p className={`text-lg font-bold ${clase}`}>
                  {valor !== null ? formatearMontoTexto(valor, moneda) : 'Sin calcular'}
                </p>
              </div>
            ))}
          </div>

          {mesesConFaltantes.length > 0 && (
            <div role="note" className={`flex items-start gap-2 rounded-xl border px-3 py-2 text-xs ${tema.avisoAmbar}`}>
              <IconoAlerta className="mt-px h-4 w-4 shrink-0" />
              <div className="space-y-0.5">
                <p className="font-semibold">
                  Algunos meses no se pueden calcular completos: registra la tasa que falta en Tasas de Cambio.
                </p>
                {mesesConFaltantes.flatMap((m) =>
                  m.faltantes.map((f) => (
                    <p key={`${m.mes}-${f.origen}-${f.destino}-${f.fecha}`}>{textoTasaFaltante(f)}</p>
                  ))
                )}
              </div>
            </div>
          )}

          <Tarjeta modoOscuro={modoOscuro} titulo="Mes a mes">
            <div className="contenedor-tabla">
              <table className="tabla-fluida w-full text-xs">
                <caption className="sr-only">
                  Ingresos, gastos y neto de cada mes en {moneda}. Las transferencias no cuentan.
                </caption>
                <thead>
                  <tr className={tema.textoSuave}>
                    <th scope="col" className="py-2 pr-3 text-left font-semibold">Mes</th>
                    <th scope="col" className="py-2 pr-3 text-left font-semibold">Comparación</th>
                    <th scope="col" className="py-2 pr-3 text-right font-semibold">Ingresos</th>
                    <th scope="col" className="py-2 pr-3 text-right font-semibold">Gastos</th>
                    <th scope="col" className="py-2 text-right font-semibold">Neto</th>
                  </tr>
                </thead>
                <tbody>
                  {[...evolucion.meses].reverse().map((m) => (
                    <tr key={m.mes} className={`border-t ${tema.linea}`}>
                      <th scope="row" className="py-2 pr-3 text-left font-semibold whitespace-nowrap">
                        <span title={nombreDelMes(m.mes)}>{mesCorto(m.mes)}</span>
                        {m.faltantes.length > 0 && (
                          <IconoAlerta className="ml-1 inline h-3.5 w-3.5 align-text-bottom text-amber-500" />
                        )}
                      </th>
                      <td data-etiqueta="Comparación" className="w-1/3 py-2 pr-3">
                        <div className="space-y-1">
                          <progress
                            className="barra-avance"
                            data-estado="ingreso"
                            value={largoBarra(m.ingresos, maximo)}
                            max={100}
                            aria-label={`Ingresos de ${nombreDelMes(m.mes)}`}
                          />
                          <progress
                            className="barra-avance"
                            data-estado="gasto"
                            value={largoBarra(m.gastos, maximo)}
                            max={100}
                            aria-label={`Gastos de ${nombreDelMes(m.mes)}`}
                          />
                        </div>
                      </td>
                      <td data-etiqueta="Ingresos" className="py-2 pr-3 text-right whitespace-nowrap">
                        {m.ingresos !== null ? formatearMontoTexto(m.ingresos, moneda) : 'Sin calcular'}
                      </td>
                      <td data-etiqueta="Gastos" className="py-2 pr-3 text-right whitespace-nowrap">
                        {m.gastos !== null ? formatearMontoTexto(m.gastos, moneda) : 'Sin calcular'}
                      </td>
                      <td data-etiqueta="Neto" className={`py-2 text-right font-semibold whitespace-nowrap ${claseNeto(m.neto)}`}>
                        {m.neto !== null ? formatearMontoTexto(m.neto, moneda) : 'Sin calcular'}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            <p className={`mt-3 text-xs ${tema.textoSuave}`}>
              Verde: ingresos · Rojo: gastos. Las transferencias entre tus cuentas no cuentan como ingreso ni gasto.
            </p>
          </Tarjeta>
        </div>
      )}
    </div>
  );
}
