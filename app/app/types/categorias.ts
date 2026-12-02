/** Tipos de PRESENTACIÓN de la pantalla de categorías (Entrega 9). Sin reglas de negocio. */

/** Qué formulario de nombre está abierto en el árbol (solo hay uno a la vez). */
export type FormularioAbierto =
  | { modo: 'crear'; padreId: string | null }
  | { modo: 'renombrar'; categoriaId: string };

/** Ventana de confirmación abierta sobre una categoría. */
export type ModoDialogoCategoria =
  | 'archivar' // confirmar archivado
  | 'eliminar' // confirmar eliminación
  | 'rechazada' // la eliminación se rechazó: se ofrece archivar
  | 'error'; // otro fallo: solo se informa
