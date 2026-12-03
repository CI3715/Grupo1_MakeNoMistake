//! Pruebas de arquitectura: verifican el diseño, no el comportamiento.
//!
//! Fallan si se rompe la regla de dependencia (RNF-13), si aparece coma
//! flotante (tipos, conversiones o literales como `1.5`) en el dominio o en la
//! aplicación (INV-03), si los comandos de
//! cuentas, movimientos y tasas tocan la red (INV-16, RNF-01), si una estructura
//! de sesión o del cliente social lleva datos financieros, si el cliente social
//! usa la red por su cuenta (INV-16, RES-02) o si el código ejecuta UPDATE o
//! DELETE sobre la tabla `eventos` (INV-04).
//!
//! Entrega 7 (sincronización y cola de envío): la red sigue permitida solo a
//! `ping.rs` y `sesion.rs`; cualquier archivo que hable con `GET /cambios` o con
//! el encabezado `Idempotency-Key` no puede tocar el libro personal ni llevar
//! estructuras con cuentas, movimientos, saldos o tasas (INV-16, RES-02); y las
//! tablas del cursor y de la cola se crean solo en `infraestructura`.
//! Corren con `cargo test --workspace`.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Dependencias externas que `dominio` y `aplicacion` no pueden usar. `keyring`
/// (almacén de secretos del sistema, Entrega 5) vive solo en el crate `app`.
const EXTERNAS: [&str; 4] = ["rusqlite", "tauri", "reqwest", "keyring"];

/// Métodos que convierten desde o hacia coma flotante sin nombrar `f32`/`f64`
/// como palabra suelta (por ejemplo `Decimal::from_f64`).
const METODOS_FLOTANTES: [&str; 6] = [
    "from_f64",
    "from_f32",
    "to_f64",
    "to_f32",
    "from_f64_retain",
    "from_f32_retain",
];

/// Nombres que delatan acceso a la red (en minúsculas). Solo los archivos de
/// `ARCHIVOS_CON_RED` pueden usarlos.
const RED_PROHIBIDA: [&str; 9] = [
    "reqwest",
    "hyper",
    "ureq",
    "http://",
    "https://",
    "std::net",
    "tokio::net",
    "tcpstream",
    "udpsocket",
];

// ---------- Utilidades ----------

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn dir_crate(nombre: &str) -> PathBuf {
    raiz().join("crates").join(nombre)
}

fn leer(ruta: &Path) -> String {
    fs::read_to_string(ruta).unwrap_or_else(|e| panic!("No se pudo leer {}: {e}", ruta.display()))
}

/// Un nombre es prohibido si coincide con una prohibida o es de su familia
fn es_prohibida(nombre: &str, prohibidas: &[&str]) -> bool {
    prohibidas
        .iter()
        .any(|p| nombre == *p || nombre.starts_with(&format!("{p}-")))
}

/// Devuelve las dependencias prohibidas que declara un Cargo.toml.
/// Solo mira las secciones de dependencias, no el resto del archivo.
fn dependencias_prohibidas(cargo_toml: &str, prohibidas: &[&str]) -> Vec<String> {
    let mut encontradas = Vec::new();
    let mut en_dependencias = false;

    for linea in cargo_toml.lines() {
        let linea = linea.trim();
        if linea.starts_with('[') {
            let cabecera = linea.trim_matches(|c| c == '[' || c == ']');
            en_dependencias = cabecera.ends_with("dependencies");
            // Forma `[dependencies.reqwest]`
            if let Some((_, nombre)) = cabecera.rsplit_once("dependencies.")
                && es_prohibida(nombre, prohibidas)
            {
                encontradas.push(nombre.to_string());
            }
            continue;
        }
        if !en_dependencias || linea.is_empty() || linea.starts_with('#') {
            continue;
        }
        let clave = linea.split('=').next().unwrap_or("").trim();
        let nombre = clave.split('.').next().unwrap_or("").trim();
        if es_prohibida(nombre, prohibidas) {
            encontradas.push(nombre.to_string());
        }
    }
    encontradas
}

/// Busca `palabra` como identificador completo (no dentro de otro nombre).
fn contiene_palabra(texto: &str, palabra: &str) -> bool {
    texto.match_indices(palabra).any(|(i, _)| {
        let antes = texto[..i].chars().next_back();
        let despues = texto[i + palabra.len()..].chars().next();
        let antes_ok = !antes.is_some_and(|c| c.is_alphabetic() || c == '_');
        let despues_ok = !despues.is_some_and(|c| c.is_alphanumeric() || c == '_');
        antes_ok && despues_ok
    })
}

fn archivos_rs(dir: &Path, acumulado: &mut Vec<PathBuf>) {
    let entradas =
        fs::read_dir(dir).unwrap_or_else(|e| panic!("No se pudo leer {}: {e}", dir.display()));
    for entrada in entradas {
        let ruta = entrada.expect("entrada de directorio inválida").path();
        if ruta.is_dir() {
            archivos_rs(&ruta, acumulado);
        } else if ruta.extension().is_some_and(|e| e == "rs") {
            acumulado.push(ruta);
        }
    }
}

/// Todos los `.rs` bajo `dir`, ordenados para que los mensajes sean estables.
fn lista_rs(dir: &Path) -> Vec<PathBuf> {
    let mut archivos = Vec::new();
    archivos_rs(dir, &mut archivos);
    archivos.sort();
    archivos
}

// ---------- Análisis del código fuente (comentarios y textos) ----------

/// Indica si la posición `i` empieza una palabra nueva (no está dentro de un identificador).
fn es_inicio_de_palabra(c: &[char], i: usize) -> bool {
    i == 0 || !(c[i - 1].is_alphanumeric() || c[i - 1] == '_')
}

/// Destino del código limpio. Mientras `omitiendo` es verdadero solo deja pasar
/// los saltos de línea, para que los números de línea no cambien.
struct Salida {
    texto: String,
    omitiendo: bool,
}

impl Salida {
    fn caracter(&mut self, c: char) {
        if !self.omitiendo || c == '\n' {
            self.texto.push(c);
        }
    }

    /// Copia un texto entre comillas: completo, o vacío si `quitar` es verdadero.
    fn trozo(&mut self, trozo: &[char], quitar: bool) {
        if self.omitiendo || quitar {
            if quitar && !self.omitiendo {
                self.texto.push_str("\"\"");
            }
            self.texto.extend(trozo.iter().filter(|c| **c == '\n'));
        } else {
            self.texto.extend(trozo.iter());
        }
    }
}

