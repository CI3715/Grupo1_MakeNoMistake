//! Entrega 9 (John): informe de gasto por categoría (RF-INF-02) y categoría con la que
//! entran las partes de cada grupo (RF-LIB-07), sobre los casos de uso en memoria.

use aplicacion::casos_de_uso::NuevoLimite;
use aplicacion::{
    CasosDeUso, DatosParteDeGrupo, DispositivoFijo, ErrorAplicacion, GeneradorSecuencial,
    NuevaCategoria, NuevaCuenta, NuevaTasa, NuevoMovimiento, RelojFijo, RepositorioEnMemoria,
};

fn entorno() -> CasosDeUso {
    CasosDeUso::nuevo(
        Box::new(RepositorioEnMemoria::nuevo()),
        Box::new(RelojFijo::nuevo("2026-11-28T12:00:00Z")),
        Box::new(GeneradorSecuencial::nuevo()),
        Box::new(DispositivoFijo::nuevo("disp-1")),
    )
}

fn cuenta(app: &mut CasosDeUso, nombre: &str, moneda: &str) -> String {
    app.crear_cuenta(NuevaCuenta {
        nombre: nombre.into(),
        tipo: "efectivo".into(),
        moneda: moneda.into(),
        saldo_inicial: "1000000.00".into(),
    })
    .unwrap()
    .id
}

fn sub(app: &mut CasosDeUso, nombre: &str, padre: &str) -> String {
    app.crear_categoria(NuevaCategoria {
        nombre: nombre.into(),
        tipo: "gasto".into(),
        id_padre: Some(padre.into()),
    })
    .unwrap()
    .id
}

fn gasto(app: &mut CasosDeUso, cuenta: &str, cat: &str, monto: &str, fecha: &str) {
    app.registrar_movimiento(NuevoMovimiento {
        cuenta_id: cuenta.into(),
        tipo: "gasto".into(),
        monto: monto.into(),
        fecha: fecha.into(),
        categoria_id: cat.into(),
        nota: None,
    })
    .unwrap();
}

fn campos(e: ErrorAplicacion) -> Vec<String> {
    match e {
        ErrorAplicacion::Validacion(v) => v.into_iter().filter_map(|x| x.campo).collect(),
        otro => panic!("esperaba un error de validación, llegó {otro:?}"),
    }
}

fn parte(evento: &str, cuenta: &str, categoria: Option<&str>) -> DatosParteDeGrupo {
    DatosParteDeGrupo {
        evento_servidor_id: evento.into(),
        grupo_id: "g1".into(),
        gasto_id: format!("gasto-{evento}"),
        cuenta_id: cuenta.into(),
        monto: "12.50".into(),
        moneda: "USD".into(),
        fecha: "2026-11-20".into(),
        concepto: "Viaje · Cena".into(),
        incluye_redondeo: false,
        categoria_id: categoria.map(str::to_string),
    }
}

/// Libro con moneda base VES, tasa del 01/11 y el límite de Alimentación del ejemplo.
fn libro_de_noviembre() -> (CasosDeUso, String, String, String) {
    let mut app = entorno();
    app.cambiar_moneda_base("VES").unwrap();
    app.registrar_tasa(NuevaTasa {
        moneda_origen: "USD".into(),
        moneda_destino: "VES".into(),
        valor: "887.00".into(),
        fecha: "2026-11-01".into(),
        fuente: "BCV".into(),
    })
    .unwrap();
    let ves = cuenta(&mut app, "Banco", "VES");
    let usd = cuenta(&mut app, "Efectivo", "USD");
    let mercado = sub(&mut app, "Mercado", "gasto:alimentacion");
    app.definir_limite(NuevoLimite {
        id_categoria: "gasto:alimentacion".into(),
        monto: "60000.00".into(),
        umbral: None,
    })
    .unwrap();
    (app, ves, usd, mercado)
}

#[test]
fn el_informe_del_mes_agrupa_desglosa_y_trae_el_presupuesto() {
    let (mut app, ves, usd, mercado) = libro_de_noviembre();
    gasto(&mut app, &ves, &mercado, "20000.00", "2026-11-03");
    gasto(&mut app, &usd, "gasto:alimentacion", "30.00", "2026-11-10");
    gasto(&mut app, &ves, "gasto:transporte", "1500.00", "2026-11-12");

    let inf = app
        .informe_gasto_por_categoria("2026-11-01", "2026-11-30", None)
        .unwrap();
    assert_eq!(inf.moneda_base, "VES");
    assert_eq!(inf.total.as_deref(), Some("48110.00"));
    let alim = &inf.categorias[0];
    assert_eq!(alim.nombre, "Alimentación");
    assert_eq!(alim.gastado.as_deref(), Some("46610.00"));
    assert_eq!(alim.limite.as_deref(), Some("60000.00"));
    assert_eq!(alim.umbral, Some(80));
    assert_eq!(alim.porcentaje, Some(78));
    assert_eq!(alim.estado.as_deref(), Some("en_orden"));
    assert_eq!(alim.subcategorias.len(), 1);
    assert_eq!(alim.subcategorias[0].nombre, "Mercado");
    assert_eq!(alim.subcategorias[0].gastado.as_deref(), Some("20000.00"));
    let transp = &inf.categorias[1];
    assert_eq!(transp.limite, None);
    assert_eq!(transp.estado, None);
}

