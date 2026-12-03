'use client';

import { useCallback, useEffect, useState } from 'react';
import { listarArbolCategoriasCommand, type CategoriaNodoDto } from './comandosCategorias';
import {
  avancePresupuestosDelMesCommand,
  listarLimitesCommand,
  type AvancePresupuestoDto,
  type LimiteDto,
} from './comandosPresupuestos';
import { fechaHoyLocal } from './formato';
import { consultarPatrimonioCommand } from './tauriCommands';

export interface ControlPresupuestos {
  estado: 'cargando' | 'listo' | 'fallo';
  categorias: CategoriaNodoDto[];
  limites: LimiteDto[];
  /** Avance de cada límite del mes en curso. Vacío si no se pudo calcular (ver `fallaAvance`). */
  avances: AvancePresupuestoDto[];
  /** true si los límites cargaron pero el cálculo del avance falló: se muestran sin barra. */
  fallaAvance: boolean;
  /** Moneda base para rotular el monto del límite; null si aún no se conoce. */
  monedaBase: string | null;
  /** Mes en curso («AAAA-MM»). */
  mes: string;
  /** Vuelve a leer todo conservando lo que hay en pantalla mientras llega. */
  recargar: () => void;
  /** Reintento tras un fallo: muestra «cargando» otra vez. */
  reintentar: () => void;
}

/**
 * Lee los límites del mes en curso, su avance y las categorías (RF-PRE-01, 02 y 03). Todo es local:
 * funciona sin sesión y sin red (RNF-03). Los límites y el avance se piden por separado, así un
 * fallo del cálculo (por ejemplo, el comando aún no disponible) no esconde los límites definidos.
 * Estado local de la pantalla (RES-06): solo cambia dentro de las promesas.
 * `versionDatos` sube tras sincronizar el libro: se vuelve a leer.
 */
export function usePresupuestos(versionDatos: number = 0): ControlPresupuestos {
  const [estado, setEstado] = useState<ControlPresupuestos['estado']>('cargando');
  const [categorias, setCategorias] = useState<CategoriaNodoDto[]>([]);
  const [limites, setLimites] = useState<LimiteDto[]>([]);
  const [avances, setAvances] = useState<AvancePresupuestoDto[]>([]);
  const [fallaAvance, setFallaAvance] = useState(false);
  const [monedaBase, setMonedaBase] = useState<string | null>(null);
  const [version, setVersion] = useState(0);
  // Se fija al abrir la pantalla: una función pura de render no debe leer el reloj.
  const [mes] = useState(() => fechaHoyLocal().slice(0, 7));

  useEffect(() => {
    let vigente = true;
    const cargar = async () => {
      try {
        const [arbol, lista] = await Promise.all([
          listarArbolCategoriasCommand(),
          listarLimitesCommand(),
        ]);
        let avance: AvancePresupuestoDto[] = [];
        let fallo = false;
        try {
          avance = await avancePresupuestosDelMesCommand();
        } catch (err) {
          fallo = true;
          console.error('[cuentas-claras] no se pudo calcular el avance de los presupuestos:', err);
        }
        let base: string | null = avance[0]?.moneda_base ?? null;
        if (base === null) {
          try {
            base = (await consultarPatrimonioCommand(fechaHoyLocal())).moneda_base;
          } catch {
            base = null; // solo rotula el campo del monto: sin ella se dice «moneda base»
          }
        }
        if (!vigente) return;
        setCategorias(arbol);
        setLimites(lista);
        setAvances(avance);
        setFallaAvance(fallo);
        setMonedaBase(base);
        setEstado('listo');
      } catch (err) {
        if (!vigente) return;
        console.error('[cuentas-claras] no se pudieron leer los presupuestos:', err);
        setEstado('fallo');
      }
    };
    void cargar();
    return () => {
      vigente = false;
    };
  }, [version, versionDatos]);

  const recargar = useCallback(() => setVersion((v) => v + 1), []);
  const reintentar = useCallback(() => {
    setEstado('cargando');
    setVersion((v) => v + 1);
  }, []);

  return { estado, categorias, limites, avances, fallaAvance, monedaBase, mes, recargar, reintentar };
}
