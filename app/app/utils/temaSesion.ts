/**
 * Mismos colores que usan las demás ventanas de la app (modo oscuro / claro). Todo son clases:
 * los campos de formulario usan la clase global `.campo` (ver `globals.css`), sin atributos `style`.
 */
export function temaSesion(modoOscuro: boolean) {
  return {
    tarjeta: modoOscuro
      ? 'bg-[#151C28] border-gray-800/80 text-white'
      : 'bg-white border-gray-200 text-slate-900',
    textoSuave: modoOscuro ? 'text-gray-400' : 'text-gray-500',
    textoEnlace: modoOscuro ? 'text-purple-300 hover:text-purple-200' : 'text-[#9333EA] hover:text-purple-700',
  };
}
