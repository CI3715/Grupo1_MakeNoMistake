import type { TasaFaltanteDto } from '../../utils/comandosPresupuestos';

/*
 * Tipos de las gráficas de los informes (Entrega 10, ADR-020).
 *
 * Los montos son SIEMPRE el texto que entregó el núcleo de Rust («1250.50»): la interfaz no los
 * suma ni los redondea. Un monto `null` significa «falta una tasa»: no se dibuja (RF-CAM-04).
 */

/** Color de una barra según el estado del presupuesto que calculó el núcleo. */
export type TonoBarra = 'normal' | 'cerca' | 'excedido';

/** Una fila de `GraficaBarras`. */
export interface BarraGrafica {
  id: string;
  etiqueta: string;
  /** Monto del núcleo; `null` si falta una tasa. */
  valor: string | null;
  /** Límite del presupuesto, si la categoría lo tiene. */
  limite?: string | null;
  /** Texto secundario ya redactado (p. ej. «78 % del límite · Cerca del límite»). */
  detalle?: string;
  tono?: TonoBarra;
  /** Tasas que faltan para valorar esta barra. */
  faltantes?: TasaFaltanteDto[];
  /** Avisos ya redactados (p. ej. cuando la tasa se busca «con fecha igual o anterior»). */
  avisos?: string[];
}

/** Un mes de `GraficaBarrasAgrupadas`: ingresos, gastos y neto. */
export interface GrupoMensual {
  id: string;
  /** Texto corto bajo la columna («nov.»). */
  etiqueta: string;
  /** Texto completo del panel y la tabla («noviembre de 2026»). */
  etiquetaLarga: string;
  ingresos: string | null;
  gastos: string | null;
  neto: string | null;
  faltantes: TasaFaltanteDto[];
}

/** Un punto de `GraficaLinea` (un cierre de mes). */
export interface PuntoLinea {
  id: string;
  etiqueta: string;
  etiquetaLarga: string;
  /** Monto del núcleo; `null` si falta una tasa (la línea se interrumpe). */
  valor: string | null;
  faltantes: TasaFaltanteDto[];
  /** Avisos ya redactados, además de los de `faltantes`. */
  avisos?: string[];
}

/** Fila de `TablaValores`: la primera celda es el concepto; las demás, valores. */
export interface FilaTabla {
  clave: string;
  celdas: string[];
  /** Aviso bajo el concepto (p. ej. la tasa que falta). */
  aviso?: string;
}

/** Línea de `PanelLectura`. */
export interface LineaLectura {
  etiqueta: string;
  valor: string;
  tono?: 'positivo' | 'negativo' | 'neutro';
}
