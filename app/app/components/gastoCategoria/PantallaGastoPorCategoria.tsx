'use client';

import React, { useRef, useState } from 'react';
import { formatearMontoTexto } from '../../utils/formato';
import { barrasDeCategorias, barrasDeSubcategorias } from '../../utils/informesVista';
import { faltantesUnicas, rangoDelMesEnCurso, textoTasaFaltante } from '../../utils/presupuestosVista';
import { temaCategorias } from '../../utils/temaCategorias';
import { useGastoPorCategoria } from '../../utils/useGastoPorCategoria';
import { BotonAccion } from '../social/BotonAccion';
import { EncabezadoPantalla } from '../social/EncabezadoPantalla';
import { EstadoCargando } from '../social/EstadoCargando';
import { EstadoVacioSocial } from '../social/EstadoVacioSocial';
import { Tarjeta } from '../social/Tarjeta';
import { IconoAlerta } from '../Iconos';
import { GraficaBarras, LeyendaGrafica, temaGraficas } from '../graficas';
import { FilaGastoCategoria } from './FilaGastoCategoria';

interface Props {
  modoOscuro: boolean;
  /** Sube tras sincronizar el libro: se vuelve a leer. */
  versionDatos?: number;
}

/**
 * Gasto por categoría (Entrega 9 · RF-INF-02): lo gastado en un rango de fechas (por defecto el
 * mes en curso) en moneda base, con desglose por subcategoría, filtro por cuenta, el límite y el
 * estado de cada categoría que tenga presupuesto, y las categorías archivadas que tuvieron
 * gastos. Cada gasto se valora con la tasa de su fecha; si falta una, se dice cuál (INV-02). Solo
 * presenta: el cálculo es del núcleo. Funciona sin sesión y sin red (RNF-03).
 */
