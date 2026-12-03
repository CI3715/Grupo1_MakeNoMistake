//! Motor local de sugerencia de categoría (Entrega 9, T1; RF-INF-06).
//!
//! La sugerencia es una consulta derivada del libro: no crea eventos, no escribe
//! nada y no sale del dispositivo (RNF-02, INV-16). El orden de reglas es el de
//! la especificación:
//!
//! 1. coincidencia exacta con una nota anterior;
//! 2. notas anteriores que comparten palabras significativas;
//! 3. diccionario de fábrica de palabras clave;
//! 4. sin sugerencia.
//!
//! En los empates gana la categoría usada más recientemente y, si el empate
//! persiste, el identificador menor. Así el resultado es determinista con el
//! mismo libro y el mismo texto.

use std::collections::{HashMap, HashSet};

use crate::Categoria;
use crate::TipoMovimiento;
use crate::diccionario::PalabraClave;

/// De dónde salió la sugerencia. Los valores de texto son el contrato de la interfaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrigenSugerencia {
    /// La nota coincide exactamente con una nota anterior.
    HistorialExacto,
    /// La nota comparte palabras significativas con notas anteriores.
    HistorialPalabras,
    /// La nota contiene una palabra clave del diccionario de fábrica.
    Diccionario,
}

impl OrigenSugerencia {
    /// Texto que viaja a la interfaz: `historial_exacto`, `historial_palabras` o `diccionario`.
    pub fn como_texto(self) -> &'static str {
        match self {
            OrigenSugerencia::HistorialExacto => "historial_exacto",
            OrigenSugerencia::HistorialPalabras => "historial_palabras",
            OrigenSugerencia::Diccionario => "diccionario",
        }
    }
}

/// Un gasto anterior que puede alimentar la sugerencia.
///
/// `orden` es la posición del movimiento en el libro ya ordenado de forma
/// determinista: un valor mayor significa un uso más reciente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsoDeCategoria {
    /// Nota original, tal como la escribió la persona.
    pub nota: String,
    /// Categoría o subcategoría confirmada.
    pub categoria_id: String,
    /// Posición en el libro; mayor es más reciente.
    pub orden: usize,
}

impl UsoDeCategoria {
    /// Atajo para construir un uso desde la capa de aplicación o las pruebas.
    pub fn nuevo(nota: impl Into<String>, categoria_id: impl Into<String>, orden: usize) -> Self {
        Self {
            nota: nota.into(),
            categoria_id: categoria_id.into(),
            orden,
        }
    }
}

/// Resultado del motor, listo para convertir al DTO de la interfaz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SugerenciaCategoria {
    /// Categoría o subcategoría propuesta.
    pub categoria_id: String,
    /// Ruta para mostrar, por ejemplo `Alimentación › Mercado`.
    pub ruta: String,
    /// Motivo legible para la persona.
    pub motivo: String,
    /// Regla que decidió la sugerencia.
    pub origen: OrigenSugerencia,
}

/// Normaliza un texto para comparar notas: minúsculas, sin acentos ni signos,
/// espacios simples y sin espacios al principio ni al final.
///
/// `"Mercado del Sábado!"` y `"mercado del sabado"` producen el mismo texto.
/// La `ñ` se convierte en `n` porque la búsqueda no debe distinguir acentos ni
/// variantes de escritura.
///
/// La mayoría de las notas son ASCII, así que se usa un recorrido por bytes en
/// ese caso; las notas con acentos u otras letras toman el recorrido por `char`.
/// El resultado solo contiene minúsculas ASCII, dígitos y espacios simples.
pub fn normalizar_texto(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    normalizar_en(texto, &mut salida);
    salida
}

/// Normaliza dentro de un búfer reutilizable. El motor la usa para no asignar
/// una cadena nueva por cada nota del historial.
fn normalizar_en(texto: &str, salida: &mut String) {
    salida.clear();
    if texto.is_ascii() {
        normalizar_ascii_en(texto, salida);
    } else {
        normalizar_unicode_en(texto, salida);
    }
}

/// Normalización rápida para notas sin caracteres fuera de ASCII.
fn normalizar_ascii_en(texto: &str, salida: &mut String) {
    let mut espacio_pendiente = false;

    for byte in texto.bytes() {
        let caracter = byte.to_ascii_lowercase();
        if caracter.is_ascii_alphanumeric() {
            if espacio_pendiente && !salida.is_empty() {
                salida.push(' ');
            }
            salida.push(caracter as char);
            espacio_pendiente = false;
        } else {
            espacio_pendiente = true;
        }
    }
}

