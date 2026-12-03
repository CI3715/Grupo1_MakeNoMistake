'use client';

import { useCallback, useEffect, useState } from 'react';
import {
  gastoPorCategoriaCommand,
  type InformeGastoCategoriaDto,
} from './comandosPresupuestos';
import { MENSAJE_GENERICO, registrarErrorCrudo } from './erroresSesion';
import { listarCuentasCommand, esErroresDto, type CuentaDto } from './tauriCommands';

export interface ControlGastoPorCategoria {
  /** Último informe recibido; se conserva mientras llega el siguiente. */
  informe: InformeGastoCategoriaDto | null;
  cuentas: CuentaDto[];
  /** true mientras se pide un informe (la primera vez o al cambiar un filtro). */
  cargando: boolean;
  /** Mensaje del núcleo (rango inválido…) o genérico si no se pudo leer; null si todo bien. */
  error: string | null;
  reintentar: () => void;
}

/**
 * Lee el gasto por categoría de un rango de fechas y, opcionalmente, de una sola cuenta
 * (RF-INF-02). El cálculo es del núcleo; esta función solo pide y guarda. Vuelve a pedir cuando
 * cambia un filtro o `versionDatos` (tras sincronizar el libro). Funciona sin red (RNF-03).
 * El estado solo cambia dentro de las promesas.
 */
export function useGastoPorCategoria(
  desde: string,
  hasta: string,
  cuentaId: string,
  versionDatos: number = 0
): ControlGastoPorCategoria {
  const [informe, setInforme] = useState<InformeGastoCategoriaDto | null>(null);
  const [cuentas, setCuentas] = useState<CuentaDto[]>([]);
  const [cargando, setCargando] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [version, setVersion] = useState(0);

  useEffect(() => {
    let vigente = true;
    listarCuentasCommand()
      .then((lista) => {
        if (vigente) setCuentas(lista.cuentas);
      })
      .catch((err: unknown) => {
        // Sin la lista el filtro por cuenta queda solo con «Todas»; el informe sigue funcionando.
        console.error('[cuentas-claras] no se pudieron leer las cuentas del filtro:', err);
      });
    return () => {
      vigente = false;
    };
  }, [versionDatos]);

  useEffect(() => {
    let vigente = true;
    Promise.resolve()
      .then(() => {
        if (vigente) setCargando(true);
        return gastoPorCategoriaCommand({
          desde,
          hasta,
          cuenta_id: cuentaId === '' ? null : cuentaId,
        });
      })
      .then((datos) => {
        if (!vigente) return;
        setInforme(datos);
        setError(null);
        setCargando(false);
      })
      .catch((err: unknown) => {
        if (!vigente) return;
        if (esErroresDto(err) && err.errores.length > 0) {
          setError(err.errores.map((e) => e.mensaje).join(' '));
        } else {
          registrarErrorCrudo(err);
          setError(MENSAJE_GENERICO);
        }
        setCargando(false);
      });
    return () => {
      vigente = false;
    };
  }, [desde, hasta, cuentaId, version, versionDatos]);

  const reintentar = useCallback(() => setVersion((v) => v + 1), []);

  return { informe, cuentas, cargando, error, reintentar };
}