export function PantallaGastoPorCategoria({ modoOscuro, versionDatos = 0 }: Props) {
  const tema = temaCategorias(modoOscuro);
  // El mes en curso se fija al abrir la pantalla (el render no debe leer el reloj).
  const [mesEnCurso] = useState(() => rangoDelMesEnCurso());
  const [rango, setRango] = useState(mesEnCurso);
  const [cuentaId, setCuentaId] = useState('');
  const [seleccionadaId, setSeleccionadaId] = useState<string | null>(null);
  const desgloseRef = useRef<HTMLDivElement>(null);
  const { informe, cuentas, cargando, error, reintentar } = useGastoPorCategoria(
    rango.desde,
    rango.hasta,
    cuentaId,
    versionDatos
  );

  const claseCampo = `w-full min-w-0 border px-3 py-2 rounded-xl text-xs focus:outline-none focus:ring-1 focus:ring-purple-500 ${tema.campo}`;
  const esMesEnCurso = rango.desde === mesEnCurso.desde && rango.hasta === mesEnCurso.hasta;
  const faltantesDelTotal = informe
    ? faltantesUnicas(informe.categorias.flatMap((c) => c.faltantes))
    : [];

  // La categoría elegida solo cuenta si sigue en el informe (al cambiar un filtro puede desaparecer).
  const categoriaElegida = informe?.categorias.find((c) => c.id_categoria === seleccionadaId) ?? null;
  const barras = informe ? barrasDeCategorias(informe.categorias) : [];
  const hayLimites = barras.some((b) => b.limite !== null && b.limite !== undefined);

  /** Elige una categoría (en la gráfica o en la lista) y lleva la vista a su desglose. */
  const elegirCategoria = (id: string) => {
    setSeleccionadaId(id);
    requestAnimationFrame(() => desgloseRef.current?.scrollIntoView({ block: 'nearest' }));
  };

  return (
    <div className="space-y-5">
      <EncabezadoPantalla
        modoOscuro={modoOscuro}
        titulo="Gasto por categoría"
        subtitulo={
          informe
            ? `En ${informe.moneda_base}, con la tasa de la fecha de cada gasto`
            : 'En moneda base, con la tasa de la fecha de cada gasto'
        }
      />

      <Tarjeta modoOscuro={modoOscuro} titulo="Filtros">
        <div className="grid gap-3 sm:grid-cols-3">
          <div>
            <label htmlFor="gasto-desde" className={`mb-1 block text-xs font-semibold ${tema.textoSuave}`}>
              Desde
            </label>
            <input
              id="gasto-desde"
              type="date"
              value={rango.desde}
              max={rango.hasta}
              onChange={(e) => e.target.value && setRango((r) => ({ ...r, desde: e.target.value }))}
              className={claseCampo}
            />
          </div>
          <div>
            <label htmlFor="gasto-hasta" className={`mb-1 block text-xs font-semibold ${tema.textoSuave}`}>
              Hasta
            </label>
            <input
              id="gasto-hasta"
              type="date"
              value={rango.hasta}
              min={rango.desde}
              onChange={(e) => e.target.value && setRango((r) => ({ ...r, hasta: e.target.value }))}
              className={claseCampo}
            />
          </div>
          <div>
            <label htmlFor="gasto-cuenta" className={`mb-1 block text-xs font-semibold ${tema.textoSuave}`}>
              Cuenta
            </label>
            <select
              id="gasto-cuenta"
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
        {!esMesEnCurso && (
          <div className="mt-3">
            <BotonAccion modoOscuro={modoOscuro} variante="secundario" onClick={() => setRango(mesEnCurso)}>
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

      {!error && cargando && informe === null && <EstadoCargando modoOscuro={modoOscuro} que="el gasto por categoría" />}

      {informe !== null && !error && (
        <div className="space-y-4" aria-busy={cargando || undefined}>
          <div
            className={`flex flex-wrap items-baseline justify-between gap-2 rounded-2xl border px-4 py-3 ${tema.tarjeta}`}
          >
            <span className={`text-xs font-semibold ${tema.textoSuave}`}>Total gastado</span>
            <span className="text-lg font-bold">
              {informe.total !== null
                ? formatearMontoTexto(informe.total, informe.moneda_base)
                : 'Sin calcular'}
            </span>
          </div>

          {informe.total === null && faltantesDelTotal.length > 0 && (
            <div role="note" className={`flex items-start gap-2 rounded-xl border px-3 py-2 text-xs ${tema.avisoAmbar}`}>
              <IconoAlerta className="mt-px h-4 w-4 shrink-0" />
              <div className="space-y-0.5">
                <p className="font-semibold">No se puede calcular el total.</p>
                {faltantesDelTotal.map((f) => (
                  <p key={`${f.origen}-${f.destino}-${f.fecha}`}>{textoTasaFaltante(f)}</p>
                ))}
              </div>
            </div>
          )}

          {informe.categorias.length === 0 ? (
            <EstadoVacioSocial
              modoOscuro={modoOscuro}
              titulo="No hay gastos en este rango"
              texto="Prueba con otras fechas u otra cuenta. Las categorías archivadas aparecen si tuvieron gastos."
            />
          ) : (
            <>
              <Tarjeta modoOscuro={modoOscuro} titulo="Gasto por categoría">
                {hayLimites && (
                  <LeyendaGrafica
                    modoOscuro={modoOscuro}
                    elementos={[
                      {
                        nombre: 'Límite del presupuesto',
                        claseMuestra: temaGraficas(modoOscuro).muestraLimite,
                        forma: 'linea',
                      },
                    ]}
                  />
                )}
                <GraficaBarras
                  modoOscuro={modoOscuro}
                  titulo="Gasto por categoría"
                  barras={barras}
                  moneda={informe.moneda_base}
                  seleccionadaId={categoriaElegida?.id_categoria ?? null}
                  onSeleccionar={elegirCategoria}
                  columnaValor="Gastado"
                />
              </Tarjeta>

              <div ref={desgloseRef}>
                <Tarjeta
                  modoOscuro={modoOscuro}
                  titulo={
                    categoriaElegida ? `Desglose de ${categoriaElegida.nombre}` : 'Desglose por subcategoría'
                  }
                >
                  {categoriaElegida === null ? (
                    <p className={`text-xs ${tema.textoSuave}`}>
                      Toca una categoría de la gráfica o de la lista para ver su desglose por subcategoría.
                    </p>
                  ) : categoriaElegida.subcategorias.length === 0 ? (
                    <p className={`text-xs ${tema.textoSuave}`}>
                      «{categoriaElegida.nombre}» no tiene subcategorías con gasto en este rango.
                    </p>
                  ) : (
                    <GraficaBarras
                      modoOscuro={modoOscuro}
                      titulo={`Desglose de ${categoriaElegida.nombre}`}
                      barras={barrasDeSubcategorias(categoriaElegida.subcategorias)}
                      moneda={informe.moneda_base}
                      columnaValor="Gastado"
                      tablaAbierta
                    />
                  )}
                </Tarjeta>
              </div>

              <h2 className="text-sm font-bold">Detalle por categoría</h2>
              <ul className="space-y-2.5">
                {informe.categorias.map((fila) => (
                  <FilaGastoCategoria
                    key={fila.id_categoria}
                    fila={fila}
                    moneda={informe.moneda_base}
                    modoOscuro={modoOscuro}
                    seleccionada={fila.id_categoria === categoriaElegida?.id_categoria}
                    onSeleccionar={() => elegirCategoria(fila.id_categoria)}
                    mostrarSubcategorias={false}
                  />
                ))}
              </ul>
            </>
          )}
        </div>
      )}
    </div>
  );
}
