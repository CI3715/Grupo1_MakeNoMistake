'use client';

import React, { useCallback, useEffect, useState } from 'react';
import type { ContextoSocial } from '../../types/social';
import { opcionesDeCategorias } from '../../utils/categoriasArbol';
import {
  categoriaDelGrupoCommand,
  elegirCategoriaGrupoCommand,
  type CategoriaGrupoDto,
} from '../../utils/comandosPresupuestos';
import { listarCategoriasCommand, type CategoriaDto } from '../../utils/tauriCommands';
import { temaSocial } from '../../utils/temaSocial';
import { useCargaRemota } from '../../utils/useCargaRemota';
import { useEnvio } from '../../utils/useEnvio';
import { BotonAccion } from './BotonAccion';
import { CampoSelect } from './CampoSelect';
import { Tarjeta } from './Tarjeta';

/** Campos con los que el núcleo puede señalar un error de esta tarjeta. */
const CAMPOS = ['categoria_id', 'categoria'] as const;

interface Props {
  ctx: ContextoSocial;
  grupoId: string;
}

interface DatosCategoriaGrupo {
  elegida: CategoriaGrupoDto;
  categorias: CategoriaDto[];
}

/**
 * «Categoría para este grupo»: la categoría con la que bajan tus partes de ahora en adelante,
 * junto a la cuenta elegida (Entrega 7). Sin elección se usa «Otros gastos». Solo ofrece
 * categorías de gasto no archivadas. El cambio afecta solo a las partes que bajen después; las
 * ya aplicadas no se tocan, y las partes de grupo nunca se clasifican automáticamente (sección
 * 2.4). La elección se guarda solo en este dispositivo (INV-16). Funciona sin red (RNF-03).
 */
export function CategoriaDelGrupo({ ctx, grupoId }: Props) {
  const tema = temaSocial(ctx.modoOscuro);
  const cargar = useCallback(async (): Promise<DatosCategoriaGrupo> => {
    const [elegida, categorias] = await Promise.all([
      categoriaDelGrupoCommand(grupoId),
      listarCategoriasCommand(),
    ]);
    return { elegida, categorias };
  }, [grupoId]);
  const { carga, recargar } = useCargaRemota(cargar);
  const envio = useEnvio(CAMPOS);
  const [seleccion, setSeleccion] = useState<string | null>(null);
  const [confirmada, setConfirmada] = useState<string | null>(null);

  const errorCampo = envio.errores.categoria_id ?? envio.errores.categoria ?? envio.errores.general;
  // Tras un error, el foco vuelve al selector para corregir (el error está debajo de él).
  useEffect(() => {
    if (errorCampo) document.getElementById(`categoria-grupo-${grupoId}`)?.focus();
  }, [errorCampo, grupoId]);

  const elegir = async (categoriaId: string, categorias: CategoriaDto[]) => {
    if (!categoriaId) return;
    setConfirmada(null);
    setSeleccion(categoriaId);
    const r = await envio.enviar(() => elegirCategoriaGrupoCommand(grupoId, categoriaId), 'elegir');
    setSeleccion(null);
    if (!r.ok) return;
    const nombre = opcionesDeCategorias(categorias, 'gasto').find(
      (o) => o.id === r.valor.categoria_id
    )?.etiqueta;
    setConfirmada(nombre ?? '');
    recargar(false);
  };

  return (
    <Tarjeta
      modoOscuro={ctx.modoOscuro}
      titulo="Categoría de tus partes"
      descripcion="Con esta categoría se registran tus próximas partes de este grupo."
    >
      {carga.estado === 'cargando' && (
        <div role="status" aria-busy="true">
          <span className="sr-only">Cargando la categoría del grupo…</span>
          <div className={`h-14 animate-pulse rounded-xl border ${tema.interior}`} aria-hidden="true" />
        </div>
      )}

      {carga.estado === 'fallo' && (
        <div role="alert" className={`rounded-xl border p-4 text-xs ${tema.avisoError}`}>
          <p className="font-semibold">No se pudo cargar la categoría del grupo</p>
          <p className="mt-1">{carga.fallo.mensaje}</p>
          <div className="mt-3">
            <BotonAccion modoOscuro={ctx.modoOscuro} variante="secundario" onClick={() => recargar()}>
              Reintentar
            </BotonAccion>
          </div>
        </div>
      )}

      {carga.estado === 'listo' && (
        <CuerpoSelector
          ctx={ctx}
          grupoId={grupoId}
          datos={carga.datos}
          seleccion={seleccion}
          confirmada={confirmada}
          errorCampo={errorCampo}
          ocupado={envio.cargando}
          onElegir={(id) => void elegir(id, carga.datos.categorias)}
        />
      )}
    </Tarjeta>
  );
}

interface PropsCuerpo {
  ctx: ContextoSocial;
  grupoId: string;
  datos: DatosCategoriaGrupo;
  seleccion: string | null;
  confirmada: string | null;
  errorCampo: string | undefined;
  ocupado: boolean;
  onElegir: (categoriaId: string) => void;
}

function CuerpoSelector({
  ctx,
  grupoId,
  datos,
  seleccion,
  confirmada,
  errorCampo,
  ocupado,
  onElegir,
}: PropsCuerpo) {
  const tema = temaSocial(ctx.modoOscuro);
  const opciones = opcionesDeCategorias(datos.categorias, 'gasto');
  const vigente = seleccion ?? datos.elegida.categoria_id;
  const disponible = opciones.some((o) => o.id === datos.elegida.categoria_id);

  return (
    <div className="space-y-3">
      <CampoSelect
        id={`categoria-grupo-${grupoId}`}
        etiqueta="Categoría para este grupo"
        valor={disponible || seleccion !== null ? vigente : ''}
        opciones={opciones.map((o) => ({
          valor: o.id,
          etiqueta:
            datos.elegida.es_por_defecto && o.id === datos.elegida.categoria_id
              ? `${o.etiqueta} (por defecto)`
              : o.etiqueta,
        }))}
        placeholder="Elige una categoría"
        onCambio={onElegir}
        deshabilitado={ocupado}
        error={errorCampo}
        modoOscuro={ctx.modoOscuro}
      />

      {!disponible && (
        <p role="status" className={`rounded-xl border p-3 text-xs ${tema.avisoAmbar}`}>
          La categoría que tenía este grupo ya no está disponible (por ejemplo, porque la archivaste).
          Elige otra para las partes que bajen de ahora en adelante.
        </p>
      )}

      {confirmada !== null && (
        <p role="status" className={`rounded-xl border p-3 text-xs ${tema.avisoOk}`}>
          Listo{confirmada ? `: tus próximas partes se registran en «${confirmada}»` : ''}.
        </p>
      )}

      <p className={`text-[11px] ${tema.textoSuave}`}>
        Si no eliges ninguna, se usa «Otros gastos». El cambio afecta solo a las partes que bajen
        después; las que ya están en tu libro no se modifican. Esta elección se guarda únicamente en
        este dispositivo.
      </p>
    </div>
  );
}
