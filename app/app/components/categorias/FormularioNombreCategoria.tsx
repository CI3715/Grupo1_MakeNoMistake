'use client';

import React, { useState } from 'react';
import { temaCategorias } from '../../utils/temaCategorias';
import { BotonAccion } from '../social/BotonAccion';

interface Props {
  /** Prefijo único para los ids (varias filas pueden abrir su formulario en la misma pantalla). */
  id: string;
  modoOscuro: boolean;
  etiqueta: string;
  placeholder?: string;
  textoBoton: string;
  valorInicial?: string;
  /** Error del campo «nombre», debajo del campo. */
  errorNombre?: string;
  /** Errores que no son del nombre (tercer nivel, tipo distinto…). */
  errorGeneral?: string;
  cargando: boolean;
  onGuardar: (nombre: string) => void;
  onCancelar: () => void;
}

/**
 * Formulario de una sola línea para dar nombre a una categoría o subcategoría, al crearla o al
 * renombrarla. No valida nada (vacío, repetido entre hermanas…): lo rechaza el dominio y el
 * mensaje sale debajo del campo que falló (RNF-18).
 */
export function FormularioNombreCategoria({
  id,
  modoOscuro,
  etiqueta,
  placeholder,
  textoBoton,
  valorInicial = '',
  errorNombre,
  errorGeneral,
  cargando,
  onGuardar,
  onCancelar,
}: Props) {
  const [nombre, setNombre] = useState(valorInicial);
  const tema = temaCategorias(modoOscuro);
  const idCampo = `${id}-nombre`;
  const idError = `${id}-nombre-error`;

  return (
    <form
      onSubmit={(e) => {
        e.preventDefault();
        onGuardar(nombre.trim());
      }}
      className="space-y-2"
      noValidate
    >
      <label htmlFor={idCampo} className={`block text-xs font-semibold ${tema.textoSuave}`}>
        {etiqueta}
      </label>
      <div className="flex flex-col sm:flex-row gap-2">
        <input
          id={idCampo}
          type="text"
          value={nombre}
          onChange={(e) => setNombre(e.target.value)}
          placeholder={placeholder}
          autoFocus
          disabled={cargando}
          aria-invalid={errorNombre ? true : undefined}
          aria-describedby={errorNombre ? idError : undefined}
          className={`flex-1 min-w-0 border px-3 py-2 rounded-xl text-xs focus:outline-none focus:ring-1 focus:ring-purple-500 ${tema.campo} ${
            errorNombre ? tema.campoError : ''
          }`}
        />
        <div className="flex gap-2">
          <BotonAccion tipo="submit" modoOscuro={modoOscuro} cargando={cargando}>
            {textoBoton}
          </BotonAccion>
          <BotonAccion modoOscuro={modoOscuro} variante="secundario" deshabilitado={cargando} onClick={onCancelar}>
            Cancelar
          </BotonAccion>
        </div>
      </div>
      {errorNombre && (
        <p id={idError} role="alert" className={`text-[11px] font-medium ${tema.textoError}`}>
          {errorNombre}
        </p>
      )}
      {errorGeneral && (
        <p role="alert" className={`text-[11px] font-medium ${tema.textoError}`}>
          {errorGeneral}
        </p>
      )}
    </form>
  );
}