/// Quita del código Rust los comentarios de línea, los de bloque (también
/// anidados) y, si `quitar_textos` es verdadero, el contenido de las cadenas
/// (normales y crudas) y de los caracteres. Si `sin_pruebas` es verdadero, quita
/// además cada elemento marcado con `#[cfg(test)]` (el módulo de pruebas completo,
/// esté donde esté en el archivo) y deja intacto el resto. Conserva los saltos de línea.
fn limpiar_codigo(fuente: &str, quitar_textos: bool, sin_pruebas: bool) -> String {
    let c: Vec<char> = fuente.chars().collect();
    let marca: Vec<char> = "#[cfg(test)]".chars().collect();
    let mut salida = Salida {
        texto: String::with_capacity(fuente.len()),
        omitiendo: false,
    };
    let mut i = 0;
    // Llaves abiertas en el código (las de comentarios y textos no cuentan).
    let mut profundidad: i32 = 0;
    // Elemento de pruebas que se está omitiendo: (profundidad al empezar, ya abrió su llave).
    let mut omision: Option<(i32, bool)> = None;

    while i < c.len() {
        let actual = c[i];
        let siguiente = c.get(i + 1).copied();

        // Comentario de línea.
        if actual == '/' && siguiente == Some('/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
            continue;
        }

        // Comentario de bloque, con anidamiento.
        if actual == '/' && siguiente == Some('*') {
            let mut anidados = 1;
            i += 2;
            while i < c.len() && anidados > 0 {
                if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                    anidados += 1;
                    i += 2;
                } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                    anidados -= 1;
                    i += 2;
                } else {
                    if c[i] == '\n' {
                        salida.caracter('\n');
                    }
                    i += 1;
                }
            }
            continue;
        }

        // Cadena cruda: r"..." o r#"..."#.
        if actual == 'r' && es_inicio_de_palabra(&c, i) {
            let mut j = i + 1;
            let mut almohadillas = 0;
            while c.get(j) == Some(&'#') {
                almohadillas += 1;
                j += 1;
            }
            if c.get(j) == Some(&'"') {
                let mut fin = c.len();
                let mut k = j + 1;
                while k < c.len() {
                    if c[k] == '"' && (0..almohadillas).all(|h| c.get(k + 1 + h) == Some(&'#')) {
                        fin = k + 1 + almohadillas;
                        break;
                    }
                    k += 1;
                }
                salida.trozo(&c[i..fin], quitar_textos);
                i = fin;
                continue;
            }
        }

        // Cadena normal, con escapes.
        if actual == '"' {
            let mut j = i + 1;
            while j < c.len() && c[j] != '"' {
                if c[j] == '\\' {
                    j += 1;
                }
                j += 1;
            }
            let fin = (j + 1).min(c.len());
            salida.trozo(&c[i..fin], quitar_textos);
            i = fin;
            continue;
        }

        // Carácter ('x', '\n', '\'', '"') o parámetro de tiempo de vida ('a).
        if actual == '\'' {
            if siguiente == Some('\\') {
                let mut j = i + 3;
                while j < c.len() && c[j] != '\'' {
                    j += 1;
                }
                let fin = (j + 1).min(c.len());
                salida.trozo(&c[i..fin], quitar_textos);
                i = fin;
                continue;
            }
            if c.get(i + 2) == Some(&'\'') {
                salida.trozo(&c[i..i + 3], quitar_textos);
                i += 3;
                continue;
            }
        }

        // Inicio de un elemento de pruebas: se omite hasta que cierre su llave
        // (o hasta el `;` si no tiene cuerpo, como `#[cfg(test)] use ...;`).
        if sin_pruebas && omision.is_none() && c[i..].starts_with(&marca) {
            omision = Some((profundidad, false));
            salida.omitiendo = true;
            i += marca.len();
            continue;
        }

        if actual == '{' {
            profundidad += 1;
            if let Some((base, false)) = omision
                && profundidad == base + 1
            {
                omision = Some((base, true));
            }
        } else if actual == '}' {
            profundidad -= 1;
            if let Some((base, true)) = omision
                && profundidad == base
            {
                // Cierre del elemento de pruebas: tampoco se copia.
                omision = None;
                salida.omitiendo = false;
                i += 1;
                continue;
            }
        } else if actual == ';'
            && let Some((base, false)) = omision
            && profundidad == base
        {
            omision = None;
            salida.omitiendo = false;
            i += 1;
            continue;
        }

        salida.caracter(actual);
        i += 1;
    }
    salida.texto
}

/// Literales de coma flotante (`1.5`, `2e10`, `1_000.25`) con su número de línea.
/// Los que van dentro de `dec!(...)` no cuentan: son `Decimal` exactos, no `f64`.
/// Hay que pasarle código ya limpio (sin comentarios ni textos).
fn literales_flotantes(codigo: &str) -> Vec<(usize, String)> {
    let c: Vec<char> = codigo.chars().collect();
    let mut halladas = Vec::new();
    let mut linea = 1;
    let mut dentro_de_dec: Option<i32> = None; // paréntesis abiertos dentro de dec!(
    let mut i = 0;

    while i < c.len() {
        if c[i] == '\n' {
            linea += 1;
        }

        if dentro_de_dec.is_none()
            && c[i..].starts_with(&['d', 'e', 'c', '!', '('])
            && es_inicio_de_palabra(&c, i)
        {
            dentro_de_dec = Some(1);
            i += 5;
            continue;
        }
        if let Some(abiertos) = dentro_de_dec {
            match c[i] {
                '(' => dentro_de_dec = Some(abiertos + 1),
                ')' => {
                    dentro_de_dec = if abiertos == 1 {
                        None
                    } else {
                        Some(abiertos - 1)
                    }
                }
                _ => {}
            }
            i += 1;
            continue;
        }

        // Un número empieza donde no continúa un nombre ni un campo (`a.0.1`).
        let empieza_numero = c[i].is_ascii_digit()
            && (i == 0 || !(c[i - 1].is_alphanumeric() || c[i - 1] == '_' || c[i - 1] == '.'));
        if empieza_numero {
            let mut j = i;
            while j < c.len() && (c[j].is_ascii_digit() || c[j] == '_') {
                j += 1;
            }
            let con_punto =
                c.get(j) == Some(&'.') && c.get(j + 1).is_some_and(char::is_ascii_digit);
            let con_exponente = matches!(c.get(j), Some('e' | 'E'))
                && (c.get(j + 1).is_some_and(char::is_ascii_digit)
                    || (matches!(c.get(j + 1), Some('+' | '-'))
                        && c.get(j + 2).is_some_and(char::is_ascii_digit)));
            if con_punto || con_exponente {
                let mut fin = j + 1;
                while fin < c.len() && (c[fin].is_ascii_digit() || c[fin] == '_') {
                    fin += 1;
                }
                halladas.push((linea, c[i..fin].iter().collect()));
                i = fin;
                continue;
            }
            i = j;
            continue;
        }
        i += 1;
    }
    halladas
}

/// Si la línea usa coma flotante, devuelve qué la delata.
fn flotante_en(codigo: &str) -> Option<String> {
    for tipo in ["f32", "f64"] {
        if contiene_palabra(codigo, tipo) {
            return Some(tipo.to_string());
        }
    }
    METODOS_FLOTANTES
        .iter()
        .find(|m| codigo.contains(**m))
        .map(|m| (*m).to_string())
}

/// Nombres de acceso a la red que aparecen en `codigo` (ya sin comentarios).
fn red_en(codigo: &str) -> Vec<&'static str> {
    let minusculas = codigo.to_lowercase();
    RED_PROHIBIDA
        .iter()
        .copied()
        .filter(|nombre| minusculas.contains(nombre))
        .collect()
}

