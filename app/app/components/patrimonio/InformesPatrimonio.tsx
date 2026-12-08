'use client';

import React, { useState } from 'react';
import { formatearFechaDDMMYYYY } from '../../utils/formato';
import {
  MESES_MAXIMOS_INFORME,
  barrasDeCuentas,
  barrasDeMonedas,
  cantidadDeMeses,
  mesesAtras,
  puntosDeEvolucionPatrimonio,
} from '../../utils/informesVista';
import type { PatrimonioDto } from '../../utils/tauriCommands';
import { useEvolucionPatrimonio } from '../../utils/useEvolucionPatrimonio';
import { IconoAlerta } from '../Iconos';
import { GraficaBarras, GraficaLinea, esMontoCero } from '../graficas';

interface Props {
  modoOscuro: boolean;
  /** Patrimonio ya consultado a `fechaConsulta` (de `consultar_patrimonio`). */
  patrimonio: PatrimonioDto;
  fechaConsulta: string;
  /** Sube al cambiar la moneda base o crear una moneda: el informe se vuelve a pedir. */
  recarga?: number;
  /** Sube tras sincronizar el libro. */
  versionDatos?: number;
}

type Composicion = 'cuenta' | 'moneda';

/**
 * Gráficas del patrimonio (RF-INF-01): composición por cuenta o por moneda, y evolución del
 * patrimonio al cierre de cada mes.
 *
 *  - «Por cuenta» sale de `consultar_patrimonio` (`en_moneda_base` de cada cuenta).
 *  - «Por moneda» y la línea de evolución salen de `evolucion_patrimonio` (contrato en
 *    `comandosInformes.ts`, pendiente de Alejandro): el núcleo lleva cada moneda a moneda base. La
 *    interfaz no suma subtotales (RES-06). Si el comando aún no existe, se avisa y el resto de la
 *    pantalla sigue funcionando.
 */