/// Normalización de notas con acentos, `ñ` u otras letras no ASCII.
fn normalizar_unicode_en(texto: &str, salida: &mut String) {
    let mut espacio_pendiente = false;

    for caracter in texto.chars() {
        let caracter = minuscula_sin_acento(caracter);
        if caracter.is_ascii_alphanumeric() {
            if espacio_pendiente && !salida.is_empty() {
                salida.push(' ');
            }
            salida.push(caracter);
            espacio_pendiente = false;
        } else {
            espacio_pendiente = true;
        }
    }
}

/// Pasa una letra a minúscula y quita el acento de las vocales españolas.
fn minuscula_sin_acento(caracter: char) -> char {
    match caracter {
        'A'..='Z' => caracter.to_ascii_lowercase(),
        'a'..='z' | '0'..='9' => caracter,
        'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' | 'Á' | 'À' | 'Ä' | 'Â' | 'Ã' | 'Å' => 'a',
        'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' | 'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' => 'o',
        'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
        'ñ' | 'Ñ' => 'n',
        'ç' | 'Ç' => 'c',
        'ý' | 'ÿ' | 'Ý' | 'Ÿ' => 'y',
        _ => caracter,
    }
}

/// Devuelve las palabras significativas de un texto ya normalizado: las de tres
/// letras o más que no están en la lista de palabras vacías.
pub fn palabras_significativas(texto: &str) -> Vec<String> {
    palabras_de_normalizado(&normalizar_texto(texto))
        .into_iter()
        .map(str::to_string)
        .collect()
}

/// Versión interna que evita asignar cuando el texto ya está normalizado.
fn palabras_de_normalizado(texto: &str) -> Vec<&str> {
    texto
        .split_whitespace()
        .filter(|palabra| es_significativa(palabra))
        .collect()
}

/// Una palabra aporta significado si tiene al menos tres letras y no es vacía.
/// El texto ya está normalizado, así que basta con contar bytes.
fn es_significativa(palabra: &str) -> bool {
    palabra.len() >= 3 && !es_palabra_vacia(palabra)
}

/// Comprueba la lista de palabras vacías sin recorrer un arreglo en cada llamada.
fn es_palabra_vacia(palabra: &str) -> bool {
    matches!(
        palabra,
        "de" | "del"
            | "la"
            | "el"
            | "con"
            | "para"
            | "por"
            | "los"
            | "las"
            | "una"
            | "uno"
            | "que"
            | "en"
            | "y"
            | "o"
            | "al"
            | "un"
            | "mi"
            | "mis"
            | "tu"
            | "tus"
            | "su"
            | "sus"
            | "lo"
            | "se"
            | "sin"
            | "sobre"
            | "tras"
            | "como"
            | "mas"
            | "muy"
            | "ya"
            | "es"
            | "son"
            | "fue"
            | "ser"
            | "esta"
            | "este"
            | "esto"
            | "estos"
            | "estas"
    )
}

/// Acumula los usos de una categoría y recuerda la nota del uso más reciente.
/// Las notas se toman prestadas del historial para no copiar cadenas en el bucle.
#[derive(Debug, Default)]
struct Acumulado<'a> {
    usos: usize,
    ultimo_orden: Option<usize>,
    nota_mas_reciente: &'a str,
}

impl<'a> Acumulado<'a> {
    fn sumar(&mut self, orden: usize, nota: &'a str) {
        self.usos += 1;
        let reemplazar = match self.ultimo_orden {
            None => true,
            Some(ultimo) => orden > ultimo || (orden == ultimo && nota < self.nota_mas_reciente),
        };
        if reemplazar {
            self.ultimo_orden = Some(orden);
            self.nota_mas_reciente = nota;
        }
    }
}

/// Elige la categoría con más usos; en empate, la del uso más reciente y luego
/// la de identificador menor. Así no depende del orden del mapa.
fn elegir_mejor<'a>(mapa: &HashMap<&'a str, Acumulado<'a>>) -> Option<(&'a str, &'a str)> {
    let mut mejor: Option<(&str, &Acumulado)> = None;

    for (id, acumulado) in mapa {
        let reemplazar = match mejor {
            None => true,
            Some((id_mejor, acumulado_mejor)) => match acumulado.usos.cmp(&acumulado_mejor.usos) {
                std::cmp::Ordering::Greater => true,
                std::cmp::Ordering::Less => false,
                std::cmp::Ordering::Equal => {
                    match acumulado.ultimo_orden.cmp(&acumulado_mejor.ultimo_orden) {
                        std::cmp::Ordering::Greater => true,
                        std::cmp::Ordering::Less => false,
                        std::cmp::Ordering::Equal => *id < id_mejor,
                    }
                }
            },
        };
        if reemplazar {
            mejor = Some((*id, acumulado));
        }
    }

    mejor.map(|(id, acumulado)| (id, acumulado.nota_mas_reciente))
}

