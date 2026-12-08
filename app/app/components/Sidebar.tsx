'use client';

import React from 'react';
import { LogoCuentasClaras } from './LogoCuentasClaras';
import { BloqueSesionSidebar } from './sesion/BloqueSesionSidebar';
import type { ControlSesion } from '../utils/useSesion';
import {
  IconoBilletera,
  IconoDetalleCuenta,
  IconoIntercambio,
  IconoPatrimonio,
  IconoCategorias,
  IconoPresupuesto,
  IconoGastoCategoria,
  IconoEvolucion,
  IconoAmigos,
  IconoGrupos,
  IconoCopiaSeguridad,
  IconoSincronizacion,
  IconoInfo,
  IconoSol,
  IconoLuna,
  IconoMenu,
} from './Iconos';

export interface SidebarProps {
  modoOscuro: boolean;
  toggleModoOscuro: () => void;
  pantallaActual: string;
  setPantallaActual: (pantalla: string) => void;
  control: ControlSesion;
  /**
   * Escritorio: `true` muestra icono + texto; `false` deja una franja angosta solo con iconos.
   * En teléfono (< 768 px) la barra es un panel que se abre sobre el contenido (`menuMovilAbierto`).
   */
  expandida: boolean;
  menuMovilAbierto: boolean;
  /** Botón de las tres barras: minimiza/expande en escritorio y cierra el panel en teléfono. */
  alternarBarra: () => void;
  /** Se llama al elegir una pantalla (cierra el panel en teléfono). */
  alNavegar: () => void;
}

interface Seccion {
  id: string;
  etiqueta: string;
  Icono: React.FC<{ className?: string }>;
}

const SECCIONES: Seccion[] = [
  { id: 'mis-cuentas', etiqueta: 'Mis cuentas', Icono: IconoBilletera },
  { id: 'detalle-cuenta', etiqueta: 'Detalle de Cuenta', Icono: IconoDetalleCuenta },
  { id: 'tasas', etiqueta: 'Tasas de Cambio', Icono: IconoIntercambio },
  { id: 'patrimonio', etiqueta: 'Patrimonio', Icono: IconoPatrimonio },
  { id: 'categorias', etiqueta: 'Categorías', Icono: IconoCategorias },
  { id: 'presupuestos', etiqueta: 'Presupuestos', Icono: IconoPresupuesto },
  { id: 'gasto-categoria', etiqueta: 'Gasto por categoría', Icono: IconoGastoCategoria },
  { id: 'evolucion-mensual', etiqueta: 'Evolución mensual', Icono: IconoEvolucion },
  { id: 'amigos', etiqueta: 'Amigos', Icono: IconoAmigos },
  { id: 'grupos', etiqueta: 'Grupos', Icono: IconoGrupos },
  { id: 'copia-seguridad', etiqueta: 'Copia de seguridad', Icono: IconoCopiaSeguridad },
  { id: 'sincronizacion-libro', etiqueta: 'Sincronización', Icono: IconoSincronizacion },
  { id: 'acerca-de', etiqueta: 'Acerca de', Icono: IconoInfo },
];