export function InformesPatrimonio({
  modoOscuro,
  patrimonio,
  fechaConsulta,
  recarga = 0,
  versionDatos = 0,
}: Props) {
  const [composicion, setComposicion] = useState<Composicion>('cuenta');
  const [cuentaElegida, setCuentaElegida] = useState('');
  const [desdeElegido, setDesdeElegido] = useState<string | null>(null);

  // Mes de la fecha de consulta: la serie termina en él. «Desde» se mantiene dentro de 1 a 60 meses.
  const mesDeConsulta = fechaConsulta.slice(0, 7);
  const desdeMasAntiguo = mesesAtras(mesDeConsulta, MESES_MAXIMOS_INFORME - 1);
  let desdeMes = desdeElegido ?? mesesAtras(mesDeConsulta, 11);
  if (cantidadDeMeses(desdeMes, mesDeConsulta) < 1) desdeMes = mesDeConsulta;
  if (cantidadDeMeses(desdeMes, mesDeConsulta) > MESES_MAXIMOS_INFORME) desdeMes = desdeMasAntiguo;
  const cantidadMeses = cantidadDeMeses(desdeMes, mesDeConsulta);
  // Una cuenta que no existe a la fecha consultada ya no filtra: se vuelve a «Todas».
  const cuentaId = patrimonio.cuentas.some((c) => c.id === cuentaElegida) ? cuentaElegida : '';

  const { datos, disponible, error, reintentar } = useEvolucionPatrimonio(
    fechaConsulta,
    cuentaId,
    cantidadMeses,
    versionDatos,
    recarga
  );

  const claseTarjeta = modoOscuro
    ? 'bg-[#151C28] border-gray-800 text-white'
    : 'bg-white border-gray-200 text-slate-900';
  const claseAviso = modoOscuro
    ? 'bg-amber-950/40 border-amber-800/70 text-amber-200'
    : 'bg-amber-50 border-amber-300 text-amber-900';
  const claseError = modoOscuro
    ? 'bg-rose-950/40 border-rose-800/60 text-rose-300'
    : 'bg-rose-50 border-rose-300 text-rose-800';
  const claseSuave = modoOscuro ? 'text-gray-400' : 'text-slate-500';

  const claseCampo =
    'campo campo-borde-fuerte w-full min-w-0 border px-3 py-2 rounded-xl text-xs font-medium focus:ring-2 focus:ring-purple-500 focus:outline-none';

  const claseSegmento = (activo: boolean) =>
    `min-w-0 flex-1 rounded-lg border px-3 py-2 text-xs font-semibold focus:outline-none focus-visible:ring-2 focus-visible:ring-purple-500 ${
      activo
        ? 'border-purple-600 bg-purple-600 text-white'
        : modoOscuro
          ? 'border-gray-700 text-gray-200 hover:bg-gray-800'
          : 'border-gray-300 text-slate-700 hover:bg-gray-100'
    }`;

  /** Aviso de lo que el informe no puede mostrar todavía. */
  const avisoNoDisponible = (que: string) => (
    <div role="status" className={`flex items-start gap-2 rounded-xl border p-3 text-xs ${claseAviso}`}>
      <IconoAlerta className="mt-px h-4 w-4 shrink-0" />
      <p className="min-w-0">
        {que} todavía no está disponible en esta versión de la aplicación. El resto del patrimonio
        funciona con normalidad.
      </p>
    </div>
  );

  const avisoError = (
    <div role="alert" className={`space-y-2 rounded-xl border p-3 text-xs ${claseError}`}>
      <p>{error}</p>
      <button
        type="button"
        onClick={reintentar}
        className="rounded-lg border border-current px-3 py-1.5 text-xs font-semibold focus:outline-none focus-visible:ring-2 focus-visible:ring-purple-500"
      >
        Reintentar
      </button>
    </div>
  );

  /** Contenido que depende de `evolucion_patrimonio`, según su estado. */
  const conEvolucion = (que: string, dibujar: (d: NonNullable<typeof datos>) => React.ReactNode) => {
    if (error) return avisoError;
    if (disponible === false) return avisoNoDisponible(que);
    if (datos === null) return <p className={`text-xs ${claseSuave}`}>Cargando…</p>;
    return dibujar(datos);
  };

  const barrasPorCuenta = barrasDeCuentas(patrimonio).filter((b) => cuentaId === '' || b.id === cuentaId);

  return (
    <div className="space-y-6">
      <div className={`min-w-0 rounded-2xl border p-5 shadow-sm ${claseTarjeta}`}>
        <h3 className="mb-3 text-sm font-bold">Filtros de las gráficas</h3>
        <div className="grid gap-3 sm:grid-cols-2">
          <div className="min-w-0">
            <label htmlFor="patrimonio-cuenta" className={`mb-1 block text-xs font-semibold ${claseSuave}`}>
              Cuenta
            </label>
            <select
              id="patrimonio-cuenta"
              value={cuentaId}
              onChange={(e) => setCuentaElegida(e.target.value)}
              className={`${claseCampo} cursor-pointer`}
            >
              <option value="">Todas las cuentas</option>
              {patrimonio.cuentas.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.nombre} · {c.moneda}
                </option>
              ))}
            </select>
          </div>
          <div className="min-w-0">
            <label htmlFor="patrimonio-desde" className={`mb-1 block text-xs font-semibold ${claseSuave}`}>
              Evolución desde el mes
            </label>
            <input
              id="patrimonio-desde"
              type="month"
              value={desdeMes}
              min={desdeMasAntiguo}
              max={mesDeConsulta}
              onChange={(e) => e.target.value && setDesdeElegido(e.target.value)}
              className={claseCampo}
            />
          </div>
        </div>
        <p className={`mt-3 text-[11px] ${claseSuave}`}>
          La evolución termina en el mes de la fecha de consulta y puede abarcar hasta{' '}
          {MESES_MAXIMOS_INFORME} meses. Por defecto se muestran los últimos 12.
        </p>
        {(cuentaId !== '' || desdeElegido !== null) && (
          <button
            type="button"
            onClick={() => {
              setCuentaElegida('');
              setDesdeElegido(null);
            }}
            className={`mt-3 rounded-lg border px-3 py-1.5 text-xs font-semibold focus:outline-none focus-visible:ring-2 focus-visible:ring-purple-500 ${
              modoOscuro ? 'border-gray-700 text-gray-200 hover:bg-gray-800' : 'border-gray-300 text-slate-700 hover:bg-gray-100'
            }`}
          >
            Quitar filtros
          </button>
        )}
      </div>

      <div className={`min-w-0 rounded-2xl border p-5 shadow-sm ${claseTarjeta}`}>
        <h3 className="mb-1 text-sm font-bold">Composición del patrimonio</h3>
        <p className={`mb-3 text-xs ${claseSuave}`}>
          En {patrimonio.moneda_base}, al {formatearFechaDDMMYYYY(patrimonio.fecha_consulta)}.
        </p>
        <div role="group" aria-label="Agrupar la composición" className="mb-3 flex gap-2">
          <button
            type="button"
            aria-pressed={composicion === 'cuenta'}
            onClick={() => setComposicion('cuenta')}
            className={claseSegmento(composicion === 'cuenta')}
          >
            Por cuenta
          </button>
          <button
            type="button"
            aria-pressed={composicion === 'moneda'}
            onClick={() => setComposicion('moneda')}
            className={claseSegmento(composicion === 'moneda')}
          >
            Por moneda
          </button>
        </div>

        {composicion === 'cuenta' ? (
          barrasPorCuenta.length === 0 ? (
            <p className={`text-xs ${claseSuave}`}>
              No hay cuentas con saldo a esta fecha. Prueba con otra fecha de consulta.
            </p>
          ) : (
            <GraficaBarras
              modoOscuro={modoOscuro}
              titulo="Composición del patrimonio por cuenta"
              barras={barrasPorCuenta}
              moneda={patrimonio.moneda_base}
              columnaValor="En moneda base"
            />
          )
        ) : (
          conEvolucion('La composición por moneda', (d) =>
            d.por_moneda.length === 0 ? (
              <p className={`text-xs ${claseSuave}`}>
                No hay saldos por moneda a esta fecha. Prueba con otra fecha de consulta u otra cuenta.
              </p>
            ) : (
              <GraficaBarras
                modoOscuro={modoOscuro}
                titulo="Composición del patrimonio por moneda"
                barras={barrasDeMonedas(d.por_moneda)}
                moneda={d.moneda_base}
                columnaValor="En moneda base"
              />
            )
          )
        )}
      </div>

      <div className={`min-w-0 rounded-2xl border p-5 shadow-sm ${claseTarjeta}`}>
        <h3 className="mb-1 text-sm font-bold">Evolución del patrimonio</h3>
        <p className={`mb-3 text-xs ${claseSuave}`}>
          Patrimonio total al cierre de cada mes, con los saldos y las tasas de ese día.
        </p>
        {conEvolucion('La evolución del patrimonio', (d) =>
          d.meses.every((m) => m.faltantes.length === 0 && esMontoCero(m.total)) ? (
            <p className={`text-xs ${claseSuave}`}>
              No hay saldos en este rango. Prueba con otro mes de inicio u otra cuenta.
            </p>
          ) : (
            <GraficaLinea
              modoOscuro={modoOscuro}
              titulo="Evolución mensual del patrimonio"
              puntos={puntosDeEvolucionPatrimonio(d.meses)}
              moneda={d.moneda_base}
              columnaValor="Patrimonio"
            />
          )
        )}
      </div>
    </div>
  );
}
