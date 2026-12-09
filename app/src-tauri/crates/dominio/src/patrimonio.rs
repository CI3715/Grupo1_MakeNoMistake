//! Evolución del patrimonio al cierre de cada mes y composición por moneda (Entrega 10).
//!
//! Reglas (100 % locales, síncronas y con decimales exactos: INV-02, INV-03, INV-16):
//! - Se calculan los `meses` cierres que terminan en el mes de `fecha_consulta`, del más
//!   antiguo al más reciente. El último cierre usa `fecha_consulta`; los demás, el último día
//!   de su mes.
//! - El saldo de cada cuenta en un cierre es su saldo inicial más los movimientos y las
//!   correcciones con fecha igual o anterior al cierre. Las cuentas creadas después del cierre
//!   no cuentan todavía, y las correcciones empiezan a contar cuando existen el movimiento
//!   original y la corrección.
//! - Cada moneda se convierte a la moneda base con la tasa de la fecha del cierre (directa o
//!   inversa, nunca cruzada). Si falta una tasa, ese cierre no muestra total y dice cuál falta;
//!   nunca se publica un patrimonio incorrecto.
//! - `por_moneda` repite la composición en `fecha_consulta`: saldo en su moneda, equivalente
//!   en moneda base y las tasas que falten.
//!
//! Rendimiento: los movimientos y las correcciones se ordenan una sola vez y se recorren con
//! un puntero por cierre; no se recalcula el saldo de cada cuenta desde cero en cada mes.

use std::collections::{HashMap, HashSet};

use rust_decimal::Decimal;

use crate::evolucion::{Valorador, meses_hacia_atras};
pub use crate::presupuestos::TasaFaltante;
use crate::{EstadoMovimiento, Moneda, Movimiento, Tasa, TipoMovimiento};

/// Cuenta que participa en la evolución del patrimonio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CuentaParaPatrimonio {
    pub id: String,
    pub moneda: Moneda,
    pub saldo_inicial: Decimal,
    /// Fecha en la que se creó la cuenta (`AAAA-MM-DD`).
    pub fecha_creacion: String,
}

/// Corrección de un movimiento, con la fecha en la que entró al libro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AjusteFechado {
    pub id_movimiento_original: String,
    pub fecha: String,
    pub efecto: Decimal,
}

/// Lo que se pide a la evolución del patrimonio. La fecha ya viene validada.
#[derive(Debug, Clone, Copy)]
pub struct ConsultaEvolucionPatrimonio<'a> {
    pub fecha_consulta: &'a str,
    /// Cantidad de cierres mensuales (al menos 1).
    pub meses: usize,
    /// `None`: todas las cuentas.
    pub cuenta_id: Option<&'a str>,
}

/// Datos del libro que necesita la evolución del patrimonio.
#[derive(Debug, Clone, Copy)]
pub struct ContextoEvolucionPatrimonio<'a> {
    pub moneda_base: &'a str,
    pub cuentas: &'a [CuentaParaPatrimonio],
    pub movimientos: &'a [Movimiento],
    pub ajustes: &'a [AjusteFechado],
    pub tasas: &'a [Tasa],
}

/// Patrimonio total al cierre de un mes, en la moneda base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CierreMesPatrimonio {
    /// `AAAA-MM`.
    pub mes: String,
    /// `AAAA-MM-DD`: último día del mes, o `fecha_consulta` en el último cierre.
    pub fecha_cierre: String,
    /// Total exacto en moneda base; `None` si falta alguna tasa del cierre.
    pub total: Option<Decimal>,
    /// Tasas que faltan para valorar alguna moneda del cierre.
    pub faltantes: Vec<TasaFaltante>,
}

/// Composición del patrimonio de una moneda a `fecha_consulta`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposicionMoneda {
    pub moneda: String,
    pub decimales: u32,
    /// Saldo exacto en la moneda original.
    pub saldo: Decimal,
    /// Equivalente exacto en moneda base; `None` si falta la tasa.
    pub en_moneda_base: Option<Decimal>,
    pub faltantes: Vec<TasaFaltante>,
}

