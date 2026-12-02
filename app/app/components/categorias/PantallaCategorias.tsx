'use client';

import React, { useCallback, useState } from 'react';
import {
  archivarCategoriaCommand,
  crearSubcategoriaCommand,
  eliminarCategoriaCommand,
  renombrarCategoriaCommand,
  type CategoriaNodoDto,
} from '../../utils/comandosCategorias';
import { esErroresDto } from '../../utils/tauriCommands';
import { MENSAJE_GENERICO, registrarErrorCrudo } from '../../utils/erroresSesion';
import { armarArbol } from '../../utils/categoriasArbol';
import { enfocarPrimerError } from '../../utils/enfocar';
import { temaCategorias } from '../../utils/temaCategorias';
import { useCategorias } from '../../utils/useCategorias';
import { useEnvio } from '../../utils/useEnvio';
import type { FormularioAbierto, ModoDialogoCategoria } from '../../types/categorias';
import { BotonAccion } from '../social/BotonAccion';
import { EstadoCargando } from '../social/EstadoCargando';
import { EstadoVacioSocial } from '../social/EstadoVacioSocial';
import { ArbolCategorias } from './ArbolCategorias';
import { DialogoCategoria } from './DialogoCategoria';
import { FormularioNombreCategoria } from './FormularioNombreCategoria';
import { IconoAlerta, IconoMas } from '../Iconos';

interface Props {
  modoOscuro: boolean;
  /** Sube tras sincronizar el libro: se vuelve a leer (pueden aparecer hermanas duplicadas). */
  versionDatos?: number;
}

/** Campos que el dominio puede señalar al crear o renombrar una categoría. */
const CAMPOS = ['nombre', 'tipo', 'padre_id', 'categoria_id'] as const;

interface DialogoAbierto {
  modo: ModoDialogoCategoria;
  categoria: CategoriaNodoDto;
  mensaje?: string;
  cargando: boolean;
}

/** El núcleo rechazó eliminar porque hay movimientos o presupuesto: se ofrece archivar. */
function seOfreceArchivar(err: unknown): boolean {
  if (!esErroresDto(err)) return false;
  return err.errores.some(
    (e) => (e.codigo ?? '').startsWith('categoria_con_') || /archiv/i.test(e.mensaje)
  );
}

function mensajeDe(err: unknown): string {
  if (esErroresDto(err) && err.errores.length > 0) return err.errores.map((e) => e.mensaje).join(' ');
  registrarErrorCrudo(err);
  return MENSAJE_GENERICO;
}

/**
 * Categorías y subcategorías (Entrega 9 · RF-LIB-07): árbol de dos niveles con crear, renombrar,
 * archivar y eliminar, y la señal de hermanas con el mismo nombre tras sincronizar. Solo
 * presenta y recoge entrada: el dominio valida y los errores salen bajo el campo que falló
 * (RNF-18). Funciona sin sesión y sin red (RNF-03).
 */
