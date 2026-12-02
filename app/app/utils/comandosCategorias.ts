import { invoke } from '@tauri-apps/api/core';
import * as simulacion from './simulacionCategorias';
import type { ErroresDto } from './tauriCommands';

/*
 * Comandos de categorías, subcategorías y sugerencia (Entrega 9). Se reexportan desde
 * `tauriCommands.ts`, que sigue siendo la puerta única hacia Rust.
 *
 * CONTRATO que esta interfaz espera del núcleo (Cristina · T2 y Alejandro · T3). Si una firma
 * cambia, se cambia SOLO aquí:
 *
 *  - `listar_arbol_categorias` → CategoriaNodoDto[]  (todas, también las archivadas)
 *  - `crear_categoria`         { datos: { nombre, tipo, padre_id? } }        → CategoriaNodoDto
 *  - `renombrar_categoria`     { datos: { categoria_id, nombre } }           → CategoriaNodoDto
 *  - `archivar_categoria`      { datos: { categoria_id } }                   → CategoriaNodoDto
 *  - `eliminar_categoria`      { datos: { categoria_id } }                   → void
 *       Si tuvo movimientos o presupuesto responde con error y `codigo`
 *       «categoria_con_movimientos» o «categoria_con_presupuesto», y un mensaje que ofrece archivarla.
 *  - `sugerir_categoria`       { datos: { nota } } → SugerenciaCategoriaDto | null
 *  - `registrar_movimiento` devuelve además `avisos` (ver AvisoPresupuestoDto) cuando el gasto
 *    cruza el umbral o supera el límite.
 *
 * Errores de validación: `{ errores: [{ campo, mensaje, codigo? }] }`, como en el resto de comandos.
 * La interfaz no decide ninguna regla: solo envía, muestra lo que responde el núcleo y ofrece
 * archivar cuando una eliminación se rechaza.
 *
 * SIMULACIÓN: con `NEXT_PUBLIC_SIMULAR_CATEGORIAS=1` (solo desarrollo) estas funciones responden
 * `utils/simulacionCategorias.ts`; con `duplicadas` además siembra dos hermanas con el mismo
 * nombre. Sin la variable se usan los comandos reales.
 */

const VALOR_SIMULACION = process.env.NEXT_PUBLIC_SIMULAR_CATEGORIAS ?? '';
/** `true` solo si se arrancó con `NEXT_PUBLIC_SIMULAR_CATEGORIAS` activa. Next lo fija al compilar. */
export const SIMULAR_CATEGORIAS = VALOR_SIMULACION !== '' && VALOR_SIMULACION !== '0';
/** Con `duplicadas`, la simulación arranca con dos hermanas del mismo nombre. */
export const SIMULAR_DUPLICADAS = VALOR_SIMULACION === 'duplicadas';

// ---------- DTOs ----------

/** Una categoría o subcategoría del libro. `padre_id` es null en las de primer nivel. */
export interface CategoriaNodoDto {
  id: string;
  nombre: string;
  /** "gasto" | "ingreso" (la subcategoría hereda el de su categoría). */
  tipo: string;
  de_fabrica: boolean;
  padre_id: string | null;
  archivada: boolean;
  /**
   * true si hay otra hermana (mismo padre) con el mismo nombre sin distinguir mayúsculas ni
   * acentos: pasa al sincronizar dos dispositivos que la crearon sin conexión. Las dos se
   * conservan y la persona archiva una.
   */
  nombre_repetido?: boolean;
}

export interface NuevaSubcategoriaPayload {
  nombre: string;
  tipo: string;
  padre_id: string | null;
}

export type OrigenSugerencia = 'historial_exacto' | 'historial_palabras' | 'diccionario';

/** Categoría propuesta mientras se escribe la nota de un gasto (RF-INF-06). */
export interface SugerenciaCategoriaDto {
  categoria_id: string;
  /** Ruta lista para mostrar: «Alimentación › Mercado». */
  ruta: string;
  /** Por qué se sugiere: «la usaste en ‘Mercado del sábado’», «palabra clave de fábrica»… */
  motivo: string;
  origen: OrigenSugerencia;
}

/** Aviso de presupuesto que devuelve el registro de un gasto (RF-PRE-03). */
export interface AvisoPresupuestoDto {
  /** «umbral»: cruzó el porcentaje de aviso. «limite»: superó el límite. */
  tipo: 'umbral' | 'limite';
  /** Ruta de la categoría con presupuesto: «Alimentación». */
  categoria: string;
  moneda: string;
  gastado: string;
  limite: string;
  /** Umbral en porcentaje entero (80). */
  umbral: string;
  /** Solo en «limite»: cuánto se pasó del límite. */
  excedido: string | null;
}

// ---------- Comandos ----------

export async function listarArbolCategoriasCommand(): Promise<CategoriaNodoDto[]> {
  if (SIMULAR_CATEGORIAS) {
    if (SIMULAR_DUPLICADAS) simulacion.sembrarDuplicadas();
    return await simulacion.listarArbol();
  }
  return await invoke<CategoriaNodoDto[]>('listar_arbol_categorias');
}

export async function crearSubcategoriaCommand(
  datos: NuevaSubcategoriaPayload
): Promise<CategoriaNodoDto> {
  if (SIMULAR_CATEGORIAS) return await simulacion.crear(datos);
  return await invoke<CategoriaNodoDto>('crear_categoria', { datos });
}

export async function renombrarCategoriaCommand(
  categoriaId: string,
  nombre: string
): Promise<CategoriaNodoDto> {
  if (SIMULAR_CATEGORIAS) return await simulacion.renombrar(categoriaId, nombre);
  return await invoke<CategoriaNodoDto>('renombrar_categoria', {
    datos: { categoria_id: categoriaId, nombre },
  });
}

export async function archivarCategoriaCommand(categoriaId: string): Promise<CategoriaNodoDto> {
  if (SIMULAR_CATEGORIAS) return await simulacion.archivar(categoriaId);
  return await invoke<CategoriaNodoDto>('archivar_categoria', {
    datos: { categoria_id: categoriaId },
  });
}

export async function eliminarCategoriaCommand(categoriaId: string): Promise<void> {
  if (SIMULAR_CATEGORIAS) return await simulacion.eliminar(categoriaId);
  return await invoke<void>('eliminar_categoria', { datos: { categoria_id: categoriaId } });
}

/** Devuelve null si ninguna regla coincide: el campo queda vacío (no se adivina «Otros gastos»). */
export async function sugerirCategoriaCommand(
  nota: string
): Promise<SugerenciaCategoriaDto | null> {
  if (SIMULAR_CATEGORIAS) return await simulacion.sugerir(nota);
  return await invoke<SugerenciaCategoriaDto | null>('sugerir_categoria', { datos: { nota } });
}

/** Tipo para quien construya errores a mano (la simulación). */
export type ErroresCategoriaDto = ErroresDto;
