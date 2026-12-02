//! Pruebas de las vistas formateadas del motor de presupuestos en la capa de aplicación.

use aplicacion::presupuestos::{
    avance_categoria_vista, avances_del_mes_vista, avisos_al_registrar_vista,
};
use dominio::presupuestos::{
    CambioLimitePresupuesto, ContextoPresupuesto, LimitePresupuesto, NodoCategoria,
};
use dominio::{EstadoMovimiento, Moneda, Monto, Movimiento, Tasa, TipoMovimiento};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn gasto(id: &str, cat: &str, monto: Decimal, mon: &str, fecha: &str) -> Movimiento {
    Movimiento {
        id: id.into(),
        id_cuenta: format!("cta-{mon}"),
        tipo: TipoMovimiento::Gasto,
        monto: Monto::crear(monto, Moneda::por_codigo(mon).unwrap()).expect("monto válido"),
        fecha: fecha.into(),
        id_categoria: cat.into(),
        nota: None,
        estado: EstadoMovimiento::Vigente,
    }
}

#[test]
fn vistas_formatean_ejemplo_noviembre_y_tasa_faltante_como_texto() {
    let monedas = Moneda::catalogo();
    let categorias = vec![
        NodoCategoria::raiz("gasto:alimentacion", "Alimentación"),
        NodoCategoria::subcategoria("sub:mercado", "Mercado", "gasto:alimentacion"),
        NodoCategoria::subcategoria("sub:restaurantes", "Restaurantes", "gasto:alimentacion"),
        NodoCategoria::subcategoria("sub:delivery", "Delivery", "gasto:alimentacion"),
        NodoCategoria::raiz("gasto:transporte", "Transporte"),
    ];
    let historial = vec![
        CambioLimitePresupuesto::Definido(LimitePresupuesto {
            id_categoria: "gasto:alimentacion".into(),
            monto: dec!(60000.00),
            umbral: 80,
            desde: "2026-11".into(),
        }),
        CambioLimitePresupuesto::Definido(LimitePresupuesto {
            id_categoria: "gasto:transporte".into(),
            monto: dec!(15000.00),
            umbral: 80,
            desde: "2026-11".into(),
        }),
    ];
    let tasas = vec![Tasa {
        id: "t-1".into(),
        moneda_origen: "USD".into(),
        moneda_destino: "VES".into(),
        valor: dec!(887.00),
        fecha: "2026-11-01".into(),
        fuente: "BCV".into(),
    }];

    let movs_previos = vec![
        gasto("m-1", "sub:mercado", dec!(20000.00), "VES", "2026-11-03"),
        gasto("m-2", "sub:restaurantes", dec!(30.00), "USD", "2026-11-10"),
        gasto("m-3", "sub:delivery", dec!(5000.00), "VES", "2026-11-15"),
    ];
    let gasto_excede = gasto("m-4", "sub:mercado", dec!(9000.00), "VES", "2026-11-22");

    let ctx_previo = ContextoPresupuesto {
        moneda_base: "VES",
        catalogo_monedas: &monedas,
        categorias: &categorias,
        historial_limites: &historial,
        movimientos: &movs_previos,
        ajustes: &[],
        tasas: &tasas,
    };

    let avisos = avisos_al_registrar_vista(&gasto_excede, &ctx_previo);
    assert_eq!(avisos.len(), 1);
    assert_eq!(avisos[0].tipo, "limite");
    assert_eq!(avisos[0].categoria, "Alimentación");
    assert_eq!(avisos[0].moneda, "VES");
    assert_eq!(avisos[0].gastado, "60610.00");
    assert_eq!(avisos[0].limite, "60000.00");
    assert_eq!(avisos[0].umbral, "80");
    assert_eq!(avisos[0].excedido.as_deref(), Some("610.00"));

    // Agregar gasto de transporte en EUR sin tasa para probar vista de tasa faltante
    let mut movs_finales = movs_previos.clone();
    movs_finales.push(gasto_excede);
    movs_finales.push(gasto(
        "m-5",
        "gasto:transporte",
        dec!(12.00),
        "EUR",
        "2026-11-18",
    ));

    let ctx_final = ContextoPresupuesto {
        moneda_base: "VES",
        catalogo_monedas: &monedas,
        categorias: &categorias,
        historial_limites: &historial,
        movimientos: &movs_finales,
        ajustes: &[],
        tasas: &tasas,
    };

    let vista_alim = avance_categoria_vista("gasto:alimentacion", "2026-11", &ctx_final)
        .expect("debe devolver vista de Alimentación");
    assert_eq!(vista_alim.gastado.as_deref(), Some("60610.00"));
    assert_eq!(vista_alim.porcentaje, Some(101));
    assert_eq!(vista_alim.estado.as_deref(), Some("excedido"));
    assert_eq!(vista_alim.excedido.as_deref(), Some("610.00"));
    assert!(vista_alim.faltantes.is_empty());

    let todas = avances_del_mes_vista("2026-11", &ctx_final);
    assert_eq!(todas.len(), 2);
    let vista_trans = &todas[1];
    assert_eq!(vista_trans.id_categoria, "gasto:transporte");
    assert!(vista_trans.gastado.is_none());
    assert!(vista_trans.porcentaje.is_none());
    assert!(vista_trans.estado.is_none());
    assert_eq!(vista_trans.faltantes.len(), 1);
    assert_eq!(vista_trans.faltantes[0].origen, "EUR");
    assert_eq!(vista_trans.faltantes[0].destino, "VES");
    assert_eq!(vista_trans.faltantes[0].fecha, "2026-11-18");
}