/// Sentencias SQL que modifican o destruyen la tabla `eventos`: UPDATE, DELETE,
/// REPLACE, DROP, ALTER o TRUNCATE sobre ella. Los triggers que las bloquean
/// (`BEFORE UPDATE ON eventos`) no cuentan.
fn sentencias_prohibidas_sobre_eventos(codigo: &str) -> Vec<String> {
    let normalizado = codigo
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_uppercase();
    let mut halladas = Vec::new();

    for palabra in ["UPDATE", "DELETE", "REPLACE", "DROP", "ALTER", "TRUNCATE"] {
        for (i, _) in normalizado.match_indices(palabra) {
            let antes = normalizado[..i].chars().next_back();
            let despues = normalizado[i + palabra.len()..].chars().next();
            let pegada_a_otro_nombre = antes.is_some_and(|c| c.is_alphanumeric() || c == '_')
                || despues.is_some_and(|c| c.is_alphanumeric() || c == '_');
            if pegada_a_otro_nombre {
                continue;
            }

            // Ventana: lo que sigue a la palabra hasta el fin de la sentencia.
            let mut ventana = &normalizado[i + palabra.len()..];
            for corte in [";", " SET ", " WHERE ", " BEGIN ", " VALUES ", " SELECT "] {
                if let Some(p) = ventana.find(corte) {
                    ventana = &ventana[..p];
                }
            }
            let limite = ventana
                .char_indices()
                .nth(80)
                .map_or(ventana.len(), |(p, _)| p);
            let ventana = &ventana[..limite];

            // `BEFORE UPDATE ON eventos`: es el trigger que protege la tabla.
            if ventana.trim_start().starts_with("ON ") {
                continue;
            }
            let nombra_eventos = ventana
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .any(|token| token == "EVENTOS");
            if nombra_eventos {
                halladas.push(format!("{palabra}{}", ventana.trim_end()));
            }
        }
    }
    halladas
}

/// Dependencias DIRECTAS: lee el Cargo.toml del crate.
fn comprobar_dependencias(nombre: &str, prohibidas: &[&str]) {
    let toml = leer(&dir_crate(nombre).join("Cargo.toml"));
    let halladas = dependencias_prohibidas(&toml, prohibidas);
    assert!(
        halladas.is_empty(),
        "El crate `{nombre}` no puede depender de: {}. Revisa su Cargo.toml (RNF-13).",
        halladas.join(", ")
    );
}

/// Nombres de todas las dependencias (directas y transitivas) de un crate,
/// obtenidas con `cargo tree`.
fn dependencias_transitivas(crate_nombre: &str) -> BTreeSet<String> {
    let salida = Command::new(env!("CARGO"))
        .args([
            "tree",
            "-p",
            crate_nombre,
            "-e",
            "normal,build",
            "--target",
            "all",
            "--prefix",
            "none",
            "--format",
            "{p}",
        ])
        .current_dir(raiz())
        .output()
        .expect("No se pudo ejecutar cargo tree");
    assert!(
        salida.status.success(),
        "cargo tree falló: {}",
        String::from_utf8_lossy(&salida.stderr)
    );
    String::from_utf8_lossy(&salida.stdout)
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_string)
        .collect()
}

/// Dependencias TRANSITIVAS: recorre todo el árbol del crate.
fn comprobar_transitivas(nombre: &str, prohibidas: &[&str]) {
    let halladas: Vec<String> = dependencias_transitivas(nombre)
        .into_iter()
        .filter(|d| es_prohibida(d, prohibidas))
        .collect();
    assert!(
        halladas.is_empty(),
        "El crate `{nombre}` arrastra dependencias prohibidas: {}. Revisa con `cargo tree -p {nombre}` (RNF-13).",
        halladas.join(", ")
    );
}

// ---------- Regla de dependencia: declaradas en el Cargo.toml ----------

#[test]
fn dominio_no_depende_de_infraestructura_externa() {
    let mut prohibidas = EXTERNAS.to_vec();
    prohibidas.extend(["aplicacion", "infraestructura"]);
    comprobar_dependencias("dominio", &prohibidas);
}

#[test]
fn aplicacion_no_depende_de_infraestructura_externa() {
    let mut prohibidas = EXTERNAS.to_vec();
    prohibidas.push("infraestructura");
    comprobar_dependencias("aplicacion", &prohibidas);
}

#[test]
fn infraestructura_no_depende_de_reqwest() {
    comprobar_dependencias("infraestructura", &["reqwest"]);
}

// ---------- Regla de dependencia: todo el árbol (transitivas) ----------

#[test]
fn dominio_no_arrastra_dependencias_externas() {
    let mut prohibidas = EXTERNAS.to_vec();
    prohibidas.extend(["aplicacion", "infraestructura"]);
    comprobar_transitivas("dominio", &prohibidas);
}

#[test]
fn aplicacion_no_arrastra_dependencias_externas() {
    let mut prohibidas = EXTERNAS.to_vec();
    prohibidas.push("infraestructura");
    comprobar_transitivas("aplicacion", &prohibidas);
}

#[test]
fn infraestructura_no_arrastra_reqwest() {
    comprobar_transitivas("infraestructura", &["reqwest"]);
}

// ---------- INV-03: sin coma flotante en dominio ni en aplicación (D-05) ----------

/// Falla si algún archivo de `src` del crate usa coma flotante: tipos `f32`/`f64`,
/// conversiones y literales como `1.5`. Ignora comentarios y textos, permite
/// `dec!(...)` y conserva los números de línea.
fn comprobar_sin_flotantes(nombre: &str) {
    let mut infracciones = Vec::new();
    for ruta in lista_rs(&dir_crate(nombre).join("src")) {
        let limpio = limpiar_codigo(&leer(&ruta), true, false);
        for (n, linea) in limpio.lines().enumerate() {
            if let Some(causa) = flotante_en(linea) {
                infracciones.push(format!("{}:{}: usa {causa}", ruta.display(), n + 1));
            }
        }
        for (linea, literal) in literales_flotantes(&limpio) {
            infracciones.push(format!(
                "{}:{linea}: literal decimal `{literal}` (usa `dec!` o Decimal::new)",
                ruta.display()
            ));
        }
    }
    assert!(
        infracciones.is_empty(),
        "El crate `{nombre}` no puede usar coma flotante (INV-03):\n{}",
        infracciones.join("\n")
    );
}

#[test]
fn dominio_no_usa_coma_flotante() {
    comprobar_sin_flotantes("dominio");
}

#[test]
fn aplicacion_no_usa_coma_flotante() {
    comprobar_sin_flotantes("aplicacion");
}

// ---------- INV-16 / RNF-01: sin red en cuentas, movimientos y DTO (D-06) ----------

/// Archivos de `src/` que pueden hablar con el servidor: el ping (Entrega 1) y la
/// sesión (Entrega 5). Cualquier otro archivo de `src/` tiene la red prohibida.
/// Los archivos del cliente social (Entrega 6) no están aquí a propósito: llaman
/// al servidor a través de `sesion.rs` (ver `el_cliente_social_usa_la_red_solo_
/// a_traves_de_sesion`).
///
/// Entrega 7: los archivos de sincronización y de la cola de envío tampoco están
/// aquí a propósito. Llaman al servidor por el adaptador de `sesion.rs`, igual que
/// el cliente social, y el módulo que elige el libro de cada usuario no tiene red.
/// Si se necesitara un adaptador HTTP nuevo, se añade aquí solo ese archivo, con
/// la aprobación de todo el equipo.
const ARCHIVOS_CON_RED: [&str; 2] = ["ping.rs", "sesion.rs"];

