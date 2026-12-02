'use client';

import { useCallback, useState } from 'react';
import type { SugerenciaCategoriaDto } from './comandosCategorias';
import { useSugerenciaCategoria } from './useSugerenciaCategoria';

export interface ControlCategoriaMovimiento {
  /** Categoría que se enviará al guardar: la elegida por la persona o, si no eligió, la sugerida. */
  categoriaId: string;
  /** La sugerencia vigente (solo si la persona todavía no eligió otra cosa); si no, null. */
  sugerencia: SugerenciaCategoriaDto | null;
  /** La persona eligió (o cambió) la categoría: desde ahí la sugerencia ya no manda. */
  elegir: (id: string) => void;
  /** Vuelve a «sin elegir» (al abrir el formulario o cambiar entre gasto e ingreso). */
  reiniciar: () => void;
}

/**
 * Categoría del gasto o ingreso que se está registrando, con la sugerencia automática.
 *
 * - En un gasto, la categoría sugerida aparece preseleccionada, marcada como «Sugerida» y con su
 *   motivo; sin sugerencia el campo queda vacío (no se adivina «Otros gastos»).
 * - La persona puede cambiarla: su elección gana y la sugerencia deja de aplicarse.
 * - Nada se registra sin confirmar: esto solo rellena el campo; el gasto se envía con «Guardar».
 * - En un ingreso no hay sugerencia (aplica al registrar un gasto) y se parte de `porDefecto`.
 *
 * El valor se deriva (sin copiarlo a un estado), así no hay efectos que sincronicen estados.
 */
export function useCategoriaDelMovimiento(
  tipo: 'gasto' | 'ingreso',
  nota: string,
  porDefectoIngreso: string
): ControlCategoriaMovimiento {
  const sugerenciaNucleo = useSugerenciaCategoria(nota, tipo === 'gasto');
  const [eleccion, setEleccion] = useState<string | null>(null);

  const elegir = useCallback((id: string) => setEleccion(id), []);
  const reiniciar = useCallback(() => setEleccion(null), []);

  const sugerencia = tipo === 'gasto' && eleccion === null ? sugerenciaNucleo : null;
  const categoriaId = eleccion ?? (tipo === 'gasto' ? (sugerencia?.categoria_id ?? '') : porDefectoIngreso);

  return { categoriaId, sugerencia, elegir, reiniciar };
}
