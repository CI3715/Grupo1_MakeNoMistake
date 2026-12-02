import { temaSocial } from './temaSocial';

/**
 * Colores de las pantallas de categorías y avisos (modo oscuro / claro). Todo son clases de
 * Tailwind: sin atributos `style` (Entrega 9, Katherine · T1 y T4 revisan que no haya estilos
 * en línea ni 'unsafe-inline' en la CSP).
 */
export function temaCategorias(modoOscuro: boolean) {
  const base = temaSocial(modoOscuro);
  return {
    ...base,
    /** Clases de un <input> o <select>. */
    campo: modoOscuro
      ? 'bg-[#0F1420] text-white border-gray-700 placeholder-gray-500 [color-scheme:dark] [&>option]:bg-[#0F1420] [&>option]:text-white'
      : 'bg-white text-slate-900 border-gray-200 placeholder-gray-400 [color-scheme:light] [&>option]:bg-white [&>option]:text-slate-900',
    campoError: 'border-rose-500',
    /** Fila de la lista de categorías. */
    fila: modoOscuro ? 'bg-[#0F1420] border-gray-800' : 'bg-slate-50 border-gray-200',
    textoError: modoOscuro ? 'text-rose-400' : 'text-rose-700',
    apagado: modoOscuro ? 'text-gray-500' : 'text-gray-400',
    pestanaActiva: 'bg-[#9333EA] text-white shadow-sm',
    pestanaInactiva: modoOscuro ? 'text-purple-200 hover:bg-white/10' : 'text-slate-700 hover:bg-slate-100',
  };
}