/// Archivos que deben existir y no pueden usar la red: el libro personal.
const ARCHIVOS_SIN_RED: [&str; 7] = [
    "cuentas.rs",
    "movimientos.rs",
    "tasas.rs",
    "dto.rs",
    // Entrega 8: copia de seguridad y sincronización del libro. Nada del libro personal
    // viaja al servidor de Cuentas Claras (RNF-01, INV-16).
    "respaldo.rs",
    // Entrega 9: informes (avance de presupuestos, gasto por categoría) y la categoría de
    // cada grupo. Se calculan y se guardan solo en el dispositivo (RNF-03, INV-16).
    "informes.rs",
    "categoria_grupo.rs",
];

#[test]
fn comandos_y_dto_no_usan_la_red() {
    let src = raiz().join("src");
    // `ping.rs` es obligatorio; `sesion.rs` puede no existir todavía.
    assert!(
        src.join("ping.rs").exists(),
        "ping.rs ya no existe: actualiza esta prueba"
    );

    let archivos: Vec<PathBuf> = lista_rs(&src)
        .into_iter()
        .filter(|r| {
            !r.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| ARCHIVOS_CON_RED.contains(&n))
        })
        .collect();

    // Que la prueba no pase en vacío si alguien renombra los archivos.
    for esperado in ARCHIVOS_SIN_RED {
        assert!(
            archivos.iter().any(|r| r.ends_with(esperado)),
            "No se encontró {esperado} en src/: actualiza esta prueba"
        );
    }

    let mut infracciones = Vec::new();
    for ruta in archivos {
        // Los textos se conservan: una URL entre comillas también es red.
        let limpio = limpiar_codigo(&leer(&ruta), false, false);
        for nombre in red_en(&limpio) {
            infracciones.push(format!("{}: menciona `{nombre}`", ruta.display()));
        }
    }
    assert!(
        infracciones.is_empty(),
        "Solo {ARCHIVOS_CON_RED:?} pueden usar la red (INV-16, RNF-01):\n{}",
        infracciones.join("\n")
    );
}

// ---------- INV-16 / RES-02: lo que viaja al servidor no lleva datos financieros ----------

/// Raíces de palabras que delatan datos financieros. Ninguna estructura de sesión
/// puede tener un campo, un tipo o un nombre serializado que las mencione.
const DATOS_FINANCIEROS: &[&str] = &[
    "cuenta",
    "movimiento",
    "saldo",
    "tasa",
    "categoria",
    "categoría",
    "patrimonio",
    "moneda",
];

/// Partes del nombre que identifican una estructura de sesión dentro de `dto.rs`.
const NOMBRES_DE_SESION: [&str; 5] = ["usuario", "sesion", "perfil", "credencial", "token"];

fn empieza_con_palabra(c: &[char], i: usize, palabra: &str) -> bool {
    let p: Vec<char> = palabra.chars().collect();
    c[i..].starts_with(&p)
        && es_inicio_de_palabra(c, i)
        && !c
            .get(i + p.len())
            .is_some_and(|x| x.is_alphanumeric() || *x == '_')
}

/// Estructuras y enumeraciones de un código: (nombre, contenido con sus llaves o
/// paréntesis). Hay que pasarle código ya sin comentarios. Ignora `struct Vacia;`.
fn definiciones_de_datos(codigo: &str) -> Vec<(String, String)> {
    let c: Vec<char> = codigo.chars().collect();
    let mut halladas = Vec::new();
    let mut i = 0;

    while i < c.len() {
        let largo = if empieza_con_palabra(&c, i, "struct") {
            6
        } else if empieza_con_palabra(&c, i, "enum") {
            4
        } else {
            i += 1;
            continue;
        };

        // Nombre de la definición.
        let mut j = i + largo;
        while c.get(j).is_some_and(|x| x.is_whitespace()) {
            j += 1;
        }
        let inicio_nombre = j;
        while c.get(j).is_some_and(|x| x.is_alphanumeric() || *x == '_') {
            j += 1;
        }
        let nombre: String = c[inicio_nombre..j].iter().collect();

        // Hasta donde abre su contenido: `{`, `(` o `;` (sin contenido).
        while j < c.len() && !matches!(c[j], '{' | '(' | ';') {
            j += 1;
        }
        let (abre, cierra) = match c.get(j) {
            Some('{') => ('{', '}'),
            Some('(') => ('(', ')'),
            _ => {
                i = (j + 1).max(i + largo);
                continue;
            }
        };

        // Contenido, con llaves o paréntesis balanceados.
        let mut profundidad = 0;
        let mut k = j;
        while k < c.len() {
            if c[k] == abre {
                profundidad += 1;
            } else if c[k] == cierra {
                profundidad -= 1;
                if profundidad == 0 {
                    break;
                }
            }
            k += 1;
        }
        let fin = k.min(c.len());
        halladas.push((nombre, c[j..fin].iter().collect()));
        i = fin.max(i + largo);
    }
    halladas
}

/// Raíces financieras que aparecen en `texto`.
fn nombres_financieros(texto: &str) -> Vec<&'static str> {
    let minusculas = texto.to_lowercase();
    DATOS_FINANCIEROS
        .iter()
        .copied()
        .filter(|palabra| minusculas.contains(palabra))
        .collect()
}

fn es_nombre_de_sesion(nombre: &str) -> bool {
    let minusculas = nombre.to_lowercase();
    NOMBRES_DE_SESION.iter().any(|p| minusculas.contains(p))
}

/// Código de un archivo de `src/` sin comentarios y sin su módulo de pruebas;
/// `None` si el archivo no existe todavía.
fn codigo_de_produccion(nombre: &str, quitar_textos: bool) -> Option<String> {
    let ruta = raiz().join("src").join(nombre);
    ruta.exists()
        .then(|| limpiar_codigo(&leer(&ruta), quitar_textos, true))
}

#[test]
fn las_estructuras_de_sesion_no_llevan_datos_financieros() {
    let mut infracciones = Vec::new();
    let mut revisadas = 0;

    // `sesion.rs`: todas sus estructuras. `dto.rs`: solo las que parecen de sesión.
    // Los textos se conservan para ver nombres serializados (`rename = "..."`).
    for (archivo, solo_de_sesion) in [("sesion.rs", false), ("dto.rs", true)] {
        let Some(codigo) = codigo_de_produccion(archivo, false) else {
            continue;
        };
        for (nombre, contenido) in definiciones_de_datos(&codigo) {
            if solo_de_sesion && !es_nombre_de_sesion(&nombre) {
                continue;
            }
            revisadas += 1;
            for palabra in nombres_financieros(&format!("{nombre} {contenido}")) {
                infracciones.push(format!(
                    "{archivo}: `{nombre}` menciona `{palabra}` y viaja al servidor"
                ));
            }
        }
    }

    // Una vez que existe `sesion.rs`, debe tener estructuras que revisar.
    if codigo_de_produccion("sesion.rs", true).is_some() {
        assert!(revisadas > 0, "sesion.rs no define ninguna estructura");
    }
    assert!(
        infracciones.is_empty(),
        "Ningún dato financiero puede viajar al servidor (INV-16, RES-02):\n{}",
        infracciones.join("\n")
    );
}

