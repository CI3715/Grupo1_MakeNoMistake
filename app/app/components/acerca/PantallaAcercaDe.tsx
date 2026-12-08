'use client';

import { useEffect, useState } from 'react';
import { getVersion } from '@tauri-apps/api/app';
import { LogoCuentasClaras } from '../LogoCuentasClaras';
import { EncabezadoPantalla } from '../social/EncabezadoPantalla';

/** «Acerca de» (Entrega 10, 2.2): la versión sale de tauri.conf.json, igual en las tres plataformas. */
export function PantallaAcercaDe({ modoOscuro }: { modoOscuro: boolean }) {
  const [version, setVersion] = useState('Cargando…');

  useEffect(() => {
    getVersion()
      .then(setVersion)
      .catch(() => setVersion('No disponible fuera de la aplicación instalada'));
  }, []);

  return (
    <div className="space-y-4">
      <EncabezadoPantalla modoOscuro={modoOscuro} titulo="Acerca de" subtitulo="Información de la aplicación" />
      <section className="tarjeta space-y-3 text-sm">
        <LogoCuentasClaras tono={modoOscuro ? 'claro' : 'oscuro'} />
        <p>Finanzas personales multimoneda con gastos compartidos. Tus datos se guardan en tu dispositivo.</p>
        <dl className="rejilla-fluida">
          <div>
            <dt className="texto-suave text-xs">Versión</dt>
            <dd className="font-bold" aria-live="polite">{version}</dd>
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
      </section>
    </div>
  );
}
