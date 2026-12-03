/**
 * SIMULACIÓN para desarrollo (Entrega 9). Solo se usa con `NEXT_PUBLIC_SIMULAR_PRESUPUESTOS=1`.
 *
 * Reemplaza a los comandos de presupuestos, gasto por categoría y categoría del grupo mientras
 * Jhonn (T2 y T3) termina los suyos, para poder construir y probar las pantallas. Vive en
 * memoria: no escribe en el libro, no hace red y se reinicia al recargar la aplicación.
 * Sus reglas imitan la especificación (secciones 2.2 y 2.3) y NO son las del núcleo: la
 * interfaz de verdad nunca las usa.
 *
 * Qué simula:
 *  - Los gastos del mes salen de una tabla fija por NOMBRE de categoría (Alimentación 51.610,00 si
 *    existen Mercado 20.000, Restaurantes 26.610 y Delivery 5.000; Transporte 12.000; Salud 3.500).
 *    Para ver el desglose, crea esas subcategorías bajo Alimentación (flujo de la sección 2.6).
 *  - «Servicios» simula una tasa faltante (USD → VES): su avance viene sin porcentaje.
 *  - El rango de fechas del informe no filtra nada; con una cuenta elegida solo sale Alimentación.
 *  - Los montos se manejan en enteros de centavos, nunca con coma flotante.
 *
 * Importa de otros módulos solo TIPOS, salvo la lectura del árbol de categorías, que es el mismo
 * comando que usa la interfaz (simulado o real) para conocer los nombres.
 */

import { listarArbolCategoriasCommand } from './comandosCategorias';
import type { CategoriaNodoDto } from './comandosCategorias';
import type {
  AvancePresupuestoDto,
  CategoriaGrupoDto,
  ConsultaGastoCategoriaPayload,
  EstadoPresupuesto,
  FilaCategoriaGastoDto,
  FilaSubcategoriaDto,
  InformeGastoCategoriaDto,
  LimiteDto,
  NuevoLimitePayload,
  TasaFaltanteDto,
} from './comandosPresupuestos';

const ESPERA_MS = 120;
const MONEDA_BASE = 'VES';
const ID_OTROS_GASTOS = 'gasto:otros';

const espera = () => new Promise<void>((r) => setTimeout(r, ESPERA_MS));

function rechazo(campo: string | null, mensaje: string): never {
  throw { errores: [{ campo, mensaje, codigo: null }] };
}

function normalizar(texto: string): string {
  return texto
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9\s]/g, ' ')
    .replace(/\s+/g, ' ')
    .trim();
}

// ---------- Montos en centavos (enteros) ----------

/** «60000.00» → 6000000. Devuelve null si no es un monto con hasta 2 decimales. */
function aCentavos(texto: string): number | null {
  const m = /^(\d+)(?:\.(\d{1,2}))?$/.exec(texto.trim());
  if (!m) return null;
  const decimales = (m[2] ?? '').padEnd(2, '0');
  return Number(m[1]) * 100 + Number(decimales);
}

/** 6000000 → «60000.00». */
function deCentavos(centavos: number): string {
  const entero = Math.floor(centavos / 100);
  const resto = String(centavos % 100).padStart(2, '0');
  return `${entero}.${resto}`;
}

function mesEnCurso(): string {
  const hoy = new Date();
  return `${hoy.getFullYear()}-${String(hoy.getMonth() + 1).padStart(2, '0')}`;
}

// ---------- Estado en memoria ----------

const limites = new Map<string, LimiteDto>();
const categoriaDeGrupo = new Map<string, string>();

/** Gasto del mes por nombre normalizado de categoría o subcategoría, en centavos. */
const GASTO_POR_NOMBRE: Record<string, number> = {
  mercado: 2000000,
  restaurantes: 2661000,
  delivery: 500000,
  transporte: 1200000,
  salud: 350000,
};

function gastoPropio(nodo: CategoriaNodoDto): number {
  return GASTO_POR_NOMBRE[normalizar(nodo.nombre)] ?? 0;
}

