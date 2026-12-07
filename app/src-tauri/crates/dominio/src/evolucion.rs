//! Evolución mensual de ingresos, gastos y neto (Entrega 10).
//!
//! Reglas (100 % locales, síncronas y con decimales exactos: INV-02, INV-03, INV-16):
//! - Se calculan los `meses` meses calendario que terminan en `hasta_mes` (incluido), del
//!   más antiguo al más reciente. Un mes sin movimientos aparece con ceros.
//! - Cuentan los ingresos y los gastos vigentes con sus correcciones aplicadas (INV-04); las
//!   partes de gastos de grupo cuentan como gasto. Con una cuenta elegida, solo los suyos.
//! - Las transferencias entre cuentas propias **no** cuentan: no son ingreso ni gasto. Hoy el
//!   libro no tiene un tipo de movimiento de transferencia (solo `Ingreso` y `Gasto`), así que
//!   no hay nada que excluir; si se agrega, se descarta en [`cuenta_en_la_evolucion`].
//! - Cada movimiento se valora en la moneda base con la tasa de su propia fecha (directa más
//!   reciente `<= fecha`, o inversa; nunca cruzadas). Si falta una tasa, el mes dice cuál
//!   falta y no muestra un total incorrecto: el lado afectado (ingresos o gastos) y el neto
//!   quedan en `None`. Los totales del período tampoco se muestran.
//! - Se suma exacto y se redondea una sola vez, al mostrar.
//!
//! Rendimiento: un solo recorrido de los movimientos, las correcciones indexadas por
//! movimiento y la tasa de cada (moneda, fecha) buscada una sola vez ([`Valorador`]).

use std::collections::HashMap;

use rust_decimal::Decimal;

use crate::presupuestos::{TasaFaltante, redondear_para_mostrar, validar_mes};
use crate::{
    Ajuste, EstadoMovimiento, Moneda, Movimiento, Tasa, TasaUsada, TipoMovimiento,
    buscar_tasa_aplicable,
};

/// Meses por defecto de la evolución: un año hacia atrás contando el mes final.
pub const MESES_POR_DEFECTO: usize = 12;

/// Lo que se pide a la evolución. `hasta_mes` ya viene validado (`AAAA-MM`).
#[derive(Debug, Clone, Copy)]
pub struct ConsultaEvolucionMensual<'a> {
    pub hasta_mes: &'a str,
    /// Cantidad de meses (al menos 1).
    pub meses: usize,
    /// `None`: todas las cuentas.
    pub cuenta_id: Option<&'a str>,
}

/// Datos del libro que necesita la evolución.
#[derive(Debug, Clone, Copy)]
pub struct ContextoEvolucion<'a> {
    pub moneda_base: &'a str,
    pub catalogo_monedas: &'a [Moneda],
    pub movimientos: &'a [Movimiento],
    pub ajustes: &'a [Ajuste],
    pub tasas: &'a [Tasa],
}

/// Un monto exacto y su versión redondeada una sola vez para mostrar; `None` si falta una tasa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cifra {
    pub exacto: Option<Decimal>,
    pub mostrado: Option<Decimal>,
}

/// Ingresos, gastos y neto de un mes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MesEvolucion {
    /// `AAAA-MM`.
    pub mes: String,
    pub ingresos: Cifra,
    pub gastos: Cifra,
    /// `ingresos − gastos`, calculado con los exactos; `None` si falta alguna tasa del mes.
    pub neto: Cifra,
    /// Tasas que faltan para valorar algún movimiento del mes (sin repetir).
    pub faltantes: Vec<TasaFaltante>,
}

/// Resultado de la evolución mensual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvolucionMensual {
    pub desde_mes: String,
    pub hasta_mes: String,
    pub moneda_base: String,
    pub cuenta_id: Option<String>,
    /// Del más antiguo al más reciente.
    pub meses: Vec<MesEvolucion>,
    /// Totales del período; `None` si falta alguna tasa en algún mes.
    pub total_ingresos: Cifra,
    pub total_gastos: Cifra,
    pub total_neto: Cifra,
}