/// Resultado de la evolución del patrimonio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvolucionPatrimonio {
    pub moneda_base: String,
    pub fecha_consulta: String,
    pub cuenta_id: Option<String>,
    /// Del cierre más antiguo al más reciente.
    pub meses: Vec<CierreMesPatrimonio>,
    /// Composición en `fecha_consulta`, una fila por moneda.
    pub por_moneda: Vec<ComposicionMoneda>,
}

/// Evento de saldo: lo que suma o resta a una cuenta en una fecha.
struct Evento {
    fecha: String,
    cuenta_id: String,
    delta: Decimal,
}

/// Calcula la evolución del patrimonio de `consulta` con los datos de `ctx`.
pub fn calcular_evolucion_patrimonio(
    consulta: ConsultaEvolucionPatrimonio<'_>,
    ctx: &ContextoEvolucionPatrimonio<'_>,
) -> EvolucionPatrimonio {
    let hasta_mes = consulta
        .fecha_consulta
        .get(..7)
        .unwrap_or(consulta.fecha_consulta);
    let meses = meses_hacia_atras(hasta_mes, consulta.meses.max(1));

    let cuentas: Vec<&CuentaParaPatrimonio> = ctx
        .cuentas
        .iter()
        .filter(|c| consulta.cuenta_id.is_none_or(|id| c.id == id))
        .filter(|c| c.fecha_creacion.as_str() <= consulta.fecha_consulta)
        .collect();
    let ids_cuentas: HashSet<&str> = cuentas.iter().map(|c| c.id.as_str()).collect();

    let originales: HashMap<&str, &Movimiento> =
        ctx.movimientos.iter().map(|m| (m.id.as_str(), m)).collect();

    let mut eventos: Vec<Evento> = Vec::with_capacity(ctx.movimientos.len() + cuentas.len());
    for c in &cuentas {
        eventos.push(Evento {
            fecha: c.fecha_creacion.clone(),
            cuenta_id: c.id.clone(),
            delta: c.saldo_inicial,
        });
    }
    for m in ctx.movimientos {
        if !ids_cuentas.contains(m.id_cuenta.as_str())
            || matches!(m.estado, EstadoMovimiento::Ajuste { .. })
        {
            continue;
        }
        let delta = match m.tipo {
            TipoMovimiento::Ingreso => m.monto.cantidad(),
            TipoMovimiento::Gasto => -m.monto.cantidad(),
        };
        eventos.push(Evento {
            fecha: m.fecha.clone(),
            cuenta_id: m.id_cuenta.clone(),
            delta,
        });
    }
    for a in ctx.ajustes {
        let Some(original) = originales.get(a.id_movimiento_original.as_str()) else {
            continue;
        };
        if !ids_cuentas.contains(original.id_cuenta.as_str()) {
            continue;
        }
        // La corrección cuenta cuando existen el original y la corrección.
        let fecha = if original.fecha.as_str() > a.fecha.as_str() {
            original.fecha.clone()
        } else {
            a.fecha.clone()
        };
        eventos.push(Evento {
            fecha,
            cuenta_id: original.id_cuenta.clone(),
            delta: a.efecto,
        });
    }
    eventos.sort_by(|a, b| a.fecha.cmp(&b.fecha));

    let mut valorador = Valorador::nuevo(ctx.moneda_base, ctx.tasas);
    let mut saldos: HashMap<String, Decimal> = HashMap::new();
    let mut indice_evento = 0;
    let mut cierres = Vec::with_capacity(meses.len());
    let mut por_moneda = Vec::new();

    for (i, mes) in meses.iter().enumerate() {
        let ultimo = i + 1 == meses.len();
        let fecha_cierre = if ultimo {
            consulta.fecha_consulta.to_string()
        } else {
            ultimo_dia_del_mes(mes)
        };

        while indice_evento < eventos.len()
            && eventos[indice_evento].fecha.as_str() <= fecha_cierre.as_str()
        {
            let evento = &eventos[indice_evento];
            *saldos.entry(evento.cuenta_id.clone()).or_default() += evento.delta;
            indice_evento += 1;
        }

        let (total, faltantes, composicion) =
            composicion_a_fecha(&saldos, &cuentas, &fecha_cierre, &mut valorador);
        if ultimo {
            por_moneda = composicion;
        }
        cierres.push(CierreMesPatrimonio {
            mes: mes.clone(),
            fecha_cierre,
            total,
            faltantes,
        });
    }

    EvolucionPatrimonio {
        moneda_base: ctx.moneda_base.to_string(),
        fecha_consulta: consulta.fecha_consulta.to_string(),
        cuenta_id: consulta.cuenta_id.map(str::to_string),
        meses: cierres,
        por_moneda,
    }
}