export function PantallaCategorias({ modoOscuro, versionDatos = 0 }: Props) {
  const tema = temaCategorias(modoOscuro);
  const { estado, categorias, recargar, reintentar } = useCategorias(versionDatos);
  const envio = useEnvio(CAMPOS);

  const [tipo, setTipo] = useState<'gasto' | 'ingreso'>('gasto');
  const [formulario, setFormulario] = useState<FormularioAbierto | null>(null);
  const [dialogo, setDialogo] = useState<DialogoAbierto | null>(null);
  const [aviso, setAviso] = useState<string | null>(null);

  const abrirFormulario = (f: FormularioAbierto) => {
    envio.limpiar();
    setAviso(null);
    setFormulario(f);
  };
  const cerrarFormulario = () => {
    envio.limpiar();
    setFormulario(null);
  };
  const cambiarTipo = (nuevo: 'gasto' | 'ingreso') => {
    cerrarFormulario();
    setTipo(nuevo);
  };

  const guardarNombre = async (nombre: string) => {
    if (!formulario) return;
    const resultado = await envio.enviar(() =>
      formulario.modo === 'crear'
        ? crearSubcategoriaCommand({ nombre, tipo, padre_id: formulario.padreId })
        : renombrarCategoriaCommand(formulario.categoriaId, nombre)
    );
    if (!resultado.ok) {
      enfocarPrimerError();
      return;
    }
    setFormulario(null);
    setAviso(
      formulario.modo === 'crear'
        ? `Creaste «${resultado.valor.nombre}».`
        : `Ahora se llama «${resultado.valor.nombre}»; sus movimientos muestran el nombre nuevo.`
    );
    recargar();
  };

  const cerrarDialogo = useCallback(() => setDialogo(null), []);

  const confirmarEliminar = async () => {
    if (!dialogo) return;
    const { categoria } = dialogo;
    setDialogo({ ...dialogo, cargando: true });
    try {
      await eliminarCategoriaCommand(categoria.id);
      setDialogo(null);
      setAviso(`Eliminaste «${categoria.nombre}».`);
      recargar();
    } catch (err) {
      setDialogo({
        modo: seOfreceArchivar(err) ? 'rechazada' : 'error',
        categoria,
        mensaje: mensajeDe(err),
        cargando: false,
      });
    }
  };

  const confirmarArchivar = async () => {
    if (!dialogo) return;
    const { categoria } = dialogo;
    setDialogo({ ...dialogo, cargando: true });
    try {
      await archivarCategoriaCommand(categoria.id);
      setDialogo(null);
      setAviso(`Archivaste «${categoria.nombre}»: ya no se ofrece para movimientos nuevos y sus movimientos siguen en los informes.`);
      recargar();
    } catch (err) {
      setDialogo({ modo: 'error', categoria, mensaje: mensajeDe(err), cargando: false });
    }
  };

  const nodos = armarArbol(categorias, tipo);
  const repetidas = categorias.filter((c) => c.tipo === tipo && c.nombre_repetido).length;
  const formularioRaizAbierto = formulario?.modo === 'crear' && formulario.padreId === null;
  const errorNombre = envio.errores.nombre;
  const errorGeneral =
    [envio.errores.general, envio.errores.tipo, envio.errores.padre_id, envio.errores.categoria_id]
      .filter(Boolean)
      .join(' ') || undefined;

  return (
    <div className="space-y-5">
      <header className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h2 className="text-2xl font-bold tracking-tight">Categorías</h2>
          <p className={`mt-1 text-xs ${tema.textoSuave}`}>
            Organiza tus {tipo === 'gasto' ? 'gastos' : 'ingresos'} en categorías y subcategorías (dos niveles).
          </p>
        </div>
        <BotonAccion modoOscuro={modoOscuro} onClick={() => abrirFormulario({ modo: 'crear', padreId: null })}>
          <IconoMas className="h-3.5 w-3.5" />
          Nueva categoría
        </BotonAccion>
      </header>

      <div className={`inline-flex gap-1 rounded-xl border p-1 ${tema.linea}`} role="group" aria-label="Tipo de categoría">
        {(['gasto', 'ingreso'] as const).map((t) => (
          <button
            key={t}
            type="button"
            aria-pressed={tipo === t}
            onClick={() => cambiarTipo(t)}
            className={`rounded-lg px-4 py-1.5 text-xs font-semibold transition cursor-pointer focus:outline-none focus-visible:ring-2 focus-visible:ring-purple-400 ${
              tipo === t ? tema.pestanaActiva : tema.pestanaInactiva
            }`}
          >
            {t === 'gasto' ? 'Gastos' : 'Ingresos'}
          </button>
        ))}
      </div>

      {aviso && (
        <p role="status" className={`rounded-xl border px-3 py-2 text-xs ${tema.avisoOk}`}>
          {aviso}
        </p>
      )}

      {repetidas > 0 && (
        <p role="note" className={`flex items-start gap-2 rounded-xl border px-3 py-2 text-xs ${tema.avisoAmbar}`}>
          <IconoAlerta className="mt-px h-4 w-4 shrink-0" />
          <span>
            Hay {repetidas} categorías con el mismo nombre en el mismo nivel, creadas sin conexión en distintos
            dispositivos. Se conservaron todas: archiva las que sobren.
          </span>
        </p>
      )}

      {formularioRaizAbierto && (
        <div className={`rounded-2xl border p-4 ${tema.tarjeta}`}>
          <FormularioNombreCategoria
            id="nueva-categoria"
            modoOscuro={modoOscuro}
            etiqueta={`Nueva categoría de ${tipo === 'gasto' ? 'gasto' : 'ingreso'}`}
            placeholder="Ej. Mascotas"
            textoBoton="Crear"
            errorNombre={errorNombre}
            errorGeneral={errorGeneral}
            cargando={envio.cargando}
            onGuardar={guardarNombre}
            onCancelar={cerrarFormulario}
          />
        </div>
      )}

      {estado === 'cargando' && <EstadoCargando modoOscuro={modoOscuro} que="las categorías" />}

      {estado === 'fallo' && (
        <div role="alert" className={`space-y-3 rounded-2xl border p-4 text-xs ${tema.avisoError}`}>
          <p>No se pudieron leer las categorías. Tus datos siguen en el dispositivo; intenta de nuevo.</p>
          <BotonAccion modoOscuro={modoOscuro} variante="secundario" onClick={reintentar}>
            Reintentar
          </BotonAccion>
        </div>
      )}

      {estado === 'listo' && nodos.length === 0 && (
        <EstadoVacioSocial
          modoOscuro={modoOscuro}
          titulo="Todavía no hay categorías"
          texto="Crea una con «Nueva categoría» y después agrégale subcategorías."
        />
      )}

      {estado === 'listo' && nodos.length > 0 && (
        <ArbolCategorias
          nodos={nodos}
          modoOscuro={modoOscuro}
          formulario={formulario}
          errorNombre={errorNombre}
          errorGeneral={errorGeneral}
          cargando={envio.cargando}
          onAbrir={abrirFormulario}
          onCerrar={cerrarFormulario}
          onGuardar={guardarNombre}
          onArchivar={(categoria) => {
            setAviso(null);
            setDialogo({ modo: 'archivar', categoria, cargando: false });
          }}
          onEliminar={(categoria) => {
            setAviso(null);
            setDialogo({ modo: 'eliminar', categoria, cargando: false });
          }}
        />
      )}

      {dialogo && (
        <DialogoCategoria
          modo={dialogo.modo}
          categoria={dialogo.categoria}
          mensaje={dialogo.mensaje}
          cargando={dialogo.cargando}
          modoOscuro={modoOscuro}
          onConfirmarArchivar={confirmarArchivar}
          onConfirmarEliminar={confirmarEliminar}
          onCerrar={cerrarDialogo}
        />
      )}
    </div>
  );
}
