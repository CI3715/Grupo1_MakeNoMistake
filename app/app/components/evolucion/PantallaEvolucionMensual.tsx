'use client';

import React, { useState } from 'react';
import { fechaHoyLocal, formatearMontoTexto } from '../../utils/formato';
import {
  MESES_MAXIMOS_INFORME,
  ajustarRangoDeMeses,
  cantidadDeMeses,
  gruposDeEvolucion,
  mesesAtras,
} from '../../utils/informesVista';
import { nombreDelMes, textoTasaFaltante } from '../../utils/presupuestosVista';
import { temaCategorias } from '../../utils/temaCategorias';
import { useEvolucionMensual } from '../../utils/useEvolucionMensual';
import { BotonAccion } from '../social/BotonAccion';
import { EncabezadoPantalla } from '../social/EncabezadoPantalla';
import { EstadoCargando } from '../social/EstadoCargando';
import { EstadoVacioSocial } from '../social/EstadoVacioSocial';
import { Tarjeta } from '../social/Tarjeta';
import { IconoAlerta } from '../Iconos';
import { GraficaBarrasAgrupadas, esMontoCero } from '../graficas';

interface Props {
  modoOscuro: boolean;
  /** Sube tras sincronizar el libro: se vuelve a leer. */
  versionDatos?: number;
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
  const [desdePorDefecto] = useState(() => mesesAtras(mesEnCurso, 11));
  const [hastaMes, setHastaMes] = useState(mesEnCurso);
  const [desdeMes, setDesdeMes] = useState(desdePorDefecto);
  const [cuentaId, setCuentaId] = useState('');
  const { evolucion, cuentas, cargando, error, reintentar } = useEvolucionMensual(
    hastaMes,
    cuentaId,
    versionDatos,
    cantidadDeMeses(desdeMes, hastaMes)
  );

  /** Cambia un extremo del rango y deja el otro dentro de lo que el núcleo acepta (1 a 60 meses). */
  const cambiarRango = (cambio: 'desde' | 'hasta', valor: string) => {
    if (!valor) return;
    const nuevo = ajustarRangoDeMeses(
      cambio === 'desde' ? valor : desdeMes,
      cambio === 'hasta' ? valor : hastaMes,
      cambio
    );
    setDesdeMes(nuevo.desde);
    setHastaMes(nuevo.hasta);
  };

  const claseCampo = `w-full min-w-0 border px-3 py-2 rounded-xl text-xs focus:outline-none focus:ring-1 focus:ring-purple-500 ${tema.campo}`;
  const moneda = evolucion?.moneda_base ?? '';
  // El signo lo decide el núcleo: solo se mira si el texto empieza por «-».
  const claseNeto = (neto: string | null) =>
    neto === null ? tema.apagado : neto.startsWith('-') ? tema.negativo : tema.positivo;
  const mesesConFaltantes = evolucion ? evolucion.meses.filter((m) => m.faltantes.length > 0) : [];
  // Sin ingresos ni gastos en ningún mes del rango (y sin tasas pendientes): no hay nada que graficar.
  const sinMovimientos =
    evolucion !== null &&
    evolucion.meses.every(
      (m) => m.faltantes.length === 0 && esMontoCero(m.ingresos) && esMontoCero(m.gastos)
    );
  const esRangoPorDefecto = hastaMes === mesEnCurso && desdeMes === desdePorDefecto;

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
        <div className="grid gap-3 sm:grid-cols-3">
          <div>
            <label htmlFor="evolucion-desde" className={`mb-1 block text-xs font-semibold ${tema.textoSuave}`}>
              Desde el mes
            </label>
            <input
              id="evolucion-desde"
              type="month"
              value={desdeMes}
              max={hastaMes}
              onChange={(e) => cambiarRango('desde', e.target.value)}
              className={claseCampo}
            />
          </div>
          <div>
            <label htmlFor="evolucion-hasta" className={`mb-1 block text-xs font-semibold ${tema.textoSuave}`}>
              Hasta el mes
            </label>
            <input
              id="evolucion-hasta"
              type="month"
              value={hastaMes}
              min={desdeMes}
              onChange={(e) => cambiarRango('hasta', e.target.value)}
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
        <p className={`mt-3 text-[11px] ${tema.textoSuave}`}>
          El rango puede abarcar hasta {MESES_MAXIMOS_INFORME} meses. Por defecto se muestran los últimos 12.
        </p>
        {!esRangoPorDefecto && (
          <div className="mt-3">
            <BotonAccion
              modoOscuro={modoOscuro}
              variante="secundario"
              onClick={() => {
                setDesdeMes(desdePorDefecto);
                setHastaMes(mesEnCurso);
              }}
            >
              Volver a los últimos 12 meses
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

      {evolucion !== null && !error && sinMovimientos && (
        <EstadoVacioSocial
          modoOscuro={modoOscuro}
          titulo="No hay ingresos ni gastos en este rango"
          texto="Prueba con otros meses u otra cuenta. Las transferencias entre tus cuentas no cuentan como ingreso ni gasto."
        />
      )}

      {evolucion !== null && !error && !sinMovimientos && (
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
            <GraficaBarrasAgrupadas
              modoOscuro={modoOscuro}
              titulo={`Ingresos, gastos y neto de cada mes en ${moneda}`}
              grupos={gruposDeEvolucion(evolucion.meses)}
              moneda={moneda}
              tablaAbierta
            />
            <p className={`mt-3 text-xs ${tema.textoSuave}`}>
              Las transferencias entre tus cuentas no cuentan como ingreso ni gasto.
            </p>
          </Tarjeta>
        </div>
      )}
    </div>
  );
}