#[test]
fn sesion_no_toca_el_libro_personal() {
    let Some(codigo) = codigo_de_produccion("sesion.rs", true) else {
        return;
    };
    let prohibidas = [
        "dominio",
        "aplicacion",
        "infraestructura",
        "CasosDeUso",
        "EstadoCasosDeUso",
    ];
    let halladas: Vec<&str> = prohibidas
        .iter()
        .copied()
        .filter(|p| contiene_palabra(&codigo, p))
        .collect();
    assert!(
        halladas.is_empty(),
        "sesion.rs no puede usar el libro personal: menciona {} (INV-16, RES-02)",
        halladas.join(", ")
    );
}

// ---------- INV-16 / RES-02: el cliente social (Entrega 6) ----------

/// Archivos del cliente social que hablan con el servidor de amistades, grupos y
/// gastos. No usan la red por su cuenta: todo pasa por el adaptador de `sesion.rs`.
const ARCHIVOS_DEL_CLIENTE_SOCIAL: [&str; 2] = ["social_cliente.rs", "social_real.rs"];

/// Archivos con estructuras que viajan al servidor o vienen de él.
const ARCHIVOS_CON_DATOS_SOCIALES: [&str; 3] =
    ["dto_social.rs", "social_cliente.rs", "social_real.rs"];

/// Raíces financieras que aparecen en una definición de datos del cliente social.
/// La moneda solo se permite en las estructuras de grupo: el grupo lleva su moneda
/// (código ISO), que no es la de ninguna cuenta del libro personal.
fn financieros_no_permitidos(nombre: &str, contenido: &str) -> Vec<&'static str> {
    let es_de_grupo = nombre.to_lowercase().contains("grupo");
    nombres_financieros(&format!("{nombre} {contenido}"))
        .into_iter()
        .filter(|palabra| !(es_de_grupo && *palabra == "moneda"))
        .collect()
}

#[test]
fn las_estructuras_del_cliente_social_no_llevan_datos_financieros() {
    let mut infracciones = Vec::new();
    for archivo in ARCHIVOS_CON_DATOS_SOCIALES {
        let Some(codigo) = codigo_de_produccion(archivo, false) else {
            panic!("No se encontró {archivo} en src/: actualiza esta prueba");
        };
        let definiciones = definiciones_de_datos(&codigo);
        assert!(!definiciones.is_empty(), "{archivo} no define estructuras");
        for (nombre, contenido) in definiciones {
            for palabra in financieros_no_permitidos(&nombre, &contenido) {
                infracciones.push(format!(
                    "{archivo}: `{nombre}` menciona `{palabra}` y viaja al servidor"
                ));
            }
        }
    }
    assert!(
        infracciones.is_empty(),
        "Ningún dato financiero puede viajar al servidor (INV-16, RES-02):\n{}",
        infracciones.join("\n")
    );
}

#[test]
fn el_cliente_social_usa_la_red_solo_a_traves_de_sesion() {
    let prohibidas = [
        "dominio",
        "aplicacion",
        "infraestructura",
        "CasosDeUso",
        "EstadoCasosDeUso",
    ];
    for archivo in ARCHIVOS_DEL_CLIENTE_SOCIAL {
        let ruta = raiz().join("src").join(archivo);
        assert!(
            ruta.exists(),
            "No se encontró {archivo}: actualiza esta prueba"
        );

        // Sin red propia. Los textos se conservan: una URL entre comillas también es red.
        let red = red_en(&limpiar_codigo(&leer(&ruta), false, false));
        assert!(
            red.is_empty(),
            "{archivo} usa la red por su cuenta: menciona {} (INV-16, RNF-01)",
            red.join(", ")
        );

        // Sin libro personal: solo amistades, grupos y gastos compartidos.
        let codigo = limpiar_codigo(&leer(&ruta), true, true);
        let halladas: Vec<&str> = prohibidas
            .iter()
            .copied()
            .filter(|p| contiene_palabra(&codigo, p))
            .collect();
        assert!(
            halladas.is_empty(),
            "{archivo} no puede usar el libro personal: menciona {} (INV-16, RES-02)",
            halladas.join(", ")
        );
    }

    // La red llega al servidor por el adaptador de `sesion.rs`, no por otro camino.
    let cliente = codigo_de_produccion("social_cliente.rs", true).unwrap_or_default();
    assert!(
        cliente.contains("crate::sesion"),
        "social_cliente.rs debe llamar al servidor a través de sesion.rs (INV-16, RNF-01)"
    );
}

// ---------- INV-16 / RES-02: sincronización y cola de envío (Entrega 7) ----------

/// Indica si un código habla con lo que añade la Entrega 7 al servidor: `GET
/// /cambios` o el encabezado `Idempotency-Key` del registro de gastos. Se busca por
/// contenido y no por nombre de archivo, así la prueba no depende de cómo se
/// llamen los archivos nuevos. Hay que pasarle código ya sin comentarios y con los
/// textos (la ruta y el encabezado van entre comillas).
fn habla_con_cambios(codigo: &str) -> bool {
    let minusculas = codigo.to_lowercase();
    minusculas.contains("/cambios") || minusculas.contains("idempotency-key")
}

/// Indica si un código crea o altera tablas SQL. Hay que pasarle código ya sin
/// comentarios y con los textos (el SQL vive dentro de cadenas).
fn define_tablas(codigo: &str) -> bool {
    let normalizado = codigo
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_uppercase();
    normalizado.contains("CREATE TABLE") || normalizado.contains("ALTER TABLE")
}

/// La red solo la usan `ping.rs` y `sesion.rs`. Esta prueba deja por escrito la
/// decisión de la Entrega 7: los archivos de sincronización y de la cola no se
/// añaden a la lista.
#[test]
fn solo_ping_y_sesion_pueden_usar_la_red() {
    assert_eq!(
        ARCHIVOS_CON_RED.to_vec(),
        vec!["ping.rs", "sesion.rs"],
        "ARCHIVOS_CON_RED cambió: los archivos de sincronización y de la cola deben \
         llamar al servidor por el adaptador de sesion.rs (INV-16, RNF-01)"
    );
}

