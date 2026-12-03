import { invoke } from '@tauri-apps/api/core';
import * as simulacion from './simulacionPresupuestos';

/*
 * Comandos de presupuestos mensuales, gasto por categoría y categoría de cada grupo (Entrega 9).
 * Se reexportan desde `tauriCommands.ts`, que sigue siendo la puerta única hacia Rust.
 *
 * ESTADO DE CADA COMANDO (si una firma cambia, se cambia SOLO aquí):
 *
 *  REALES (Cristina · T2, ya en `movimientos.rs` y registrados en `lib.rs`):
 *   - `definir_limite`  { datos: { id_categoria, monto, umbral? } } → LimiteDto
 *   - `quitar_limite`   { id_categoria }                             → void
 *   - `listar_limites`                                               → LimiteDto[] (los vigentes este mes)
 *
 *  REALES (John · T2 y T3, en `informes.rs` y `categoria_grupo.rs`, registrados en `lib.rs`):
 *   - `avance_presupuestos_del_mes` { datos: { mes?: "AAAA-MM" } }   → AvancePresupuestoDto[]
 *        Envuelve `CasosDeUso::listar_avances_presupuestos` (motor de Angel). Sin `mes`, el en curso.
 *        También trae `tasas_usadas`, que esta interfaz no usa.
 *   - `gasto_por_categoria` { datos: { desde, hasta, cuenta_id? } }  → InformeGastoCategoriaDto
 *        El límite, el estado y el porcentaje de cada categoría solo llegan si `desde` y `hasta`
 *        caen en el mismo mes (son los del mes entero y de todas las cuentas).
 *   - `categoria_del_grupo` { datos: { grupo_id } }                  → CategoriaGrupoDto
 *   - `elegir_categoria_grupo` { datos: { grupo_id, categoria_id } } → CategoriaGrupoDto
 *        Rechaza categorías de ingreso, archivadas o inexistentes con el campo `categoria_id`.
 *
 * La interfaz no decide ninguna regla: envía, muestra lo que responde el núcleo y no suma ni
 * calcula porcentajes (INV-02, INV-03). Los montos llegan como texto ya formateado.
 * Errores de validación: `{ errores: [{ campo, mensaje, codigo? }] }`, como en el resto.
 *
 * SIMULACIÓN: con `NEXT_PUBLIC_SIMULAR_PRESUPUESTOS=1` (solo desarrollo) TODOS estos comandos
 * responden `utils/simulacionPresupuestos.ts`, también los de límites, para que la pantalla sea
 * coherente al maquetar sin Tauri. Sin la variable se usan los comandos reales.
 */

const VALOR_SIMULACION = process.env.NEXT_PUBLIC_SIMULAR_PRESUPUESTOS ?? '';
/** `true` solo si se arrancó con `NEXT_PUBLIC_SIMULAR_PRESUPUESTOS` activa. Next lo fija al compilar. */
export const SIMULAR_PRESUPUESTOS = VALOR_SIMULACION !== '' && VALOR_SIMULACION !== '0';

// ---------- DTOs: presupuestos ----------

/** Límite mensual vigente de una categoría o subcategoría de gasto (RF-PRE-01). */
export interface LimiteDto {
  id_categoria: string;
  /** Monto positivo en moneda base, como texto («60000.00»). */
  monto: string;
  /** Umbral de aviso en porcentaje entero (80). */
  umbral: number;
  /** Mes desde el que rige («AAAA-MM»). */
  desde: string;
}

export interface NuevoLimitePayload {
  id_categoria: string;
  monto: string;
  /** Sin valor, el núcleo aplica el 80 % por defecto. */
  umbral?: number | null;
}

/** Tasa que falta para poder valorar un gasto en moneda base (INV-02). */
export interface TasaFaltanteDto {
  origen: string;
  destino: string;
  /** Fecha del gasto sin tasa (AAAA-MM-DD). */
  fecha: string;
}

export type EstadoPresupuesto = 'en_orden' | 'cerca_del_limite' | 'excedido';

/**
 * Avance del mes de una categoría con límite (RF-PRE-02, RF-PRE-03). Si falta alguna tasa,
 * `faltantes` trae cuáles y `gastado`, `porcentaje`, `estado` y `excedido` vienen en null: la
 * interfaz nunca muestra un porcentaje incorrecto.
 */
export interface AvancePresupuestoDto {
  id_categoria: string;
  /** «Alimentación» o «Alimentación › Mercado». */
  categoria_ruta: string;
  /** «AAAA-MM». */
  mes: string;
  moneda_base: string;
  limite: string;
  umbral: number;
  gastado: string | null;
  /** Ya redondeado por el núcleo solo para mostrar. */
  porcentaje: number | null;
  estado: EstadoPresupuesto | null;
  /** Solo en «excedido»: cuánto se pasó del límite. */
  excedido: string | null;
  faltantes: TasaFaltanteDto[];
}

