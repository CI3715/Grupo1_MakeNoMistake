//! Entrega 10 (John, pasos 2 y 6): rendimiento de los informes con un libro de 50.000
//! movimientos contra SQLite real.
//!
//! El libro lo genera `herramientas/generar_libro_grande.py` (determinista, semilla 42):
//! 12 meses hasta 2026-11, cuatro cuentas en monedas distintas, subcategorías, límites,
//! tasas diarias, correcciones y partes de gastos de grupo. La prueba lo importa como una
//! copia de seguridad sin cifrar, con el mismo cableado que `src/lib.rs`, y mide los tres
//! informes de un año: gasto por categoría, evolución mensual y avance de presupuestos.
//!
//! El objetivo es que cada informe de un año responda en menos de 1 segundo. Los tiempos
//! solo son representativos compilando con optimizaciones, así que la prueba es
//! `#[ignore]` y se ejecuta con:
//!
//! ```bash
//! cargo test --release -p infraestructura --test rendimiento_informes -- --ignored --nocapture
//! ```
//!
//! o con `bash scripts/medir-informes.sh` desde la raíz. Necesita Python 3.9 o posterior
//! (se busca en `CUENTAS_CLARAS_PYTHON`, luego `python3` y luego `python`).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use aplicacion::{CasosDeUso, RelojFijo};
use infraestructura::cifrado::CifradorArgon2;
use infraestructura::db::BaseDatos;
use infraestructura::dispositivo::DispositivoOrigenSqlite;
use infraestructura::id_gen::GeneradorUuid;
use infraestructura::repositorios::RepositorioEventosSqlite;

const AHORA: &str = "2026-11-30T20:00:00Z";
const MOVIMIENTOS: usize = 50_000;
const LIMITE: Duration = Duration::from_secs(1);

struct CarpetaTemporal(PathBuf);

