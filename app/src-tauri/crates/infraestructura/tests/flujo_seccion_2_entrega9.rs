//! Entrega 9 · T5: prueba de extremo a extremo del flujo de la sección 2 contra SQLite real.
//!
//! Recorre lo que hace una persona, con el mismo cableado que `src/lib.rs` y sin red (este
//! crate no puede hacer HTTP: lo prohíbe `tests/arquitectura.rs`):
//!
//! 1. Moneda base VES, tasa 1 USD = 887,00 VES del 01/11, cuentas en VES y USD.
//! 2. Subcategorías Mercado, Restaurantes y Delivery bajo Alimentación.
//! 3. Límite de 60 000,00 Bs para Alimentación con umbral del 80 % (por defecto).
//! 4. Los cuatro gastos del ejemplo de noviembre (sección 2.2.4): acumulado, porcentaje,
//!    estado y aviso de cada paso (el aviso nunca bloquea el registro).
//! 5. Avance del mes y gasto por categoría (con desglose y filtro por cuenta).
//! 6. Una parte de un grupo cuya categoría elegida es Alimentación: cuenta en el
//!    presupuesto y en el informe; la de otro grupo sin elección va a «Otros gastos».
//! 7. Una corrección baja el gasto y el estado vuelve atrás; archivar una subcategoría con
//!    gastos la deja en el informe marcada como archivada.
//! 8. Al cerrar y reabrir el libro todo da lo mismo (las proyecciones se reconstruyen).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use aplicacion::casos_de_uso::NuevoLimite;
use aplicacion::{
    CasosDeUso, DatosCorregirMovimiento, NuevaCategoria, NuevaCuenta, NuevaTasa, NuevoMovimiento,
    ParteDeGrupoEntrante, RelojFijo,
};
use infraestructura::db::BaseDatos;
use infraestructura::dispositivo::DispositivoOrigenSqlite;
use infraestructura::id_gen::GeneradorUuid;
use infraestructura::repositorios::RepositorioEventosSqlite;
use infraestructura::sincronizacion::{LoteLocal, SincronizacionSqlite};

/// Un día después del último gasto del ejemplo: el límite rige desde noviembre.
const AHORA: &str = "2026-11-28T15:00:00Z";

struct ArchivoTemporal(PathBuf);

impl Drop for ArchivoTemporal {
    fn drop(&mut self) {
        for sufijo in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{sufijo}", self.0.display()));
        }
    }
}

struct Libro {
    casos: CasosDeUso,
    sync: SincronizacionSqlite,
    _base: BaseDatos,
}

/// Abre el libro con el mismo cableado que `src/lib.rs`, salvo el reloj, que es fijo.
fn abrir(ruta: &Path) -> Libro {
    let base = BaseDatos::persistente(ruta).expect("abrir el libro local");
    let conexion = base.conexion();
    let dispositivo =
        DispositivoOrigenSqlite::nuevo(Arc::clone(&conexion)).expect("identificar el dispositivo");
    let sync = SincronizacionSqlite::nuevo(Arc::clone(&conexion)).expect("tablas locales");
    let casos = CasosDeUso::nuevo(
        Box::new(RepositorioEventosSqlite::with_conn(conexion)),
        Box::new(RelojFijo::nuevo(AHORA)),
        Box::new(GeneradorUuid::nuevo()),
        Box::new(dispositivo),
    );
    Libro {
        casos,
        sync,
        _base: base,
    }
}

fn cuenta(casos: &mut CasosDeUso, nombre: &str, moneda: &str, saldo: &str) -> String {
    casos
        .crear_cuenta(NuevaCuenta {
            nombre: nombre.into(),
            tipo: "banco".into(),
            moneda: moneda.into(),
            saldo_inicial: saldo.into(),
        })
        .expect("crear la cuenta")
        .id
}

fn subcategoria(casos: &mut CasosDeUso, nombre: &str) -> String {
    casos
        .crear_categoria(NuevaCategoria {
            nombre: nombre.into(),
            tipo: "gasto".into(),
            id_padre: Some("gasto:alimentacion".into()),
        })
        .expect("crear la subcategoría")
        .id
}

/// Lo que se espera de Alimentación después de cada paso.
struct Paso<'a> {
    descripcion: &'a str,
    cuenta: &'a str,
    categoria: &'a str,
    monto: &'a str,
    fecha: &'a str,
    gastado: &'a str,
    porcentaje: u32,
    estado: &'a str,
    aviso: Option<&'a str>,
}

fn avance_alimentacion(casos: &CasosDeUso) -> aplicacion::presupuestos::AvancePresupuestoVista {
    casos
        .listar_avances_presupuestos("2026-11")
        .expect("avance del mes")
        .into_iter()
        .find(|a| a.id_categoria == "gasto:alimentacion")
        .expect("Alimentación tiene presupuesto")
}

fn informe(
    casos: &CasosDeUso,
    cuenta: Option<&str>,
) -> aplicacion::presupuestos::InformeGastoCategoriaVista {
    casos
        .informe_gasto_por_categoria("2026-11-01", "2026-11-30", cuenta)
        .expect("informe de noviembre")
}

