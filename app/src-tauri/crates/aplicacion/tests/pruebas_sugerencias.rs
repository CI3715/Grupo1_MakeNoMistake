//! Sugerencia de categoría de la Entrega 9 (RF-INF-06) a nivel de casos de uso.
//!
//! Comprueban el contrato que consume la interfaz: `categoria_id`, `ruta`,
//! `motivo` y `origen`, y que el historial sale solo de gastos vigentes y
//! manuales. Los detalles del motor viven en las pruebas de `dominio`.

use aplicacion::{
    CasosDeUso, DatosParteDeGrupo, DispositivoFijo, GeneradorSecuencial, NuevaCategoria,
    NuevaCuenta, NuevoMovimiento, RelojFijo, RepositorioEnMemoria,
};

const AHORA: &str = "2026-11-26T10:00:00Z";

fn libro_vacio() -> CasosDeUso {
    CasosDeUso::nuevo(
        Box::new(RepositorioEnMemoria::nuevo()),
        Box::new(RelojFijo::nuevo(AHORA)),
        Box::new(GeneradorSecuencial::nuevo()),
        Box::new(DispositivoFijo::nuevo("laptop-ana")),
    )
}

fn cuenta(app: &mut CasosDeUso) -> String {
    app.crear_cuenta(NuevaCuenta {
        nombre: "Efectivo".to_string(),
        tipo: "efectivo".to_string(),
        moneda: "USD".to_string(),
        saldo_inicial: "100.00".to_string(),
    })
    .unwrap()
    .id
}

fn movimiento(
    app: &mut CasosDeUso,
    cuenta_id: &str,
    tipo: &str,
    monto: &str,
    categoria: &str,
    nota: Option<&str>,
) -> String {
    app.registrar_movimiento(NuevoMovimiento {
        cuenta_id: cuenta_id.to_string(),
        tipo: tipo.to_string(),
        monto: monto.to_string(),
        fecha: "2026-11-20".to_string(),
        categoria_id: categoria.to_string(),
        nota: nota.map(str::to_string),
    })
    .unwrap()
    .id
}

#[test]
fn sugiere_con_el_historial_el_diccionario_y_no_adivina_otros() {
    let mut app = libro_vacio();
    let cuenta = cuenta(&mut app);
    movimiento(
        &mut app,
        &cuenta,
        "egreso",
        "10.00",
        "gasto:alimentacion",
        Some("Mercado del sábado"),
    );

    let exacta = app
        .sugerir_categoria("MERCADO DEL SÁBADO")
        .unwrap()
        .expect("coincidencia exacta");
    assert_eq!(exacta.categoria_id, "gasto:alimentacion");
    assert_eq!(exacta.ruta, "Alimentación");
    assert_eq!(exacta.origen, "historial_exacto");
    assert!(exacta.motivo.contains("Mercado del sábado"));

    let por_palabras = app
        .sugerir_categoria("mercado")
        .unwrap()
        .expect("palabra en común");
    assert_eq!(por_palabras.categoria_id, "gasto:alimentacion");
    assert_eq!(por_palabras.origen, "historial_palabras");

    let diccionario = app
        .sugerir_categoria("farmacia")
        .unwrap()
        .expect("palabra del diccionario");
    assert_eq!(diccionario.categoria_id, "gasto:salud");
    assert_eq!(diccionario.ruta, "Salud");
    assert_eq!(diccionario.origen, "diccionario");
    assert!(diccionario.motivo.contains("farmacia"));

    assert!(app.sugerir_categoria("regalo para ana").unwrap().is_none());
    assert!(app.sugerir_categoria("   ").unwrap().is_none());
}

#[test]
fn prefiere_la_subcategoria_existente_y_cae_al_padre_si_se_archiva() {
    let mut app = libro_vacio();
    let gasolina = app
        .crear_categoria(NuevaCategoria {
            nombre: "Gasolina".to_string(),
            tipo: "gasto".to_string(),
            id_padre: Some("gasto:transporte".to_string()),
        })
        .unwrap();

    let sugerencia = app
        .sugerir_categoria("gasolina")
        .unwrap()
        .expect("subcategoría preferida");
    assert_eq!(sugerencia.categoria_id, gasolina.id);
    assert_eq!(sugerencia.ruta, "Transporte › Gasolina");

    app.archivar_categoria(&gasolina.id).unwrap();
    let padre = app
        .sugerir_categoria("gasolina")
        .unwrap()
        .expect("cae a la categoría padre");
    assert_eq!(padre.categoria_id, "gasto:transporte");
    assert_eq!(padre.ruta, "Transporte");
}

#[test]
fn las_partes_de_grupo_no_alimentan_el_historial() {
    let mut app = libro_vacio();
    let cuenta = cuenta(&mut app);
    app.aplicar_parte_de_grupo(DatosParteDeGrupo {
        evento_servidor_id: "servidor-1".to_string(),
        grupo_id: "grupo-1".to_string(),
        gasto_id: "gasto-1".to_string(),
        cuenta_id: cuenta,
        monto: "10.00".to_string(),
        moneda: "USD".to_string(),
        fecha: "2026-11-20".to_string(),
        concepto: "farmacia".to_string(),
        incluye_redondeo: false,
        categoria_id: None,
    })
    .unwrap();

    let sugerencia = app
        .sugerir_categoria("farmacia")
        .unwrap()
        .expect("solo queda el diccionario");
    assert_eq!(sugerencia.origen, "diccionario");
    assert_eq!(sugerencia.categoria_id, "gasto:salud");
}

#[test]
fn la_eleccion_confirmada_gana_al_diccionario() {
    let mut app = libro_vacio();
    let cuenta = cuenta(&mut app);
    // La persona guardó «farmacia» en Otros gastos; esa confirmación manda.
    movimiento(
        &mut app,
        &cuenta,
        "egreso",
        "5.00",
        "gasto:otros",
        Some("farmacia"),
    );

    let sugerencia = app
        .sugerir_categoria("farmacia")
        .unwrap()
        .expect("historial exacto");
    assert_eq!(sugerencia.categoria_id, "gasto:otros");
    assert_eq!(sugerencia.origen, "historial_exacto");
}

#[test]
fn no_sugiere_categorias_archivadas_ni_ingresos_ni_notas_vacias() {
    let mut app = libro_vacio();
    let cuenta = cuenta(&mut app);

    let mascotas = app
        .crear_categoria(NuevaCategoria {
            nombre: "Mascotas".to_string(),
            tipo: "gasto".to_string(),
            id_padre: None,
        })
        .unwrap();
    movimiento(
        &mut app,
        &cuenta,
        "egreso",
        "5.00",
        &mascotas.id,
        Some("mascotas"),
    );
    app.archivar_categoria(&mascotas.id).unwrap();
    assert!(app.sugerir_categoria("mascotas").unwrap().is_none());

    // Un ingreso con la misma palabra no debe alimentar el historial de gastos.
    movimiento(
        &mut app,
        &cuenta,
        "ingreso",
        "100.00",
        "ingreso:salario",
        Some("farmacia"),
    );
    let diccionario = app
        .sugerir_categoria("farmacia")
        .unwrap()
        .expect("diccionario de gasto");
    assert_eq!(diccionario.categoria_id, "gasto:salud");
    assert_eq!(diccionario.origen, "diccionario");

    // Un gasto sin nota no aporta nada al historial.
    movimiento(&mut app, &cuenta, "egreso", "5.00", "gasto:otros", None);
    assert!(app.sugerir_categoria("regalo").unwrap().is_none());
}
