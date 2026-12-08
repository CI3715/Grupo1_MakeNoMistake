//! Informe de gasto por categoría en un rango de fechas (Entrega 9: RF-INF-02).
//!
//! Reglas (100 % locales, síncronas y con decimales exactos: INV-02, INV-03, INV-16):
//! - Cuenta cada gasto cuya fecha cae en `[desde, hasta]` (ambos incluidos), con sus
//!   ajustes aplicados; los ingresos no cuentan. Con una cuenta elegida, solo los suyos.
//! - Las partes de gastos de grupo cuentan en la categoría con la que entraron.
//! - El gasto de una subcategoría suma también en su categoría padre; el informe agrupa
//!   por categoría de primer nivel y desglosa por subcategoría.
//! - Cada gasto se valora en la moneda base con la tasa de su propia fecha. Si falta una
//!   tasa, la categoría (y la subcategoría) dice cuál falta y no muestra un total
//!   incorrecto; el total general tampoco.
//! - Los montos se suman exactos y se redondean una sola vez, al mostrar.
//! - Solo aparecen las categorías que tuvieron gasto en el rango (también las archivadas).

use rust_decimal::Decimal;

use crate::evolucion::{Valorador, efectos_por_movimiento, monto_vigente};
use crate::presupuestos::{
    ContextoPresupuesto, NodoCategoria, TasaFaltante, redondear_para_mostrar,
};
use crate::{EstadoMovimiento, TipoMovimiento};

/// Lo que se pide al informe. Las fechas ya vienen validadas (`AAAA-MM-DD`, `desde <= hasta`).
#[derive(Debug, Clone, Copy)]
pub struct ConsultaGastoPorCategoria<'a> {
    pub desde: &'a str,
    pub hasta: &'a str,
    /// `None`: todas las cuentas.
    pub cuenta_id: Option<&'a str>,
}

/// Gasto de una subcategoría en el rango.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GastoSubcategoria {
    pub id_categoria: String,
    /// Suma exacta en moneda base; `None` si falta alguna tasa.
    pub gastado_exacto: Option<Decimal>,
    /// Redondeado una vez a los decimales de la moneda base; `None` si falta alguna tasa.
    pub gastado_mostrado: Option<Decimal>,
    pub faltantes: Vec<TasaFaltante>,
}

/// Gasto de una categoría de primer nivel (con sus subcategorías) en el rango.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GastoCategoria {
    pub id_categoria: String,
    pub gastado_exacto: Option<Decimal>,
    pub gastado_mostrado: Option<Decimal>,
    /// Tasas que faltan para valorar algún gasto de la categoría o de sus subcategorías.
    pub faltantes: Vec<TasaFaltante>,
    /// Solo las subcategorías con gasto en el rango.
    pub subcategorias: Vec<GastoSubcategoria>,
}

/// Resultado del informe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InformeGastoPorCategoria {
    pub desde: String,
    pub hasta: String,
    pub moneda_base: String,
    pub cuenta_id: Option<String>,
    /// Ordenadas de mayor a menor gasto; las que no se pueden valorar van al final.
    pub categorias: Vec<GastoCategoria>,
    /// Suma exacta de todas; `None` si falta alguna tasa.
    pub total_exacto: Option<Decimal>,
    /// Redondeado una vez; `None` si falta alguna tasa.
    pub total_mostrado: Option<Decimal>,
}

/// Acumulador de una categoría o subcategoría mientras se recorren los gastos.
#[derive(Default)]
struct Suma {
    exacto: Decimal,
    faltantes: Vec<TasaFaltante>,
    hubo_gasto: bool,
}

impl Suma {
    fn sumar(&mut self, valor: &Result<Decimal, TasaFaltante>) {
        self.hubo_gasto = true;
        match valor {
            Ok(v) => self.exacto += *v,
            Err(f) => agregar_faltante(&mut self.faltantes, f),
        }
    }

    fn exacto(&self) -> Option<Decimal> {
        self.faltantes.is_empty().then_some(self.exacto)
    }
}

fn agregar_faltante(lista: &mut Vec<TasaFaltante>, f: &TasaFaltante) {
    if !lista.contains(f) {
        lista.push(f.clone());
    }
}

/// Categoría de primer nivel a la que suma `id_categoria` (ella misma si no tiene padre).
fn raiz_de(id_categoria: &str, categorias: &[NodoCategoria]) -> String {
    categorias
        .iter()
        .find(|c| c.id == id_categoria)
        .and_then(|c| c.id_padre.clone())
        .unwrap_or_else(|| id_categoria.to_string())
}

