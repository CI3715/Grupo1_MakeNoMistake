'use client';

import { useCallback, useEffect, useState } from 'react';
import { listarArbolCategoriasCommand, type CategoriaNodoDto } from './comandosCategorias';

export interface ControlCategorias {
  estado: 'cargando' | 'listo' | 'fallo';
  categorias: CategoriaNodoDto[];
  /** Vuelve a leer el árbol conservando lo que hay en pantalla mientras llega. */
  recargar: () => void;
  /** Reintento tras un fallo: muestra «cargando» otra vez. */
  reintentar: () => void;
}

/**
 * Lee todas las categorías del libro (también las archivadas) con su jerarquía. Funciona sin
 * sesión y sin red (RNF-03). Estado local de la pantalla (RES-06); el estado solo cambia dentro
 * de las promesas. `versionDatos` sube tras sincronizar el libro: se vuelve a leer, y así
 * aparecen las hermanas duplicadas que dejó la fusión.
 */
export function useCategorias(versionDatos: number = 0): ControlCategorias {
  const [estado, setEstado] = useState<ControlCategorias['estado']>('cargando');
  const [categorias, setCategorias] = useState<CategoriaNodoDto[]>([]);
  const [version, setVersion] = useState(0);

  useEffect(() => {
    let vigente = true;
    listarArbolCategoriasCommand()
      .then((lista) => {
        if (!vigente) return;
        setCategorias(lista);
        setEstado('listo');
      })
      .catch((err: unknown) => {
        if (!vigente) return;
        console.error('[cuentas-claras] no se pudieron leer las categorías:', err);
        setEstado('fallo');
      });
    return () => {
      vigente = false;
    };
  }, [version, versionDatos]);

  const recargar = useCallback(() => setVersion((v) => v + 1), []);
  const reintentar = useCallback(() => {
    setEstado('cargando');
    setVersion((v) => v + 1);
  }, []);

  return { estado, categorias, recargar, reintentar };
}