/// Los `meses` meses calendario que terminan en `hasta_mes` (`AAAA-MM`), del más antiguo al
/// más reciente. Devuelve una lista vacía si `hasta_mes` no es válido o `meses` es 0.
pub fn meses_hacia_atras(hasta_mes: &str, meses: usize) -> Vec<String> {
    if validar_mes(hasta_mes).is_err() {
        return Vec::new();
    }
    let (Ok(mut anio), Ok(mut mes)) = (
        hasta_mes[..4].parse::<i32>(),
        hasta_mes[5..7].parse::<u32>(),
    ) else {
        return Vec::new();
    };
    let mut lista = Vec::with_capacity(meses);
    for _ in 0..meses {
        if anio < 1 {
            break;
        }
        lista.push(format!("{anio:04}-{mes:02}"));
        if mes == 1 {
            anio -= 1;
            mes = 12;
        } else {
            mes -= 1;
        }
    }
    lista.reverse();
    lista
}

/// Valora montos en la moneda base con la tasa de su fecha, con las mismas reglas que
/// [`crate::presupuestos::valorar_gasto_en_fecha`], pero buscando la tasa de cada
/// (moneda, fecha) una sola vez: con 50.000 movimientos hay pocos cientos de pares distintos.
pub struct Valorador<'a> {
    moneda_base: &'a str,
    tasas: &'a [Tasa],
    cache: HashMap<(String, String), Option<TasaUsada>>,
}

impl<'a> Valorador<'a> {
    pub fn nuevo(moneda_base: &'a str, tasas: &'a [Tasa]) -> Self {
        Valorador {
            moneda_base,
            tasas,
            cache: HashMap::new(),
        }
    }

    /// `monto` (en `moneda`, del día `fecha`) expresado exacto en la moneda base.
    pub fn valorar(
        &mut self,
        monto: Decimal,
        moneda: &str,
        fecha: &str,
    ) -> Result<Decimal, TasaFaltante> {
        if moneda.eq_ignore_ascii_case(self.moneda_base) || monto.is_zero() {
            return Ok(monto);
        }
        let clave = (moneda.to_string(), fecha.to_string());
        let (base, tasas) = (self.moneda_base, self.tasas);
        let tasa = self
            .cache
            .entry(clave)
            .or_insert_with(|| buscar_tasa_aplicable(moneda, base, fecha, tasas));
        match tasa {
            Some(t) if t.es_inversa => Ok(monto / t.valor),
            Some(t) => Ok(monto * t.valor),
            None => Err(TasaFaltante {
                moneda_origen: moneda.trim().to_uppercase(),
                moneda_destino: base.trim().to_uppercase(),
                fecha: fecha.to_string(),
            }),
        }
    }
}

/// Suma de los efectos de las correcciones de cada movimiento original, indexada por id.
pub fn efectos_por_movimiento(ajustes: &[Ajuste]) -> HashMap<&str, Decimal> {
    let mut efectos: HashMap<&str, Decimal> = HashMap::new();
    for a in ajustes {
        *efectos
            .entry(a.id_movimiento_original.as_str())
            .or_default() += a.efecto;
    }
    efectos
}

/// Monto vigente de un movimiento tras sus correcciones (INV-04). El `efecto` es lo que la
/// corrección suma al saldo: en un gasto se resta del monto y en un ingreso se suma.
pub fn monto_vigente(movimiento: &Movimiento, efectos: &HashMap<&str, Decimal>) -> Decimal {
    let decimales = movimiento.moneda().decimales;
    let efecto = efectos
        .get(movimiento.id.as_str())
        .copied()
        .unwrap_or_default();
    let mut vigente = match movimiento.tipo {
        TipoMovimiento::Gasto => movimiento.monto.cantidad() - efecto,
        TipoMovimiento::Ingreso => movimiento.monto.cantidad() + efecto,
    };
    vigente.rescale(decimales);
    vigente
}

