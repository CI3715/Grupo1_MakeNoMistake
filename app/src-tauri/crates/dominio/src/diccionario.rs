//! Diccionario de fábrica de palabras clave por categoría (Entrega 9, T2).
//!
//! Es una tabla de datos pura, sin estado ni acceso al libro: la usa el motor de
//! sugerencias cuando el historial de la persona no alcanza para decidir. Cada
//! palabra está normalizada (minúsculas, sin acentos ni signos) y apunta a una
//! categoría de gasto de fábrica.
//!
//! `subcategoria_preferida` permite que una palabra apunte a una subcategoría si
//! la persona ya creó una con ese nombre (por ejemplo, Transporte › Gasolina).
//! Si no existe, se sugiere la categoría padre. El diccionario nunca sugiere
//! «Otros gastos»: esa categoría no tiene palabras clave.
//!
//! Este diccionario no se envía al servidor ni sale del dispositivo (RNF-02,
//! INV-16): es una constante compilada en la aplicación.

/// Una palabra clave de fábrica y la categoría de gasto que propone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PalabraClave {
    /// Palabra ya normalizada (minúsculas, sin acentos ni signos).
    pub palabra: &'static str,
    /// Identificador canónico de la categoría de gasto de fábrica.
    pub categoria_id: &'static str,
    /// Nombre normalizado de una subcategoría que se prefiere si existe y no está archivada.
    pub subcategoria_preferida: Option<&'static str>,
}

/// Crea una entrada que apunta directamente a la categoría de fábrica.
const fn palabra(palabra: &'static str, categoria_id: &'static str) -> PalabraClave {
    PalabraClave {
        palabra,
        categoria_id,
        subcategoria_preferida: None,
    }
}

/// Crea una entrada que prefiere una subcategoría con ese nombre normalizado.
const fn palabra_con_subcategoria(
    palabra: &'static str,
    categoria_id: &'static str,
    subcategoria_preferida: &'static str,
) -> PalabraClave {
    PalabraClave {
        palabra,
        categoria_id,
        subcategoria_preferida: Some(subcategoria_preferida),
    }
}

