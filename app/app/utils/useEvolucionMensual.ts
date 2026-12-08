'use client';

import { useCallback, useEffect, useState } from 'react';
import { evolucionMensualCommand, type EvolucionMensualDto } from './comandosInformes';
import { MENSAJE_GENERICO, registrarErrorCrudo } from './erroresSesion';
import { listarCuentasCommand, esErroresDto, type CuentaDto } from './tauriCommands';

export interface ControlEvolucionMensual {
  /** Última evolución recibida; se conserva mientras llega la siguiente. */
  evolucion: EvolucionMensualDto | null;
  cuentas: CuentaDto[];
  cargando: boolean;
  /** Mensaje del núcleo (mes inválido…) o genérico si no se pudo leer; null si todo bien. */
  error: string | null;
  reintentar: () => void;
}

/**
 * Lee la evolución mensual (`meses` meses, por defecto 12, hasta `hastaMes`) de todas las cuentas o de una. El cálculo
 * es del núcleo; esta función solo pide y guarda. Vuelve a pedir cuando cambia un filtro o
 * `versionDatos` (tras sincronizar el libro). Funciona sin red (RNF-03).
 */
export function useEvolucionMensual(
  hastaMes: string,
  cuentaId: string,
  versionDatos: number = 0,
  /** Cuántos meses leer hasta `hastaMes`; sin valor, los 12 por defecto del núcleo. */
  meses: number | null = null
): ControlEvolucionMensual {
  const [evolucion, setEvolucion] = useState<EvolucionMensualDto | null>(null);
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
        // Sin la lista el filtro queda solo con «Todas»; la evolución sigue funcionando.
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
        return evolucionMensualCommand({
          hasta_mes: hastaMes,
          meses,
          cuenta_id: cuentaId === '' ? null : cuentaId,
        });
      })
      .then((datos) => {
        if (!vigente) return;
        setEvolucion(datos);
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
  }, [hastaMes, cuentaId, meses, version, versionDatos]);

  const reintentar = useCallback(() => setVersion((v) => v + 1), []);

  return { evolucion, cuentas, cargando, error, reintentar };
}
