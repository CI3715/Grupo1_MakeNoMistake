'use client';

import React, { useEffect, useState } from 'react';
import { getVersion } from '@tauri-apps/api/app';
import { LogoCuentasClaras } from './LogoCuentasClaras';
import { EncabezadoPantalla } from './social/EncabezadoPantalla';
import { Tarjeta } from './social/Tarjeta';

/** «Acerca de» (Entrega 10, 2.2): la versión sale de tauri.conf.json, igual en Windows, Linux y Android. */
export function PantallaAcercaDe({ modoOscuro }: { modoOscuro: boolean }) {
  const [version, setVersion] = useState('Consultando…');

  useEffect(() => {
    let vigente = true;
    // `async` convierte en rechazo el error que se lanza al abrir la interfaz fuera de Tauri.
    const leer = async () => getVersion();
    leer()
      .then((v) => vigente && setVersion(v))
      .catch(() => vigente && setVersion('No disponible. Abre la aplicación instalada para verla.'));
    return () => {
      vigente = false;
    };
  }, []);

  return (
    <div className="min-w-0 space-y-4">
      <EncabezadoPantalla
        modoOscuro={modoOscuro}
        titulo="Acerca de"
        subtitulo="Información de la aplicación instalada"
      />
      <Tarjeta modoOscuro={modoOscuro} titulo="Cuentas Claras">
        <div className="space-y-4 text-sm">
          <LogoCuentasClaras tono={modoOscuro ? 'claro' : 'oscuro'} />
          <p className="texto-suave text-xs leading-relaxed">
            Finanzas personales multimoneda con gastos compartidos. Tu libro personal se guarda
            exclusivamente en tu dispositivo.
          </p>
          <dl className="grid grid-cols-1 gap-3 border-t border-gray-500/20 pt-3 sm:grid-cols-3">
            <div>
              <dt className="texto-suave text-xs">Versión</dt>
              <dd className="font-bold" aria-live="polite">
                {version}
              </dd>
            </div>
            <div>
              <dt className="texto-suave text-xs">Licencia</dt>
              <dd className="font-bold">Apache 2.0</dd>
            </div>
            <div>
              <dt className="texto-suave text-xs">Equipo</dt>
              <dd className="font-bold">Grupo 1 · MakeNoMistake</dd>
            </div>
          </dl>
        </div>
      </Tarjeta>
    </div>
  );
}
