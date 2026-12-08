'use client';

import React, { useEffect, useState } from 'react';
import { getVersion } from '@tauri-apps/api/app';
import { EncabezadoPantalla } from './social/EncabezadoPantalla';
import { Tarjeta } from './social/Tarjeta';

/** «Acerca de»: la versión sale de tauri.conf.json, igual en Windows, Linux y Android. */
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
      <EncabezadoPantalla modoOscuro={modoOscuro} titulo="Acerca de" />
      <Tarjeta modoOscuro={modoOscuro} titulo="Cuentas Claras">
        <dl className="space-y-2 text-sm">
          <div className="flex flex-wrap justify-between gap-2">
            <dt className="texto-suave">Versión</dt>
            <dd className="font-semibold">{version}</dd>
          </div>
          <div className="flex flex-wrap justify-between gap-2">
            <dt className="texto-suave">Licencia</dt>
            <dd className="font-semibold">Apache 2.0</dd>
          </div>
        </dl>
      </Tarjeta>
    </div>
  );
}
