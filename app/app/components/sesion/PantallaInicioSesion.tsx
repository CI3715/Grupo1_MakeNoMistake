'use client';

import React, { useEffect, useState } from 'react';
import { CampoInicioSesion, DatosInicioSesion, ErroresSesion } from '../../types/sesion';
import { temaSesion } from '../../utils/temaSesion';
import { CampoTexto } from './CampoTexto';
import { BotonEnviar } from './BotonEnviar';

interface Props {
  modoOscuro: boolean;
  /** Errores por campo (y «general») que entrega quien conecta la pantalla. */
  errores?: ErroresSesion<CampoInicioSesion>;
  cargando?: boolean;
  /** Correo con el que se rellena el campo (p. ej. el recién registrado). */
  correoInicial?: string;
  /** Mensaje informativo (p. ej. «Usuario creado»). */
  aviso?: string;
  onEnviar?: (datos: DatosInicioSesion) => void;
  onIrARegistro: () => void;
  enModal?: boolean;
}

/** Pantalla de inicio de sesión. Solo presenta y recoge entrada: no valida reglas. */
export const PantallaInicioSesion: React.FC<Props> = ({
  modoOscuro,
  errores = {},
  cargando = false,
  correoInicial = '',
  aviso,
  onEnviar,
  onIrARegistro,
  enModal = false,
}) => {
  const [correo, setCorreo] = useState(correoInicial);
  const [contrasena, setContrasena] = useState('');
  const tema = temaSesion(modoOscuro);

  // Tras un error, el foco va al primer campo que falló.
  useEffect(() => {
    const primero = (['correo', 'contrasena'] as const).find((c) => errores[c]);
    if (primero) document.getElementById(primero)?.focus();
  }, [errores]);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    onEnviar?.({ correo, contrasena });
  };

  const contenido = (
    <>
      <div className={enModal ? 'mb-4 pr-8 border-b border-borde pb-3' : 'mb-6'}>
        <h2 className={`${enModal ? 'text-lg font-bold' : 'text-2xl font-bold'} tracking-tight text-texto`}>
          Iniciar sesión
        </h2>
        <p className={`text-xs mt-0.5 ${enModal ? 'text-suave' : tema.textoSuave}`}>
          Identifícate para usar las funciones compartidas. Tus cuentas y movimientos no salen de tu dispositivo.
        </p>
      </div>

      {aviso && (
        <div role="status" className="mb-4 rounded-xl border border-emerald-700/50 bg-emerald-950/30 p-3 text-xs text-emerald-300">
          {aviso}
        </div>
      )}

      <form onSubmit={handleSubmit} noValidate className="space-y-4">
          <CampoTexto
            id="correo"
            etiqueta="Correo"
            tipo="email"
            placeholder="tu@correo.com"
            autoComplete="email"
            autoFocus={!correoInicial}
            valor={correo}
            onCambio={setCorreo}
            error={errores.correo}
            deshabilitado={cargando}
            modoOscuro={modoOscuro}
          />
          <CampoTexto
            id="contrasena"
            etiqueta="Contraseña"
            tipo="password"
            autoComplete="current-password"
            autoFocus={!!correoInicial}
            valor={contrasena}
            onCambio={setContrasena}
            error={errores.contrasena}
            deshabilitado={cargando}
            modoOscuro={modoOscuro}
          />

          {errores.general && (
            <div role="alert" className="p-3 rounded-xl border border-rose-800/60 bg-rose-950/40 text-rose-300 text-xs">
              {errores.general}
            </div>
          )}

          <BotonEnviar cargando={cargando} textoNormal="Iniciar sesión" textoCargando="Iniciando sesión…" />
        </form>

        <p className={`text-xs text-center mt-5 ${tema.textoSuave}`}>
          ¿No tienes usuario?{' '}
          <button type="button" onClick={onIrARegistro} className={`rounded font-semibold underline cursor-pointer focus:outline-none focus-visible:ring-2 focus-visible:ring-purple-500 ${tema.textoEnlace}`}>
            Crear usuario
          </button>
        </p>
    </>
  );

  if (enModal) {
    return <div className="w-full text-texto">{contenido}</div>;
  }

  return (
    <div className="w-full max-w-md mx-auto pt-6">
      <div className={`p-7 rounded-2xl border shadow-sm ${tema.tarjeta}`}>
        {contenido}
      </div>

      <p className={`text-[11px] text-center mt-4 ${tema.textoSuave}`}>
        Iniciar sesión es opcional: tus cuentas, movimientos, tasas y patrimonio funcionan sin usuario y sin conexión.
      </p>
    </div>
  );
};
