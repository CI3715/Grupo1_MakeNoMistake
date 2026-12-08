/*
 * Helpers de ESCALA de las gráficas. Convierten el texto que envió el núcleo en un número SOLO
 * para decidir qué tan alta o larga se dibuja una barra o dónde cae un punto. Ningún monto que
 * se muestra sale de aquí: los textos en pantalla son los del núcleo (RES-06, INV-03).
 */

/** Número para escalar. `null` si no hay monto (falta una tasa) o no es un número. */
export function aEscala(texto: string | null | undefined): number | null {
  if (texto === null || texto === undefined || texto.trim() === '') return null;
  const n = Number(texto);
  return Number.isFinite(n) ? n : null;
}

/** Dominio que siempre incluye el cero. Si todo es cero, [0, 1] para que la escala no se rompa. */
export function dominioConCero(valores: ReadonlyArray<number | null>): [number, number] {
  const reales = valores.filter((v): v is number => v !== null);
  const bajo = Math.min(0, ...reales);
  const alto = Math.max(0, ...reales);
  return bajo === alto ? [0, 1] : [bajo, alto];
}

/** Índice del valor más alto (el primero si empatan); -1 si no hay ninguno. Solo compara. */
export function indiceDelMayor(valores: ReadonlyArray<number | null>): number {
  let mejor = -1;
  valores.forEach((v, i) => {
    if (v !== null && (mejor === -1 || v > (valores[mejor] as number))) mejor = i;
  });
  return mejor;
}

/** Índice del valor más bajo (el primero si empatan); -1 si no hay ninguno. Solo compara. */
export function indiceDelMenor(valores: ReadonlyArray<number | null>): number {
  let mejor = -1;
  valores.forEach((v, i) => {
    if (v !== null && (mejor === -1 || v < (valores[mejor] as number))) mejor = i;
  });
  return mejor;
}

/** `true` si el texto es un cero («0», «0.00», «-0.00»). Lee el texto; no hace aritmética. */
export function esMontoCero(texto: string | null): boolean {
  return texto !== null && /^[+-]?0+(\.0+)?$/.test(texto.trim());
}

/** Tono de un monto por su signo, leyendo el texto (sin aritmética). */
export function tonoDelMonto(texto: string | null): 'positivo' | 'negativo' | 'neutro' {
  if (texto === null) return 'neutro';
  const t = texto.trim();
  if (esMontoCero(t)) return 'neutro';
  return t.startsWith('-') ? 'negativo' : 'positivo';
}