/// `true` si el movimiento entra en la evolución: no es una fila de ajuste (su efecto ya está
/// en el original) ni una transferencia entre cuentas propias.
pub fn cuenta_en_la_evolucion(movimiento: &Movimiento) -> bool {
    !matches!(movimiento.estado, EstadoMovimiento::Ajuste { .. })
}

#[derive(Default)]
struct Suma {
    exacto: Decimal,
    faltantes: Vec<TasaFaltante>,
}

impl Suma {
    fn sumar(&mut self, valor: Result<Decimal, TasaFaltante>) {
        match valor {
            Ok(v) => self.exacto += v,
            Err(f) => {
                if !self.faltantes.contains(&f) {
                    self.faltantes.push(f);
                }
            }
        }
    }

    fn exacto(&self) -> Option<Decimal> {
        self.faltantes.is_empty().then_some(self.exacto)
    }
}

fn cifra(exacto: Option<Decimal>, decimales: u32) -> Cifra {
    Cifra {
        exacto,
        mostrado: exacto.map(|v| redondear_para_mostrar(v, decimales)),
    }
}

/// Calcula la evolución mensual de `consulta` con los datos de `ctx`.
pub fn calcular_evolucion_mensual(
    consulta: ConsultaEvolucionMensual<'_>,
    ctx: &ContextoEvolucion<'_>,
) -> EvolucionMensual {
    let decimales = ctx
        .catalogo_monedas
        .iter()
        .find(|m| m.codigo.eq_ignore_ascii_case(ctx.moneda_base))
        .map(|m| m.decimales)
        .unwrap_or(2);
    let meses = meses_hacia_atras(consulta.hasta_mes, consulta.meses.max(1));
    let indice_mes: HashMap<&str, usize> = meses
        .iter()
        .enumerate()
        .map(|(i, m)| (m.as_str(), i))
        .collect();
    let efectos = efectos_por_movimiento(ctx.ajustes);
    let mut valorador = Valorador::nuevo(ctx.moneda_base, ctx.tasas);
    let mut ingresos: Vec<Suma> = meses.iter().map(|_| Suma::default()).collect();
    let mut gastos: Vec<Suma> = meses.iter().map(|_| Suma::default()).collect();

    for mov in ctx.movimientos {
        if !cuenta_en_la_evolucion(mov) || consulta.cuenta_id.is_some_and(|c| c != mov.id_cuenta) {
            continue;
        }
        let Some(&i) = mov.fecha.get(..7).and_then(|m| indice_mes.get(m)) else {
            continue;
        };
        let monto = monto_vigente(mov, &efectos);
        if monto.is_zero() {
            continue;
        }
        let valor = valorador.valorar(monto, &mov.moneda().codigo, &mov.fecha);
        match mov.tipo {
            TipoMovimiento::Ingreso => ingresos[i].sumar(valor),
            TipoMovimiento::Gasto => gastos[i].sumar(valor),
        }
    }

    let mut total_ing = Some(Decimal::ZERO);
    let mut total_gas = Some(Decimal::ZERO);
    let filas: Vec<MesEvolucion> = meses
        .iter()
        .zip(ingresos.into_iter().zip(gastos))
        .map(|(mes, (ing, gas))| {
            let (ei, eg) = (ing.exacto(), gas.exacto());
            total_ing = total_ing.zip(ei).map(|(t, v)| t + v);
            total_gas = total_gas.zip(eg).map(|(t, v)| t + v);
            let mut faltantes = ing.faltantes;
            for f in gas.faltantes {
                if !faltantes.contains(&f) {
                    faltantes.push(f);
                }
            }
            MesEvolucion {
                mes: mes.clone(),
                ingresos: cifra(ei, decimales),
                gastos: cifra(eg, decimales),
                neto: cifra(ei.zip(eg).map(|(i, g)| i - g), decimales),
                faltantes,
            }
        })
        .collect();

    EvolucionMensual {
        desde_mes: meses.first().cloned().unwrap_or_default(),
        hasta_mes: consulta.hasta_mes.to_string(),
        moneda_base: ctx.moneda_base.trim().to_uppercase(),
        cuenta_id: consulta.cuenta_id.map(str::to_string),
        meses: filas,
        total_ingresos: cifra(total_ing, decimales),
        total_gastos: cifra(total_gas, decimales),
        total_neto: cifra(total_ing.zip(total_gas).map(|(i, g)| i - g), decimales),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::Monto;
    use rust_decimal_macros::dec;

    fn mov(
        id: &str,
        cuenta: &str,
        tipo: TipoMovimiento,
        monto: Decimal,
        moneda: &str,
        fecha: &str,
    ) -> Movimiento {
        Movimiento {
            id: id.into(),
            id_cuenta: cuenta.into(),
            tipo,
            monto: Monto::crear(monto, Moneda::por_codigo(moneda).unwrap()).unwrap(),
            fecha: fecha.into(),
            id_categoria: "gasto:otros".into(),
            nota: None,
            estado: EstadoMovimiento::Vigente,
        }
    }

    fn gasto(id: &str, monto: Decimal, moneda: &str, fecha: &str) -> Movimiento {
        mov(id, "c1", TipoMovimiento::Gasto, monto, moneda, fecha)
    }

    fn ingreso(id: &str, monto: Decimal, moneda: &str, fecha: &str) -> Movimiento {
        mov(id, "c1", TipoMovimiento::Ingreso, monto, moneda, fecha)
    }

    fn tasa(origen: &str, destino: &str, valor: Decimal, fecha: &str) -> Tasa {
        Tasa {
            id: format!("{origen}-{destino}-{fecha}"),
            moneda_origen: origen.into(),
            moneda_destino: destino.into(),
            valor,
            fecha: fecha.into(),
            fuente: "BCV".into(),
        }
    }

    fn evolucion(
        movs: &[Movimiento],
        ajustes: &[Ajuste],
        tasas: &[Tasa],
        hasta: &str,
        meses: usize,
        cuenta: Option<&str>,
    ) -> EvolucionMensual {
        let monedas = Moneda::catalogo();
        calcular_evolucion_mensual(
            ConsultaEvolucionMensual {
                hasta_mes: hasta,
                meses,
                cuenta_id: cuenta,
            },
            &ContextoEvolucion {
                moneda_base: "USD",
                catalogo_monedas: &monedas,
                movimientos: movs,
                ajustes,
                tasas,
            },
        )
    }

    #[test]
    fn los_meses_hacia_atras_cruzan_el_cambio_de_anio() {
        assert_eq!(
            meses_hacia_atras("2026-02", 4),
            vec!["2025-11", "2025-12", "2026-01", "2026-02"]
        );
        assert_eq!(meses_hacia_atras("2026-11", 12).len(), 12);
        assert_eq!(meses_hacia_atras("2026-11", 12)[0], "2025-12");
        assert!(meses_hacia_atras("2026-13", 3).is_empty());
        assert!(meses_hacia_atras("2026-11", 0).is_empty());
    }

    #[test]
    fn calcula_ingresos_gastos_y_neto_de_cada_mes_con_meses_vacios_en_cero() {
        let movs = vec![
            ingreso("i1", dec!(1000.00), "USD", "2026-10-01"),
            gasto("g1", dec!(250.50), "USD", "2026-10-15"),
            gasto("g2", dec!(800.00), "USD", "2026-11-03"),
            // Fuera del rango: no cuentan.
            ingreso("i0", dec!(5.00), "USD", "2026-08-31"),
            gasto("g9", dec!(5.00), "USD", "2026-12-01"),
        ];
        let e = evolucion(&movs, &[], &[], "2026-11", 3, None);
        assert_eq!(e.desde_mes, "2026-09");
        assert_eq!(e.hasta_mes, "2026-11");
        let meses: Vec<&str> = e.meses.iter().map(|m| m.mes.as_str()).collect();
        assert_eq!(meses, vec!["2026-09", "2026-10", "2026-11"]);

        let sep = &e.meses[0];
        assert_eq!(sep.ingresos.mostrado, Some(dec!(0.00)));
        assert_eq!(sep.neto.mostrado, Some(dec!(0.00)));
        let oct = &e.meses[1];
        assert_eq!(oct.ingresos.mostrado, Some(dec!(1000.00)));
        assert_eq!(oct.gastos.mostrado, Some(dec!(250.50)));
        assert_eq!(oct.neto.mostrado, Some(dec!(749.50)));
        let nov = &e.meses[2];
        assert_eq!(nov.neto.mostrado, Some(dec!(-800.00)));

        assert_eq!(e.total_ingresos.mostrado, Some(dec!(1000.00)));
        assert_eq!(e.total_gastos.mostrado, Some(dec!(1050.50)));
        assert_eq!(e.total_neto.mostrado, Some(dec!(-50.50)));
    }

    #[test]
    fn valora_cada_movimiento_con_la_tasa_de_su_fecha_y_redondea_una_sola_vez() {
        // 1 USD = 3 VES el 01/11 y = 4 VES el 16/11. Un gasto de 10 VES del 10/11 vale
        // 3.333…; otro del 20/11 vale 2.5. Exacto: 5.8333… → se muestra 5.83.
        let tasas = vec![
            tasa("USD", "VES", dec!(3), "2026-11-01"),
            tasa("USD", "VES", dec!(4), "2026-11-16"),
        ];
        let movs = vec![
            gasto("g1", dec!(10.00), "VES", "2026-11-10"),
            gasto("g2", dec!(10.00), "VES", "2026-11-20"),
            ingreso("i1", dec!(12.00), "VES", "2026-11-20"),
        ];
        let e = evolucion(&movs, &[], &tasas, "2026-11", 1, None);
        let nov = &e.meses[0];
        assert_eq!(nov.gastos.mostrado, Some(dec!(5.83)));
        assert_eq!(nov.ingresos.mostrado, Some(dec!(3.00)));
        // El neto sale de los exactos: 3 − 5.8333… = −2.8333… → −2.83.
        assert_eq!(nov.neto.mostrado, Some(dec!(-2.83)));
        assert!(nov.faltantes.is_empty());
    }

    #[test]
    fn si_falta_una_tasa_el_mes_lo_dice_y_no_muestra_total_ni_neto() {
        let tasas = vec![tasa("EUR", "USD", dec!(1.10), "2026-11-01")];
        let movs = vec![
            ingreso("i1", dec!(100.00), "USD", "2026-10-05"),
            // Antes de la primera tasa EUR→USD: falta la de su fecha.
            gasto("g1", dec!(10.00), "EUR", "2026-10-20"),
            gasto("g2", dec!(10.00), "EUR", "2026-11-02"),
        ];
        let e = evolucion(&movs, &[], &tasas, "2026-11", 2, None);
        let oct = &e.meses[0];
        assert_eq!(oct.ingresos.mostrado, Some(dec!(100.00)));
        assert_eq!(oct.gastos.mostrado, None);
        assert_eq!(oct.neto.mostrado, None);
        assert_eq!(
            oct.faltantes,
            vec![TasaFaltante {
                moneda_origen: "EUR".into(),
                moneda_destino: "USD".into(),
                fecha: "2026-10-20".into(),
            }]
        );
        let nov = &e.meses[1];
        assert_eq!(nov.gastos.mostrado, Some(dec!(11.00)));
        assert!(nov.faltantes.is_empty());
        assert_eq!(e.total_gastos.mostrado, None);
        assert_eq!(e.total_neto.mostrado, None);
        assert_eq!(e.total_ingresos.mostrado, Some(dec!(100.00)));
    }

    #[test]
    fn usa_la_tasa_inversa_y_aplica_las_correcciones_de_ingresos_y_gastos() {
        let tasas = vec![tasa("USD", "VES", dec!(40), "2026-11-01")];
        let movs = vec![
            gasto("g1", dec!(400.00), "VES", "2026-11-05"),
            ingreso("i1", dec!(50.00), "USD", "2026-11-05"),
            gasto("g2", dec!(30.00), "USD", "2026-11-06"),
        ];
        let usd = Moneda::por_codigo("USD").unwrap();
        let ajustes = vec![
            // El ingreso de 50 pasa a 60: suma 10 al saldo.
            Ajuste {
                id_ajuste: "a1".into(),
                id_movimiento_original: "i1".into(),
                monto_correcto: dec!(60.00),
                efecto: dec!(10.00),
                moneda: usd.clone(),
            },
            // El gasto de 30 se corrige a 0: queda fuera.
            Ajuste {
                id_ajuste: "a2".into(),
                id_movimiento_original: "g2".into(),
                monto_correcto: dec!(0.00),
                efecto: dec!(30.00),
                moneda: usd,
            },
        ];
        let e = evolucion(&movs, &ajustes, &tasas, "2026-11", 1, None);
        let nov = &e.meses[0];
        assert_eq!(nov.ingresos.mostrado, Some(dec!(60.00)));
        assert_eq!(nov.gastos.mostrado, Some(dec!(10.00)));
        assert_eq!(nov.neto.mostrado, Some(dec!(50.00)));
    }

    #[test]
    fn filtra_por_cuenta_e_ignora_las_filas_de_ajuste() {
        let mut fila_ajuste = gasto("adj", dec!(99.00), "USD", "2026-11-05");
        fila_ajuste.estado = EstadoMovimiento::Ajuste {
            id_movimiento_original: "g1".into(),
        };
        let movs = vec![
            gasto("g1", dec!(10.00), "USD", "2026-11-05"),
            mov(
                "g2",
                "c2",
                TipoMovimiento::Gasto,
                dec!(20.00),
                "USD",
                "2026-11-05",
            ),
            fila_ajuste,
        ];
        let todas = evolucion(&movs, &[], &[], "2026-11", 1, None);
        assert_eq!(todas.meses[0].gastos.mostrado, Some(dec!(30.00)));
        let una = evolucion(&movs, &[], &[], "2026-11", 1, Some("c2"));
        assert_eq!(una.meses[0].gastos.mostrado, Some(dec!(20.00)));
        assert_eq!(una.cuenta_id.as_deref(), Some("c2"));
    }

    #[test]
    fn el_valorador_da_lo_mismo_que_la_valoracion_de_presupuestos() {
        use crate::presupuestos::{GastoDelMes, valorar_gasto_en_fecha};
        let tasas = vec![
            tasa("USD", "VES", dec!(36.5), "2026-11-01"),
            tasa("EUR", "USD", dec!(1.08), "2026-11-01"),
        ];
        let mut v = Valorador::nuevo("USD", &tasas);
        for (moneda, fecha) in [
            ("VES", "2026-11-03"),
            ("EUR", "2026-11-03"),
            ("VES", "2026-10-31"),
            ("USD", "2026-11-03"),
        ] {
            let g = GastoDelMes {
                id_movimiento: "m".into(),
                id_categoria: "c".into(),
                fecha: fecha.into(),
                moneda: moneda.into(),
                monto_vigente: dec!(123.45),
            };
            let esperado =
                valorar_gasto_en_fecha(&g, "USD", &tasas).map(|x| x.monto_en_moneda_base);
            // Dos veces: la segunda sale de la caché.
            assert_eq!(v.valorar(dec!(123.45), moneda, fecha), esperado);
            assert_eq!(v.valorar(dec!(123.45), moneda, fecha), esperado);
        }
    }
}
