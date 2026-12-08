'use client';

import React, { Fragment, useState } from 'react';
import { Sidebar } from './components/Sidebar';
import { LogoCuentasClaras } from './components/LogoCuentasClaras';
import { IconoMenu } from './components/Iconos';
import { PantallaCuentas } from './components/PantallaCuentas';
import { PantallaTasas } from './components/PantallaTasas';
import { PantallaPatrimonio } from './components/PantallaPatrimonio';
import { PantallaCategorias } from './components/categorias/PantallaCategorias';
import { PantallaPresupuestos } from './components/presupuestos/PantallaPresupuestos';
import { PantallaGastoPorCategoria } from './components/gastoCategoria/PantallaGastoPorCategoria';
import { PantallaEvolucionMensual } from './components/evolucion/PantallaEvolucionMensual';
import { PantallaSesion } from './components/sesion/PantallaSesion';
import { PantallaSocial } from './components/social/PantallaSocial';
import { PantallaCopiaSeguridad } from './components/copia/PantallaCopiaSeguridad';
import { PantallaSincronizacionLibro } from './components/sincronizacionLibro/PantallaSincronizacionLibro';
import { PantallaAcercaDe } from './components/PantallaAcercaDe';
import { BienvenidaPrimerAcceso } from './components/sesion/BienvenidaPrimerAcceso';
import { AvisoSesionVencida } from './components/sesion/AvisoSesionVencida';
import { useSesion } from './utils/useSesion';
import { useSincronizacion } from './utils/useSincronizacion';
import { useSincronizacionLibro } from './utils/useSincronizacionLibro';