/// Todo archivo de `src/` que hable con `GET /cambios` o con `Idempotency-Key`
/// (el cliente de sincronización y el de la cola) viaja al servidor: no puede usar
/// el libro personal ni definir estructuras con cuentas, movimientos, saldos o
/// tasas. La moneda solo se permite en estructuras con «grupo» en el nombre (por
/// ejemplo `EventoGastoDeGrupo`), como en el cliente social. Si el archivo que
/// habla con `/cambios` también aplica movimientos al libro, la prueba falla: hay
/// que separar el cliente (red, sin libro) del comando que aplica al libro (sin red).
#[test]
fn los_archivos_que_hablan_con_cambios_no_llevan_libro_ni_datos_financieros() {
    const LIBRO: [&str; 5] = [
        "dominio",
        "aplicacion",
        "infraestructura",
        "CasosDeUso",
        "EstadoCasosDeUso",
    ];
    let mut infracciones = Vec::new();
    for ruta in lista_rs(&raiz().join("src")) {
        let nombre = ruta
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        // `sesion.rs` y `ping.rs` ya tienen sus propias pruebas; `pruebas.rs` es
        // un módulo de pruebas completo.
        if ARCHIVOS_CON_RED.contains(&nombre.as_str()) || nombre == "pruebas.rs" {
            continue;
        }
        let con_textos = limpiar_codigo(&leer(&ruta), false, true);
        if !habla_con_cambios(&con_textos) {
            continue;
        }

        let sin_textos = limpiar_codigo(&leer(&ruta), true, true);
        for prohibida in LIBRO {
            if contiene_palabra(&sin_textos, prohibida) {
                infracciones.push(format!(
                    "{nombre}: habla con /cambios o con Idempotency-Key y menciona `{prohibida}` (libro personal)"
                ));
            }
        }
        for (definicion, contenido) in definiciones_de_datos(&con_textos) {
            for palabra in financieros_no_permitidos(&definicion, &contenido) {
                infracciones.push(format!(
                    "{nombre}: `{definicion}` menciona `{palabra}` y viaja al servidor"
                ));
            }
        }
    }
    assert!(
        infracciones.is_empty(),
        "El cliente de sincronización y la cola no pueden tocar el libro ni llevar datos financieros (INV-16, RES-02):\n{}",
        infracciones.join("\n")
    );
}

/// El cursor, la cola de envío, la cuenta elegida y las partes pendientes viven en
/// `infraestructura`. Ni el dominio, ni la aplicación, ni los comandos de `src/`
/// crean tablas: lo hacen solo los repositorios.
#[test]
fn las_tablas_de_sincronizacion_viven_solo_en_infraestructura() {
    let carpetas = [
        dir_crate("dominio").join("src"),
        dir_crate("aplicacion").join("src"),
        raiz().join("src"),
    ];
    let mut infracciones = Vec::new();
    let mut revisados = 0;
    for carpeta in carpetas {
        for ruta in lista_rs(&carpeta) {
            revisados += 1;
            // Los textos se conservan (el SQL vive dentro de cadenas) y se omiten
            // los bloques `#[cfg(test)]`.
            if define_tablas(&limpiar_codigo(&leer(&ruta), false, true)) {
                infracciones.push(ruta.display().to_string());
            }
        }
    }
    assert!(revisados > 0, "No se revisó ningún archivo");
    assert!(
        infracciones.is_empty(),
        "Las tablas se crean solo en infraestructura (cursor, cola, pendientes):\n{}",
        infracciones.join("\n")
    );
}

// ---------- INV-04: sin UPDATE ni DELETE sobre la tabla eventos (M-04) ----------

#[test]
fn el_codigo_no_modifica_ni_borra_eventos() {
    let carpetas = [
        dir_crate("dominio").join("src"),
        dir_crate("aplicacion").join("src"),
        dir_crate("infraestructura").join("src"),
        raiz().join("src"),
    ];

    let mut infracciones = Vec::new();
    let mut revisados = 0;
    for carpeta in carpetas {
        for ruta in lista_rs(&carpeta) {
            // Los textos se conservan (el SQL vive dentro de cadenas) y se omiten
            // los bloques `#[cfg(test)]`, que sí pueden probar los triggers.
            let limpio = limpiar_codigo(&leer(&ruta), false, true);
            revisados += 1;
            for sentencia in sentencias_prohibidas_sobre_eventos(&limpio) {
                infracciones.push(format!("{}: `{sentencia}`", ruta.display()));
            }
        }
    }
    assert!(revisados > 0, "No se revisó ningún archivo");
    assert!(
        infracciones.is_empty(),
        "El libro de eventos solo admite inserciones (INV-04):\n{}",
        infracciones.join("\n")
    );
}

// ---------- Pruebas de las propias pruebas ----------

#[test]
fn detecta_dependencias_prohibidas() {
    let toml = "[package]\nname = \"dominio\"\n\n[dependencies]\nrust_decimal = \"1\"\nreqwest = { version = \"0.12\" }\n\n[dev-dependencies]\ntauri-plugin-log = \"2\"\n";
    assert_eq!(
        dependencias_prohibidas(toml, &EXTERNAS),
        vec!["reqwest", "tauri-plugin-log"]
    );
}

#[test]
fn ignora_texto_fuera_de_las_dependencias() {
    let toml = "[package]\nname = \"dominio\"\ndescription = \"sin tauri ni reqwest\"\n\n[dependencies]\nrust_decimal = \"1\"\n";
    assert!(dependencias_prohibidas(toml, &EXTERNAS).is_empty());
}

#[test]
fn detecta_flotantes_como_palabra_completa() {
    assert!(contiene_palabra("let x: f64 = 1.0;", "f64"));
    assert!(contiene_palabra("let x = 1.0f64;", "f64"));
    assert!(contiene_palabra("let x: f32 = 0.0;", "f32"));
    assert!(!contiene_palabra("let inf64 = 1;", "f64"));
    assert!(!contiene_palabra("let f64_total = 1;", "f64"));
}

#[test]
fn detecta_conversiones_desde_y_hacia_flotantes() {
    assert!(flotante_en("let d = Decimal::from_f64(x);").is_some());
    assert!(flotante_en("let v = d.to_f64();").is_some());
    assert!(flotante_en("let d = Decimal::from_f32_retain(x);").is_some());
    assert!(flotante_en("let d = Decimal::new(1050, 2);").is_none());
}

#[test]
fn el_limpiador_quita_comentarios_de_linea_y_de_bloque() {
    let codigo = "let a = 1; // f64\n/* f32 /* anidado f64 */ f32 */ let b = 2;";
    let limpio = limpiar_codigo(codigo, true, false);
    assert!(flotante_en(&limpio).is_none(), "quedó: {limpio}");
    assert!(limpio.contains("let a = 1;"));
    assert!(limpio.contains("let b = 2;"));
}

#[test]
fn el_limpiador_quita_o_conserva_los_textos_segun_se_pida() {
    let codigo = "let m = \"usa f64 aqui\";";
    assert!(flotante_en(&limpiar_codigo(codigo, true, false)).is_none());
    assert!(flotante_en(&limpiar_codigo(codigo, false, false)).is_some());
}

#[test]
fn el_limpiador_entiende_las_cadenas_crudas() {
    let codigo = "let j = r#\"{\"x\":\"f64\"}\"#; let y = 1;";
    let limpio = limpiar_codigo(codigo, true, false);
    assert!(flotante_en(&limpio).is_none(), "quedó: {limpio}");
    assert!(limpio.contains("let y = 1;"));
}