impl Drop for CarpetaTemporal {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn carpeta_temporal() -> CarpetaTemporal {
    let ruta = std::env::temp_dir().join(format!(
        "cuentas-claras-rendimiento-{}-{}",
        std::process::id(),
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&ruta).unwrap();
    CarpetaTemporal(ruta)
}

fn raiz_del_repositorio() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../..")
        .canonicalize()
        .expect("no se encontró la raíz del repositorio")
}

fn python() -> String {
    let candidatos: Vec<String> = std::env::var("CUENTAS_CLARAS_PYTHON")
        .into_iter()
        .chain(["python3".to_string(), "python".to_string()])
        .collect();
    for candidato in &candidatos {
        let salida = Command::new(candidato)
            .args(["-c", "import sys; assert sys.version_info >= (3, 9)"])
            .output();
        if salida.is_ok_and(|s| s.status.success()) {
            return candidato.clone();
        }
    }
    panic!(
        "Esta prueba necesita Python 3.9 o posterior (probé {candidatos:?}). \
         Instálalo o indica el intérprete en CUENTAS_CLARAS_PYTHON."
    );
}

/// Genera el libro grande con el script del repositorio y devuelve sus bytes.
fn generar_libro(carpeta: &Path) -> Vec<u8> {
    let salida = carpeta.join("libro-50000.txt");
    let estado = Command::new(python())
        .arg("-I")
        .arg(raiz_del_repositorio().join("herramientas/generar_libro_grande.py"))
        .args(["--movimientos", &MOVIMIENTOS.to_string()])
        .args(["--meses", "12", "--hasta", "2026-11", "--semilla", "42"])
        .arg("--salida")
        .arg(&salida)
        .output()
        .expect("no se pudo ejecutar el generador");
    assert!(
        estado.status.success(),
        "el generador falló: {}",
        String::from_utf8_lossy(&estado.stderr)
    );
    std::fs::read(salida).unwrap()
}

/// Abre el libro con el mismo cableado que `src/lib.rs`, salvo el reloj, que es fijo.
fn abrir(ruta: &Path) -> (CasosDeUso, BaseDatos) {
    let base = BaseDatos::persistente(ruta).expect("abrir el libro local");
    let conexion = base.conexion();
    let dispositivo =
        DispositivoOrigenSqlite::nuevo(Arc::clone(&conexion)).expect("identificar el dispositivo");
    let casos = CasosDeUso::nuevo(
        Box::new(RepositorioEventosSqlite::with_conn(conexion)),
        Box::new(RelojFijo::nuevo(AHORA)),
        Box::new(GeneradorUuid::nuevo()),
        Box::new(dispositivo),
    );
    (casos, base)
}

/// Mide `f` (la mejor de tres ejecuciones, para no medir el arranque en frío del disco)
/// y devuelve también la primera, que es la que ve la persona al abrir la pantalla.
fn medir<T>(nombre: &str, mut f: impl FnMut() -> T) -> (T, Duration) {
    let mut primera = None;
    let mut mejor = Duration::MAX;
    let mut resultado = None;
    for _ in 0..3 {
        let inicio = Instant::now();
        let r = f();
        let t = inicio.elapsed();
        primera.get_or_insert(t);
        mejor = mejor.min(t);
        resultado = Some(r);
    }
    let primera = primera.unwrap();
    println!("{nombre:<40} primera {primera:>10.1?}   mejor {mejor:>10.1?}");
    (resultado.unwrap(), primera)
}

#[test]
#[ignore = "mide tiempos: ejecútala con --release -- --ignored (scripts/medir-informes.sh)"]
fn los_informes_de_un_anio_responden_en_menos_de_un_segundo_con_50000_movimientos() {
    let carpeta = carpeta_temporal();
    let inicio = Instant::now();
    let bytes = generar_libro(&carpeta.0);
    println!(
        "{:<40} {:>10.1?}",
        "generar el libro (Python)",
        inicio.elapsed()
    );

    let ruta = carpeta.0.join("cuentas_claras.db");
    {
        let (mut casos, _base) = abrir(&ruta);
        let inicio = Instant::now();
        let informe = casos
            .importar_copia(&bytes, None, &CifradorArgon2::nuevo())
            .expect("importar el libro generado");
        println!("{:<40} {:>10.1?}", "importar la copia", inicio.elapsed());
        assert!(informe.rechazados.is_empty(), "{:?}", informe.rechazados);
    }

    // Se reabre el libro, como al iniciar la app: las proyecciones se reconstruyen.
    let inicio = Instant::now();
    let (casos, _base) = abrir(&ruta);
    println!(
        "{:<40} {:>10.1?}",
        "abrir el libro (reconstruir)",
        inicio.elapsed()
    );
    assert_eq!(casos.listar_cuentas().unwrap().cuentas.len(), 4);

    let (gasto, t_gasto) = medir("gasto por categoría (12 meses)", || {
        casos
            .informe_gasto_por_categoria("2025-12-01", "2026-11-30", None)
            .unwrap()
    });
    assert!(gasto.total.is_some(), "todas las tasas existen: hay total");
    assert!(!gasto.categorias.is_empty());

    let (_, t_cuenta) = medir("gasto por categoría (12 meses, 1 cuenta)", || {
        casos
            .informe_gasto_por_categoria("2025-12-01", "2026-11-30", Some("cta-gen-ves"))
            .unwrap()
    });

    let (evolucion, t_evolucion) = medir("evolución mensual (12 meses)", || {
        casos
            .evolucion_mensual(Some("2026-11"), None, None)
            .unwrap()
    });
    assert_eq!(evolucion.meses.len(), 12);
    assert_eq!(evolucion.desde_mes, "2025-12");
    assert!(
        evolucion
            .meses
            .iter()
            .all(|m| m.neto.is_some() && m.faltantes.is_empty()),
        "todas las tasas existen: cada mes tiene neto"
    );

    let (_, t_evolucion_cuenta) = medir("evolución mensual (12 meses, 1 cuenta)", || {
        casos
            .evolucion_mensual(Some("2026-11"), None, Some("cta-gen-eur"))
            .unwrap()
    });

    let (avances, t_avance) = medir("avance de presupuestos del mes", || {
        casos.listar_avances_presupuestos("2026-11").unwrap()
    });
    assert_eq!(avances.len(), 3, "los tres límites del libro generado");

    for (nombre, t) in [
        ("gasto por categoría", t_gasto),
        ("gasto por categoría de una cuenta", t_cuenta),
        ("evolución mensual", t_evolucion),
        ("evolución mensual de una cuenta", t_evolucion_cuenta),
        ("avance de presupuestos", t_avance),
    ] {
        if cfg!(debug_assertions) {
            println!("(sin --release los tiempos no son representativos: no se exige {LIMITE:?})");
        } else {
            assert!(t < LIMITE, "{nombre} tardó {t:?} (máximo {LIMITE:?})");
        }
    }
}