export default function Home() {
  const [pantallaActual, setPantallaActual] = useState<string>('mis-cuentas');
  const [modoOscuro, setModoOscuro] = useState(true);
  // Barra lateral: en escritorio se minimiza a una franja de iconos; en teléfono (< 768 px) es un
  // panel que se abre sobre el contenido. Los dos estados son independientes.
  const [barraExpandida, setBarraExpandida] = useState(true);
  const [menuMovilAbierto, setMenuMovilAbierto] = useState(false);
  const control = useSesion();
  const sincronizacion = useSincronizacion({
    sesionEstado: control.sesion.estado,
    claveLibro: control.claveLibro,
  });
  // Sincronización del libro entre dispositivos propios (Entrega 8). Es distinta de la
  // anterior (gastos de grupo con el servidor). Cuando llegan eventos de otro dispositivo o se
  // importa una copia, las pantallas personales vuelven a leer el libro.
  const refrescarLibro = sincronizacion.refrescar;
  const sincronizacionLibro = useSincronizacionLibro({
    claveLibro: control.claveLibro,
    alCambiarLibro: () => void refrescarLibro(),
  });

  const toggleModoOscuro = () => {
    setModoOscuro((prev) => !prev);
  };

  // Botón de las tres barras de la barra lateral. Se decide al hacer clic (no al renderizar) si la
  // ventana es de teléfono, así no hace falta leer el tamaño de la ventana dentro de un efecto.
  const alternarBarra = () => {
    if (window.matchMedia('(max-width: 767px)').matches) {
      setMenuMovilAbierto(false);
    } else {
      setBarraExpandida((prev) => !prev);
    }
  };

  // Mapeamos el estado principal al tipo exacto esperado por PantallaCuentas
  const vistaSubpantalla: 'mis-cuentas' | 'detalle-cuenta' =
    pantallaActual === 'detalle-cuenta' ? 'detalle-cuenta' : 'mis-cuentas';

  const handleCambiarSubpantalla = (
    vista: 'mis-cuentas' | 'detalle-cuenta' | 'tasas' | 'patrimonio'
  ) => {
    setPantallaActual(vista);
  };

  return (
    <div
      data-tema={modoOscuro ? 'oscuro' : 'claro'}
      className={`flex h-dvh overflow-hidden ${
        modoOscuro ? 'bg-[#0B0F17] text-white' : 'bg-slate-50 text-slate-900'
      }`}
    >
      <Sidebar
        modoOscuro={modoOscuro}
        toggleModoOscuro={toggleModoOscuro}
        pantallaActual={pantallaActual}
        setPantallaActual={setPantallaActual}
        control={control}
        expandida={barraExpandida}
        menuMovilAbierto={menuMovilAbierto}
        alternarBarra={alternarBarra}
        alNavegar={() => setMenuMovilAbierto(false)}
      />
      {menuMovilAbierto && (
        <div
          className="fixed inset-0 z-30 bg-black/60 md:hidden"
          aria-hidden="true"
          onClick={() => setMenuMovilAbierto(false)}
        />
      )}
      <div className="flex min-w-0 flex-1 flex-col">
        {/* Barra superior solo en teléfono: abre la barra lateral. */}
        <header className="flex shrink-0 items-center gap-3 border-b border-purple-900/40 bg-[#180a29] px-3 py-2 text-white md:hidden">
          <button
            type="button"
            onClick={() => setMenuMovilAbierto(true)}
            aria-label="Abrir el menú"
            aria-controls="barra-lateral"
            aria-expanded={menuMovilAbierto}
            className="flex h-9 w-9 items-center justify-center rounded-xl text-purple-200 transition hover:bg-white/10 focus:outline-none focus-visible:ring-2 focus-visible:ring-purple-400 cursor-pointer"
          >
            <IconoMenu className="h-5 w-5" />
          </button>
          <LogoCuentasClaras tono="claro" mostrarLema={false} />
        </header>
      <main className="pagina relative min-w-0 flex-1 overflow-y-auto">
        <div className="mx-auto w-full max-w-[1480px]">
          {control.avisoVencidaVisible && (
            <AvisoSesionVencida
              modoOscuro={modoOscuro}
              mostrarBoton={pantallaActual !== 'inicio-sesion'}
              onIniciarSesion={() => setPantallaActual('inicio-sesion')}
              onCerrar={control.ocultarAviso}
            />
          )}
          {/* Al iniciar o cerrar sesión cambia la clave: las pantallas se montan de nuevo y piden
              sus datos al libro nuevo, sin dejar a la vista nada del usuario anterior. Las pantallas
              de sesión quedan fuera para no desmontar el formulario que está iniciando sesión. */}
          <Fragment key={control.claveLibro}>
            {(pantallaActual === 'mis-cuentas' || pantallaActual === 'detalle-cuenta') && (
              <PantallaCuentas
                modoOscuro={modoOscuro}
                vistaSubpantalla={vistaSubpantalla}
                setVistaSubpantalla={handleCambiarSubpantalla}
                versionDatos={sincronizacion.versionDatos}
              />
            )}
            {pantallaActual === 'tasas' && <PantallaTasas modoOscuro={modoOscuro} />}
            {pantallaActual === 'patrimonio' && (
              <PantallaPatrimonio modoOscuro={modoOscuro} versionDatos={sincronizacion.versionDatos} />
            )}
            {pantallaActual === 'categorias' && (
              <PantallaCategorias modoOscuro={modoOscuro} versionDatos={sincronizacion.versionDatos} />
            )}
            {pantallaActual === 'presupuestos' && (
              <PantallaPresupuestos modoOscuro={modoOscuro} versionDatos={sincronizacion.versionDatos} />
            )}
            {pantallaActual === 'gasto-categoria' && (
              <PantallaGastoPorCategoria modoOscuro={modoOscuro} versionDatos={sincronizacion.versionDatos} />
            )}
            {pantallaActual === 'evolucion-mensual' && (
              <PantallaEvolucionMensual modoOscuro={modoOscuro} versionDatos={sincronizacion.versionDatos} />
            )}
            {(pantallaActual === 'amigos' || pantallaActual === 'grupos') && (
              <PantallaSocial
                modoOscuro={modoOscuro}
                vista={pantallaActual}
                setPantallaActual={setPantallaActual}
                sincronizacion={sincronizacion}
              />
            )}
            {pantallaActual === 'copia-seguridad' && (
              <PantallaCopiaSeguridad
                modoOscuro={modoOscuro}
                alCambiarLibro={() => void refrescarLibro()}
              />
            )}
            {pantallaActual === 'sincronizacion-libro' && (
              <PantallaSincronizacionLibro modoOscuro={modoOscuro} control={sincronizacionLibro} />
            )}
          </Fragment>
          {pantallaActual === 'acerca-de' && <PantallaAcercaDe modoOscuro={modoOscuro} />}
          {(pantallaActual === 'inicio-sesion' ||
            pantallaActual === 'registro' ||
            pantallaActual === 'perfil') && (
            <PantallaSesion
              modoOscuro={modoOscuro}
              vista={pantallaActual}
              setPantallaActual={setPantallaActual}
              control={control}
            />
          )}
        </div>
      </main>
      </div>
      <BienvenidaPrimerAcceso modoOscuro={modoOscuro} setPantallaActual={setPantallaActual} />
    </div>
  );
}