#[test]
fn el_limpiador_no_confunde_caracteres_ni_tiempos_de_vida() {
    // Una comilla dentro de un carácter no abre una cadena.
    let con_comilla = "let c = '\"'; let x: f64 = 1.0;";
    assert!(flotante_en(&limpiar_codigo(con_comilla, true, false)).is_some());
    // Un tiempo de vida no abre un carácter.
    let con_vida = "fn f<'a>(x: &'a str) -> f64 { 0.0 }";
    assert!(flotante_en(&limpiar_codigo(con_vida, true, false)).is_some());
    // Un escapado dentro de una cadena no la cierra antes de tiempo.
    let con_escape = "let t = \"dijo \\\"f64\\\"\"; let u = 1;";
    let limpio = limpiar_codigo(con_escape, true, false);
    assert!(flotante_en(&limpio).is_none(), "quedó: {limpio}");
    assert!(limpio.contains("let u = 1;"));
}

#[test]
fn el_limpiador_conserva_los_numeros_de_linea() {
    let codigo = "a\n/* x\ny */\nb\n\"p\nq\"\nc";
    let limpio = limpiar_codigo(codigo, true, false);
    assert_eq!(limpio.lines().count(), codigo.lines().count());
}

#[test]
fn detecta_nombres_de_red() {
    assert_eq!(red_en("use reqwest::Client;"), vec!["reqwest"]);
    assert!(!red_en("let url = \"http://localhost:8000\";").is_empty());
    assert!(!red_en("let s = std::net::TcpStream::connect(a);").is_empty());
    assert!(red_en("let n = Cuenta::crear(id, nombre);").is_empty());
}

#[test]
fn detecta_update_y_delete_sobre_eventos() {
    for sql in [
        "conn.execute(\"UPDATE eventos SET tipo = 'x'\", [])",
        "conn.execute(\"delete from eventos where id = 1\", [])",
        "conn.execute(\"DELETE FROM main.eventos\", [])",
        "conn.execute(\"INSERT OR REPLACE INTO eventos (id) VALUES (1)\", [])",
        "conn.execute(\"DROP TABLE IF EXISTS eventos;\", [])",
        "conn.execute(\n    \"UPDATE\n       eventos\n     SET tipo = 'x'\",\n    [])",
    ] {
        assert!(
            !sentencias_prohibidas_sobre_eventos(sql).is_empty(),
            "debía detectarse: {sql}"
        );
    }
}

#[test]
fn permite_los_triggers_y_las_proyecciones() {
    for sql in [
        "CREATE TRIGGER IF NOT EXISTS eventos_no_update BEFORE UPDATE ON eventos BEGIN SELECT RAISE(ABORT, 'eventos es inmutable'); END;",
        "CREATE TRIGGER IF NOT EXISTS eventos_no_delete BEFORE DELETE ON eventos BEGIN SELECT RAISE(ABORT, 'eventos es inmutable'); END;",
        "conn.execute(\"DELETE FROM cuentas\", [])",
        "conn.execute(\"UPDATE cuentas SET saldo_actual = ?1 WHERE id = ?2\", [])",
        "conn.execute(\"INSERT INTO eventos (id, tipo) VALUES (?1, ?2)\", [])",
        "conn.query_row(\"SELECT COUNT(*) FROM eventos WHERE id = ?1\", [])",
        "let actualizado_en = evento.momento_registro;",
    ] {
        assert!(
            sentencias_prohibidas_sobre_eventos(sql).is_empty(),
            "no debía detectarse: {sql}"
        );
    }
}

#[test]
fn detecta_literales_de_coma_flotante() {
    for codigo in [
        "let x = 1.5;",
        "let x = 2e10;",
        "let x = 1_000.25;",
        "let x = 3.0f64;",
        "let x = 1e-5;",
        "foo(1.5, dec!(2.5))",
    ] {
        assert!(
            !literales_flotantes(codigo).is_empty(),
            "debía detectarse: {codigo}"
        );
    }
}

#[test]
fn no_confunde_otros_numeros_con_literales_flotantes() {
    for codigo in [
        "let t = a.0.1;",
        "let r = 0..5;",
        "let r = 1..=5;",
        "let h = 0x1e5;",
        "let n = 10;",
        "let z = 1.max(2);",
        "let d = dec!(10.50);",
        "let d = rust_decimal_macros::dec!(1250.50);",
        "let d = dec!(\n  3.5\n);",
    ] {
        assert!(
            literales_flotantes(codigo).is_empty(),
            "no debía detectarse: {codigo}"
        );
    }
}

#[test]
fn los_literales_flotantes_informan_su_linea() {
    let hallazgos = literales_flotantes("a\nb\nlet x = 1.5;");
    assert_eq!(hallazgos, vec![(3, "1.5".to_string())]);
}

#[test]
fn el_limpiador_omite_solo_el_bloque_de_pruebas() {
    let fuente = "fn a() {}\n#[cfg(test)]\nmod pruebas {\n    fn t() { let s = \"}{\"; if x { y } }\n    const Q: &str = \"DELETE FROM eventos\";\n}\nconst P: &str = \"UPDATE eventos SET x = 1\";\n";
    let limpio = limpiar_codigo(fuente, false, true);
    assert!(!limpio.contains("pruebas"), "quedó: {limpio}");
    assert!(!limpio.contains("DELETE FROM eventos"), "quedó: {limpio}");
    // Lo que viene DESPUÉS del módulo de pruebas sí se revisa.
    assert!(
        limpio.contains("UPDATE eventos SET x = 1"),
        "quedó: {limpio}"
    );
    assert!(limpio.contains("fn a() {}"));
    assert_eq!(limpio.lines().count(), fuente.lines().count());
}

#[test]
fn el_limpiador_omite_elementos_de_pruebas_sin_cuerpo_o_anidados() {
    let sin_cuerpo = limpiar_codigo("#[cfg(test)]\nuse foo::bar;\nfn real() {}\n", false, true);
    assert!(sin_cuerpo.contains("fn real"));
    assert!(!sin_cuerpo.contains("foo"));

    let anidado = limpiar_codigo(
        "fn a() {}\n#[cfg(test)]\nmod t { mod interno { fn x() {} } fn y() {} }\nfn b() {}\n",
        false,
        true,
    );
    assert!(anidado.contains("fn a") && anidado.contains("fn b"));
    assert!(!anidado.contains("interno"));
}

#[test]
fn sin_omitir_las_pruebas_se_ve_todo() {
    let fuente = "#[cfg(test)]\nmod p { const Q: &str = \"DELETE FROM eventos\"; }\n";
    assert!(limpiar_codigo(fuente, false, false).contains("DELETE FROM eventos"));
}

#[test]
fn extrae_las_estructuras_y_sus_campos() {
    let codigo = "#[derive(Debug)]\npub struct A { pub x: String, pub y: u32 }\nstruct B(String);\nenum C { Uno, Dos { z: i32 } }\nfn f(estructura: u8) {}\nstruct Vacia;\n";
    let definiciones = definiciones_de_datos(codigo);
    let nombres: Vec<&str> = definiciones.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(nombres, vec!["A", "B", "C"]);
    assert!(definiciones[0].1.contains("pub y: u32"));
    assert!(definiciones[1].1.contains("String"));
    assert!(definiciones[2].1.contains("z: i32"));
}

