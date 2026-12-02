/**
 * Helpers de PRESENTACIÓN del árbol de categorías (Entrega 9). Solo ordenan y agrupan lo que
 * entrega el núcleo para pintarlo; no deciden qué se puede crear, archivar o elegir.
 */

import type { CategoriaNodoDto } from './comandosCategorias';
import type { CategoriaDto } from './tauriCommands';
import { ordenarOtrosAlFinal } from './categorias';

export interface NodoArbol {
  categoria: CategoriaNodoDto;
  hijas: CategoriaNodoDto[];
}

/** Categorías de un tipo con sus subcategorías debajo; «Otros gastos/ingresos» siempre al final. */
export function armarArbol(todas: CategoriaNodoDto[], tipo: string): NodoArbol[] {
  const delTipo = todas.filter((c) => c.tipo === tipo);
  const raices = ordenarOtrosAlFinal(delTipo.filter((c) => !c.padre_id));
  return raices.map((categoria) => ({
    categoria,
    hijas: delTipo.filter((c) => c.padre_id === categoria.id),
  }));
}

export interface OpcionCategoria {
  id: string;
  /** «Alimentación» o «Alimentación › Mercado». */
  etiqueta: string;
}

/**
 * Opciones del selector de categoría de un formulario: cada categoría seguida de sus
 * subcategorías. Nunca incluye las archivadas (ni las subcategorías de una archivada), aunque
 * el núcleo ya no las entregue.
 */
export function opcionesDeCategorias(categorias: CategoriaDto[], tipo: string): OpcionCategoria[] {
  const activas = categorias.filter((c) => c.tipo === tipo && !c.archivada);
  const raices = ordenarOtrosAlFinal(activas.filter((c) => !c.padre_id));
  const opciones: OpcionCategoria[] = [];
  for (const raiz of raices) {
    opciones.push({ id: raiz.id, etiqueta: raiz.nombre });
    for (const hija of activas.filter((c) => c.padre_id === raiz.id)) {
      opciones.push({ id: hija.id, etiqueta: `${raiz.nombre} › ${hija.nombre}` });
    }
  }
  return opciones;
}

/** Id de la primera categoría de primer nivel de un tipo (valor inicial de los ingresos). */
export function primeraCategoriaDe(categorias: CategoriaDto[], tipo: string): string {
  const raices = ordenarOtrosAlFinal(
    categorias.filter((c) => c.tipo === tipo && !c.archivada && !c.padre_id)
  );
  return raices.length > 0 ? raices[0].id : '';
}