/// Identificadores de las categorías que se pueden sugerir: gasto, activas y con
/// el padre activo. Se calcula una vez por consulta para que el recorrido del
/// historial no busque la categoría en cada uso.
fn ids_elegibles<'a>(categorias: &'a [Categoria], archivadas: &HashSet<String>) -> Vec<&'a str> {
    let por_id: HashMap<&str, &Categoria> = categorias
        .iter()
        .map(|categoria| (categoria.id.as_str(), categoria))
        .collect();
    let mut elegibles = Vec::with_capacity(categorias.len());

    for categoria in categorias {
        if categoria.tipo != TipoMovimiento::Gasto || archivadas.contains(&categoria.id) {
            continue;
        }
        if let Some(id_padre) = &categoria.id_padre {
            if archivadas.contains(id_padre) {
                continue;
            }
            match por_id.get(id_padre.as_str()) {
                Some(padre) if padre.tipo == TipoMovimiento::Gasto => {}
                _ => continue,
            }
        }
        elegibles.push(categoria.id.as_str());
    }

    elegibles
}

/// Devuelve la categoría si existe, es de gasto y ni ella ni su padre están
/// archivados. Las categorías de ingreso y las archivadas nunca se sugieren.
fn es_elegible<'a>(
    id: &str,
    categorias: &'a [Categoria],
    archivadas: &HashSet<String>,
) -> Option<&'a Categoria> {
    let categoria = categorias.iter().find(|c| c.id == id)?;
    if categoria.tipo != TipoMovimiento::Gasto || archivadas.contains(&categoria.id) {
        return None;
    }

    if let Some(id_padre) = &categoria.id_padre {
        if archivadas.contains(id_padre) {
            return None;
        }
        let padre = categorias.iter().find(|c| &c.id == id_padre)?;
        if padre.tipo != TipoMovimiento::Gasto {
            return None;
        }
    }

    Some(categoria)
}

/// Arma la ruta visible de una categoría: `Alimentación › Mercado` o solo el
/// nombre si es de primer nivel.
fn ruta_categoria(categoria: &Categoria, categorias: &[Categoria]) -> String {
    match categoria
        .id_padre
        .as_ref()
        .and_then(|id_padre| categorias.iter().find(|c| &c.id == id_padre))
    {
        Some(padre) => format!("{} › {}", padre.nombre, categoria.nombre),
        None => categoria.nombre.clone(),
    }
}

/// Resuelve el destino de una palabra clave. Si la persona creó una
/// subcategoría con el nombre preferido y sigue activa, se sugiere esa;
/// si no, la categoría padre.
fn resolver_destino_diccionario<'a>(
    entrada: &PalabraClave,
    categorias: &'a [Categoria],
    archivadas: &HashSet<String>,
) -> Option<&'a Categoria> {
    let padre = es_elegible(entrada.categoria_id, categorias, archivadas)?;
    let Some(nombre_preferido) = entrada.subcategoria_preferida else {
        return Some(padre);
    };
    let nombre_preferido = normalizar_texto(nombre_preferido);

    let mut hijas: Vec<&Categoria> = categorias
        .iter()
        .filter(|c| c.id_padre.as_deref() == Some(padre.id.as_str()))
        .filter(|c| normalizar_texto(&c.nombre) == nombre_preferido)
        .filter(|c| es_elegible(&c.id, categorias, archivadas).is_some())
        .collect();
    hijas.sort_by(|a, b| a.id.cmp(&b.id));

    hijas.first().copied().or(Some(padre))
}

