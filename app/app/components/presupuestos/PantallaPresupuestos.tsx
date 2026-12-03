'use client';

import React, { useState } from 'react';
import {
  definirLimiteCommand,
  quitarLimiteCommand,
  type LimiteDto,
  type NuevoLimitePayload,
} from '../../utils/comandosPresupuestos';
import { opcionesDeCategorias } from '../../utils/categoriasArbol';
import { enfocarPrimerError } from '../../utils/enfocar';
import { nombreDelMes, rutaDeCategoria } from '../../utils/presupuestosVista';
import { temaCategorias } from '../../utils/temaCategorias';
import { useEnvio } from '../../utils/useEnvio';
import { usePresupuestos } from '../../utils/usePresupuestos';
import { BotonAccion } from '../social/BotonAccion';
import { EncabezadoPantalla } from '../social/EncabezadoPantalla';
import { EstadoCargando } from '../social/EstadoCargando';
import { EstadoVacioSocial } from '../social/EstadoVacioSocial';
import { Tarjeta } from '../social/Tarjeta';
import { IconoAlerta, IconoMas } from '../Iconos';
import { FilaPresupuesto } from './FilaPresupuesto';
import { FormularioLimite } from './FormularioLimite';

interface Props {
  modoOscuro: boolean;
  /** Sube tras sincronizar el libro: se vuelve a leer. */
  versionDatos?: number;
}

/** Campos con los que el núcleo puede señalar un error al definir un límite. */
const CAMPOS = ['id_categoria', 'monto', 'umbral'] as const;

type FormularioAbierto = { modo: 'nuevo' } | { modo: 'cambiar'; limite: LimiteDto };

/**
 * Presupuestos mensuales (Entrega 9 · RF-PRE-01, 02 y 03): definir, cambiar y quitar el límite de
 * una categoría o subcategoría de gasto, y ver su avance del mes con barra y estado (En orden,
 * Cerca del límite, Excedido). Si falta una tasa, dice cuál en lugar de mostrar un porcentaje
 * incorrecto (INV-02). Solo presenta y recoge entrada: el núcleo valida y calcula. Funciona sin
 * sesión y sin red (RNF-03).
 */