/** Gasto de un nodo con sus subcategorías (también las archivadas: siguen en los informes). */
function gastoConSubcategorias(nodo: CategoriaNodoDto, todas: CategoriaNodoDto[]): number {
  return todas
    .filter((c) => c.padre_id === nodo.id)
    .reduce((suma, hija) => suma + gastoPropio(hija), gastoPropio(nodo));
}

/** «Servicios» simula que falta la tasa USD → VES del día 12 del mes en curso. */
function faltantesDe(nodo: CategoriaNodoDto, mes: string): TasaFaltanteDto[] {
  return nodo.id === 'gasto:servicios' ? [{ origen: 'USD', destino: MONEDA_BASE, fecha: `${mes}-12` }] : [];
}

function rutaDe(nodo: CategoriaNodoDto, todas: CategoriaNodoDto[]): string {
  const padre = todas.find((c) => c.id === nodo.padre_id);
  return padre ? `${padre.nombre} › ${nodo.nombre}` : nodo.nombre;
}

interface Medida {
  porcentaje: number;
  estado: EstadoPresupuesto;
  excedido: string | null;
}

/** Compara con enteros exactos; el porcentaje se redondea solo para mostrarlo. */
function medir(gastado: number, limite: number, umbral: number): Medida {
  const porcentaje = Math.round((gastado * 100) / limite);
  if (gastado > limite) {
    return { porcentaje, estado: 'excedido', excedido: deCentavos(gastado - limite) };
  }
  if (gastado * 100 >= umbral * limite) return { porcentaje, estado: 'cerca_del_limite', excedido: null };
  return { porcentaje, estado: 'en_orden', excedido: null };
}

// ---------- Comandos simulados: presupuestos ----------

export async function listarLimites(): Promise<LimiteDto[]> {
  await espera();
  return [...limites.values()].map((l) => ({ ...l }));
}

export async function definirLimite(datos: NuevoLimitePayload): Promise<LimiteDto> {
  await espera();
  if (!datos.id_categoria) rechazo('id_categoria', 'Elige la categoría a la que pondrás el límite.');
  const centavos = aCentavos(datos.monto);
  if (centavos === null) rechazo('monto', 'Escribe un monto válido, por ejemplo 60000,00.');
  if (centavos <= 0) rechazo('monto', 'El límite debe ser mayor que cero.');
  const umbral = datos.umbral ?? 80;
  if (!Number.isInteger(umbral) || umbral < 1 || umbral > 99) {
    rechazo('umbral', 'El umbral de aviso debe estar entre 1 % y 99 %.');
  }
  const todas = await listarArbolCategoriasCommand();
  const nodo = todas.find((c) => c.id === datos.id_categoria);
  if (!nodo) rechazo('id_categoria', 'La categoría elegida no existe.');
  if (nodo.tipo !== 'gasto') rechazo('id_categoria', 'Solo se puede poner un límite a una categoría de gasto.');
  const limite: LimiteDto = {
    id_categoria: nodo.id,
    monto: deCentavos(centavos),
    umbral,
    desde: limites.get(nodo.id)?.desde ?? mesEnCurso(),
  };
  limites.set(nodo.id, limite);
  return { ...limite };
}

export async function quitarLimite(idCategoria: string): Promise<void> {
  await espera();
  if (!limites.has(idCategoria)) rechazo('id_categoria', 'Esa categoría no tiene un límite que quitar.');
  limites.delete(idCategoria);
}

export async function avances(mes?: string): Promise<AvancePresupuestoDto[]> {
  await espera();
  const mesPedido = mes ?? mesEnCurso();
  const todas = await listarArbolCategoriasCommand();
  const resultado: AvancePresupuestoDto[] = [];
  for (const limite of limites.values()) {
    const nodo = todas.find((c) => c.id === limite.id_categoria);
    const limiteCentavos = aCentavos(limite.monto);
    if (!nodo || limiteCentavos === null) continue;
    const base = {
      id_categoria: nodo.id,
      categoria_ruta: rutaDe(nodo, todas),
      mes: mesPedido,
      moneda_base: MONEDA_BASE,
      limite: limite.monto,
      umbral: limite.umbral,
    };
    const faltantes = faltantesDe(nodo, mesPedido);
    if (faltantes.length > 0) {
      resultado.push({ ...base, gastado: null, porcentaje: null, estado: null, excedido: null, faltantes });
      continue;
    }
    const gastado = gastoConSubcategorias(nodo, todas);
    const medida = medir(gastado, limiteCentavos, limite.umbral);
    resultado.push({
      ...base,
      gastado: deCentavos(gastado),
      porcentaje: medida.porcentaje,
      estado: medida.estado,
      excedido: medida.excedido,
      faltantes: [],
    });
  }
  return resultado;
}