// ---------- DTOs: gasto por categoría ----------

export interface ConsultaGastoCategoriaPayload {
  /** AAAA-MM-DD. */
  desde: string;
  /** AAAA-MM-DD. */
  hasta: string;
  /** Sin valor, todas las cuentas. */
  cuenta_id?: string | null;
}

/** Una subcategoría dentro del desglose de una categoría. */
export interface FilaSubcategoriaDto {
  id_categoria: string;
  nombre: string;
  archivada: boolean;
  /** null si falta una tasa para valorarla. */
  gastado: string | null;
  faltantes: TasaFaltanteDto[];
}

/** Una categoría con su gasto en el rango, su desglose y, si tiene presupuesto, su estado. */
export interface FilaCategoriaGastoDto {
  id_categoria: string;
  nombre: string;
  archivada: boolean;
  /** Gasto de la categoría y sus subcategorías en moneda base; null si falta una tasa. */
  gastado: string | null;
  faltantes: TasaFaltanteDto[];
  /** Presupuesto del mes de la categoría, si lo tiene. */
  limite: string | null;
  umbral: number | null;
  porcentaje: number | null;
  estado: EstadoPresupuesto | null;
  excedido: string | null;
  subcategorias: FilaSubcategoriaDto[];
}

export interface InformeGastoCategoriaDto {
  desde: string;
  hasta: string;
  moneda_base: string;
  cuenta_id: string | null;
  /** Solo las categorías con gasto en el rango (también las archivadas que lo tuvieron). */
  categorias: FilaCategoriaGastoDto[];
  /** Suma de todas; null si falta alguna tasa. */
  total: string | null;
}

// ---------- DTOs: categoría del grupo ----------

/** Categoría con la que bajan las partes de un grupo (RF-LIB-07). */
export interface CategoriaGrupoDto {
  grupo_id: string;
  /** La elegida, o «gasto:otros» («Otros gastos») si la persona no eligió. */
  categoria_id: string;
  es_por_defecto: boolean;
}

// ---------- Comandos: presupuestos ----------

export async function listarLimitesCommand(): Promise<LimiteDto[]> {
  if (SIMULAR_PRESUPUESTOS) return await simulacion.listarLimites();
  return await invoke<LimiteDto[]>('listar_limites');
}

export async function definirLimiteCommand(datos: NuevoLimitePayload): Promise<LimiteDto> {
  if (SIMULAR_PRESUPUESTOS) return await simulacion.definirLimite(datos);
  return await invoke<LimiteDto>('definir_limite', { datos });
}

export async function quitarLimiteCommand(idCategoria: string): Promise<void> {
  if (SIMULAR_PRESUPUESTOS) return await simulacion.quitarLimite(idCategoria);
  return await invoke<void>('quitar_limite', { id_categoria: idCategoria });
}

/** Avance de todos los límites vigentes en `mes` (AAAA-MM); sin `mes`, el mes en curso. */
export async function avancePresupuestosDelMesCommand(
  mes?: string
): Promise<AvancePresupuestoDto[]> {
  if (SIMULAR_PRESUPUESTOS) return await simulacion.avances(mes);
  return await invoke<AvancePresupuestoDto[]>('avance_presupuestos_del_mes', {
    datos: { mes: mes ?? null },
  });
}

// ---------- Comandos: gasto por categoría ----------

export async function gastoPorCategoriaCommand(
  datos: ConsultaGastoCategoriaPayload
): Promise<InformeGastoCategoriaDto> {
  if (SIMULAR_PRESUPUESTOS) return await simulacion.gastoPorCategoria(datos);
  return await invoke<InformeGastoCategoriaDto>('gasto_por_categoria', {
    datos: { ...datos, cuenta_id: datos.cuenta_id ?? null },
  });
}

// ---------- Comandos: categoría del grupo ----------

export async function categoriaDelGrupoCommand(grupoId: string): Promise<CategoriaGrupoDto> {
  if (SIMULAR_PRESUPUESTOS) return await simulacion.categoriaDelGrupo(grupoId);
  return await invoke<CategoriaGrupoDto>('categoria_del_grupo', { datos: { grupo_id: grupoId } });
}

export async function elegirCategoriaGrupoCommand(
  grupoId: string,
  categoriaId: string
): Promise<CategoriaGrupoDto> {
  if (SIMULAR_PRESUPUESTOS) return await simulacion.elegirCategoriaGrupo(grupoId, categoriaId);
  return await invoke<CategoriaGrupoDto>('elegir_categoria_grupo', {
    datos: { grupo_id: grupoId, categoria_id: categoriaId },
  });
}