/// Agrupa los saldos por moneda a `fecha` y los convierte a la moneda base.
fn composicion_a_fecha(
    saldos: &HashMap<String, Decimal>,
    cuentas: &[&CuentaParaPatrimonio],
    fecha: &str,
    valorador: &mut Valorador<'_>,
) -> (Option<Decimal>, Vec<TasaFaltante>, Vec<ComposicionMoneda>) {
    let mut orden: Vec<(String, u32)> = Vec::new();
    let mut sumas: HashMap<String, Decimal> = HashMap::new();

    for c in cuentas {
        if c.fecha_creacion.as_str() > fecha {
            continue;
        }
        let codigo = c.moneda.codigo.clone();
        if !sumas.contains_key(&codigo) {
            orden.push((codigo.clone(), c.moneda.decimales));
        }
        *sumas.entry(codigo).or_default() += saldos.get(&c.id).copied().unwrap_or_default();
    }

    let mut total = Decimal::ZERO;
    let mut faltantes = Vec::new();
    let mut filas = Vec::with_capacity(orden.len());

    for (moneda, decimales) in orden {
        let saldo = sumas[&moneda];
        let mut faltantes_fila = Vec::new();
        let en_moneda_base = match valorador.valorar(saldo, &moneda, fecha) {
            Ok(valor) => Some(valor),
            Err(faltante) => {
                faltantes_fila.push(faltante.clone());
                faltantes.push(faltante);
                None
            }
        };
        if let Some(valor) = en_moneda_base {
            total += valor;
        }
        filas.push(ComposicionMoneda {
            moneda,
            decimales,
            saldo,
            en_moneda_base,
            faltantes: faltantes_fila,
        });
    }

    let total = faltantes.is_empty().then_some(total);
    (total, faltantes, filas)
}

/// Último día del mes `AAAA-MM`, teniendo en cuenta los años bisiestos.
pub fn ultimo_dia_del_mes(mes: &str) -> String {
    let anio = mes.get(..4).and_then(|s| s.parse::<i32>().ok());
    let numero = mes.get(5..7).and_then(|s| s.parse::<u32>().ok());
    match (anio, numero) {
        (Some(a), Some(m)) if (1..=12).contains(&m) => {
            let dias = match m {
                1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
                4 | 6 | 9 | 11 => 30,
                2 if es_bisiesto(a) => 29,
                2 => 28,
                _ => 0,
            };
            format!("{a:04}-{m:02}-{dias:02}")
        }
        _ => mes.to_string(),
    }
}