export function PantallaPresupuestos({ modoOscuro, versionDatos = 0 }: Props) {
  const tema = temaCategorias(modoOscuro);
  const control = usePresupuestos(versionDatos);
  const { estado, categorias, limites, avances, fallaAvance, monedaBase, mes } = control;
  const envio = useEnvio(CAMPOS);

  const [formulario, setFormulario] = useState<FormularioAbierto | null>(null);
  const [confirmandoQuitar, setConfirmandoQuitar] = useState<string | null>(null);
  const [aviso, setAviso] = useState<string | null>(null);
  const [errorQuitar, setErrorQuitar] = useState<string | null>(null);

  const abrirFormulario = (f: FormularioAbierto) => {
    envio.limpiar();
    setAviso(null);
    setErrorQuitar(null);
    setConfirmandoQuitar(null);
    setFormulario(f);
  };
  const cerrarFormulario = () => {
    envio.limpiar();
    setFormulario(null);
  };

  const guardar = async (datos: NuevoLimitePayload) => {
    const resultado = await envio.enviar(() => definirLimiteCommand(datos));
    if (!resultado.ok) {
      enfocarPrimerError();
      return;
    }
    const era = formulario?.modo === 'cambiar';
    const ruta = rutaDeCategoria(resultado.valor.id_categoria, categorias);
    setFormulario(null);
    setAviso(
      era
        ? `Cambiaste el límite de «${ruta}». Rige desde este mes y los meses anteriores conservan el suyo.`
        : `Definiste un límite para «${ruta}». Se repite cada mes hasta que lo cambies o lo quites.`
    );
    control.recargar();
  };

  const quitar = async (limite: LimiteDto) => {
    setErrorQuitar(null);
    const resultado = await envio.enviar(() => quitarLimiteCommand(limite.id_categoria), 'quitar');
    if (!resultado.ok) {
      setConfirmandoQuitar(null);
      setErrorQuitar(
        `No se pudo quitar el límite de «${rutaDeCategoria(limite.id_categoria, categorias)}». Intenta de nuevo.`
      );
      return;
    }
    setConfirmandoQuitar(null);
    setAviso(
      `Quitaste el límite de «${rutaDeCategoria(limite.id_categoria, categorias)}» desde este mes.`
    );
    control.recargar();
  };

  const opcionesNuevas = opcionesDeCategorias(categorias, 'gasto').filter(
    (o) => !limites.some((l) => l.id_categoria === o.id)
  );
  const erroresFormulario = {
    id_categoria: envio.errores.id_categoria,
    monto: envio.errores.monto,
    umbral: envio.errores.umbral,
    general: envio.errores.general,
  };

  return (
    <div className="space-y-5">
      <EncabezadoPantalla
        modoOscuro={modoOscuro}
        titulo="Presupuestos"
        subtitulo={`Límite de gasto mensual por categoría · ${nombreDelMes(mes)}`}
        acciones={
          <BotonAccion
            modoOscuro={modoOscuro}
            deshabilitado={estado !== 'listo'}
            onClick={() => abrirFormulario({ modo: 'nuevo' })}
          >
            <IconoMas className="h-3.5 w-3.5" />
            Nuevo límite
          </BotonAccion>
        }
      />

      {aviso && (
        <p role="status" className={`rounded-xl border px-3 py-2 text-xs ${tema.avisoOk}`}>
          {aviso}
        </p>
      )}

      {errorQuitar && (
        <p role="alert" className={`rounded-xl border px-3 py-2 text-xs ${tema.avisoError}`}>
          {errorQuitar}
        </p>
      )}

      {estado === 'listo' && formulario && (
        <Tarjeta
          modoOscuro={modoOscuro}
          titulo={formulario.modo === 'nuevo' ? 'Nuevo límite' : 'Cambiar límite'}
        >
          <FormularioLimite
            key={formulario.modo === 'cambiar' ? formulario.limite.id_categoria : 'nuevo'}
            id="limite"
            modoOscuro={modoOscuro}
            opciones={opcionesNuevas}
            categoriaFija={
              formulario.modo === 'cambiar'
                ? {
                    id: formulario.limite.id_categoria,
                    etiqueta: rutaDeCategoria(formulario.limite.id_categoria, categorias),
                  }
                : undefined
            }
            montoInicial={formulario.modo === 'cambiar' ? formulario.limite.monto : ''}
            umbralInicial={formulario.modo === 'cambiar' ? formulario.limite.umbral : undefined}
            monedaBase={monedaBase}
            errores={erroresFormulario}
            cargando={envio.enCurso === 'envio'}
            onGuardar={(datos) => void guardar(datos)}
            onCancelar={cerrarFormulario}
          />
        </Tarjeta>
      )}

      {estado === 'cargando' && <EstadoCargando modoOscuro={modoOscuro} que="los presupuestos" />}

      {estado === 'fallo' && (
        <div role="alert" className={`space-y-3 rounded-2xl border p-4 text-xs ${tema.avisoError}`}>
          <p>No se pudieron leer los presupuestos. Tus datos siguen en el dispositivo; intenta de nuevo.</p>
          <BotonAccion modoOscuro={modoOscuro} variante="secundario" onClick={control.reintentar}>
            Reintentar
          </BotonAccion>
        </div>
      )}

      {estado === 'listo' && fallaAvance && limites.length > 0 && (
        <p role="note" className={`flex items-start gap-2 rounded-xl border px-3 py-2 text-xs ${tema.avisoAmbar}`}>
          <IconoAlerta className="mt-px h-4 w-4 shrink-0" />
          <span>
            No se pudo calcular el avance de este mes. Tus límites siguen guardados; vuelve a intentarlo
            en un momento.
          </span>
        </p>
      )}

      {estado === 'listo' && limites.length === 0 && (
        <EstadoVacioSocial
          modoOscuro={modoOscuro}
          titulo="Todavía no tienes límites"
          texto="Pon un límite mensual a una categoría de gasto con «Nuevo límite» y aquí verás cuánto llevas gastado."
        />
      )}

      {estado === 'listo' && limites.length > 0 && (
        <Tarjeta
          modoOscuro={modoOscuro}
          titulo={`Tus límites de ${nombreDelMes(mes)}`}
          descripcion="Lo gastado en una subcategoría cuenta también para su categoría."
        >
          <ul className="space-y-2.5">
            {limites.map((limite) => (
              <FilaPresupuesto
                key={limite.id_categoria}
                limite={limite}
                ruta={rutaDeCategoria(limite.id_categoria, categorias)}
                avance={avances.find((a) => a.id_categoria === limite.id_categoria)}
                monedaBase={monedaBase}
                modoOscuro={modoOscuro}
                confirmandoQuitar={confirmandoQuitar === limite.id_categoria}
                cargando={envio.cargando}
                onCambiar={() => abrirFormulario({ modo: 'cambiar', limite })}
                onPedirQuitar={() => {
                  setFormulario(null);
                  setAviso(null);
                  setErrorQuitar(null);
                  setConfirmandoQuitar(limite.id_categoria);
                }}
                onConfirmarQuitar={() => void quitar(limite)}
                onCancelarQuitar={() => setConfirmandoQuitar(null)}
              />
            ))}
          </ul>
        </Tarjeta>
      )}
    </div>
  );
}