fn parte_de_grupo(evento: &str, posicion: i64, grupo: &str, monto: &str) -> ParteDeGrupoEntrante {
    ParteDeGrupoEntrante {
        evento_servidor_id: evento.into(),
        posicion,
        grupo_id: grupo.into(),
        grupo_nombre: format!("Grupo {grupo}"),
        gasto_id: format!("gasto-{evento}"),
        concepto: "Cena".into(),
        fecha: "2026-11-25".into(),
        moneda: "VES".into(),
        monto: monto.into(),
        incluye_redondeo: false,
    }
}

/// Aplica partes como lo hace la sincronización: con la cuenta y la categoría elegidas
/// para cada grupo, todo en un lote.
fn aplicar_partes(libro: &Libro, partes: &[ParteDeGrupoEntrante]) {
    let mut lote = LoteLocal::default();
    for p in partes {
        let cuenta = libro
            .sync
            .cuenta_de_grupo(&p.grupo_id)
            .unwrap()
            .expect("cuenta del grupo");
        let categoria = libro.sync.categoria_de_grupo(&p.grupo_id).unwrap();
        if let Some(evento) = libro
            .casos
            .preparar_parte_de_grupo(p.con_cuenta_y_categoria(&cuenta, categoria.as_deref()))
            .expect("parte válida")
        {
            lote.eventos.push(evento);
        }
    }
    libro.sync.guardar_lote(&lote).expect("guardar el lote");
}