/// Ordena de mayor a menor gasto; las que no se pueden valorar quedan al final, y a igual
/// gasto decide el id para que el orden no dependa del orden de los eventos.
fn ordenar_por_gasto<T>(lista: &mut [T], clave: impl Fn(&T) -> (Option<Decimal>, &str)) {
    lista.sort_by(|a, b| {
        let (ga, ia) = clave(a);
        let (gb, ib) = clave(b);
        match (ga, gb) {
            (Some(x), Some(y)) => y.cmp(&x).then_with(|| ia.cmp(ib)),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => ia.cmp(ib),
        }
    });
}

/// Calcula el gasto por categoría de `consulta` con los datos de `ctx` (RF-INF-02).
pub fn calcular_gasto_por_categoria(
    consulta: ConsultaGastoPorCategoria<'_>,
    ctx: &ContextoPresupuesto<'_>,
) -> InformeGastoPorCategoria {
    let decimales = ctx
        .catalogo_monedas
        .iter()
        .find(|m| m.codigo.eq_ignore_ascii_case(ctx.moneda_base))
        .map(|m| m.decimales)
        .unwrap_or(2);

    // Orden de aparición de cada raíz y cada subcategoría, para recorrer en un orden fijo.
    // Correcciones indexadas por movimiento y tasa de cada (moneda, fecha) buscada una sola
    // vez: el informe de un año con 50.000 movimientos recorre el libro una vez (Entrega 10).
    let efectos = efectos_por_movimiento(ctx.ajustes);
    let mut valorador = Valorador::nuevo(ctx.moneda_base, ctx.tasas);
    let mut raices: Vec<(String, Suma)> = Vec::new();
    let mut subcategorias: Vec<(String, String, Suma)> = Vec::new();

    for mov in ctx.movimientos {
        if mov.tipo != TipoMovimiento::Gasto
            || matches!(mov.estado, EstadoMovimiento::Ajuste { .. })
            || mov.fecha.as_str() < consulta.desde
            || mov.fecha.as_str() > consulta.hasta
            || consulta.cuenta_id.is_some_and(|c| c != mov.id_cuenta)
        {
            continue;
        }
        let vigente = monto_vigente(mov, &efectos);
        if vigente.is_zero() {
            continue;
        }
        let valor = valorador.valorar(vigente, &mov.moneda().codigo, &mov.fecha);

        let raiz = raiz_de(&mov.id_categoria, ctx.categorias);
        let indice = match raices.iter().position(|(id, _)| id == &raiz) {
            Some(i) => i,
            None => {
                raices.push((raiz.clone(), Suma::default()));
                raices.len() - 1
            }
        };
        raices[indice].1.sumar(&valor);

        if raiz != mov.id_categoria {
            let indice = match subcategorias
                .iter()
                .position(|(id, _, _)| id == &mov.id_categoria)
            {
                Some(i) => i,
                None => {
                    subcategorias.push((mov.id_categoria.clone(), raiz, Suma::default()));
                    subcategorias.len() - 1
                }
            };
            subcategorias[indice].2.sumar(&valor);
        }
    }

    let mut total = Suma::default();
    let mut categorias: Vec<GastoCategoria> = raices
        .into_iter()
        .filter(|(_, suma)| suma.hubo_gasto)
        .map(|(id, suma)| {
            match suma.exacto() {
                Some(v) => total.exacto += v,
                None => suma
                    .faltantes
                    .iter()
                    .for_each(|f| agregar_faltante(&mut total.faltantes, f)),
            }
            let mut subs: Vec<GastoSubcategoria> = subcategorias
                .iter()
                .filter(|(_, padre, s)| padre == &id && s.hubo_gasto)
                .map(|(id_sub, _, s)| GastoSubcategoria {
                    id_categoria: id_sub.clone(),
                    gastado_exacto: s.exacto(),
                    gastado_mostrado: s.exacto().map(|v| redondear_para_mostrar(v, decimales)),
                    faltantes: s.faltantes.clone(),
                })
                .collect();
            ordenar_por_gasto(&mut subs, |s| (s.gastado_exacto, s.id_categoria.as_str()));
            GastoCategoria {
                gastado_exacto: suma.exacto(),
                gastado_mostrado: suma.exacto().map(|v| redondear_para_mostrar(v, decimales)),
                faltantes: suma.faltantes,
                id_categoria: id,
                subcategorias: subs,
            }
        })
        .collect();
    ordenar_por_gasto(&mut categorias, |c| {
        (c.gastado_exacto, c.id_categoria.as_str())
    });

    let total_exacto = total.exacto();
    InformeGastoPorCategoria {
        desde: consulta.desde.to_string(),
        hasta: consulta.hasta.to_string(),
        moneda_base: ctx.moneda_base.trim().to_uppercase(),
        cuenta_id: consulta.cuenta_id.map(str::to_string),
        categorias,
        total_mostrado: total_exacto.map(|v| redondear_para_mostrar(v, decimales)),
        total_exacto,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::presupuestos::NodoCategoria;
    use crate::{Ajuste, Moneda, Monto, Movimiento, Tasa};
    use rust_decimal_macros::dec;

    fn moneda(codigo: &str) -> Moneda {
        Moneda::por_codigo(codigo).expect("moneda de fábrica")
    }

    fn gasto(
        id: &str,
        cuenta: &str,
        cat: &str,
        monto: Decimal,
        mon: &str,
        fecha: &str,
    ) -> Movimiento {
        Movimiento {
            id: id.into(),
            id_cuenta: cuenta.into(),
            tipo: TipoMovimiento::Gasto,
            monto: Monto::crear(monto, moneda(mon)).expect("monto"),
            fecha: fecha.into(),
            id_categoria: cat.into(),
            nota: None,
            estado: EstadoMovimiento::Vigente,
        }
    }

    fn categorias() -> Vec<NodoCategoria> {
        vec![
            NodoCategoria::raiz("gasto:alimentacion", "Alimentación"),
            NodoCategoria::subcategoria("sub:mercado", "Mercado", "gasto:alimentacion"),
            NodoCategoria::subcategoria("sub:restaurantes", "Restaurantes", "gasto:alimentacion"),
            NodoCategoria::raiz("gasto:transporte", "Transporte"),
            NodoCategoria::raiz("gasto:otros", "Otros gastos"),
        ]
    }

    fn tasa_usd_ves() -> Tasa {
        Tasa {
            id: "t1".into(),
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: dec!(887.00),
            fecha: "2026-11-01".into(),
            fuente: "BCV".into(),
        }
    }

    fn informe(
        movs: &[Movimiento],
        ajustes: &[Ajuste],
        tasas: &[Tasa],
        desde: &str,
        hasta: &str,
        cuenta: Option<&str>,
    ) -> InformeGastoPorCategoria {
        let monedas = Moneda::catalogo();
        let cats = categorias();
        let ctx = ContextoPresupuesto {
            moneda_base: "VES",
            catalogo_monedas: &monedas,
            categorias: &cats,
            historial_limites: &[],
            movimientos: movs,
            ajustes,
            tasas,
        };
        calcular_gasto_por_categoria(
            ConsultaGastoPorCategoria {
                desde,
                hasta,
                cuenta_id: cuenta,
            },
            &ctx,
        )
    }

    #[test]
    fn agrupa_por_categoria_padre_con_desglose_y_valora_con_la_tasa_de_cada_fecha() {
        let movs = vec![
            gasto(
                "m1",
                "ves",
                "sub:mercado",
                dec!(20000.00),
                "VES",
                "2026-11-03",
            ),
            gasto(
                "m2",
                "usd",
                "sub:restaurantes",
                dec!(30.00),
                "USD",
                "2026-11-10",
            ),
            gasto(
                "m3",
                "ves",
                "gasto:alimentacion",
                dec!(5000.00),
                "VES",
                "2026-11-15",
            ),
            gasto(
                "m4",
                "ves",
                "gasto:transporte",
                dec!(100.00),
                "VES",
                "2026-11-16",
            ),
        ];
        let inf = informe(
            &movs,
            &[],
            &[tasa_usd_ves()],
            "2026-11-01",
            "2026-11-30",
            None,
        );

        assert_eq!(inf.moneda_base, "VES");
        assert_eq!(inf.categorias.len(), 2);
        let alim = &inf.categorias[0];
        assert_eq!(alim.id_categoria, "gasto:alimentacion");
        // 20 000 + 30 × 887 + 5 000 = 51 610
        assert_eq!(alim.gastado_mostrado, Some(dec!(51610.00)));
        assert_eq!(alim.subcategorias.len(), 2);
        assert_eq!(alim.subcategorias[0].id_categoria, "sub:restaurantes");
        assert_eq!(alim.subcategorias[0].gastado_mostrado, Some(dec!(26610.00)));
        assert_eq!(alim.subcategorias[1].gastado_mostrado, Some(dec!(20000.00)));
        assert_eq!(inf.categorias[1].gastado_mostrado, Some(dec!(100.00)));
        assert_eq!(inf.total_mostrado, Some(dec!(51710.00)));
    }

    #[test]
    fn respeta_el_rango_incluyendo_los_extremos_y_la_cuenta_elegida() {
        let movs = vec![
            gasto("m0", "ves", "gasto:otros", dec!(1.00), "VES", "2026-10-31"),
            gasto("m1", "ves", "gasto:otros", dec!(2.00), "VES", "2026-11-01"),
            gasto("m2", "otra", "gasto:otros", dec!(4.00), "VES", "2026-11-30"),
            gasto("m3", "ves", "gasto:otros", dec!(8.00), "VES", "2026-12-01"),
        ];
        let todas = informe(&movs, &[], &[], "2026-11-01", "2026-11-30", None);
        assert_eq!(todas.total_mostrado, Some(dec!(6.00)));
        let una = informe(&movs, &[], &[], "2026-11-01", "2026-11-30", Some("ves"));
        assert_eq!(una.total_mostrado, Some(dec!(2.00)));
        assert_eq!(una.cuenta_id.as_deref(), Some("ves"));
    }

    #[test]
    fn excluye_ingresos_aplica_ajustes_y_omite_gastos_corregidos_a_cero() {
        let mut ingreso = gasto(
            "i1",
            "ves",
            "gasto:otros",
            dec!(999.00),
            "VES",
            "2026-11-05",
        );
        ingreso.tipo = TipoMovimiento::Ingreso;
        let movs = vec![
            ingreso,
            gasto(
                "m1",
                "ves",
                "gasto:otros",
                dec!(100.00),
                "VES",
                "2026-11-05",
            ),
            gasto(
                "m2",
                "ves",
                "gasto:transporte",
                dec!(50.00),
                "VES",
                "2026-11-06",
            ),
        ];
        let ajustes = vec![
            Ajuste {
                id_ajuste: "a1".into(),
                id_movimiento_original: "m1".into(),
                monto_correcto: dec!(80.00),
                efecto: dec!(20.00),
                moneda: moneda("VES"),
            },
            Ajuste {
                id_ajuste: "a2".into(),
                id_movimiento_original: "m2".into(),
                monto_correcto: dec!(0.00),
                efecto: dec!(50.00),
                moneda: moneda("VES"),
            },
        ];
        let inf = informe(&movs, &ajustes, &[], "2026-11-01", "2026-11-30", None);
        assert_eq!(inf.categorias.len(), 1);
        assert_eq!(inf.categorias[0].gastado_mostrado, Some(dec!(80.00)));
    }

    #[test]
    fn sin_tasa_dice_cual_falta_y_no_inventa_totales() {
        let movs = vec![
            gasto("m1", "usd", "sub:mercado", dec!(10.00), "USD", "2026-10-20"),
            gasto(
                "m2",
                "ves",
                "sub:restaurantes",
                dec!(500.00),
                "VES",
                "2026-10-21",
            ),
            gasto(
                "m3",
                "ves",
                "gasto:transporte",
                dec!(70.00),
                "VES",
                "2026-10-22",
            ),
        ];
        // La única tasa es del 01/11: no sirve para gastos de octubre.
        let inf = informe(
            &movs,
            &[],
            &[tasa_usd_ves()],
            "2026-10-01",
            "2026-10-31",
            None,
        );

        assert_eq!(inf.total_mostrado, None);
        assert_eq!(inf.categorias[0].id_categoria, "gasto:transporte");
        let alim = &inf.categorias[1];
        assert_eq!(alim.gastado_mostrado, None);
        assert_eq!(
            alim.faltantes,
            vec![TasaFaltante {
                moneda_origen: "USD".into(),
                moneda_destino: "VES".into(),
                fecha: "2026-10-20".into(),
            }]
        );
        let mercado = alim
            .subcategorias
            .iter()
            .find(|s| s.id_categoria == "sub:mercado")
            .expect("mercado");
        assert_eq!(mercado.gastado_mostrado, None);
        let rest = alim
            .subcategorias
            .iter()
            .find(|s| s.id_categoria == "sub:restaurantes")
            .expect("restaurantes");
        assert_eq!(rest.gastado_mostrado, Some(dec!(500.00)));
    }

    #[test]
    fn redondea_una_sola_vez_al_final() {
        // 0.333 USD no existe (2 decimales), pero 3 gastos de 0.01 USD a 0.5 VES dan 0.015,
        // que redondeado una vez es 0.02 y redondeado por gasto sería 0.03.
        let tasa = Tasa {
            valor: dec!(0.5),
            ..tasa_usd_ves()
        };
        let movs = vec![
            gasto("m1", "usd", "gasto:otros", dec!(0.01), "USD", "2026-11-02"),
            gasto("m2", "usd", "gasto:otros", dec!(0.01), "USD", "2026-11-02"),
            gasto("m3", "usd", "gasto:otros", dec!(0.01), "USD", "2026-11-02"),
        ];
        let inf = informe(&movs, &[], &[tasa], "2026-11-01", "2026-11-30", None);
        assert_eq!(inf.categorias[0].gastado_exacto, Some(dec!(0.015)));
        assert_eq!(inf.total_mostrado, Some(dec!(0.02)));
    }

    #[test]
    fn sin_gastos_el_informe_esta_vacio_y_el_total_es_cero() {
        let inf = informe(&[], &[], &[], "2026-11-01", "2026-11-30", None);
        assert!(inf.categorias.is_empty());
        assert_eq!(inf.total_mostrado, Some(dec!(0.00)));
    }
}
