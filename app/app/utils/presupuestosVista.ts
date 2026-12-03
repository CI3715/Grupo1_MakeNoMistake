/**
 * Helpers de PRESENTACIÓN de presupuestos y gasto por categoría (Entrega 9). Solo traducen lo que
 * entrega el núcleo a textos y clases: no calculan gastos, porcentajes ni estados (INV-02, INV-03).
 */

import type { CategoriaNodoDto } from './comandosCategorias';
import type { EstadoPresupuesto, TasaFaltanteDto } from './comandosPresupuestos';
import { fechaHoyLocal, formatearFechaDDMMYYYY } from './formato';

const MESES = [
  'enero',
  'febrero',
  'marzo',
  'abril',
  'mayo',
  'junio',
  'julio',
  'agosto',
  'septiembre',
  'octubre',
  'noviembre',
  'diciembre',
] as const;

/** «2026-12» → «diciembre de 2026». Si el texto no tiene esa forma, se devuelve igual. */
export function nombreDelMes(mes: string): string {
  const m = /^(\d{4})-(\d{2})$/.exec(mes);
  if (!m) return mes;
  const nombre = MESES[Number(m[2]) - 1];
  return nombre ? `${nombre} de ${m[1]}` : mes;
}

export const ETIQUETA_ESTADO: Record<EstadoPresupuesto, string> = {
  en_orden: 'En orden',
  cerca_del_limite: 'Cerca del límite',
  excedido: 'Excedido',
};

/** Clases del chip de estado según el tema. */
export function claseChipEstado(estado: EstadoPresupuesto, modoOscuro: boolean): string {
  if (estado === 'excedido') {
    return modoOscuro ? 'bg-rose-950/60 text-rose-300' : 'bg-rose-100 text-rose-800';
  }
  if (estado === 'cerca_del_limite') {
    return modoOscuro ? 'bg-amber-950/60 text-amber-300' : 'bg-amber-100 text-amber-800';
  }
  return modoOscuro ? 'bg-emerald-950/60 text-emerald-300' : 'bg-emerald-100 text-emerald-800';
}

/** «Alimentación» o «Alimentación › Mercado», con el nombre que tiene HOY la categoría. */
export function rutaDeCategoria(id: string, categorias: CategoriaNodoDto[]): string {
  const nodo = categorias.find((c) => c.id === id);
  if (!nodo) return id;
  const padre = nodo.padre_id ? categorias.find((c) => c.id === nodo.padre_id) : undefined;
  return padre ? `${padre.nombre} › ${nodo.nombre}` : nodo.nombre;
}

/** «Falta la tasa USD → VES del 12/11/2026.» (una frase por cada tasa que falta). */
export function textoTasaFaltante(f: TasaFaltanteDto): string {
  return `Falta la tasa ${f.origen} → ${f.destino} del ${formatearFechaDDMMYYYY(f.fecha)}.`;
}

/** Tasas faltantes sin repetir (varios gastos pueden necesitar la misma). */
export function faltantesUnicas(lista: TasaFaltanteDto[]): TasaFaltanteDto[] {
  const vistas = new Set<string>();
  return lista.filter((f) => {
    const clave = `${f.origen}|${f.destino}|${f.fecha}`;
    if (vistas.has(clave)) return false;
    vistas.add(clave);
    return true;
  });
}

/** Primer y último día del mes en curso (AAAA-MM-DD): el rango por defecto del informe. */
export function rangoDelMesEnCurso(): { desde: string; hasta: string } {
  const hoy = fechaHoyLocal();
  const anio = Number(hoy.slice(0, 4));
  const mes = Number(hoy.slice(5, 7));
  const ultimo = new Date(anio, mes, 0).getDate(); // día 0 del mes siguiente = último de este
  const base = hoy.slice(0, 8);
  return { desde: `${base}01`, hasta: `${base}${String(ultimo).padStart(2, '0')}` };
}
