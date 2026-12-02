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
