import Link from 'next/link';

/**
 * Página que Next muestra cuando una ruta no existe. Se define aquí para no usar la página de
 * error por defecto de Next, que trae estilos en línea que la CSP de producción no admite
 * (Entrega 9, T1). Solo usa clases.
 */
export default function NoEncontrada() {
  return (
    <main className="flex min-h-screen flex-col items-center justify-center gap-3 p-6 text-center">
      <h1 className="text-xl font-semibold">Pantalla no encontrada</h1>
      <p className="max-w-sm text-sm text-gray-500">
        Esta dirección no existe en Cuentas Claras. Vuelve al inicio y elige una sección del menú.
      </p>
      <Link
        href="/"
        className="rounded-xl bg-[#9333EA] px-4 py-2 text-sm font-semibold text-white focus:outline-none focus-visible:ring-2 focus-visible:ring-purple-400"
      >
        Volver al inicio
      </Link>
    </main>
  );
}