export const Sidebar: React.FC<SidebarProps> = ({
  modoOscuro,
  toggleModoOscuro,
  pantallaActual,
  setPantallaActual,
  control,
  expandida,
  menuMovilAbierto,
  alternarBarra,
  alNavegar,
}) => {
  // Con la barra minimizada (solo escritorio) el texto se oculta con `md:hidden`; en teléfono el
  // panel siempre muestra el texto completo.
  const ocultarTexto = expandida ? '' : 'md:hidden';

  const ir = (pantalla: string) => {
    setPantallaActual(pantalla);
    alNavegar();
  };

  return (
    <aside
      id="barra-lateral"
      aria-label="Barra lateral"
      className={`fixed inset-y-0 left-0 z-40 flex h-dvh w-60 shrink-0 flex-col justify-between overflow-y-auto overflow-x-hidden border-r px-3 pb-4 pt-4 text-white transition-[width,transform] duration-200 md:static md:z-auto md:translate-x-0 ${
        menuMovilAbierto ? 'translate-x-0 shadow-2xl' : '-translate-x-full'
      } ${expandida ? 'md:w-56' : 'md:w-[4.5rem]'} ${
        modoOscuro ? 'border-purple-900/40 bg-[#180a29]' : 'border-purple-900/20 bg-[#211337]'
      }`}
    >
      <div>
        <div
          className={`mb-4 flex items-center gap-2 border-b border-purple-800/60 pb-3 ${
            expandida ? 'justify-between' : 'justify-between md:flex-col md:justify-center md:gap-3'
          }`}
        >
          <LogoCuentasClaras tono="claro" soloIcono={!expandida} />
          <button
            type="button"
            onClick={alternarBarra}
            aria-label={expandida ? 'Minimizar la barra lateral' : 'Expandir la barra lateral'}
            aria-controls="barra-lateral"
            aria-expanded={expandida}
            title={expandida ? 'Minimizar la barra' : 'Expandir la barra'}
            className="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl text-purple-200 transition hover:bg-white/10 hover:text-white focus:outline-none focus-visible:ring-2 focus-visible:ring-purple-400 cursor-pointer"
          >
            <IconoMenu className="h-5 w-5" />
          </button>
        </div>

        <nav aria-label="Secciones" className="flex flex-col gap-1">
          {SECCIONES.map(({ id, etiqueta, Icono }) => {
            const activa = pantallaActual === id;
            return (
              <button
                key={id}
                type="button"
                onClick={() => ir(id)}
                aria-current={activa ? 'page' : undefined}
                title={etiqueta}
                aria-label={etiqueta}
                className={`flex items-center gap-2.5 rounded-xl px-3 py-2 text-left text-sm font-medium transition cursor-pointer focus:outline-none focus-visible:ring-2 focus-visible:ring-purple-400 ${
                  expandida ? '' : 'md:justify-center md:px-0'
                } ${
                  activa
                    ? 'bg-marca-500 text-white shadow-md shadow-purple-900/50'
                    : 'text-purple-200 hover:bg-white/10'
                }`}
              >
                <Icono className="h-4 w-4 shrink-0" />
                <span className={`truncate ${ocultarTexto}`}>{etiqueta}</span>
              </button>
            );
          })}
        </nav>
      </div>

      <div className="mt-4 flex flex-col gap-3 border-t border-purple-800/60 pt-3">
        <BloqueSesionSidebar
          control={control}
          pantallaActual={pantallaActual}
          setPantallaActual={ir}
          colapsada={!expandida}
        />
        <div
          className={`flex items-center text-xs ${
            expandida ? 'justify-between' : 'justify-between md:justify-center'
          }`}
        >
          <span className={`text-purple-300 ${ocultarTexto}`}>{modoOscuro ? 'Oscuro' : 'Claro'}</span>
          <button
            type="button"
            onClick={toggleModoOscuro}
            aria-label={modoOscuro ? 'Cambiar a modo claro' : 'Cambiar a modo oscuro'}
            title={modoOscuro ? 'Cambiar a modo claro' : 'Cambiar a modo oscuro'}
            className="flex items-center gap-1.5 rounded-full bg-marca-500 px-3 py-1.5 text-[11px] font-medium text-white shadow transition hover:bg-marca-600 cursor-pointer focus:outline-none focus-visible:ring-2 focus-visible:ring-purple-300"
          >
            {modoOscuro ? <IconoLuna className="h-3.5 w-3.5" /> : <IconoSol className="h-3.5 w-3.5" />}
            <span className={ocultarTexto}>{modoOscuro ? 'Oscuro' : 'Claro'}</span>
          </button>
        </div>
      </div>
    </aside>
  );
};
