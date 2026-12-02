'use client';

import { useEffect, useState } from 'react';
import { sugerirCategoriaCommand, type SugerenciaCategoriaDto } from './comandosCategorias';

/** Espera tras la última tecla antes de preguntar al núcleo (la respuesta tarda < 200 ms). */
const ESPERA_TECLEO_MS = 150;

/**
 * Pide al núcleo la categoría sugerida mientras se escribe la nota de un gasto (RF-INF-06).
 * Solo consume el comando: normalizar, buscar en el historial y consultar el diccionario lo
 * hace Rust, en el dispositivo (RNF-02, INV-16). Si el comando falla no se muestra nada: la
 * sugerencia es una ayuda y registrar el gasto nunca depende de ella.
 *
 * El estado solo cambia dentro del temporizador y de las promesas, y una respuesta tardía de una
 * nota anterior se descarta.
 */
export function useSugerenciaCategoria(nota: string, activo: boolean): SugerenciaCategoriaDto | null {
  const [sugerencia, setSugerencia] = useState<SugerenciaCategoriaDto | null>(null);

  useEffect(() => {
    let vigente = true;
    const temporizador = window.setTimeout(() => {
      const texto = nota.trim();
      if (!activo || texto === '') {
        setSugerencia(null);
        return;
      }
      sugerirCategoriaCommand(texto)
        .then((s) => {
          if (vigente) setSugerencia(s);
        })
        .catch(() => {
          if (vigente) setSugerencia(null);
        });
    }, ESPERA_TECLEO_MS);
    return () => {
      vigente = false;
      window.clearTimeout(temporizador);
    };
  }, [nota, activo]);

  return sugerencia;
}
