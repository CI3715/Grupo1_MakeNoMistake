//! Pruebas automatizadas del motor de presupuestos mensuales (Entrega 9 · Angel · Tarea 4).
//!
//! Cubre todos los casos exigidos por la especificación y los criterios de aceptación:
//! - Ejemplo completo de noviembre de la sección 2.2.4 como tabla de casos.
//! - Subcategorías (cuentan para su categoría padre y admiten presupuesto propio).
//! - Ajustes (al alza, a la baja, encadenados y a cero mediante `corregir_movimiento`).
//! - Monedas distintas (tasa directa, tasa inversa, empate por fecha, sin tasas cruzadas,
//!   redondeo único).
//! - Tasa faltante (informa qué par y fecha faltan sin porcentaje incorrecto, INV-02;
//!   nunca bloquea el registro, RF-PRE-03).
//! - Cruce exacto del umbral y del límite con decimales exactos (INV-03).
//! - Tasa nueva posterior que no altera gastos anteriores, pero sí gastos posteriores.
//! - Historial de límites entre meses, partes de gastos de grupo y exclusión de ingresos.

use dominio::presupuestos::{
    CambioLimitePresupuesto, ContextoPresupuesto, EstadoPresupuesto, LimitePresupuesto,
    LimitePresupuestoQuitado, NodoCategoria, ResultadoAvance, TasaFaltante, TipoAvisoPresupuesto,
    calcular_avance_mes, calcular_avances_del_mes, calcular_porcentaje_mostrado, clasificar_estado,
    detectar_cruces_al_registrar, resolver_limite_vigente,
};
use dominio::{
    Ajuste, EstadoMovimiento, GastoDeGrupoAplicado, Moneda, Monto, Movimiento, Tasa,
    TipoMovimiento, corregir_movimiento,
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn moneda(codigo: &str) -> Moneda {
    Moneda::por_codigo(codigo).expect("moneda de fábrica")
}

fn crear_gasto(
    id: &str,
    id_categoria: &str,
    monto: Decimal,
    codigo_moneda: &str,
    fecha: &str,
    nota: &str,
) -> Movimiento {
    Movimiento {
        id: id.to_string(),
        id_cuenta: format!("cta-{codigo_moneda}"),
        tipo: TipoMovimiento::Gasto,
        monto: Monto::crear(monto, moneda(codigo_moneda)).expect("monto válido"),
        fecha: fecha.to_string(),
        id_categoria: id_categoria.to_string(),
        nota: Some(nota.to_string()),
        estado: EstadoMovimiento::Vigente,
    }
}

fn categorias_ejemplo() -> Vec<NodoCategoria> {
    vec![
        NodoCategoria::raiz("gasto:alimentacion", "Alimentación"),
        NodoCategoria::subcategoria("sub:mercado", "Mercado", "gasto:alimentacion"),
        NodoCategoria::subcategoria("sub:restaurantes", "Restaurantes", "gasto:alimentacion"),
        NodoCategoria::subcategoria("sub:delivery", "Delivery", "gasto:alimentacion"),
        NodoCategoria::raiz("gasto:transporte", "Transporte"),
        NodoCategoria::subcategoria("sub:gasolina", "Gasolina", "gasto:transporte"),
        NodoCategoria::raiz("gasto:otros", "Otros gastos"),
    ]
}

// ── 1. Ejemplo completo de noviembre (Sección 2.2.4) como tabla de casos ──

#[test]
fn ejemplo_noviembre_seccion_2_2_tabla_de_casos() {
    struct CasoNoviembre {
        id: &'static str,
        fecha: &'static str,
        descripcion: &'static str,
        id_subcategoria: &'static str,
        monto: Decimal,
        moneda: &'static str,
        acumulado_esperado: Decimal,
        porcentaje_esperado: u32,
        estado_esperado: EstadoPresupuesto,
        aviso_esperado: Option<TipoAvisoPresupuesto>,
        excedido_esperado: Option<Decimal>,
    }

    // Tabla fiel a la sección 2.2.4 de la Especificación de Entrega 9:
    // Moneda base VES, tasa 1 USD = 887,00 VES (01/11), límite 60.000,00 Bs, umbral 80%.
    let tabla = [
        CasoNoviembre {
            id: "mov-1",
            fecha: "2026-11-03",
            descripcion: "Mercado del sábado",
            id_subcategoria: "sub:mercado",
            monto: dec!(20000.00),
            moneda: "VES",
            acumulado_esperado: dec!(20000.00),
            porcentaje_esperado: 33,
            estado_esperado: EstadoPresupuesto::EnOrden,
            aviso_esperado: None,
            excedido_esperado: None,
        },
        CasoNoviembre {
            id: "mov-2",
            fecha: "2026-11-10",
            descripcion: "Pizza con amigos · $ 30,00",
            id_subcategoria: "sub:restaurantes",
            monto: dec!(30.00),
            moneda: "USD",
            acumulado_esperado: dec!(46610.00),
            porcentaje_esperado: 78,
            estado_esperado: EstadoPresupuesto::EnOrden,
            aviso_esperado: None,
            excedido_esperado: None,
        },
        CasoNoviembre {
            id: "mov-3",
            fecha: "2026-11-15",
            descripcion: "Delivery de sushi",
            id_subcategoria: "sub:delivery",
            monto: dec!(5000.00),
            moneda: "VES",
            acumulado_esperado: dec!(51610.00),
            porcentaje_esperado: 86,
            estado_esperado: EstadoPresupuesto::CercaDelLimite,
            aviso_esperado: Some(TipoAvisoPresupuesto::Umbral),
            excedido_esperado: None,
        },
        CasoNoviembre {
            id: "mov-4",
            fecha: "2026-11-22",
            descripcion: "Mercado",
            id_subcategoria: "sub:mercado",
            monto: dec!(9000.00),
            moneda: "VES",
            acumulado_esperado: dec!(60610.00),
            porcentaje_esperado: 101,
            estado_esperado: EstadoPresupuesto::Excedido,
            aviso_esperado: Some(TipoAvisoPresupuesto::Limite),
            excedido_esperado: Some(dec!(610.00)),
        },
    ];

    let monedas = Moneda::catalogo();
    let categorias = categorias_ejemplo();
    let historial = vec![CambioLimitePresupuesto::Definido(LimitePresupuesto {
        id_categoria: "gasto:alimentacion".into(),
        monto: dec!(60000.00),
        umbral: 80,
        desde: "2026-11".into(),
    })];
    let mut tasas = vec![Tasa {
        id: "tasa-01-11".into(),
        moneda_origen: "USD".into(),
        moneda_destino: "VES".into(),
        valor: dec!(887.00),
        fecha: "2026-11-01".into(),
        fuente: "BCV".into(),
    }];
    let mut movimientos: Vec<Movimiento> = Vec::new();

    for caso in &tabla {
        let nuevo = crear_gasto(
            caso.id,
            caso.id_subcategoria,
            caso.monto,
            caso.moneda,
            caso.fecha,
            caso.descripcion,
        );

        let ctx_previo = ContextoPresupuesto {
            moneda_base: "VES",
            catalogo_monedas: &monedas,
            categorias: &categorias,
            historial_limites: &historial,
            movimientos: &movimientos,
            ajustes: &[],
            tasas: &tasas,
        };
        let avisos = detectar_cruces_al_registrar(&nuevo, &ctx_previo);

        match caso.aviso_esperado {
            None => assert!(
                avisos.is_empty(),
                "No debía emitir aviso en '{}': {avisos:?}",
                caso.descripcion
            ),
            Some(tipo_esperado) => {
                assert_eq!(
                    avisos.len(),
                    1,
                    "Debía emitir exactamente 1 aviso en '{}'",
                    caso.descripcion
                );
                assert_eq!(avisos[0].tipo, tipo_esperado);
                assert_eq!(avisos[0].categoria_ruta, "Alimentación");
                assert_eq!(avisos[0].gastado_mostrado, caso.acumulado_esperado);
                assert_eq!(avisos[0].excedido_mostrado, caso.excedido_esperado);
            }
        }

        movimientos.push(nuevo);

        let ctx_despues = ContextoPresupuesto {
            moneda_base: "VES",
            catalogo_monedas: &monedas,
            categorias: &categorias,
            historial_limites: &historial,
            movimientos: &movimientos,
            ajustes: &[],
            tasas: &tasas,
        };
        let ResultadoAvance::Calculado(avance) =
            calcular_avance_mes("gasto:alimentacion", "2026-11", &ctx_despues)
        else {
            panic!("El avance debía calcularse en '{}'", caso.descripcion);
        };

        assert_eq!(avance.gastado_mostrado, caso.acumulado_esperado);
        assert_eq!(avance.porcentaje_mostrado, caso.porcentaje_esperado);
        assert_eq!(avance.estado, caso.estado_esperado);
        assert_eq!(avance.excedido_mostrado, caso.excedido_esperado);
    }

    // Regla del ejemplo: el 20/11 se registra tasa nueva 1 USD = 900,00 VES.
    // La pizza del 10/11 sigue valiendo 26.610,00 Bs y el acumulado no cambia.
    tasas.push(Tasa {
        id: "tasa-20-11".into(),
        moneda_origen: "USD".into(),
        moneda_destino: "VES".into(),
        valor: dec!(900.00),
        fecha: "2026-11-20".into(),
        fuente: "BCV".into(),
    });
    let ctx_con_tasa_nueva = ContextoPresupuesto {
        moneda_base: "VES",
        catalogo_monedas: &monedas,
        categorias: &categorias,
        historial_limites: &historial,
        movimientos: &movimientos,
        ajustes: &[],
        tasas: &tasas,
    };
    let ResultadoAvance::Calculado(avance_tras_tasa) =
        calcular_avance_mes("gasto:alimentacion", "2026-11", &ctx_con_tasa_nueva)
    else {
        panic!("El avance debe seguir calculándose");
    };
    assert_eq!(avance_tras_tasa.gastado_mostrado, dec!(60610.00));
    assert_eq!(avance_tras_tasa.porcentaje_mostrado, 101);
    assert_eq!(avance_tras_tasa.excedido_mostrado, Some(dec!(610.00)));

    // Un gasto posterior cuando ya estaba excedido NO vuelve a emitir aviso (una vez por cruce).
    let gasto_extra = crear_gasto(
        "mov-5",
        "sub:mercado",
        dec!(1500.00),
        "VES",
        "2026-11-25",
        "Panadería",
    );
    assert!(detectar_cruces_al_registrar(&gasto_extra, &ctx_con_tasa_nueva).is_empty());
}

// ── 2. Subcategorías: agregación al padre y límite independiente ──

#[test]
fn subcategorias_cuentan_para_el_padre_y_soportan_limite_propio() {
    let monedas = Moneda::catalogo();
    let categorias = categorias_ejemplo();
    let historial = vec![
        CambioLimitePresupuesto::Definido(LimitePresupuesto {
            id_categoria: "gasto:alimentacion".into(),
            monto: dec!(1000.00),
            umbral: 80,
            desde: "2026-11".into(),
        }),
        CambioLimitePresupuesto::Definido(LimitePresupuesto {
            id_categoria: "sub:delivery".into(),
            monto: dec!(300.00),
            umbral: 75,
            desde: "2026-11".into(),
        }),
    ];

    let movimientos = vec![
        crear_gasto(
            "m-1",
            "gasto:alimentacion",
            dec!(200.00),
            "USD",
            "2026-11-02",
            "Compras varias",
        ),
        crear_gasto(
            "m-2",
            "sub:mercado",
            dec!(350.00),
            "USD",
            "2026-11-05",
            "Supermercado",
        ),
        crear_gasto(
            "m-3",
            "sub:delivery",
            dec!(260.00),
            "USD",
            "2026-11-09",
            "Sushi",
        ),
        // Otra categoría distinta no debe sumarse
        crear_gasto(
            "m-4",
            "sub:gasolina",
            dec!(500.00),
            "USD",
            "2026-11-11",
            "Estación",
        ),
    ];

    let ctx = ContextoPresupuesto {
        moneda_base: "USD",
        catalogo_monedas: &monedas,
        categorias: &categorias,
        historial_limites: &historial,
        movimientos: &movimientos,
        ajustes: &[],
        tasas: &[],
    };

    // Padre suma directo (200) + Mercado (350) + Delivery (260) = 810 -> 81% CercaDelLimite
    let ResultadoAvance::Calculado(padre) =
        calcular_avance_mes("gasto:alimentacion", "2026-11", &ctx)
    else {
        panic!("debe calcular avance del padre");
    };
    assert_eq!(padre.gastado_mostrado, dec!(810.00));
    assert_eq!(padre.porcentaje_mostrado, 81);
    assert_eq!(padre.estado, EstadoPresupuesto::CercaDelLimite);

    // Subcategoría Delivery solo suma sus propios gastos (260 / 300 = 87% CercaDelLimite)
    let ResultadoAvance::Calculado(sub) = calcular_avance_mes("sub:delivery", "2026-11", &ctx)
    else {
        panic!("debe calcular avance de la subcategoría");
    };
    assert_eq!(sub.categoria_ruta, "Alimentación › Delivery");
    assert_eq!(sub.gastado_mostrado, dec!(260.00));
    assert_eq!(sub.porcentaje_mostrado, 87);
    assert_eq!(sub.estado, EstadoPresupuesto::CercaDelLimite);
}

// ── 3. Ajustes (al alza, a la baja, encadenados y a cero) ──

#[test]
fn ajustes_al_alza_a_la_baja_encadenados_y_a_cero() {
    let monedas = Moneda::catalogo();
    let categorias = categorias_ejemplo();
    let historial = vec![CambioLimitePresupuesto::Definido(LimitePresupuesto {
        id_categoria: "gasto:alimentacion".into(),
        monto: dec!(500.00),
        umbral: 80,
        desde: "2026-11".into(),
    })];

    let mut m1 = crear_gasto(
        "m-1",
        "sub:mercado",
        dec!(300.00),
        "USD",
        "2026-11-04",
        "Mercado",
    );
    let mut m2 = crear_gasto(
        "m-2",
        "sub:restaurantes",
        dec!(150.00),
        "USD",
        "2026-11-08",
        "Cena",
    );
    // Un gasto en EUR que luego se anula corrigiéndolo a 0.00: no debe requerir tasa ni sumar.
    let mut m3_anulado = crear_gasto(
        "m-3",
        "sub:delivery",
        dec!(40.00),
        "EUR",
        "2026-11-10",
        "Pedido duplicado",
    );

    let movs_iniciales = vec![m1.clone(), m2.clone(), m3_anulado.clone()];
    let mut ajustes: Vec<Ajuste> = Vec::new();

    // 1) Corregir m1 al alza: 300 -> 420
    let (aj1, _) = corregir_movimiento("aj-1".into(), "m-1", "420.00", &movs_iniciales, &ajustes)
        .expect("ajuste 1 válido");
    ajustes.push(aj1);

    // 2) Corregir m1 de nuevo a la baja (ajuste encadenado): 420 -> 380
    let (aj2, _) = corregir_movimiento("aj-2".into(), "m-1", "380.00", &movs_iniciales, &ajustes)
        .expect("ajuste 2 válido");
    ajustes.push(aj2);

    // 3) Corregir m2 a la baja: 150 -> 50
    let (aj3, _) = corregir_movimiento("aj-3".into(), "m-2", "50.00", &movs_iniciales, &ajustes)
        .expect("ajuste 3 válido");
    ajustes.push(aj3);

    // 4) Anular m3 corrigiéndolo a 0.00
    let (aj4, _) = corregir_movimiento("aj-4".into(), "m-3", "0.00", &movs_iniciales, &ajustes)
        .expect("ajuste a cero válido");
    ajustes.push(aj4);

    m1.estado = EstadoMovimiento::Corregido;
    m2.estado = EstadoMovimiento::Corregido;
    m3_anulado.estado = EstadoMovimiento::Corregido;

    // También incluimos una fila con EstadoMovimiento::Ajuste para verificar que no se duplique
    let fila_ajuste = Movimiento {
        id: "aj-1".into(),
        id_cuenta: "cta-USD".into(),
        tipo: TipoMovimiento::Gasto,
        monto: Monto::crear(dec!(120.00), moneda("USD")).expect("monto válido"),
        fecha: "2026-11-04".into(),
        id_categoria: "sub:mercado".into(),
        nota: None,
        estado: EstadoMovimiento::Ajuste {
            id_movimiento_original: "m-1".into(),
        },
    };

    let movimientos = vec![m1, m2, m3_anulado, fila_ajuste];
    let ctx = ContextoPresupuesto {
        moneda_base: "USD",
        catalogo_monedas: &monedas,
        categorias: &categorias,
        historial_limites: &historial,
        movimientos: &movimientos,
        ajustes: &ajustes,
        tasas: &[], // sin tasa EUR->USD, pero m3 fue corregido a 0.00
    };

    let ResultadoAvance::Calculado(avance) =
        calcular_avance_mes("gasto:alimentacion", "2026-11", &ctx)
    else {
        panic!("el avance debe calcularse con los ajustes aplicados");
    };

    // Vigentes: 380 + 50 + 0 = 430.00 sobre 500.00 = 86% -> CercaDelLimite
    assert_eq!(avance.gastado_exacto, dec!(430.00));
    assert_eq!(avance.gastado_mostrado, dec!(430.00));
    assert_eq!(avance.porcentaje_mostrado, 86);
    assert_eq!(avance.estado, EstadoPresupuesto::CercaDelLimite);
}

// ── 4. Monedas distintas: directa, inversa, empate, sin tasa cruzada y redondeo único ──

#[test]
fn monedas_distintas_directa_inversa_empate_y_redondeo_unico() {
    let monedas = Moneda::catalogo();
    let categorias = categorias_ejemplo();
    let historial = vec![CambioLimitePresupuesto::Definido(LimitePresupuesto {
        id_categoria: "gasto:alimentacion".into(),
        monto: dec!(100.00),
        umbral: 80,
        desde: "2026-11".into(),
    })];

    let tasas = vec![
        // Dos tasas EUR->USD el mismo día: debe ganar la registrada después (1.10)
        Tasa {
            id: "t-eur-1".into(),
            moneda_origen: "EUR".into(),
            moneda_destino: "USD".into(),
            valor: dec!(1.05),
            fecha: "2026-11-01".into(),
            fuente: "Inicial".into(),
        },
        Tasa {
            id: "t-eur-2".into(),
            moneda_origen: "EUR".into(),
            moneda_destino: "USD".into(),
            valor: dec!(1.10),
            fecha: "2026-11-01".into(),
            fuente: "Actualizada".into(),
        },
        // Tasa USD->VES usada de forma inversa para valorar gastos en VES hacia USD:
        // 100 VES / 3 = 33.333333... USD. Tres gastos de 100 VES deben sumar 100.00 USD exactos
        // (no 33.33 * 3 = 99.99), demostrando redondeo único (INV-03).
        Tasa {
            id: "t-ves".into(),
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: dec!(3.00),
            fecha: "2026-11-01".into(),
            fuente: "BCV".into(),
        },
    ];

    let movimientos = vec![
        crear_gasto("m-1", "sub:mercado", dec!(10.00), "EUR", "2026-11-02", "A"), // 11.00 USD
        crear_gasto("m-2", "sub:mercado", dec!(100.00), "VES", "2026-11-03", "B"), // 33.333... USD
        crear_gasto("m-3", "sub:mercado", dec!(100.00), "VES", "2026-11-04", "C"), // 33.333... USD
        crear_gasto("m-4", "sub:mercado", dec!(100.00), "VES", "2026-11-05", "D"), // 33.333... USD
    ];

    let ctx = ContextoPresupuesto {
        moneda_base: "USD",
        catalogo_monedas: &monedas,
        categorias: &categorias,
        historial_limites: &historial,
        movimientos: &movimientos,
        ajustes: &[],
        tasas: &tasas,
    };

    let ResultadoAvance::Calculado(avance) =
        calcular_avance_mes("gasto:alimentacion", "2026-11", &ctx)
    else {
        panic!("debe valorar EUR directo y VES inverso");
    };

    // 11.00 + 100.00 = 111.00 USD -> Excedido por 11.00 USD
    assert_eq!(avance.gastado_mostrado, dec!(111.00));
    assert_eq!(avance.estado, EstadoPresupuesto::Excedido);
    assert_eq!(avance.excedido_mostrado, Some(dec!(11.00)));
    assert_eq!(avance.tasas_usadas.len(), 2);
}

#[test]
fn nunca_calcula_tasas_cruzadas_a_traves_de_tercera_moneda() {
    let monedas = Moneda::catalogo();
    let categorias = categorias_ejemplo();
    let historial = vec![CambioLimitePresupuesto::Definido(LimitePresupuesto {
        id_categoria: "gasto:alimentacion".into(),
        monto: dec!(1000.00),
        umbral: 80,
        desde: "2026-11".into(),
    })];
    // Existen EUR->USD y USD->VES, pero NO existe tasa directa ni inversa EUR<->VES
    let tasas = vec![
        Tasa {
            id: "t-1".into(),
            moneda_origen: "EUR".into(),
            moneda_destino: "USD".into(),
            valor: dec!(1.10),
            fecha: "2026-11-01".into(),
            fuente: "BCE".into(),
        },
        Tasa {
            id: "t-2".into(),
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: dec!(887.00),
            fecha: "2026-11-01".into(),
            fuente: "BCV".into(),
        },
    ];
    let movimientos = vec![crear_gasto(
        "m-eur",
        "sub:restaurantes",
        dec!(20.00),
        "EUR",
        "2026-11-05",
        "Almuerzo",
    )];

    let ctx = ContextoPresupuesto {
        moneda_base: "VES",
        catalogo_monedas: &monedas,
        categorias: &categorias,
        historial_limites: &historial,
        movimientos: &movimientos,
        ajustes: &[],
        tasas: &tasas,
    };

    let ResultadoAvance::TasaFaltante(sin_tasa) =
        calcular_avance_mes("gasto:alimentacion", "2026-11", &ctx)
    else {
        panic!("sin tasa directa ni inversa EUR<->VES debe informar tasa faltante");
    };
    assert_eq!(
        sin_tasa.faltantes,
        vec![TasaFaltante {
            moneda_origen: "EUR".into(),
            moneda_destino: "VES".into(),
            fecha: "2026-11-05".into(),
        }]
    );
}

// ── 5. Tasa faltante: informa cuál falta sin porcentaje incorrecto y no bloquea registro ──

#[test]
fn tasa_faltante_informa_par_y_fecha_y_no_bloquea_registro() {
    let monedas = Moneda::catalogo();
    let categorias = categorias_ejemplo();
    let historial = vec![CambioLimitePresupuesto::Definido(LimitePresupuesto {
        id_categoria: "gasto:alimentacion".into(),
        monto: dec!(60000.00),
        umbral: 80,
        desde: "2026-11".into(),
    })];

    let mov_local = crear_gasto(
        "m-1",
        "sub:mercado",
        dec!(20000.00),
        "VES",
        "2026-11-03",
        "Mercado",
    );
    let mov_sin_tasa = crear_gasto(
        "m-2",
        "sub:restaurantes",
        dec!(50.00),
        "USD",
        "2026-11-10",
        "Cena sin tasa",
    );

    // Registrar un gasto sin tasa NUNCA bloquea ni entra en pánico: simplemente no emite aviso.
    let ctx_previo = ContextoPresupuesto {
        moneda_base: "VES",
        catalogo_monedas: &monedas,
        categorias: &categorias,
        historial_limites: &historial,
        movimientos: std::slice::from_ref(&mov_local),
        ajustes: &[],
        tasas: &[],
    };
    let avisos = detectar_cruces_al_registrar(&mov_sin_tasa, &ctx_previo);
    assert!(avisos.is_empty());

    // Al consultar el avance del mes, informa exactamente la tasa faltante sin porcentaje parcial.
    let movs_despues = vec![mov_local.clone(), mov_sin_tasa];
    let ctx_despues = ContextoPresupuesto {
        moneda_base: "VES",
        catalogo_monedas: &monedas,
        categorias: &categorias,
        historial_limites: &historial,
        movimientos: &movs_despues,
        ajustes: &[],
        tasas: &[],
    };
    let res = calcular_avance_mes("gasto:alimentacion", "2026-11", &ctx_despues);
    match res {
        ResultadoAvance::TasaFaltante(info) => {
            assert_eq!(info.limite, dec!(60000.00));
            assert_eq!(info.umbral, 80);
            assert_eq!(
                info.faltantes,
                vec![TasaFaltante {
                    moneda_origen: "USD".into(),
                    moneda_destino: "VES".into(),
                    fecha: "2026-11-10".into(),
                }]
            );
        }
        otro => panic!("Se esperaba ResultadoAvance::TasaFaltante, se obtuvo {otro:?}"),
    }
}

// ── 6. Cruce exacto del umbral y límite con decimales exactos (INV-03) ──

#[test]
fn cruce_exacto_del_umbral_y_limite_tabla_de_fronteras() {
    let casos = [
        // (gastado, limite, umbral, porcentaje_mostrado, estado_esperado, excedido_esperado)
        (
            dec!(799.99),
            dec!(1000.00),
            80u32,
            80u32, // redondeado a 80%, pero exacto < 800.00 -> EnOrden
            EstadoPresupuesto::EnOrden,
            None,
        ),
        (
            dec!(800.00),
            dec!(1000.00),
            80,
            80, // exacto == 800.00 -> CercaDelLimite
            EstadoPresupuesto::CercaDelLimite,
            None,
        ),
        (
            dec!(1000.00),
            dec!(1000.00),
            80,
            100, // exacto == límite -> CercaDelLimite (sin pasar el límite)
            EstadoPresupuesto::CercaDelLimite,
            None,
        ),
        (
            dec!(1000.01),
            dec!(1000.00),
            80,
            100, // redondeado a 100%, pero exacto > 1000.00 -> Excedido por 0.01
            EstadoPresupuesto::Excedido,
            Some(dec!(0.01)),
        ),
        // Umbral fraccionario no entero: 33% de 333.33 = 109.9989
        (
            dec!(109.99),
            dec!(333.33),
            33,
            33,
            EstadoPresupuesto::EnOrden,
            None,
        ),
        (
            dec!(110.00),
            dec!(333.33),
            33,
            33,
            EstadoPresupuesto::CercaDelLimite,
            None,
        ),
    ];

    for (gastado, limite, umbral, pct_esperado, estado_esperado, exc_esperado) in casos {
        assert_eq!(calcular_porcentaje_mostrado(gastado, limite), pct_esperado);
        assert_eq!(
            clasificar_estado(gastado, limite, umbral),
            (estado_esperado, exc_esperado)
        );
    }
}

// ── 7. Tasa nueva posterior no altera gastos anteriores, pero sí gastos posteriores ──

#[test]
fn tasa_nueva_no_altera_gastos_anteriores_pero_aplica_a_posteriores() {
    let monedas = Moneda::catalogo();
    let categorias = categorias_ejemplo();
    let historial = vec![CambioLimitePresupuesto::Definido(LimitePresupuesto {
        id_categoria: "gasto:alimentacion".into(),
        monto: dec!(100000.00),
        umbral: 80,
        desde: "2026-11".into(),
    })];
    let tasas = vec![
        Tasa {
            id: "t-01".into(),
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: dec!(887.00),
            fecha: "2026-11-01".into(),
            fuente: "BCV".into(),
        },
        Tasa {
            id: "t-20".into(),
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: dec!(900.00),
            fecha: "2026-11-20".into(),
            fuente: "BCV".into(),
        },
    ];
    let movimientos = vec![
        // 10/11 usa tasa del 01/11: 30 * 887 = 26.610,00
        crear_gasto(
            "m-1",
            "sub:restaurantes",
            dec!(30.00),
            "USD",
            "2026-11-10",
            "Pizza",
        ),
        // 21/11 usa tasa del 20/11: 10 * 900 = 9.000,00
        crear_gasto(
            "m-2",
            "sub:restaurantes",
            dec!(10.00),
            "USD",
            "2026-11-21",
            "Hamburguesa",
        ),
    ];

    let ctx = ContextoPresupuesto {
        moneda_base: "VES",
        catalogo_monedas: &monedas,
        categorias: &categorias,
        historial_limites: &historial,
        movimientos: &movimientos,
        ajustes: &[],
        tasas: &tasas,
    };
    let ResultadoAvance::Calculado(avance) =
        calcular_avance_mes("gasto:alimentacion", "2026-11", &ctx)
    else {
        panic!("debe calcular avance con tasas históricas");
    };
    assert_eq!(avance.gastado_mostrado, dec!(35610.00)); // 26.610 + 9.000
}

// ── 8. Historial de límites entre meses, partes de grupo e ingresos excluidos ──

#[test]
fn historial_limites_entre_meses_partes_de_grupo_y_sin_ingresos() {
    let monedas = Moneda::catalogo();
    let categorias = categorias_ejemplo();
    let historial = vec![
        CambioLimitePresupuesto::Definido(LimitePresupuesto {
            id_categoria: "gasto:otros".into(),
            monto: dec!(200.00),
            umbral: 80,
            desde: "2026-10".into(),
        }),
        CambioLimitePresupuesto::Definido(LimitePresupuesto {
            id_categoria: "gasto:otros".into(),
            monto: dec!(300.00),
            umbral: 80,
            desde: "2026-11".into(),
        }),
        CambioLimitePresupuesto::Quitado(LimitePresupuestoQuitado {
            id_categoria: "gasto:otros".into(),
            desde: "2026-12".into(),
        }),
    ];

    // Verificar resolución directa
    assert_eq!(
        resolver_limite_vigente(&historial, "gasto:otros", "2026-10")
            .unwrap()
            .monto,
        dec!(200.00)
    );
    assert_eq!(
        resolver_limite_vigente(&historial, "gasto:otros", "2026-11")
            .unwrap()
            .monto,
        dec!(300.00)
    );
    assert!(resolver_limite_vigente(&historial, "gasto:otros", "2026-12").is_none());

    // Parte de gasto de grupo (en "gasto:otros" por defecto) + un ingreso (que NO debe contar)
    let parte_oct = GastoDeGrupoAplicado {
        id_evento_servidor: "srv-oct".into(),
        id_grupo: "grp-1".into(),
        id_gasto: "g-1".into(),
        id_cuenta: "cta-USD".into(),
        monto: dec!(180.00),
        moneda: moneda("USD"),
        fecha: "2026-10-15".into(),
        concepto: "Viaje · Hotel".into(),
        incluye_redondeo: false,
        id_categoria: "gasto:otros".into(),
    }
    .como_movimiento();

    let parte_nov = GastoDeGrupoAplicado {
        id_evento_servidor: "srv-nov".into(),
        id_grupo: "grp-1".into(),
        id_gasto: "g-2".into(),
        id_cuenta: "cta-USD".into(),
        monto: dec!(180.00),
        moneda: moneda("USD"),
        fecha: "2026-11-15".into(),
        concepto: "Viaje · Comida".into(),
        incluye_redondeo: false,
        id_categoria: "gasto:otros".into(),
    }
    .como_movimiento();

    let ingreso_nov = Movimiento {
        id: "m-ing".into(),
        id_cuenta: "cta-USD".into(),
        tipo: TipoMovimiento::Ingreso,
        monto: Monto::crear(dec!(500.00), moneda("USD")).expect("monto válido"),
        fecha: "2026-11-16".into(),
        id_categoria: "gasto:otros".into(),
        nota: Some("Reembolso".into()),
        estado: EstadoMovimiento::Vigente,
    };

    let movimientos = vec![
        Movimiento {
            id: parte_oct.id_movimiento,
            id_cuenta: parte_oct.id_cuenta,
            tipo: parte_oct.tipo,
            monto: Monto::crear(parte_oct.monto, parte_oct.moneda).expect("monto válido"),
            fecha: parte_oct.fecha,
            id_categoria: parte_oct.id_categoria,
            nota: parte_oct.nota,
            estado: EstadoMovimiento::Vigente,
        },
        Movimiento {
            id: parte_nov.id_movimiento,
            id_cuenta: parte_nov.id_cuenta,
            tipo: parte_nov.tipo,
            monto: Monto::crear(parte_nov.monto, parte_nov.moneda).expect("monto válido"),
            fecha: parte_nov.fecha,
            id_categoria: parte_nov.id_categoria,
            nota: parte_nov.nota,
            estado: EstadoMovimiento::Vigente,
        },
        ingreso_nov.clone(),
    ];

    let ctx = ContextoPresupuesto {
        moneda_base: "USD",
        catalogo_monedas: &monedas,
        categorias: &categorias,
        historial_limites: &historial,
        movimientos: &movimientos,
        ajustes: &[],
        tasas: &[],
    };

    // En octubre el límite era 200: 180 / 200 = 90% -> CercaDelLimite
    let ResultadoAvance::Calculado(oct) = calcular_avance_mes("gasto:otros", "2026-10", &ctx)
    else {
        panic!("octubre debe conservar su límite de 200");
    };
    assert_eq!(oct.limite, dec!(200.00));
    assert_eq!(oct.porcentaje_mostrado, 90);
    assert_eq!(oct.estado, EstadoPresupuesto::CercaDelLimite);

    // En noviembre el límite cambió a 300: 180 / 300 = 60% -> EnOrden (y el ingreso no cuenta)
    let ResultadoAvance::Calculado(nov) = calcular_avance_mes("gasto:otros", "2026-11", &ctx)
    else {
        panic!("noviembre debe usar su límite de 300");
    };
    assert_eq!(nov.limite, dec!(300.00));
    assert_eq!(nov.gastado_mostrado, dec!(180.00));
    assert_eq!(nov.porcentaje_mostrado, 60);
    assert_eq!(nov.estado, EstadoPresupuesto::EnOrden);

    // En diciembre el límite fue quitado -> SinLimite
    assert_eq!(
        calcular_avance_mes("gasto:otros", "2026-12", &ctx),
        ResultadoAvance::SinLimite
    );

    // Un ingreso nunca dispara avisos
    assert!(detectar_cruces_al_registrar(&ingreso_nov, &ctx).is_empty());
}

// ── 9. Listado consolidado de avances vigentes del mes ──

#[test]
fn calcular_avances_del_mes_omite_sin_limite_y_conserva_calculados_y_sin_tasa() {
    let monedas = Moneda::catalogo();
    let categorias = categorias_ejemplo();
    let historial = vec![
        CambioLimitePresupuesto::Definido(LimitePresupuesto {
            id_categoria: "gasto:alimentacion".into(),
            monto: dec!(1000.00),
            umbral: 80,
            desde: "2026-11".into(),
        }),
        CambioLimitePresupuesto::Definido(LimitePresupuesto {
            id_categoria: "gasto:transporte".into(),
            monto: dec!(500.00),
            umbral: 80,
            desde: "2026-11".into(),
        }),
        CambioLimitePresupuesto::Definido(LimitePresupuesto {
            id_categoria: "gasto:otros".into(),
            monto: dec!(100.00),
            umbral: 80,
            desde: "2026-10".into(),
        }),
        CambioLimitePresupuesto::Quitado(LimitePresupuestoQuitado {
            id_categoria: "gasto:otros".into(),
            desde: "2026-11".into(),
        }),
    ];

    let movimientos = vec![
        crear_gasto(
            "m-1",
            "sub:mercado",
            dec!(250.00),
            "USD",
            "2026-11-05",
            "Mercado",
        ),
        // Transporte tiene un gasto en EUR sin tasa
        crear_gasto(
            "m-2",
            "sub:gasolina",
            dec!(30.00),
            "EUR",
            "2026-11-06",
            "Gasolina",
        ),
    ];

    let ctx = ContextoPresupuesto {
        moneda_base: "USD",
        catalogo_monedas: &monedas,
        categorias: &categorias,
        historial_limites: &historial,
        movimientos: &movimientos,
        ajustes: &[],
        tasas: &[],
    };

    let avances = calcular_avances_del_mes("2026-11", &ctx);
    assert_eq!(avances.len(), 2);
    assert!(
        matches!(&avances[0], ResultadoAvance::Calculado(a) if a.id_categoria == "gasto:alimentacion")
    );
    assert!(
        matches!(&avances[1], ResultadoAvance::TasaFaltante(s) if s.id_categoria == "gasto:transporte")
    );
}