#[test]
fn con_una_cuenta_solo_cuenta_sus_gastos_y_un_rango_de_varios_meses_no_trae_presupuesto() {
    let (mut app, ves, usd, mercado) = libro_de_noviembre();
    gasto(&mut app, &ves, &mercado, "20000.00", "2026-11-03");
    gasto(&mut app, &usd, "gasto:alimentacion", "30.00", "2026-11-10");

    let solo_ves = app
        .informe_gasto_por_categoria("2026-11-01", "2026-11-30", Some(&ves))
        .unwrap();
    assert_eq!(solo_ves.total.as_deref(), Some("20000.00"));
    assert_eq!(solo_ves.cuenta_id.as_deref(), Some(ves.as_str()));

    let varios = app
        .informe_gasto_por_categoria("2026-10-01", "2026-11-30", None)
        .unwrap();
    assert_eq!(varios.categorias[0].gastado.as_deref(), Some("46610.00"));
    assert_eq!(varios.categorias[0].limite, None);
}

#[test]
fn una_categoria_archivada_con_gastos_sigue_en_el_informe() {
    let (mut app, ves, _, mercado) = libro_de_noviembre();
    gasto(&mut app, &ves, &mercado, "100.00", "2026-11-03");
    app.archivar_categoria(&mercado).unwrap();

    let inf = app
        .informe_gasto_por_categoria("2026-11-01", "2026-11-30", None)
        .unwrap();
    let s = &inf.categorias[0].subcategorias[0];
    assert_eq!(s.id_categoria, mercado);
    assert!(s.archivada);
    assert!(!inf.categorias[0].archivada);
}

#[test]
fn sin_tasa_dice_cual_falta_y_el_total_queda_vacio() {
    let (mut app, _, usd, _) = libro_de_noviembre();
    gasto(&mut app, &usd, "gasto:salud", "10.00", "2026-10-15");

    let inf = app
        .informe_gasto_por_categoria("2026-10-01", "2026-10-31", None)
        .unwrap();
    assert_eq!(inf.total, None);
    assert_eq!(inf.categorias[0].gastado, None);
    let f = &inf.categorias[0].faltantes[0];
    assert_eq!(
        (f.origen.as_str(), f.destino.as_str(), f.fecha.as_str()),
        ("USD", "VES", "2026-10-15")
    );
}

#[test]
fn rechaza_fechas_mal_escritas_o_invertidas_y_cuentas_que_no_existen() {
    let app = entorno();
    assert_eq!(
        campos(
            app.informe_gasto_por_categoria("2026/11/01", "2026-11-31", None)
                .unwrap_err()
        ),
        vec!["desde", "hasta"]
    );
    assert_eq!(
        campos(
            app.informe_gasto_por_categoria("2026-11-30", "2026-11-01", None)
                .unwrap_err()
        ),
        vec!["hasta"]
    );
    assert_eq!(
        campos(
            app.informe_gasto_por_categoria("2026-11-01", "2026-11-30", Some("no-existe"))
                .unwrap_err()
        ),
        vec!["cuenta_id"]
    );
}

#[test]
fn la_categoria_de_grupo_debe_ser_de_gasto_existente_y_no_archivada() {
    let mut app = entorno();
    let hogar = sub(&mut app, "Farmacia", "gasto:salud");
    assert_eq!(
        app.validar_categoria_de_grupo("gasto:transporte").unwrap(),
        "gasto:transporte"
    );
    assert_eq!(app.validar_categoria_de_grupo(&hogar).unwrap(), hogar);
    for mala in ["ingreso:salario", "no-existe", "  "] {
        assert_eq!(
            campos(app.validar_categoria_de_grupo(mala).unwrap_err()),
            vec!["categoria_id"],
            "{mala}"
        );
    }
    app.archivar_categoria(&hogar).unwrap();
    assert_eq!(
        campos(app.validar_categoria_de_grupo(&hogar).unwrap_err()),
        vec!["categoria_id"]
    );
}

#[test]
fn la_parte_entra_en_la_categoria_elegida_y_sin_eleccion_en_otros_gastos() {
    let mut app = entorno();
    let usd = cuenta(&mut app, "Efectivo", "USD");
    app.aplicar_parte_de_grupo(parte("e1", &usd, Some("gasto:transporte")))
        .unwrap();
    app.aplicar_parte_de_grupo(parte("e2", &usd, None)).unwrap();
    // Una categoría que ya no sirve (de ingreso) no se usa: entra en «Otros gastos».
    app.aplicar_parte_de_grupo(parte("e3", &usd, Some("ingreso:salario")))
        .unwrap();

    let detalle = app.detalle_cuenta(&usd).unwrap();
    let cat_de = |nota_id: &str| {
        detalle
            .movimientos
            .iter()
            .find(|m| m.id == nota_id)
            .map(|m| m.categoria.id.clone())
            .expect("movimiento de la parte")
    };
    assert_eq!(cat_de("e1"), "gasto:transporte");
    assert_eq!(cat_de("e2"), "gasto:otros");
    assert_eq!(cat_de("e3"), "gasto:otros");

    let inf = app
        .informe_gasto_por_categoria("2026-11-01", "2026-11-30", None)
        .unwrap();
    let transporte = inf
        .categorias
        .iter()
        .find(|c| c.id_categoria == "gasto:transporte")
        .expect("la parte cuenta en Transporte");
    assert_eq!(transporte.gastado.as_deref(), Some("12.50"));
}