#[test]
fn detecta_datos_financieros_en_estructuras() {
    assert!(!nombres_financieros("pub saldo_total: String").is_empty());
    assert!(!nombres_financieros("pub items: Vec<CuentaDto>").is_empty());
    assert!(!nombres_financieros("#[serde(rename = \"Categoría\")]").is_empty());
    assert!(
        nombres_financieros(
            "pub nombre_usuario: String, pub contrasena: String, pub vence_en: String"
        )
        .is_empty()
    );
}

#[test]
fn reconoce_las_estructuras_de_sesion_por_su_nombre() {
    assert!(es_nombre_de_sesion("RegistroUsuarioDto"));
    assert!(es_nombre_de_sesion("RespuestaSesion"));
    assert!(es_nombre_de_sesion("PerfilDto"));
    assert!(!es_nombre_de_sesion("CuentaDto"));
    assert!(!es_nombre_de_sesion("MovimientoDto"));
}

#[test]
fn la_moneda_solo_se_permite_en_las_estructuras_de_grupo() {
    assert!(financieros_no_permitidos("NuevoGrupoDto", "{ pub moneda: String }").is_empty());
    assert!(!financieros_no_permitidos("MonedaDto", "{ pub x: String }").is_empty());
    assert!(!financieros_no_permitidos("GastoDto", "{ pub moneda: String }").is_empty());
    assert_eq!(
        financieros_no_permitidos("GrupoDto", "{ pub saldo: String, pub moneda: String }"),
        vec!["saldo"]
    );
}

#[test]
fn detecta_los_archivos_que_hablan_con_cambios() {
    assert!(habla_con_cambios("let ruta = \"/cambios?desde=0\";"));
    assert!(habla_con_cambios("cabecera(\"Idempotency-Key\", clave)"));
    assert!(habla_con_cambios("cabecera(\"idempotency-key\", clave)"));
    assert!(!habla_con_cambios("let ruta = \"/grupos\";"));
    assert!(!habla_con_cambios("fn cambios_locales() {}"));
}

#[test]
fn detecta_la_creacion_de_tablas() {
    assert!(define_tablas("CREATE TABLE cursor (posicion INTEGER)"));
    assert!(define_tablas("create table if not exists cola (id TEXT)"));
    assert!(define_tablas("CREATE\n    TABLE pendientes (id TEXT)"));
    assert!(define_tablas(
        "ALTER TABLE movimientos ADD COLUMN origen TEXT"
    ));
    assert!(!define_tablas("SELECT posicion FROM cursor"));
    assert!(!define_tablas("INSERT INTO cola VALUES (1)"));
}

#[test]
fn las_estructuras_de_cambios_y_de_la_cola_siguen_la_regla_de_la_moneda() {
    // El evento del servidor trae la moneda del grupo: solo vale si el nombre dice «grupo».
    assert!(
        financieros_no_permitidos(
            "EventoGastoDeGrupo",
            "{ pub monto: String, pub moneda: String, pub incluye_redondeo: bool }"
        )
        .is_empty()
    );
    assert!(!financieros_no_permitidos("EventoDeCambio", "{ pub moneda: String }").is_empty());
    // La petición de cambios solo lleva el cursor.
    assert!(financieros_no_permitidos("PeticionDeCambios", "{ pub desde: u64 }").is_empty());
    // El cuerpo de la cola no puede llevar cuentas ni saldos.
    assert!(!financieros_no_permitidos("GastoEnCola", "{ pub cuenta_id: String }").is_empty());
    assert_eq!(
        financieros_no_permitidos("GastoEnCola", "{ pub saldo: String, pub monto: String }"),
        vec!["saldo"]
    );
}

// ---------- Entrega 9 (T4): los informes y la categoría del grupo funcionan sin red ----------

/// Los comandos de informes y de la categoría del grupo no pueden depender de la sesión,
/// del cliente HTTP ni del cliente social: ni siquiera a través de `sesion.rs`, como sí
/// hacen la sincronización y la cola. Así funcionan igual con el servidor apagado, sin
/// conexión y sin haber iniciado sesión (RNF-03, INV-16), y nada de lo que calculan o
/// guardan puede viajar al servidor.
#[test]
fn informes_y_categoria_del_grupo_no_dependen_de_la_sesion_ni_del_servidor() {
    const PROHIBIDAS: [&str; 9] = [
        "sesion",
        "ClienteHttp",
        "ClienteSocial",
        "social_cliente",
        "social_real",
        "social_envio",
        "sincronizacion_cliente",
        "Almacen",
        "async",
    ];
    let mut infracciones = Vec::new();
    for nombre in ["informes.rs", "categoria_grupo.rs"] {
        let Some(codigo) = codigo_de_produccion(nombre, true) else {
            panic!("No se encontró {nombre} en src/: actualiza esta prueba");
        };
        for prohibida in PROHIBIDAS {
            if contiene_palabra(&codigo, prohibida) {
                infracciones.push(format!("{nombre}: menciona `{prohibida}`"));
            }
        }
    }
    assert!(
        infracciones.is_empty(),
        "Los informes y la categoría del grupo deben funcionar sin red ni sesión:\n{}",
        infracciones.join("\n")
    );
}

/// Criterio de aceptación de la Entrega 9: «ninguna petición sale del dispositivo con
/// nombres de compras, categorías ni presupuestos». Ninguna estructura de los archivos que
/// hablan con el servidor (sesión, ping, cliente social, sincronización con grupos y su
/// cola) puede llevar notas, categorías, límites, umbrales, presupuestos ni sugerencias.
/// Las categorías ya las vigila `DATOS_FINANCIEROS`; aquí se añaden las de la Entrega 9.
#[test]
fn nada_de_la_entrega_9_viaja_al_servidor() {
    const RAICES: [&str; 7] = [
        "nota",
        "categor",
        "limite",
        "límite",
        "umbral",
        "presupuest",
        "sugerenc",
    ];
    const ARCHIVOS_QUE_VIAJAN: [&str; 7] = [
        "ping.rs",
        "sesion.rs",
        "dto_social.rs",
        "social_cliente.rs",
        "social_real.rs",
        "social_envio.rs",
        "sincronizacion_cliente.rs",
    ];
    let mut revisados = 0;
    let mut infracciones = Vec::new();
    for nombre in ARCHIVOS_QUE_VIAJAN {
        let Some(codigo) = codigo_de_produccion(nombre, false) else {
            continue;
        };
        revisados += 1;
        for (definicion, contenido) in definiciones_de_datos(&codigo) {
            let texto = format!("{definicion} {contenido}").to_lowercase();
            for raiz in RAICES {
                if texto.contains(raiz) {
                    infracciones.push(format!("{nombre}: `{definicion}` menciona `{raiz}`"));
                }
            }
        }
    }
    assert!(
        revisados >= 5,
        "Faltan archivos del cliente: actualiza esta prueba"
    );
    assert!(
        infracciones.is_empty(),
        "Lo que viaja al servidor no puede llevar compras, categorías ni presupuestos (INV-16, RNF-02):\n{}",
        infracciones.join("\n")
    );
}