#[test]
fn casos_de_uso_integrado_con_subcategorias_limites_y_avisos_al_registrar() {
    use aplicacion::{
        CasosDeUso, DispositivoFijo, GeneradorSecuencial, NuevaCategoria, NuevaCuenta, NuevaTasa,
        NuevoLimite, NuevoMovimiento, RelojFijo, RepositorioEnMemoria,
    };

    let mut casos = CasosDeUso::nuevo(
        Box::new(RepositorioEnMemoria::nuevo()),
        Box::new(RelojFijo::nuevo("2026-11-22T12:00:00Z")),
        Box::new(GeneradorSecuencial::nuevo()),
        Box::new(DispositivoFijo::nuevo("disp-1")),
    );

    casos
        .cambiar_moneda_base("VES")
        .expect("moneda base VES válida");

    let cta_ves = casos
        .crear_cuenta(NuevaCuenta {
            nombre: "Banco VES".into(),
            tipo: "banco".into(),
            moneda: "VES".into(),
            saldo_inicial: "100000.00".into(),
        })
        .expect("cuenta VES");
    let cta_usd = casos
        .crear_cuenta(NuevaCuenta {
            nombre: "Efectivo USD".into(),
            tipo: "efectivo".into(),
            moneda: "USD".into(),
            saldo_inicial: "500.00".into(),
        })
        .expect("cuenta USD");

    casos
        .registrar_tasa(NuevaTasa {
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: "887.00".into(),
            fecha: "2026-11-01".into(),
            fuente: "BCV".into(),
        })
        .expect("tasa 01/11");

    let sub_mercado = casos
        .crear_categoria(NuevaCategoria {
            nombre: "Mercado".into(),
            tipo: "gasto".into(),
            id_padre: Some("gasto:alimentacion".into()),
        })
        .expect("subcategoría Mercado");
    let sub_rest = casos
        .crear_categoria(NuevaCategoria {
            nombre: "Restaurantes".into(),
            tipo: "gasto".into(),
            id_padre: Some("gasto:alimentacion".into()),
        })
        .expect("subcategoría Restaurantes");
    let sub_delivery = casos
        .crear_categoria(NuevaCategoria {
            nombre: "Delivery".into(),
            tipo: "gasto".into(),
            id_padre: Some("gasto:alimentacion".into()),
        })
        .expect("subcategoría Delivery");

    casos
        .definir_limite(NuevoLimite {
            id_categoria: "gasto:alimentacion".into(),
            monto: "60000.00".into(),
            umbral: Some(80),
        })
        .expect("límite Alimentación");

    // 03/11 Mercado 20.000 VES -> 33% En orden, sin aviso
    let m1 = casos
        .registrar_movimiento(NuevoMovimiento {
            cuenta_id: cta_ves.id.clone(),
            tipo: "gasto".into(),
            monto: "20000.00".into(),
            fecha: "2026-11-03".into(),
            categoria_id: sub_mercado.id.clone(),
            nota: Some("Mercado del sábado".into()),
        })
        .expect("m1");
    assert!(m1.avisos.is_empty());

    // 10/11 Pizza $30 USD -> 46.610 VES (78%) En orden, sin aviso
    let m2 = casos
        .registrar_movimiento(NuevoMovimiento {
            cuenta_id: cta_usd.id.clone(),
            tipo: "gasto".into(),
            monto: "30.00".into(),
            fecha: "2026-11-10".into(),
            categoria_id: sub_rest.id.clone(),
            nota: Some("Pizza con amigos".into()),
        })
        .expect("m2");
    assert!(m2.avisos.is_empty());

    // 15/11 Delivery 5.000 VES -> 51.610 VES (86%) Cerca del límite -> aviso "umbral"
    let m3 = casos
        .registrar_movimiento(NuevoMovimiento {
            cuenta_id: cta_ves.id.clone(),
            tipo: "gasto".into(),
            monto: "5000.00".into(),
            fecha: "2026-11-15".into(),
            categoria_id: sub_delivery.id.clone(),
            nota: Some("Delivery de sushi".into()),
        })
        .expect("m3");
    assert_eq!(m3.avisos.len(), 1);
    assert_eq!(m3.avisos[0].tipo, "umbral");
    assert_eq!(m3.avisos[0].categoria, "Alimentación");
    assert_eq!(m3.avisos[0].gastado, "51610.00");
    assert_eq!(m3.avisos[0].excedido, None);

    // 22/11 Mercado 9.000 VES -> 60.610 VES (101%) Excedido por 610.00 -> aviso "limite"
    let m4 = casos
        .registrar_movimiento(NuevoMovimiento {
            cuenta_id: cta_ves.id.clone(),
            tipo: "gasto".into(),
            monto: "9000.00".into(),
            fecha: "2026-11-22".into(),
            categoria_id: sub_mercado.id.clone(),
            nota: Some("Mercado".into()),
        })
        .expect("m4");
    assert_eq!(m4.avisos.len(), 1);
    assert_eq!(m4.avisos[0].tipo, "limite");
    assert_eq!(m4.avisos[0].gastado, "60610.00");
    assert_eq!(m4.avisos[0].excedido.as_deref(), Some("610.00"));

    // Registrar tasa del 20/11 (900.00) NO cambia el avance histórico
    casos
        .registrar_tasa(NuevaTasa {
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: "900.00".into(),
            fecha: "2026-11-20".into(),
            fuente: "BCV".into(),
        })
        .expect("tasa 20/11");

    let avance = casos
        .calcular_avance_presupuesto("gasto:alimentacion", "2026-11")
        .expect("consulta avance")
        .expect("tiene límite");
    assert_eq!(avance.gastado.as_deref(), Some("60610.00"));
    assert_eq!(avance.porcentaje, Some(101));
    assert_eq!(avance.estado.as_deref(), Some("excedido"));
    assert_eq!(avance.excedido.as_deref(), Some("610.00"));

    let todos = casos
        .listar_avances_presupuestos("2026-11")
        .expect("lista avances");
    assert_eq!(todos.len(), 1);
    assert_eq!(todos[0], avance);
}
