//! Entrega 9 · T5: prueba de extremo a extremo del flujo completo de la sección 2.6 de la
//! especificación («The Budget Flow») contra SQLite real.
//!
//! Sigue los seis pasos del enunciado, en su orden, con el mismo cableado que `src/lib.rs`
//! y sin red (este crate no puede hacer HTTP: lo prohíbe `tests/arquitectura.rs`). Parte de
//! moneda base VES, tasa 1 USD = 887,00 VES del 01/11 y cuentas en VES y USD:
//!
//! 1. Subcategorías: Mercado, Restaurantes y Delivery bajo Alimentación.
//! 2. Presupuesto: 60 000,00 Bs para Alimentación con umbral del 80 %.
//! 3. Sugerencia: «mercado» → Alimentación › Mercado con su motivo, «farmacia» → Salud,
//!    «regalo para ana» → nada. Se cambia una sugerencia antes de confirmar y la próxima
//!    vez gana la elección del usuario.
//! 4. Avance y avisos: los cuatro gastos del ejemplo (2.2.4), con el aviso al cruzar el 80 %
//!    y al superar el límite, sin que ningún registro quede bloqueado.
//! 5. Tasa de su fecha: la tasa del 20/11 (900,00) no cambia el avance.
//! 6. Archivar: eliminar Delivery se rechaza; se archiva, deja de ofrecerse en el formulario
//!    y en las sugerencias, y el informe de noviembre lo sigue mostrando.
//!
//! Además (resto de la sección 2): gasto por categoría con desglose y filtro por cuenta
//! (2.3), partes de grupo en la categoría elegida para su grupo (2.1), una corrección
//! (INV-04) y, al cerrar y reabrir el libro, el mismo resultado.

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

    // Punto de partida: moneda base, tasa del 01/11 y cuentas.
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

    // 1. Subcategorías.
    let mercado = subcategoria(&mut libro.casos, "Mercado");
    let restaurantes = subcategoria(&mut libro.casos, "Restaurantes");
    let delivery = subcategoria(&mut libro.casos, "Delivery");

    // 2. Presupuesto (umbral por defecto: 80 %).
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

    // 3. Sugerencia.
    let mercado_sugerido = libro
        .casos
        .sugerir_categoria("mercado")
        .unwrap()
        .expect("«mercado» tiene sugerencia");
    assert_eq!(mercado_sugerido.categoria_id, mercado);
    assert_eq!(mercado_sugerido.ruta, "Alimentación › Mercado");
    assert!(
        !mercado_sugerido.motivo.trim().is_empty(),
        "muestra su motivo"
    );
    let farmacia = libro
        .casos
        .sugerir_categoria("farmacia")
        .unwrap()
        .expect("«farmacia» tiene sugerencia");
    assert_eq!(farmacia.categoria_id, "gasto:salud");
    assert_eq!(farmacia.origen, "diccionario");
    assert_eq!(
        libro.casos.sugerir_categoria("regalo para ana").unwrap(),
        None
    );
    // Sugerir no registra nada: el libro sigue sin movimientos.
    assert!(
        libro
            .casos
            .detalle_cuenta(&banco)
            .unwrap()
            .movimientos
            .is_empty()
    );
    // La persona cambia la sugerencia (Salud) por Mercado antes de confirmar. Es de
    // octubre para no tocar el presupuesto de noviembre del paso 4.
    libro
        .casos
        .registrar_movimiento(NuevoMovimiento {
            cuenta_id: banco.clone(),
            tipo: "gasto".into(),
            monto: "100.00".into(),
            fecha: "2026-10-31".into(),
            categoria_id: mercado.clone(),
            nota: Some("farmacia".into()),
        })
        .unwrap();
    let la_proxima = libro
        .casos
        .sugerir_categoria("Farmacia")
        .unwrap()
        .expect("ahora sale del historial");
    assert_eq!(
        la_proxima.categoria_id, mercado,
        "gana la elección sobre el diccionario"
    );
    assert_eq!(la_proxima.origen, "historial_exacto");

    // 4. Avance y avisos: los cuatro gastos del ejemplo de noviembre.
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

    // 5. Tasa de su fecha: la del 20/11 no cambia el avance (la pizza es del 10/11).
    libro
        .casos
        .registrar_tasa(NuevaTasa {
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: "900.00".into(),
            fecha: "2026-11-20".into(),
            fuente: "BCV".into(),
        })
        .unwrap();
    assert_eq!(avance_alimentacion(&libro.casos), avance);

    // 6. Archivar: eliminar Delivery se rechaza (tiene gastos); se archiva.
    assert!(
        libro.casos.eliminar_categoria(&delivery).is_err(),
        "una categoría con movimientos no se puede eliminar"
    );
    libro.casos.archivar_categoria(&delivery).unwrap();
    let en_formulario = libro
        .casos
        .listar_categorias()
        .unwrap()
        .into_iter()
        .find(|c| c.id == delivery)
        .expect("la categoría sigue en el libro");
    assert!(en_formulario.archivada, "el formulario ya no la ofrece");
    let sugerida = libro.casos.sugerir_categoria("Delivery de sushi").unwrap();
    assert!(
        sugerida.is_none_or(|s| s.categoria_id != delivery),
        "nunca se sugiere una categoría archivada"
    );
    // Archivar no altera el avance ni los saldos.
    assert_eq!(avance_alimentacion(&libro.casos), avance);

    // 2.3 Gasto por categoría de noviembre, con desglose; Delivery archivada sigue.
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
    assert!(alim.subcategorias[2].archivada);
    let solo_usd = informe(&libro.casos, Some(&efectivo));
    assert_eq!(solo_usd.total.as_deref(), Some("26610.00"));

    // 2.1 Partes de grupo: la del grupo con Alimentación elegida cuenta en el presupuesto.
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

    // INV-04: corregir el último mercado a 1 000 Bs: 61 610 − 8 000 = 53 610 → 89 %, cerca.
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
    let antes_de_cerrar = informe(&libro.casos, None);
    let archivada = antes_de_cerrar.categorias[0]
        .subcategorias
        .iter()
        .find(|s| s.id_categoria == delivery)
        .expect("Delivery tuvo gastos: sigue en el informe");
    assert!(archivada.archivada);
    let avances_antes = libro.casos.listar_avances_presupuestos("2026-11").unwrap();

    // Cerrar y reabrir: el libro se reconstruye desde los eventos y da lo mismo.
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