fn es_bisiesto(anio: i32) -> bool {
    (anio % 4 == 0 && anio % 100 != 0) || anio % 400 == 0
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::Monto;
    use std::str::FromStr;

    fn decimal(texto: &str) -> Decimal {
        Decimal::from_str(texto).unwrap()
    }

    fn moneda(codigo: &str) -> Moneda {
        Moneda::por_codigo(codigo).unwrap()
    }

    fn cuenta(id: &str, codigo: &str, saldo: &str, fecha: &str) -> CuentaParaPatrimonio {
        CuentaParaPatrimonio {
            id: id.to_string(),
            moneda: moneda(codigo),
            saldo_inicial: decimal(saldo),
            fecha_creacion: fecha.to_string(),
        }
    }

    fn movimiento(
        id: &str,
        cuenta: &str,
        tipo: TipoMovimiento,
        monto: &str,
        fecha: &str,
        codigo: &str,
    ) -> Movimiento {
        Movimiento {
            id: id.to_string(),
            id_cuenta: cuenta.to_string(),
            tipo,
            monto: Monto::crear(decimal(monto), moneda(codigo)).unwrap(),
            fecha: fecha.to_string(),
            id_categoria: "gasto:otros".to_string(),
            nota: None,
            estado: EstadoMovimiento::Vigente,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn calcular(
        cuentas: &[CuentaParaPatrimonio],
        movimientos: &[Movimiento],
        ajustes: &[AjusteFechado],
        tasas: &[Tasa],
        base: &str,
        fecha: &str,
        meses: usize,
        cuenta_id: Option<&str>,
    ) -> EvolucionPatrimonio {
        calcular_evolucion_patrimonio(
            ConsultaEvolucionPatrimonio {
                fecha_consulta: fecha,
                meses,
                cuenta_id,
            },
            &ContextoEvolucionPatrimonio {
                moneda_base: base,
                cuentas,
                movimientos,
                ajustes,
                tasas,
            },
        )
    }

    #[test]
    fn el_ultimo_cierre_usa_la_fecha_de_consulta_y_los_demas_el_ultimo_dia() {
        assert_eq!(ultimo_dia_del_mes("2026-02"), "2026-02-28");
        assert_eq!(ultimo_dia_del_mes("2024-02"), "2024-02-29");
        assert_eq!(ultimo_dia_del_mes("2026-04"), "2026-04-30");

        let cuentas = [cuenta("c1", "USD", "100.00", "2026-01-01")];
        let evo = calcular(&cuentas, &[], &[], &[], "USD", "2026-03-15", 3, None);
        let fechas: Vec<&str> = evo.meses.iter().map(|m| m.fecha_cierre.as_str()).collect();
        assert_eq!(fechas, ["2026-01-31", "2026-02-28", "2026-03-15"]);
        assert_eq!(evo.por_moneda[0].saldo, decimal("100.00"));
    }

    #[test]
    fn suma_las_monedas_en_la_moneda_base_con_la_tasa_del_cierre() {
        let cuentas = [
            cuenta("ves", "VES", "88700.00", "2026-10-01"),
            cuenta("usd", "USD", "200.00", "2026-10-01"),
        ];
        let tasas = [Tasa {
            id: "t1".into(),
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: decimal("887.00"),
            fecha: "2026-10-20".into(),
            fuente: "BCV".into(),
        }];
        let evo = calcular(&cuentas, &[], &[], &tasas, "VES", "2026-10-23", 1, None);
        assert_eq!(evo.meses[0].total, Some(decimal("266100.00")));
        assert!(evo.meses[0].faltantes.is_empty());
        let por_moneda: Vec<_> = evo
            .por_moneda
            .iter()
            .map(|m| (m.moneda.as_str(), m.saldo, m.en_moneda_base))
            .collect();
        assert_eq!(
            por_moneda,
            vec![
                ("VES", decimal("88700.00"), Some(decimal("88700.00"))),
                ("USD", decimal("200.00"), Some(decimal("177400.00"))),
            ]
        );
    }

    #[test]
    fn si_falta_una_tasa_el_cierre_no_muestra_total_y_dice_cual_falta() {
        let cuentas = [cuenta("usdt", "USDT", "50.00", "2026-10-01")];
        let evo = calcular(&cuentas, &[], &[], &[], "USD", "2026-10-23", 1, None);
        assert_eq!(evo.meses[0].total, None);
        assert_eq!(
            evo.meses[0].faltantes,
            vec![TasaFaltante {
                moneda_origen: "USDT".into(),
                moneda_destino: "USD".into(),
                fecha: "2026-10-23".into(),
            }]
        );
        assert_eq!(evo.por_moneda[0].en_moneda_base, None);
        assert_eq!(evo.por_moneda[0].saldo, decimal("50.00"));
    }

    #[test]
    fn la_composicion_agrupa_las_cuentas_de_la_misma_moneda() {
        let cuentas = [
            cuenta("a", "USD", "100.00", "2026-10-01"),
            cuenta("b", "USD", "25.50", "2026-10-01"),
            cuenta("c", "EUR", "10.00", "2026-10-01"),
        ];
        let tasas = [Tasa {
            id: "t1".into(),
            moneda_origen: "EUR".into(),
            moneda_destino: "USD".into(),
            valor: decimal("1.20"),
            fecha: "2026-10-01".into(),
            fuente: "manual".into(),
        }];
        let evo = calcular(&cuentas, &[], &[], &tasas, "USD", "2026-10-23", 1, None);
        assert_eq!(evo.por_moneda.len(), 2);
        assert_eq!(evo.por_moneda[0].moneda, "USD");
        assert_eq!(evo.por_moneda[0].saldo, decimal("125.50"));
        assert_eq!(evo.por_moneda[1].moneda, "EUR");
        assert_eq!(evo.por_moneda[1].en_moneda_base, Some(decimal("12.00")));
        assert_eq!(evo.meses[0].total, Some(decimal("137.50")));
    }

    #[test]
    fn una_correccion_cuenta_desde_su_fecha_y_no_antes() {
        let cuentas = [cuenta("c1", "USD", "1000.00", "2026-01-01")];
        let movimientos = [movimiento(
            "m1",
            "c1",
            TipoMovimiento::Gasto,
            "100.00",
            "2026-01-10",
            "USD",
        )];
        let ajustes = [AjusteFechado {
            id_movimiento_original: "m1".into(),
            fecha: "2026-02-05".into(),
            efecto: decimal("20.00"),
        }];
        let evo = calcular(
            &cuentas,
            &movimientos,
            &ajustes,
            &[],
            "USD",
            "2026-02-28",
            2,
            None,
        );
        assert_eq!(evo.meses[0].total, Some(decimal("900.00")));
        assert_eq!(evo.meses[1].total, Some(decimal("920.00")));
    }

    #[test]
    fn las_cuentas_creadas_despues_del_cierre_no_cuentan_y_se_puede_filtrar_una() {
        let cuentas = [
            cuenta("vieja", "USD", "100.00", "2026-01-05"),
            cuenta("nueva", "USD", "400.00", "2026-03-01"),
            cuenta("otra", "USD", "7.00", "2026-01-01"),
        ];
        let evo = calcular(&cuentas, &[], &[], &[], "USD", "2026-03-31", 3, None);
        assert_eq!(evo.meses[0].total, Some(decimal("107.00")));
        assert_eq!(evo.meses[1].total, Some(decimal("107.00")));
        assert_eq!(evo.meses[2].total, Some(decimal("507.00")));

        let solo_otra = calcular(
            &cuentas,
            &[],
            &[],
            &[],
            "USD",
            "2026-03-31",
            3,
            Some("otra"),
        );
        assert_eq!(solo_otra.meses[2].total, Some(decimal("7.00")));
        assert_eq!(solo_otra.por_moneda[0].saldo, decimal("7.00"));
    }

    #[test]
    fn los_movimientos_posteriores_al_cierre_no_cuentan() {
        let cuentas = [cuenta("c1", "USD", "100.00", "2026-01-01")];
        let movimientos = [
            movimiento(
                "m1",
                "c1",
                TipoMovimiento::Ingreso,
                "10.00",
                "2026-01-15",
                "USD",
            ),
            movimiento(
                "m2",
                "c1",
                TipoMovimiento::Gasto,
                "5.00",
                "2026-02-10",
                "USD",
            ),
        ];
        let evo = calcular(
            &cuentas,
            &movimientos,
            &[],
            &[],
            "USD",
            "2026-02-20",
            2,
            None,
        );
        assert_eq!(evo.meses[0].total, Some(decimal("110.00")));
        assert_eq!(evo.meses[1].total, Some(decimal("105.00")));
    }
}
