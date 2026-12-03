'use client';

import React, { useState } from 'react';
import type { NuevoLimitePayload } from '../../utils/comandosPresupuestos';
import { normalizarDecimal } from '../../utils/formato';
import { temaCategorias } from '../../utils/temaCategorias';
import { BotonAccion } from '../social/BotonAccion';

interface OpcionCategoria {
  id: string;
  etiqueta: string;
}

interface Props {
  modoOscuro: boolean;
  /** Prefijo único para los ids de los campos. */
  id: string;
  /** Categorías que aún no tienen límite (solo al crear uno nuevo). */
  opciones: OpcionCategoria[];
  /** Al cambiar un límite existente: la categoría ya viene fija. */
  categoriaFija?: { id: string; etiqueta: string };
  /** Valores con los que arranca el formulario (al cambiar un límite). */
  montoInicial?: string;
  umbralInicial?: number;
  /** Moneda base del monto; null si aún no se conoce. */
  monedaBase: string | null;
  errores: Partial<Record<'id_categoria' | 'monto' | 'umbral' | 'general', string>>;
  cargando: boolean;
  onGuardar: (datos: NuevoLimitePayload) => void;
  onCancelar: () => void;
}

const UMBRAL_POR_DEFECTO = '80';

/**
 * Formulario para definir o cambiar un límite mensual (RF-PRE-01). Solo recoge y envía: el núcleo
 * valida (monto positivo, umbral de 1 % a 99 %, solo categorías de gasto) y el mensaje sale debajo
 * del campo que falló (RNF-18). La única comprobación local es que el umbral sea un número entero,
 * porque de otro modo no se podría enviar al núcleo.
 */
export function FormularioLimite({
  modoOscuro,
  id,
  opciones,
  categoriaFija,
  montoInicial = '',
  umbralInicial,
  monedaBase,
  errores,
  cargando,
  onGuardar,
  onCancelar,
}: Props) {
  const tema = temaCategorias(modoOscuro);
  const [categoria, setCategoria] = useState(categoriaFija?.id ?? '');
  const [monto, setMonto] = useState(montoInicial);
  const [umbral, setUmbral] = useState(
    umbralInicial !== undefined ? String(umbralInicial) : UMBRAL_POR_DEFECTO
  );
  const [errorLocalUmbral, setErrorLocalUmbral] = useState<string | undefined>(undefined);

  const idCategoria = `${id}-categoria`;
  const idMonto = `${id}-monto`;
  const idUmbral = `${id}-umbral`;
  const errorCategoria = errores.id_categoria;
  const errorUmbral = errorLocalUmbral ?? errores.umbral;
  const claseCampo = (conError: boolean) =>
    `w-full min-w-0 border px-3 py-2 rounded-xl text-xs focus:outline-none focus:ring-1 focus:ring-purple-500 ${tema.campo} ${
      conError ? tema.campoError : ''
    }`;

  const enviar = (e: React.FormEvent) => {
    e.preventDefault();
    const texto = umbral.trim();
    if (texto !== '' && !/^\d+$/.test(texto)) {
      setErrorLocalUmbral('El umbral debe ser un número entero, por ejemplo 80.');
      return;
    }
    setErrorLocalUmbral(undefined);
    onGuardar({
      id_categoria: categoriaFija?.id ?? categoria,
      monto: normalizarDecimal(monto),
      umbral: texto === '' ? null : Number(texto),
    });
  };

  return (
    <form onSubmit={enviar} noValidate className="space-y-3">
      <div>
        <label htmlFor={idCategoria} className={`mb-1 block text-xs font-semibold ${tema.textoSuave}`}>
          Categoría
        </label>
        {categoriaFija ? (
          <p id={idCategoria} className="text-sm font-semibold">
            {categoriaFija.etiqueta}
          </p>
        ) : (
          <select
            id={idCategoria}
            value={categoria}
            onChange={(e) => setCategoria(e.target.value)}
            disabled={cargando}
            aria-invalid={errorCategoria ? true : undefined}
            aria-describedby={errorCategoria ? `${idCategoria}-error` : undefined}
            className={`${claseCampo(Boolean(errorCategoria))} cursor-pointer`}
          >
            <option value="">
              {opciones.length === 0 ? 'No hay categorías sin límite...' : 'Seleccione categoría...'}
            </option>
            {opciones.map((o) => (
              <option key={o.id} value={o.id}>
                {o.etiqueta}
              </option>
            ))}
          </select>
        )}
        {errorCategoria && (
          <p id={`${idCategoria}-error`} role="alert" className={`mt-1 text-[11px] font-medium ${tema.textoError}`}>
            {errorCategoria}
          </p>
        )}
      </div>

      <div className="grid gap-3 sm:grid-cols-2">
        <div>
          <label htmlFor={idMonto} className={`mb-1 block text-xs font-semibold ${tema.textoSuave}`}>
            Límite mensual ({monedaBase ?? 'moneda base'})
          </label>
          <input
            id={idMonto}
            type="text"
            inputMode="decimal"
            value={monto}
            onChange={(e) => setMonto(e.target.value)}
            placeholder="Ej. 60000,00"
            disabled={cargando}
            aria-invalid={errores.monto ? true : undefined}
            aria-describedby={errores.monto ? `${idMonto}-error` : undefined}
            className={claseCampo(Boolean(errores.monto))}
          />
          {errores.monto && (
            <p id={`${idMonto}-error`} role="alert" className={`mt-1 text-[11px] font-medium ${tema.textoError}`}>
              {errores.monto}
            </p>
          )}
        </div>

        <div>
          <label htmlFor={idUmbral} className={`mb-1 block text-xs font-semibold ${tema.textoSuave}`}>
            Avisarme al llegar a (%)
          </label>
          <input
            id={idUmbral}
            type="text"
            inputMode="numeric"
            value={umbral}
            onChange={(e) => {
              setUmbral(e.target.value);
              setErrorLocalUmbral(undefined);
            }}
            placeholder={UMBRAL_POR_DEFECTO}
            disabled={cargando}
            aria-invalid={errorUmbral ? true : undefined}
            aria-describedby={errorUmbral ? `${idUmbral}-error` : undefined}
            className={claseCampo(Boolean(errorUmbral))}
          />
          {errorUmbral && (
            <p id={`${idUmbral}-error`} role="alert" className={`mt-1 text-[11px] font-medium ${tema.textoError}`}>
              {errorUmbral}
            </p>
          )}
        </div>
      </div>

      <p className={`text-[11px] ${tema.textoSuave}`}>
        El límite rige desde este mes y se repite cada mes hasta que lo cambies o lo quites. Los
        meses anteriores conservan el límite que tenían.
      </p>

      {errores.general && (
        <p role="alert" className={`text-[11px] font-medium ${tema.textoError}`}>
          {errores.general}
        </p>
      )}

      <div className="flex gap-2">
        <BotonAccion tipo="submit" modoOscuro={modoOscuro} cargando={cargando}>
          {categoriaFija ? 'Guardar cambios' : 'Definir límite'}
        </BotonAccion>
        <BotonAccion modoOscuro={modoOscuro} variante="secundario" deshabilitado={cargando} onClick={onCancelar}>
          Cancelar
        </BotonAccion>
      </div>
    </form>
  );
}