/// Diccionario de fábrica de la Entrega 9.
///
/// No incluye «Otros gastos» ni palabras que la especificación usa como ejemplo
/// de «sin sugerencia» (por ejemplo, «regalo»). Tampoco incluye categorías de
/// ingreso: la sugerencia solo aplica al registrar un gasto.
pub const DICCIONARIO_DE_FABRICA: &[PalabraClave] = &[
    // Alimentación
    palabra_con_subcategoria("mercado", "gasto:alimentacion", "mercado"),
    palabra_con_subcategoria("supermercado", "gasto:alimentacion", "supermercado"),
    palabra_con_subcategoria("restaurante", "gasto:alimentacion", "restaurante"),
    palabra_con_subcategoria("restaurantes", "gasto:alimentacion", "restaurantes"),
    palabra("comida", "gasto:alimentacion"),
    palabra("almuerzo", "gasto:alimentacion"),
    palabra("cena", "gasto:alimentacion"),
    palabra("desayuno", "gasto:alimentacion"),
    palabra("merienda", "gasto:alimentacion"),
    palabra("panaderia", "gasto:alimentacion"),
    palabra("carniceria", "gasto:alimentacion"),
    palabra("verduleria", "gasto:alimentacion"),
    palabra_con_subcategoria("delivery", "gasto:alimentacion", "delivery"),
    palabra_con_subcategoria("pizza", "gasto:alimentacion", "pizza"),
    palabra("sushi", "gasto:alimentacion"),
    palabra_con_subcategoria("cafe", "gasto:alimentacion", "cafe"),
    palabra("cafeteria", "gasto:alimentacion"),
    palabra("abarrotes", "gasto:alimentacion"),
    // Transporte
    palabra_con_subcategoria("gasolina", "gasto:transporte", "gasolina"),
    palabra("combustible", "gasto:transporte"),
    palabra("diesel", "gasto:transporte"),
    palabra_con_subcategoria("taxi", "gasto:transporte", "taxi"),
    palabra("autobus", "gasto:transporte"),
    palabra("bus", "gasto:transporte"),
    palabra("metro", "gasto:transporte"),
    palabra("tren", "gasto:transporte"),
    palabra("peaje", "gasto:transporte"),
    palabra("estacionamiento", "gasto:transporte"),
    palabra("parqueadero", "gasto:transporte"),
    palabra("pasaje", "gasto:transporte"),
    palabra("transporte", "gasto:transporte"),
    palabra("uber", "gasto:transporte"),
    palabra("cabify", "gasto:transporte"),
    palabra("moto", "gasto:transporte"),
    // Servicios
    palabra("luz", "gasto:servicios"),
    palabra("electricidad", "gasto:servicios"),
    palabra("agua", "gasto:servicios"),
    palabra("gas", "gasto:servicios"),
    palabra("internet", "gasto:servicios"),
    palabra("telefono", "gasto:servicios"),
    palabra("celular", "gasto:servicios"),
    palabra("cable", "gasto:servicios"),
    palabra("aseo", "gasto:servicios"),
    palabra("condominio", "gasto:servicios"),
    palabra("alquiler", "gasto:servicios"),
    palabra("seguro", "gasto:servicios"),
    // Salud
    palabra("farmacia", "gasto:salud"),
    palabra("medicina", "gasto:salud"),
    palabra("medicamento", "gasto:salud"),
    palabra("medico", "gasto:salud"),
    palabra("consulta", "gasto:salud"),
    palabra("hospital", "gasto:salud"),
    palabra("clinica", "gasto:salud"),
    palabra("laboratorio", "gasto:salud"),
    palabra("odontologo", "gasto:salud"),
    palabra("dentista", "gasto:salud"),
    palabra("terapia", "gasto:salud"),
    palabra("examen", "gasto:salud"),
    palabra("vacuna", "gasto:salud"),
    // Educación
    palabra("colegio", "gasto:educacion"),
    palabra("escuela", "gasto:educacion"),
    palabra("universidad", "gasto:educacion"),
    palabra("curso", "gasto:educacion"),
    palabra("taller", "gasto:educacion"),
    palabra("matricula", "gasto:educacion"),
    palabra("libro", "gasto:educacion"),
    palabra("libros", "gasto:educacion"),
    palabra("utiles", "gasto:educacion"),
    palabra("cuaderno", "gasto:educacion"),
    palabra("academia", "gasto:educacion"),
    // Entretenimiento
    palabra_con_subcategoria("cine", "gasto:entretenimiento", "cine"),
    palabra("pelicula", "gasto:entretenimiento"),
    palabra("concierto", "gasto:entretenimiento"),
    palabra("teatro", "gasto:entretenimiento"),
    palabra("juego", "gasto:entretenimiento"),
    palabra("videojuego", "gasto:entretenimiento"),
    palabra("streaming", "gasto:entretenimiento"),
    palabra("netflix", "gasto:entretenimiento"),
    palabra("spotify", "gasto:entretenimiento"),
    palabra("bar", "gasto:entretenimiento"),
    palabra("discoteca", "gasto:entretenimiento"),
    palabra("museo", "gasto:entretenimiento"),
];

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::TipoMovimiento;
    use crate::categorias_de_fabrica;
    use crate::sugerencias::normalizar_texto;

    #[test]
    fn todas_las_palabras_estan_normalizadas_y_no_se_repiten() {
        let mut vistas = std::collections::HashSet::new();
        for entrada in DICCIONARIO_DE_FABRICA {
            assert_eq!(
                normalizar_texto(entrada.palabra),
                entrada.palabra,
                "la palabra «{}» debe estar normalizada",
                entrada.palabra
            );
            assert!(
                vistas.insert(entrada.palabra),
                "la palabra «{}» está repetida",
                entrada.palabra
            );
            if let Some(preferida) = entrada.subcategoria_preferida {
                assert_eq!(
                    normalizar_texto(preferida),
                    preferida,
                    "la subcategoría «{preferida}» debe estar normalizada"
                );
            }
        }
    }

    #[test]
    fn todos_los_destinos_son_categorias_de_gasto_de_fabrica() {
        let fabrica = categorias_de_fabrica();
        for entrada in DICCIONARIO_DE_FABRICA {
            let categoria = fabrica
                .iter()
                .find(|c| c.id == entrada.categoria_id)
                .unwrap_or_else(|| {
                    panic!(
                        "la palabra «{}» apunta a una categoría inexistente: {}",
                        entrada.palabra, entrada.categoria_id
                    )
                });
            assert_eq!(
                categoria.tipo,
                TipoMovimiento::Gasto,
                "«{}» solo puede apuntar a gastos",
                entrada.palabra
            );
            assert_ne!(
                categoria.id, "gasto:otros",
                "el diccionario no debe adivinar «Otros gastos»"
            );
        }
    }

    #[test]
    fn todas_las_categorias_de_gasto_salvo_otros_tienen_palabras() {
        for categoria in categorias_de_fabrica()
            .into_iter()
            .filter(|c| c.tipo == TipoMovimiento::Gasto && c.id != "gasto:otros")
        {
            assert!(
                DICCIONARIO_DE_FABRICA
                    .iter()
                    .any(|e| e.categoria_id == categoria.id),
                "la categoría {} no tiene ninguna palabra clave",
                categoria.id
            );
        }
    }

    #[test]
    fn no_contiene_el_ejemplo_que_debe_quedar_sin_sugerencia() {
        for palabra in ["regalo", "para", "ana"] {
            assert!(
                DICCIONARIO_DE_FABRICA.iter().all(|e| e.palabra != palabra),
                "«{palabra}» no debe estar en el diccionario"
            );
        }
    }
}
