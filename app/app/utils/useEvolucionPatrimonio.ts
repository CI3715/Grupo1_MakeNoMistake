'use client';

import { useCallback, useEffect, useState } from 'react';
import { evolucionPatrimonioCommand, type EvolucionPatrimonioDto } from './comandosInformes';
import { MENSAJE_GENERICO, registrarErrorCrudo } from './erroresSesion';
import { esErroresDto } from './tauriCommands';

export interface ControlEvolucionPatrimonio {
  /** Última evolución recibida; se conserva mientras llega la siguiente. */
  datos: EvolucionPatrimonioDto | null;
  /**
   * `false` si esta versión del núcleo no publica `evolucion_patrimonio` (versiones anteriores a
   * la Entrega 10); `null` mientras no se sabe. Las pantallas lo usan para avisar en lugar de
   * mostrar un error.
   */
  disponible: boolean | null;
  cargando: boolean;
  /** Mensaje del núcleo o genérico si no se pudo leer; null si todo bien. */
  error: string | null;
  reintentar: () => void;
}

/**
 * Lee la evolución mensual del patrimonio (`meses` cierres de mes, por defecto 12) y la composición por
 * moneda a `fecha`, de todas las cuentas o de una. El cálculo es del núcleo; esta función solo
 * pide y guarda. Vuelve a pedir al cambiar un filtro, `recarga` (cambio de moneda base) o
 * `versionDatos` (tras sincronizar). Funciona sin red ni sesión (RNF-03).
 */
export function useEvolucionPatrimonio(
  fecha: string,
  cuentaId: string,
  /** Cuántos cierres de mes pedir (1 a 60); `null` deja los 12 por defecto del núcleo. */
  meses: number | null = null,
  versionDatos: number = 0,
  recarga: number = 0
): ControlEvolucionPatrimonio {
  const [datos, setDatos] = useState<EvolucionPatrimonioDto | null>(null);
  const [disponible, setDisponible] = useState<boolean | null>(null);
  const [cargando, setCargando] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [version, setVersion] = useState(0);

  useEffect(() => {
    let vigente = true;
    Promise.resolve()
      .then(() => {
        if (vigente) setCargando(true);
        return evolucionPatrimonioCommand({
          fecha,
          meses,
          cuenta_id: cuentaId === '' ? null : cuentaId,
        });
      })
      .then((resultado) => {
        if (!vigente) return;
        setDisponible(resultado.disponible);
        setDatos(resultado.disponible ? resultado.datos : null);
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
  }, [fecha, cuentaId, meses, version, versionDatos, recarga]);

  const reintentar = useCallback(() => setVersion((v) => v + 1), []);

  return { datos, disponible, cargando, error, reintentar };
}