// ---------- Comandos simulados: gasto por categoría ----------

export async function gastoPorCategoria(
  datos: ConsultaGastoCategoriaPayload
): Promise<InformeGastoCategoriaDto> {
  await espera();
  if (datos.desde > datos.hasta) {
    rechazo('hasta', 'La fecha final no puede ser anterior a la inicial.');
  }
  const todas = await listarArbolCategoriasCommand();
  const mes = mesEnCurso();
  const raices = todas.filter((c) => c.tipo === 'gasto' && !c.padre_id);
  const filas: FilaCategoriaGastoDto[] = [];
  let total = 0;
  let totalIncompleto = false;

  for (const raiz of raices) {
    // Con una cuenta elegida, la simulación solo deja Alimentación.
    if (datos.cuenta_id && raiz.id !== 'gasto:alimentacion') continue;
    const hijas = todas.filter((c) => c.padre_id === raiz.id);
    const faltantes = faltantesDe(raiz, mes);
    const subcategorias: FilaSubcategoriaDto[] = hijas
      .filter((h) => gastoPropio(h) > 0)
      .map((h) => ({
        id_categoria: h.id,
        nombre: h.nombre,
        archivada: h.archivada,
        gastado: deCentavos(gastoPropio(h)),
        faltantes: [],
      }));
    const gastado = gastoConSubcategorias(raiz, todas);
    if (gastado === 0 && faltantes.length === 0) continue;

    const limite = limites.get(raiz.id);
    const limiteCentavos = limite ? aCentavos(limite.monto) : null;
    const medida =
      limite && limiteCentavos !== null && faltantes.length === 0
        ? medir(gastado, limiteCentavos, limite.umbral)
        : null;

    if (faltantes.length > 0) totalIncompleto = true;
    else total += gastado;

    filas.push({
      id_categoria: raiz.id,
      nombre: raiz.nombre,
      archivada: raiz.archivada,
      gastado: faltantes.length > 0 ? null : deCentavos(gastado),
      faltantes,
      limite: limite?.monto ?? null,
      umbral: limite?.umbral ?? null,
      porcentaje: medida?.porcentaje ?? null,
      estado: medida?.estado ?? null,
      excedido: medida?.excedido ?? null,
      subcategorias,
    });
  }

  return {
    desde: datos.desde,
    hasta: datos.hasta,
    moneda_base: MONEDA_BASE,
    cuenta_id: datos.cuenta_id ?? null,
    categorias: filas,
    total: totalIncompleto ? null : deCentavos(total),
  };
}

// ---------- Comandos simulados: categoría del grupo ----------

export async function categoriaDelGrupo(grupoId: string): Promise<CategoriaGrupoDto> {
  await espera();
  const elegida = categoriaDeGrupo.get(grupoId);
  return {
    grupo_id: grupoId,
    categoria_id: elegida ?? ID_OTROS_GASTOS,
    es_por_defecto: elegida === undefined,
  };
}

export async function elegirCategoriaGrupo(
  grupoId: string,
  categoriaId: string
): Promise<CategoriaGrupoDto> {
  await espera();
  if (!categoriaId) rechazo('categoria_id', 'Elige una categoría para las partes de este grupo.');
  const todas = await listarArbolCategoriasCommand();
  const nodo = todas.find((c) => c.id === categoriaId);
  if (!nodo) rechazo('categoria_id', 'La categoría elegida no existe.');
  if (nodo.tipo !== 'gasto') rechazo('categoria_id', 'Las partes de un grupo son gastos: elige una categoría de gasto.');
  if (nodo.archivada) rechazo('categoria_id', 'Esa categoría está archivada. Elige otra.');
  categoriaDeGrupo.set(grupoId, categoriaId);
  return { grupo_id: grupoId, categoria_id: categoriaId, es_por_defecto: false };
}
