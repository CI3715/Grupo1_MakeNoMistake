import { temaSocial } from '../../utils/temaSocial';

/**
 * Colores de las gráficas (modo oscuro / claro). Todo son clases literales de Tailwind (`fill-*`,
 * `stroke-*`, `bg-*`): sin atributos `style`, que la CSP no admite (ADR-020). Los colores de
 * ingreso, gasto y neto son los mismos que usa el resto de la app (verde, rojo, morado).
 */
export function temaGraficas(modoOscuro: boolean) {
  return {
    ...temaSocial(modoOscuro),
    /** Fondo de la barra completa (la «pista»). */
    pista: modoOscuro ? 'fill-white/10' : 'fill-slate-200',
    barraNormal: modoOscuro ? 'fill-purple-400' : 'fill-purple-600',
    barraCerca: modoOscuro ? 'fill-amber-400' : 'fill-amber-500',
    barraExcedida: modoOscuro ? 'fill-rose-400' : 'fill-rose-600',
    /** Marca del límite del presupuesto. */
    limite: modoOscuro ? 'stroke-sky-300' : 'stroke-sky-700',
    ingresos: modoOscuro ? 'fill-emerald-400' : 'fill-emerald-500',
    gastos: modoOscuro ? 'fill-rose-400' : 'fill-rose-500',
    neto: modoOscuro ? 'stroke-purple-300' : 'stroke-purple-700',
    /** Línea del cero y cuadrícula. */
    cero: modoOscuro ? 'stroke-gray-500' : 'stroke-gray-400',
    cuadricula: modoOscuro ? 'stroke-white/10' : 'stroke-slate-200',
    linea: modoOscuro ? 'stroke-purple-300' : 'stroke-purple-600',
    punto: modoOscuro ? 'fill-purple-300' : 'fill-purple-600',
    /** Mes sin tasa: marca discontinua y triángulo. */
    hueco: modoOscuro ? 'stroke-amber-300' : 'stroke-amber-600',
    huecoRelleno: modoOscuro ? 'fill-amber-300' : 'fill-amber-600',
    bandaActiva: modoOscuro ? 'fill-white/10' : 'fill-purple-500/10',
    /** Muestras de la leyenda (elementos HTML). */
    muestraIngresos: modoOscuro ? 'bg-emerald-400' : 'bg-emerald-500',
    muestraGastos: modoOscuro ? 'bg-rose-400' : 'bg-rose-500',
    muestraNeto: modoOscuro ? 'bg-purple-300' : 'bg-purple-700',
    muestraLimite: modoOscuro ? 'bg-sky-300' : 'bg-sky-700',
    muestraLinea: modoOscuro ? 'bg-purple-300' : 'bg-purple-600',
    muestraHueco: modoOscuro ? 'bg-amber-300' : 'bg-amber-600',
    /** Fila o columna seleccionada. */
    seleccion: modoOscuro
      ? 'bg-white/10 ring-1 ring-purple-400'
      : 'bg-purple-50 ring-1 ring-purple-400',
    /** Zona táctil: anillo de foco visible con el teclado. */
    foco: 'focus:outline-none focus-visible:ring-2 focus-visible:ring-purple-500',
    aviso: modoOscuro ? 'text-amber-300' : 'text-amber-800',
  };
}