#[test]
fn flujo_completo_de_la_seccion_2_con_el_ejemplo_de_noviembre() {
    let archivo = ArchivoTemporal(
        std::env::temp_dir().join(format!("cc_e9_flujo_{}.db", uuid::Uuid::new_v4())),
    );
    let mut libro = abrir(&archivo.0);

    // 1. Moneda base, tasa y cuentas.
    libro.casos.cambiar_moneda_base("VES").unwrap();
    libro
        .casos
        .registrar_tasa(NuevaTasa {
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: "887.00".into(),
            fecha: "2026-11-01".into(),
            fuente: "BCV".into(),
        })
        .unwrap();
    let banco = cuenta(&mut libro.casos, "Banco", "VES", "200000.00");
    let efectivo = cuenta(&mut libro.casos, "Efectivo", "USD", "500.00");

    // 2. Subcategorías.
    let mercado = subcategoria(&mut libro.casos, "Mercado");
    let restaurantes = subcategoria(&mut libro.casos, "Restaurantes");
    let delivery = subcategoria(&mut libro.casos, "Delivery");

    // 3. Límite del mes (umbral por defecto: 80 %).
    let limite = libro
        .casos
        .definir_limite(NuevoLimite {
            id_categoria: "gasto:alimentacion".into(),
            monto: "60000,00".into(),
            umbral: None,
        })
        .unwrap();
    assert_eq!((limite.monto.as_str(), limite.umbral), ("60000.00", 80));
    assert_eq!(limite.desde, "2026-11");

    // 4. Los cuatro gastos del ejemplo de noviembre.
    let pasos = [
        Paso {
            descripcion: "Mercado del sábado",
            cuenta: &banco,
            categoria: &mercado,
            monto: "20000.00",
            fecha: "2026-11-03",
            gastado: "20000.00",
            porcentaje: 33,
            estado: "en_orden",
            aviso: None,
        },
        Paso {
            descripcion: "Pizza con amigos",
            cuenta: &efectivo,
            categoria: &restaurantes,
            monto: "30.00",
            fecha: "2026-11-10",
            gastado: "46610.00",
            porcentaje: 78,
            estado: "en_orden",
            aviso: None,
        },
        Paso {
            descripcion: "Delivery de sushi",
            cuenta: &banco,
            categoria: &delivery,
            monto: "5000.00",
            fecha: "2026-11-15",
            gastado: "51610.00",
            porcentaje: 86,
            estado: "cerca_del_limite",
            aviso: Some("umbral"),
        },
        Paso {
            descripcion: "Mercado",
            cuenta: &banco,
            categoria: &mercado,
            monto: "9000.00",
            fecha: "2026-11-22",
            gastado: "60610.00",
            porcentaje: 101,
            estado: "excedido",
            aviso: Some("limite"),
        },
    ];
    let mut ultimo_mercado = String::new();
    for paso in &pasos {
        let registrado = libro
            .casos
            .registrar_movimiento(NuevoMovimiento {
                cuenta_id: paso.cuenta.to_string(),
                tipo: "gasto".into(),
                monto: paso.monto.into(),
                fecha: paso.fecha.into(),
                categoria_id: paso.categoria.to_string(),
                nota: Some(paso.descripcion.into()),
            })
            .unwrap_or_else(|e| panic!("«{}» no se registró: {e:?}", paso.descripcion));
        if paso.categoria == mercado {
            ultimo_mercado = registrado.id.clone();
        }
        let tipos: Vec<&str> = registrado.avisos.iter().map(|a| a.tipo.as_str()).collect();
        assert_eq!(
            tipos,
            paso.aviso.into_iter().collect::<Vec<_>>(),
            "{}",
            paso.descripcion
        );

        let avance = avance_alimentacion(&libro.casos);
        assert_eq!(
            avance.gastado.as_deref(),
            Some(paso.gastado),
            "{}",
            paso.descripcion
        );
        assert_eq!(
            avance.porcentaje,
            Some(paso.porcentaje),
            "{}",
            paso.descripcion
        );
        assert_eq!(
            avance.estado.as_deref(),
            Some(paso.estado),
            "{}",
            paso.descripcion
        );
    }
    let avance = avance_alimentacion(&libro.casos);
    assert_eq!(avance.excedido.as_deref(), Some("610.00"));
    assert_eq!(avance.categoria_ruta, "Alimentación");

    // 5. Gasto por categoría del mes, con desglose; y solo de la cuenta en dólares.
    let inf = informe(&libro.casos, None);
    assert_eq!(inf.moneda_base, "VES");
    assert_eq!(inf.total.as_deref(), Some("60610.00"));
    let alim = &inf.categorias[0];
    assert_eq!(alim.gastado.as_deref(), Some("60610.00"));
    assert_eq!(alim.estado.as_deref(), Some("excedido"));
    let desglose: Vec<(&str, Option<&str>)> = alim
        .subcategorias
        .iter()
        .map(|s| (s.nombre.as_str(), s.gastado.as_deref()))
        .collect();
    assert_eq!(
        desglose,
        vec![
            ("Mercado", Some("29000.00")),
            ("Restaurantes", Some("26610.00")),
            ("Delivery", Some("5000.00")),
        ]
    );
    let solo_usd = informe(&libro.casos, Some(&efectivo));
    assert_eq!(solo_usd.total.as_deref(), Some("26610.00"));

    // 6. Partes de grupo: la del grupo con Alimentación elegida cuenta en el presupuesto.
    libro.sync.elegir_cuenta("viaje", &banco).unwrap();
    libro.sync.elegir_cuenta("oficina", &banco).unwrap();
    let elegida = libro
        .casos
        .validar_categoria_de_grupo("gasto:alimentacion")
        .unwrap();
    libro.sync.elegir_categoria("viaje", &elegida).unwrap();
    assert!(
        libro
            .casos
            .validar_categoria_de_grupo("ingreso:salario")
            .is_err()
    );
    aplicar_partes(
        &libro,
        &[
            parte_de_grupo("srv-1", 1, "viaje", "1000.00"),
            parte_de_grupo("srv-2", 2, "oficina", "300.00"),
        ],
    );
    // Aplicar otra vez lo mismo (sincronizar desde el cursor 0) no duplica nada.
    aplicar_partes(&libro, &[parte_de_grupo("srv-1", 1, "viaje", "1000.00")]);
    assert_eq!(
        avance_alimentacion(&libro.casos).gastado.as_deref(),
        Some("61610.00")
    );
    let inf = informe(&libro.casos, None);
    assert_eq!(inf.total.as_deref(), Some("61910.00"));
    let otros = inf
        .categorias
        .iter()
        .find(|c| c.id_categoria == "gasto:otros")
        .expect("la parte sin categoría elegida va a Otros gastos");
    assert_eq!(otros.gastado.as_deref(), Some("300.00"));

    // 7. Corregir el último mercado a 1 000 Bs: 61 610 − 8 000 = 53 610 → 89 %, cerca.
    libro
        .casos
        .corregir_movimiento(DatosCorregirMovimiento {
            movimiento_id: ultimo_mercado,
            monto_correcto: "1000.00".into(),
        })
        .unwrap();
    let avance = avance_alimentacion(&libro.casos);
    assert_eq!(avance.gastado.as_deref(), Some("53610.00"));
    assert_eq!(avance.porcentaje, Some(89));
    assert_eq!(avance.estado.as_deref(), Some("cerca_del_limite"));
    libro.casos.archivar_categoria(&delivery).unwrap();
    let antes_de_cerrar = informe(&libro.casos, None);
    let archivada = antes_de_cerrar.categorias[0]
        .subcategorias
        .iter()
        .find(|s| s.id_categoria == delivery)
        .expect("Delivery tuvo gastos: sigue en el informe");
    assert!(archivada.archivada);
    let avances_antes = libro.casos.listar_avances_presupuestos("2026-11").unwrap();

    // 8. Cerrar y reabrir: el libro se reconstruye desde los eventos y da lo mismo.
    drop(libro);
    let libro = abrir(&archivo.0);
    assert_eq!(informe(&libro.casos, None), antes_de_cerrar);
    assert_eq!(
        libro.casos.listar_avances_presupuestos("2026-11").unwrap(),
        avances_antes
    );
    assert_eq!(
        libro.sync.categoria_de_grupo("viaje").unwrap().as_deref(),
        Some("gasto:alimentacion")
    );
}