/// Busca la categoría sugerida para una nota.
///
/// El historial debe venir solo de gastos manuales: la capa de aplicación
/// excluye las partes de grupo y los ajustes antes de llamar aquí.
pub fn sugerir_categoria(
    nota: &str,
    historial: &[UsoDeCategoria],
    categorias: &[Categoria],
    archivadas: &HashSet<String>,
    diccionario: &[PalabraClave],
) -> Option<SugerenciaCategoria> {
    let consulta = normalizar_texto(nota);
    if consulta.is_empty() {
        return None;
    }

    let palabras_consulta: Vec<&str> = palabras_de_normalizado(&consulta);
    let elegibles = ids_elegibles(categorias, archivadas);

    // 1 y 2. Un solo recorrido del historial: cada nota se normaliza una sola vez
    // y alimenta la coincidencia exacta o la de palabras, nunca las dos. Si hay
    // alguna coincidencia exacta, la regla 1 decide y la 2 no se consulta.
    let mut exactos: HashMap<&str, Acumulado> = HashMap::new();
    let mut por_palabras: HashMap<&str, Acumulado> = HashMap::new();
    let mut normalizada = String::new();
    for uso in historial {
        let nota_anterior = uso.nota.trim();
        if nota_anterior.is_empty() || !elegibles.contains(&uso.categoria_id.as_str()) {
            continue;
        }

        normalizar_en(nota_anterior, &mut normalizada);
        if normalizada.is_empty() {
            continue;
        }

        if normalizada == consulta {
            exactos
                .entry(uso.categoria_id.as_str())
                .or_default()
                .sumar(uso.orden, nota_anterior);
        } else if !palabras_consulta.is_empty()
            && normalizada
                .split_whitespace()
                .any(|palabra| palabras_consulta.contains(&palabra))
        {
            // Cada gasto anterior cuenta una vez, aunque comparta varias palabras.
            por_palabras
                .entry(uso.categoria_id.as_str())
                .or_default()
                .sumar(uso.orden, nota_anterior);
        }
    }

    if let Some((categoria_id, nota_mas_reciente)) = elegir_mejor(&exactos) {
        let categoria = es_elegible(categoria_id, categorias, archivadas)?;
        return Some(SugerenciaCategoria {
            categoria_id: categoria.id.clone(),
            ruta: ruta_categoria(categoria, categorias),
            motivo: format!("la usaste en «{nota_mas_reciente}»"),
            origen: OrigenSugerencia::HistorialExacto,
        });
    }

    if let Some((categoria_id, nota_mas_reciente)) = elegir_mejor(&por_palabras) {
        let categoria = es_elegible(categoria_id, categorias, archivadas)?;
        return Some(SugerenciaCategoria {
            categoria_id: categoria.id.clone(),
            ruta: ruta_categoria(categoria, categorias),
            motivo: format!("la usaste en «{nota_mas_reciente}»"),
            origen: OrigenSugerencia::HistorialPalabras,
        });
    }

    // 3. Diccionario de fábrica. La palabra más larga es la más específica; si
    //    su categoría está archivada, se prueba la siguiente entrada que coincida.
    if !palabras_consulta.is_empty() {
        let mut candidatas: Vec<(usize, &PalabraClave)> = diccionario
            .iter()
            .enumerate()
            .filter(|(_, entrada)| palabras_consulta.contains(&entrada.palabra))
            .collect();
        candidatas.sort_by(|(indice_a, a), (indice_b, b)| {
            b.palabra
                .len()
                .cmp(&a.palabra.len())
                .then_with(|| indice_a.cmp(indice_b))
        });

        for (_, entrada) in candidatas {
            let Some(categoria) = resolver_destino_diccionario(entrada, categorias, archivadas)
            else {
                continue;
            };
            let ruta = ruta_categoria(categoria, categorias);
            return Some(SugerenciaCategoria {
                categoria_id: categoria.id.clone(),
                motivo: format!("«{}» es una palabra clave de {ruta}", entrada.palabra),
                ruta,
                origen: OrigenSugerencia::Diccionario,
            });
        }
    }

    // 4. Sin sugerencia: no se adivina «Otros gastos».
    None
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::categorias_de_fabrica;
    use crate::diccionario::DICCIONARIO_DE_FABRICA;
    use std::time::{Duration, Instant};

    fn hija(id: &str, nombre: &str, padre: &str) -> Categoria {
        Categoria {
            id: id.to_string(),
            nombre: nombre.to_string(),
            tipo: TipoMovimiento::Gasto,
            de_fabrica: false,
            id_padre: Some(padre.to_string()),
        }
    }

    fn categorias_con_ejemplo() -> Vec<Categoria> {
        let mut categorias = categorias_de_fabrica();
        categorias.push(hija("mercado", "Mercado", "gasto:alimentacion"));
        categorias.push(hija("restaurantes", "Restaurantes", "gasto:alimentacion"));
        categorias.push(hija("gasolina", "Gasolina", "gasto:transporte"));
        categorias
    }

    fn historial_ejemplo() -> Vec<UsoDeCategoria> {
        vec![
            UsoDeCategoria::nuevo("Mercado del sábado", "mercado", 0),
            UsoDeCategoria::nuevo("Gasolina bomba Las Mercedes", "gasolina", 1),
            UsoDeCategoria::nuevo("Pizza con amigos", "restaurantes", 2),
        ]
    }

    fn sugerir(
        nota: &str,
        historial: &[UsoDeCategoria],
        categorias: &[Categoria],
        archivadas: &HashSet<String>,
    ) -> Option<SugerenciaCategoria> {
        sugerir_categoria(
            nota,
            historial,
            categorias,
            archivadas,
            DICCIONARIO_DE_FABRICA,
        )
    }

    #[test]
    fn normaliza_mayusculas_acentos_signos_y_espacios() {
        assert_eq!(
            normalizar_texto("  MERCADO   del SÁBADO!! "),
            "mercado del sabado"
        );
        assert_eq!(normalizar_texto("mañana"), "manana");
        assert_eq!(normalizar_texto("Pizza-con_amigos"), "pizza con amigos");
        assert_eq!(normalizar_texto("!!!"), "");
    }

    #[test]
    fn palabras_significativas_quita_vacias_y_cortas() {
        assert_eq!(
            palabras_significativas("de la farmacia del niño"),
            vec!["farmacia".to_string(), "nino".to_string()]
        );
    }

    #[test]
    fn tabla_de_ejemplos_de_la_seccion_2_4() {
        let categorias = categorias_con_ejemplo();
        let historial = historial_ejemplo();
        let sin_archivadas = HashSet::new();

        let exacta = sugerir(
            "MERCADO DEL SÁBADO",
            &historial,
            &categorias,
            &sin_archivadas,
        )
        .expect("coincidencia exacta");
        assert_eq!(exacta.categoria_id, "mercado");
        assert_eq!(exacta.ruta, "Alimentación › Mercado");
        assert_eq!(exacta.origen, OrigenSugerencia::HistorialExacto);
        assert!(exacta.motivo.contains("Mercado del sábado"));

        let por_palabras =
            sugerir("mercado", &historial, &categorias, &sin_archivadas).expect("palabra en común");
        assert_eq!(por_palabras.categoria_id, "mercado");
        assert_eq!(por_palabras.origen, OrigenSugerencia::HistorialPalabras);

        let gasolina =
            sugerir("gasolina", &historial, &categorias, &sin_archivadas).expect("gasolina");
        assert_eq!(gasolina.categoria_id, "gasolina");
        assert_eq!(gasolina.ruta, "Transporte › Gasolina");

        let farmacia =
            sugerir("farmacia", &historial, &categorias, &sin_archivadas).expect("diccionario");
        assert_eq!(farmacia.categoria_id, "gasto:salud");
        assert_eq!(farmacia.ruta, "Salud");
        assert_eq!(farmacia.origen, OrigenSugerencia::Diccionario);
        assert!(farmacia.motivo.contains("farmacia"));

        assert!(sugerir("regalo para ana", &historial, &categorias, &sin_archivadas).is_none());
    }

    #[test]
    fn el_historial_gana_al_diccionario_y_lo_confirmado_alimenta_el_historial() {
        let categorias = categorias_con_ejemplo();
        let sin_archivadas = HashSet::new();
        // La persona corrigió «farmacia» y la guardó en Otros gastos.
        let historial = vec![UsoDeCategoria::nuevo("farmacia", "gasto:otros", 0)];

        let sugerencia = sugerir("farmacia", &historial, &categorias, &sin_archivadas)
            .expect("la elección confirmada gana");
        assert_eq!(sugerencia.categoria_id, "gasto:otros");
        assert_eq!(sugerencia.origen, OrigenSugerencia::HistorialExacto);
    }

    #[test]
    fn empate_gana_el_uso_mas_reciente_y_luego_el_id_menor() {
        let categorias = categorias_con_ejemplo();
        let sin_archivadas = HashSet::new();

        let reciente = vec![
            UsoDeCategoria::nuevo("cafe uno", "gasto:alimentacion", 0),
            UsoDeCategoria::nuevo("cafe dos", "gasto:entretenimiento", 1),
        ];
        assert_eq!(
            sugerir("cafe", &reciente, &categorias, &sin_archivadas)
                .expect("empate")
                .categoria_id,
            "gasto:entretenimiento"
        );

        let mismo_orden = vec![
            UsoDeCategoria::nuevo("cafe uno", "gasto:entretenimiento", 7),
            UsoDeCategoria::nuevo("cafe dos", "gasto:alimentacion", 7),
        ];
        assert_eq!(
            sugerir("cafe", &mismo_orden, &categorias, &sin_archivadas)
                .expect("empate total")
                .categoria_id,
            "gasto:alimentacion"
        );
    }

    #[test]
    fn nunca_sugiere_archivadas_ni_hijas_de_una_archivada() {
        let categorias = categorias_con_ejemplo();
        let historial = historial_ejemplo();

        let mut archivadas = HashSet::new();
        archivadas.insert("mercado".to_string());
        let sugerencia = sugerir("mercado del sábado", &historial, &categorias, &archivadas)
            .expect("cae al diccionario y usa la categoría padre");
        assert_eq!(sugerencia.categoria_id, "gasto:alimentacion");

        let mut padre_archivado = HashSet::new();
        padre_archivado.insert("gasto:alimentacion".to_string());
        assert!(
            sugerir(
                "mercado del sábado",
                &historial,
                &categorias,
                &padre_archivado
            )
            .is_none()
        );
    }

    #[test]
    fn el_diccionario_prefiere_la_subcategoria_si_existe() {
        let sin_historial: Vec<UsoDeCategoria> = Vec::new();
        let sin_archivadas = HashSet::new();

        let categorias = categorias_con_ejemplo();
        let con_hija = sugerir("gasolina", &sin_historial, &categorias, &sin_archivadas)
            .expect("subcategoría preferida");
        assert_eq!(con_hija.categoria_id, "gasolina");
        assert_eq!(con_hija.ruta, "Transporte › Gasolina");

        let sin_hija: Vec<Categoria> = categorias
            .into_iter()
            .filter(|c| c.id != "gasolina")
            .collect();
        let con_padre = sugerir("gasolina", &sin_historial, &sin_hija, &sin_archivadas)
            .expect("categoría padre");
        assert_eq!(con_padre.categoria_id, "gasto:transporte");
        assert_eq!(con_padre.ruta, "Transporte");
    }

    #[test]
    fn no_sugiere_categorias_de_ingreso() {
        let categorias = categorias_de_fabrica();
        let sin_archivadas = HashSet::new();
        for nota in ["salario", "ventas", "regalos"] {
            assert!(
                sugerir(nota, &[], &categorias, &sin_archivadas).is_none(),
                "«{nota}» no debe sugerir una categoría de ingreso"
            );
        }
    }

    #[test]
    fn es_determinista_aunque_el_historial_llegue_desordenado() {
        let categorias = categorias_con_ejemplo();
        let sin_archivadas = HashSet::new();
        let historial = vec![
            UsoDeCategoria::nuevo("Pizza con amigos", "restaurantes", 2),
            UsoDeCategoria::nuevo("Mercado del sábado", "mercado", 0),
            UsoDeCategoria::nuevo("Gasolina bomba Las Mercedes", "gasolina", 1),
        ];
        let esperado = sugerir("mercado", &historial, &categorias, &sin_archivadas);
        for _ in 0..20 {
            assert_eq!(
                sugerir("mercado", &historial, &categorias, &sin_archivadas),
                esperado
            );
        }
    }

    #[test]
    fn cincuenta_mil_usos_responden_en_menos_de_doscientos_milisegundos() {
        let categorias = categorias_de_fabrica();
        let sin_archivadas = HashSet::new();
        let mut historial = Vec::with_capacity(50_000);
        for indice in 0..50_000 {
            historial.push(UsoDeCategoria::nuevo(
                format!("compra de mercado numero {indice}"),
                "gasto:alimentacion",
                indice,
            ));
        }

        let inicio = Instant::now();
        let sugerencia = sugerir("mercado", &historial, &categorias, &sin_archivadas);
        let duracion = inicio.elapsed();

        assert_eq!(
            sugerencia
                .expect("debe encontrar el historial")
                .categoria_id,
            "gasto:alimentacion"
        );
        assert!(
            duracion < Duration::from_millis(200),
            "la sugerencia tardó {duracion:?} con 50.000 usos"
        );
    }
}
