//! Motor de cálculo de presupuestos mensuales (Entrega 9: RF-PRE-02, RF-PRE-03).
//!
//! Reglas implementadas en este módulo (100% locales, síncronas y con decimales exactos,
//! sin coma flotante ni acceso a red: INV-02, INV-03, INV-16):
//! - El gasto del mes de una categoría suma los gastos de la categoría y de todas sus
//!   subcategorías cuya fecha cae en ese mes calendario (`AAAA-MM`), con ajustes aplicados,
//!   incluyendo partes de gastos de grupo y excluyendo ingresos.
//! - El límite vigente en un mes rige desde el mes en que se define y se repite cada mes
//!   hasta que se cambie o se quite; cambiarlo o quitarlo no altera meses anteriores.

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};

use crate::{
    Ajuste, Campo, Categoria, ErrorDominio, EstadoMovimiento, Moneda, Movimiento, Tasa, TasaUsada,
    TipoMovimiento, buscar_tasa_aplicable,
};

/// Nodo mínimo de categoría o subcategoría para resolver jerarquías de dos niveles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodoCategoria {
    pub id: String,
    pub nombre: String,
    pub id_padre: Option<String>,
}

impl NodoCategoria {
    /// Crea un nodo de categoría de primer nivel.
    pub fn raiz(id: impl Into<String>, nombre: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            nombre: nombre.into(),
            id_padre: None,
        }
    }

    /// Crea un nodo de subcategoría perteneciente a `id_padre`.
    pub fn subcategoria(
        id: impl Into<String>,
        nombre: impl Into<String>,
        id_padre: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            nombre: nombre.into(),
            id_padre: Some(id_padre.into()),
        }
    }
}

impl From<&Categoria> for NodoCategoria {
    fn from(c: &Categoria) -> Self {
        Self {
            id: c.id.clone(),
            nombre: c.nombre.clone(),
            id_padre: None,
        }
    }
}

/// Devuelve los identificadores que cuentan para `id_categoria`: la propia categoría
/// y todas sus subcategorías directas (jerarquía de dos niveles, RF-LIB-07).
pub fn ids_categoria_y_subcategorias(
    id_categoria: &str,
    categorias: &[NodoCategoria],
) -> Vec<String> {
    let mut ids = vec![id_categoria.to_string()];
    for cat in categorias {
        if cat.id_padre.as_deref() == Some(id_categoria) && !ids.iter().any(|id| id == &cat.id) {
            ids.push(cat.id.clone());
        }
    }
    ids
}

/// Construye la ruta legible de una categoría (`"Alimentación"` o `"Alimentación › Mercado"`).
pub fn ruta_categoria(id_categoria: &str, categorias: &[NodoCategoria]) -> String {
    let Some(cat) = categorias.iter().find(|c| c.id == id_categoria) else {
        return id_categoria.to_string();
    };
    if let Some(ref id_padre) = cat.id_padre
        && let Some(padre) = categorias.iter().find(|c| &c.id == id_padre)
    {
        return format!("{} › {}", padre.nombre, cat.nombre);
    }
    cat.nombre.clone()
}

/// Límite de gasto mensual para una categoría o subcategoría de gasto (RF-PRE-01).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LimitePresupuesto {
    pub id_categoria: String,
    /// Monto positivo del límite expresado en la moneda base.
    pub monto: Decimal,
    /// Umbral de aviso en porcentaje entero (1..=99, por defecto 80).
    pub umbral: u32,
    /// Mes calendario (`AAAA-MM`) desde el que rige este límite.
    pub desde: String,
}

/// Evento que quita el límite mensual de una categoría a partir del mes `desde` (`AAAA-MM`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LimitePresupuestoQuitado {
    pub id_categoria: String,
    pub desde: String,
}

/// Cambio registrado en el historial de límites de presupuesto, en orden de registro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CambioLimitePresupuesto {
    Definido(LimitePresupuesto),
    Quitado(LimitePresupuestoQuitado),
}

impl CambioLimitePresupuesto {
    pub fn id_categoria(&self) -> &str {
        match self {
            CambioLimitePresupuesto::Definido(l) => &l.id_categoria,
            CambioLimitePresupuesto::Quitado(q) => &q.id_categoria,
        }
    }

    pub fn desde(&self) -> &str {
        match self {
            CambioLimitePresupuesto::Definido(l) => &l.desde,
            CambioLimitePresupuesto::Quitado(q) => &q.desde,
        }
    }
}

/// Valida que `mes` tenga el formato calendario `AAAA-MM` con mes entre `01` y `12`.
pub fn validar_mes(mes: &str) -> Result<(), ErrorDominio> {
    let err = || ErrorDominio::nuevo(Campo::Fecha, "El mes debe tener el formato AAAA-MM");
    let bytes = mes.as_bytes();
    if bytes.len() != 7 || bytes[4] != b'-' {
        return Err(err());
    }
    if !bytes[..4].iter().all(|b| b.is_ascii_digit())
        || !bytes[5..].iter().all(|b| b.is_ascii_digit())
    {
        return Err(err());
    }
    let numero: u32 = mes[5..].parse().map_err(|_| err())?;
    if !(1..=12).contains(&numero) {
        return Err(err());
    }
    Ok(())
}

/// Extrae el mes calendario (`AAAA-MM`) de una fecha `AAAA-MM-DD`.
pub fn mes_de_fecha(fecha: &str) -> Option<&str> {
    let mes = fecha.get(..7)?;
    validar_mes(mes).ok()?;
    Some(mes)
}

/// Resuelve el límite vigente en `mes` (`AAAA-MM`) para `id_categoria` (RF-PRE-01, RF-PRE-02).
///
/// Reglas:
/// - Un límite rige desde el mes `desde` y se repite cada mes siguiente hasta que otro evento
///   lo cambie o lo quite.
/// - Cambiar o quitar un límite en un mes posterior no altera el límite de meses anteriores.
/// - Si hay varios cambios para el mismo `desde`, gana el registrado más recientemente en el
///   historial. Si los eventos llegaron de otro dispositivo fuera de orden cronológico de `desde`,
///   gana el mayor `desde` menor o igual a `mes`.
pub fn resolver_limite_vigente<'a>(
    historial: &'a [CambioLimitePresupuesto],
    id_categoria: &str,
    mes: &str,
) -> Option<&'a LimitePresupuesto> {
    let ultimo = historial
        .iter()
        .enumerate()
        .filter(|(_, cambio)| cambio.id_categoria() == id_categoria && cambio.desde() <= mes)
        .max_by(|(i1, c1), (i2, c2)| c1.desde().cmp(c2.desde()).then_with(|| i1.cmp(i2)))
        .map(|(_, cambio)| cambio)?;

    match ultimo {
        CambioLimitePresupuesto::Definido(limite) => Some(limite),
        CambioLimitePresupuesto::Quitado(_) => None,
    }
}

/// Calcula el monto vigente de un movimiento de gasto tras aplicar todos sus ajustes (INV-04).
///
/// Para un gasto: `vigente = monto_original - Σ(efectos)`.
pub fn monto_vigente_gasto(movimiento: &Movimiento, ajustes: &[Ajuste]) -> Decimal {
    let mut original = movimiento.monto.cantidad();
    let decimales = movimiento.moneda().decimales;
    original.rescale(decimales);

    let suma_efectos: Decimal = ajustes
        .iter()
        .filter(|a| a.id_movimiento_original == movimiento.id)
        .map(|a| a.efecto)
        .sum();

    let mut vigente = original - suma_efectos;
    vigente.rescale(decimales);
    vigente
}

/// Gasto individual elegible para un mes calendario con su monto vigente ya ajustado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GastoDelMes {
    pub id_movimiento: String,
    pub id_categoria: String,
    pub fecha: String,
    pub moneda: String,
    pub monto_vigente: Decimal,
}

/// Recolecta todos los gastos del mes `mes` (`AAAA-MM`) que pertenecen a `id_categoria` o a
/// cualquiera de sus subcategorías, con ajustes ya aplicados (RF-PRE-02).
///
/// - Incluye gastos registrados manualmente y partes de gastos de grupo (que se proyectan
///   como movimientos de tipo `Gasto`).
/// - Excluye ingresos y omite filas `EstadoMovimiento::Ajuste` para no duplicar ajustes.
pub fn recolectar_gastos_del_mes(
    id_categoria: &str,
    mes: &str,
    categorias: &[NodoCategoria],
    movimientos: &[Movimiento],
    ajustes: &[Ajuste],
) -> Vec<GastoDelMes> {
    let ids_incluidos = ids_categoria_y_subcategorias(id_categoria, categorias);
    let mut resultado = Vec::new();

    for mov in movimientos {
        if mov.tipo != TipoMovimiento::Gasto {
            continue;
        }
        if matches!(mov.estado, EstadoMovimiento::Ajuste { .. }) {
            continue;
        }
        if mes_de_fecha(&mov.fecha) != Some(mes) {
            continue;
        }
        if !ids_incluidos.iter().any(|id| id == &mov.id_categoria) {
            continue;
        }

        let monto_vigente = monto_vigente_gasto(mov, ajustes);
        resultado.push(GastoDelMes {
            id_movimiento: mov.id.clone(),
            id_categoria: mov.id_categoria.clone(),
            fecha: mov.fecha.clone(),
            moneda: mov.moneda().codigo.clone(),
            monto_vigente,
        });
    }

    resultado
}

/// Tasa faltante que impide valorar un gasto del mes en la moneda base (INV-02).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TasaFaltante {
    pub moneda_origen: String,
    pub moneda_destino: String,
    /// Fecha del gasto (`AAAA-MM-DD`) para la cual no existe tasa vigente igual o anterior.
    pub fecha: String,
}

/// Gasto individual valorado en la moneda base usando la tasa de su propia fecha (RF-PRE-02).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GastoValorado {
    pub id_movimiento: String,
    pub id_categoria: String,
    pub fecha: String,
    pub moneda_original: String,
    pub monto_original_vigente: Decimal,
    /// Monto exacto en moneda base, sin redondeo intermedio (INV-03).
    pub monto_en_moneda_base: Decimal,
    /// Tasa aplicada (`None` si el gasto ya estaba en la moneda base o su monto vigente es cero).
    pub tasa_usada: Option<TasaUsada>,
}

/// Valoración completa en moneda base de los gastos elegibles de un mes calendario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValoracionGastosMes {
    pub moneda_base: String,
    /// Suma exacta en moneda base sin redondeo intermedio (para comparaciones exactas, INV-03).
    pub total_exacto: Decimal,
    /// Suma redondeada una sola vez a los decimales de la moneda base (solo para mostrar).
    pub total_mostrado: Decimal,
    /// Detalle de cada gasto valorado con la tasa de su propia fecha.
    pub gastos_valorados: Vec<GastoValorado>,
    /// Tasas distintas utilizadas durante la valoración del mes.
    pub tasas_usadas: Vec<TasaUsada>,
}

/// Redondea un monto decimal a los decimales de la moneda base (redondeo único para mostrar).
pub fn redondear_para_mostrar(valor: Decimal, decimales: u32) -> Decimal {
    let mut redondeado =
        valor.round_dp_with_strategy(decimales, RoundingStrategy::MidpointAwayFromZero);
    redondeado.rescale(decimales);
    redondeado
}

/// Calcula el porcentaje entero redondeado solo para mostrar en pantalla (INV-03).
///
/// Las comparaciones contra umbral y límite **nunca** deben usar este porcentaje redondeado;
/// se hacen siempre con decimales exactos.
pub fn calcular_porcentaje_mostrado(gastado_exacto: Decimal, limite: Decimal) -> u32 {
    if limite <= Decimal::ZERO || gastado_exacto <= Decimal::ZERO {
        return 0;
    }
    let porcentaje = (gastado_exacto * Decimal::from(100)) / limite;
    let redondeado = porcentaje.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero);
    redondeado.to_u32().unwrap_or(u32::MAX)
}

/// Valora un único gasto en `moneda_base` usando la tasa vigente para su propia `fecha`
/// (reglas de la Entrega 4: tasa directa más reciente `<= fecha`, o inversa si no hay directa;
/// nunca tasas cruzadas). Una tasa registrada después de `gasto.fecha` no altera el resultado.
pub fn valorar_gasto_en_fecha(
    gasto: &GastoDelMes,
    moneda_base: &str,
    tasas: &[Tasa],
) -> Result<GastoValorado, TasaFaltante> {
    if gasto.moneda.eq_ignore_ascii_case(moneda_base) || gasto.monto_vigente.is_zero() {
        return Ok(GastoValorado {
            id_movimiento: gasto.id_movimiento.clone(),
            id_categoria: gasto.id_categoria.clone(),
            fecha: gasto.fecha.clone(),
            moneda_original: gasto.moneda.clone(),
            monto_original_vigente: gasto.monto_vigente,
            monto_en_moneda_base: gasto.monto_vigente,
            tasa_usada: None,
        });
    }

    let Some(tasa) = buscar_tasa_aplicable(&gasto.moneda, moneda_base, &gasto.fecha, tasas) else {
        return Err(TasaFaltante {
            moneda_origen: gasto.moneda.trim().to_uppercase(),
            moneda_destino: moneda_base.trim().to_uppercase(),
            fecha: gasto.fecha.clone(),
        });
    };

    let monto_en_moneda_base = if tasa.es_inversa {
        gasto.monto_vigente / tasa.valor
    } else {
        gasto.monto_vigente * tasa.valor
    };

    Ok(GastoValorado {
        id_movimiento: gasto.id_movimiento.clone(),
        id_categoria: gasto.id_categoria.clone(),
        fecha: gasto.fecha.clone(),
        moneda_original: gasto.moneda.clone(),
        monto_original_vigente: gasto.monto_vigente,
        monto_en_moneda_base,
        tasa_usada: Some(tasa),
    })
}

/// Valora todos los gastos de un mes en `moneda_base` usando la tasa de la fecha de cada gasto.
///
/// - Si falta al menos una tasa, devuelve `Err(faltantes)` con todas las tasas faltantes
///   (sin inventar ningún total ni porcentaje, INV-02).
/// - Acumula los montos convertidos con precisión decimal exacta y aplica un único redondeo
///   para `total_mostrado` (INV-03).
pub fn valorar_gastos_del_mes(
    gastos: &[GastoDelMes],
    moneda_base: &str,
    tasas: &[Tasa],
    catalogo_monedas: &[Moneda],
) -> Result<ValoracionGastosMes, Vec<TasaFaltante>> {
    let decimales_base = catalogo_monedas
        .iter()
        .find(|m| m.codigo.eq_ignore_ascii_case(moneda_base))
        .map(|m| m.decimales)
        .unwrap_or(2);

    let mut total_exacto = Decimal::ZERO;
    let mut gastos_valorados = Vec::with_capacity(gastos.len());
    let mut tasas_usadas: Vec<TasaUsada> = Vec::new();
    let mut faltantes: Vec<TasaFaltante> = Vec::new();

    for gasto in gastos {
        match valorar_gasto_en_fecha(gasto, moneda_base, tasas) {
            Ok(valorado) => {
                total_exacto += valorado.monto_en_moneda_base;
                if let Some(ref tasa) = valorado.tasa_usada
                    && !tasas_usadas.iter().any(|u| {
                        u.moneda_origen.eq_ignore_ascii_case(&tasa.moneda_origen)
                            && u.moneda_destino.eq_ignore_ascii_case(&tasa.moneda_destino)
                            && u.fecha == tasa.fecha
                            && u.valor == tasa.valor
                            && u.es_inversa == tasa.es_inversa
                    })
                {
                    tasas_usadas.push(tasa.clone());
                }
                gastos_valorados.push(valorado);
            }
            Err(faltante) => {
                if !faltantes.iter().any(|f| {
                    f.moneda_origen == faltante.moneda_origen
                        && f.moneda_destino == faltante.moneda_destino
                        && f.fecha == faltante.fecha
                }) {
                    faltantes.push(faltante);
                }
            }
        }
    }

    if !faltantes.is_empty() {
        return Err(faltantes);
    }

    let total_mostrado = redondear_para_mostrar(total_exacto, decimales_base);

    Ok(ValoracionGastosMes {
        moneda_base: moneda_base.trim().to_uppercase(),
        total_exacto,
        total_mostrado,
        gastos_valorados,
        tasas_usadas,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GastoDeGrupoAplicado, Moneda, Monto};
    use rust_decimal_macros::dec;

    fn moneda_ves() -> Moneda {
        Moneda::por_codigo("VES").unwrap()
    }

    fn gasto(id: &str, cat: &str, monto: Decimal, fecha: &str) -> Movimiento {
        Movimiento {
            id: id.into(),
            id_cuenta: "cta-1".into(),
            tipo: TipoMovimiento::Gasto,
            monto: Monto::new(monto, moneda_ves()),
            fecha: fecha.into(),
            id_categoria: cat.into(),
            nota: None,
            estado: EstadoMovimiento::Vigente,
        }
    }

    #[test]
    fn resolver_limite_rige_desde_su_mes_se_repite_y_conserva_meses_anteriores() {
        let historial = vec![
            CambioLimitePresupuesto::Definido(LimitePresupuesto {
                id_categoria: "gasto:alimentacion".into(),
                monto: dec!(50000.00),
                umbral: 80,
                desde: "2026-10".into(),
            }),
            CambioLimitePresupuesto::Definido(LimitePresupuesto {
                id_categoria: "gasto:alimentacion".into(),
                monto: dec!(60000.00),
                umbral: 85,
                desde: "2026-11".into(),
            }),
            CambioLimitePresupuesto::Quitado(LimitePresupuestoQuitado {
                id_categoria: "gasto:alimentacion".into(),
                desde: "2027-01".into(),
            }),
        ];

        assert!(resolver_limite_vigente(&historial, "gasto:alimentacion", "2026-09").is_none());

        let oct = resolver_limite_vigente(&historial, "gasto:alimentacion", "2026-10").unwrap();
        assert_eq!(oct.monto, dec!(50000.00));
        assert_eq!(oct.umbral, 80);

        let nov = resolver_limite_vigente(&historial, "gasto:alimentacion", "2026-11").unwrap();
        assert_eq!(nov.monto, dec!(60000.00));
        assert_eq!(nov.umbral, 85);

        // Se repite en diciembre
        let dic = resolver_limite_vigente(&historial, "gasto:alimentacion", "2026-12").unwrap();
        assert_eq!(dic.monto, dec!(60000.00));

        // Quitado desde enero 2027, sin afectar diciembre
        assert!(resolver_limite_vigente(&historial, "gasto:alimentacion", "2027-01").is_none());
        assert!(resolver_limite_vigente(&historial, "gasto:alimentacion", "2027-02").is_none());
    }

    #[test]
    fn resolver_limite_mismo_mes_gana_el_mas_reciente() {
        let historial = vec![
            CambioLimitePresupuesto::Definido(LimitePresupuesto {
                id_categoria: "gasto:alimentacion".into(),
                monto: dec!(40000.00),
                umbral: 70,
                desde: "2026-11".into(),
            }),
            CambioLimitePresupuesto::Definido(LimitePresupuesto {
                id_categoria: "gasto:alimentacion".into(),
                monto: dec!(60000.00),
                umbral: 80,
                desde: "2026-11".into(),
            }),
        ];

        let nov = resolver_limite_vigente(&historial, "gasto:alimentacion", "2026-11").unwrap();
        assert_eq!(nov.monto, dec!(60000.00));
        assert_eq!(nov.umbral, 80);
    }

    #[test]
    fn recolectar_gastos_incluye_subcategorias_ajustes_y_grupo_y_excluye_ingresos() {
        let categorias = vec![
            NodoCategoria::raiz("gasto:alimentacion", "Alimentación"),
            NodoCategoria::subcategoria("sub:mercado", "Mercado", "gasto:alimentacion"),
            NodoCategoria::subcategoria("sub:delivery", "Delivery", "gasto:alimentacion"),
            NodoCategoria::raiz("gasto:otros", "Otros gastos"),
        ];

        let mut g_corregido = gasto("m-1", "sub:mercado", dec!(20000.00), "2026-11-03");
        g_corregido.estado = EstadoMovimiento::Corregido;

        let g_directo = gasto("m-2", "gasto:alimentacion", dec!(5000.00), "2026-11-15");
        let g_otro_mes = gasto("m-3", "sub:delivery", dec!(9000.00), "2026-10-28");
        let ingreso = Movimiento {
            id: "m-ing".into(),
            id_cuenta: "cta-1".into(),
            tipo: TipoMovimiento::Ingreso,
            monto: Monto::new(dec!(50000.00), moneda_ves()),
            fecha: "2026-11-05".into(),
            id_categoria: "gasto:alimentacion".into(),
            nota: None,
            estado: EstadoMovimiento::Vigente,
        };

        // Parte de gasto de grupo proyectada como movimiento de gasto
        let parte_grupo = GastoDeGrupoAplicado {
            id_evento_servidor: "srv-1".into(),
            id_grupo: "grp-1".into(),
            id_gasto: "g-1".into(),
            id_cuenta: "cta-1".into(),
            monto: dec!(12000.00),
            moneda: moneda_ves(),
            fecha: "2026-11-18".into(),
            concepto: "Cena grupal".into(),
            incluye_redondeo: false,
        };
        let mut ev_grupo = parte_grupo.como_movimiento();
        ev_grupo.id_categoria = "sub:delivery".into();
        let mov_grupo = Movimiento {
            id: ev_grupo.id_movimiento,
            id_cuenta: ev_grupo.id_cuenta,
            tipo: ev_grupo.tipo,
            monto: Monto::new(ev_grupo.monto, ev_grupo.moneda),
            fecha: ev_grupo.fecha,
            id_categoria: ev_grupo.id_categoria,
            nota: ev_grupo.nota,
            estado: EstadoMovimiento::Vigente,
        };

        // Ajuste: m-1 se corrigió de 20.000 a 18.500 (efecto = +1.500 en saldo)
        let ajustes = vec![Ajuste {
            id_ajuste: "aj-1".into(),
            id_movimiento_original: "m-1".into(),
            monto_correcto: dec!(18500.00),
            efecto: dec!(1500.00),
            moneda: moneda_ves(),
        }];

        let movimientos = vec![g_corregido, g_directo, g_otro_mes, ingreso, mov_grupo];
        let gastos = recolectar_gastos_del_mes(
            "gasto:alimentacion",
            "2026-11",
            &categorias,
            &movimientos,
            &ajustes,
        );

        assert_eq!(gastos.len(), 3);
        let total: Decimal = gastos.iter().map(|g| g.monto_vigente).sum();
        assert_eq!(total, dec!(35500.00)); // 18.500 + 5.000 + 12.000
    }

    #[test]
    fn ruta_categoria_arma_nombre_jerarquico() {
        let categorias = vec![
            NodoCategoria::raiz("gasto:alimentacion", "Alimentación"),
            NodoCategoria::subcategoria("sub:mercado", "Mercado", "gasto:alimentacion"),
        ];
        assert_eq!(
            ruta_categoria("gasto:alimentacion", &categorias),
            "Alimentación"
        );
        assert_eq!(
            ruta_categoria("sub:mercado", &categorias),
            "Alimentación › Mercado"
        );
    }

    #[test]
    fn valorar_gasto_usa_tasa_de_su_fecha_y_tasa_posterior_no_cambia_avance() {
        let gastos = vec![GastoDelMes {
            id_movimiento: "m-pizza".into(),
            id_categoria: "sub:restaurantes".into(),
            fecha: "2026-11-10".into(),
            moneda: "USD".into(),
            monto_vigente: dec!(30.00),
        }];

        let tasa_nov_01 = Tasa {
            id: "t-1".into(),
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: dec!(887.00),
            fecha: "2026-11-01".into(),
            fuente: "BCV".into(),
        };
        let tasa_nov_20 = Tasa {
            id: "t-2".into(),
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: dec!(900.00),
            fecha: "2026-11-20".into(),
            fuente: "BCV".into(),
        };

        let antes = valorar_gastos_del_mes(
            &gastos,
            "VES",
            std::slice::from_ref(&tasa_nov_01),
            &Moneda::catalogo(),
        )
        .expect("debe valorar con la tasa del 01/11");
        assert_eq!(antes.total_exacto, dec!(26610.00));
        assert_eq!(antes.total_mostrado, dec!(26610.00));

        // Al registrar una tasa el 20/11, la pizza del 10/11 sigue valiendo 26.610,00 VES
        let despues = valorar_gastos_del_mes(
            &gastos,
            "VES",
            &[tasa_nov_01, tasa_nov_20],
            &Moneda::catalogo(),
        )
        .expect("debe mantener valoración histórica");
        assert_eq!(despues.total_exacto, dec!(26610.00));
        assert_eq!(despues.total_mostrado, dec!(26610.00));
    }

    #[test]
    fn valorar_gasto_aplica_tasa_inversa_con_precision_exacta() {
        let gastos = vec![GastoDelMes {
            id_movimiento: "m-ves".into(),
            id_categoria: "gasto:alimentacion".into(),
            fecha: "2026-11-10".into(),
            moneda: "VES".into(),
            monto_vigente: dec!(100.00),
        }];
        let tasas = vec![Tasa {
            id: "t-1".into(),
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: dec!(40.00),
            fecha: "2026-11-01".into(),
            fuente: "BCV".into(),
        }];

        let val = valorar_gastos_del_mes(&gastos, "USD", &tasas, &Moneda::catalogo())
            .expect("debe aplicar tasa inversa USD->VES para convertir VES->USD");
        assert_eq!(val.total_exacto, dec!(2.5));
        assert_eq!(val.total_mostrado, dec!(2.50));
        assert!(val.tasas_usadas[0].es_inversa);
    }

    #[test]
    fn valorar_gasto_informa_tasa_faltante_sin_calcular_total() {
        let gastos = vec![GastoDelMes {
            id_movimiento: "m-eur".into(),
            id_categoria: "gasto:alimentacion".into(),
            fecha: "2026-11-10".into(),
            moneda: "EUR".into(),
            monto_vigente: dec!(25.00),
        }];
        // Tasa registrada con fecha posterior (no aplica al 10/11)
        let tasas = vec![Tasa {
            id: "t-futura".into(),
            moneda_origen: "EUR".into(),
            moneda_destino: "VES".into(),
            valor: dec!(950.00),
            fecha: "2026-11-12".into(),
            fuente: "BCV".into(),
        }];

        let err = valorar_gastos_del_mes(&gastos, "VES", &tasas, &Moneda::catalogo())
            .expect_err("debe fallar indicando la tasa faltante");
        assert_eq!(
            err,
            vec![TasaFaltante {
                moneda_origen: "EUR".into(),
                moneda_destino: "VES".into(),
                fecha: "2026-11-10".into(),
            }]
        );
    }

    #[test]
    fn porcentaje_mostrado_redondea_como_en_el_ejemplo() {
        assert_eq!(
            calcular_porcentaje_mostrado(dec!(20000.00), dec!(60000.00)),
            33
        );
        assert_eq!(
            calcular_porcentaje_mostrado(dec!(46610.00), dec!(60000.00)),
            78
        );
        assert_eq!(
            calcular_porcentaje_mostrado(dec!(51610.00), dec!(60000.00)),
            86
        );
        assert_eq!(
            calcular_porcentaje_mostrado(dec!(60610.00), dec!(60000.00)),
            101
        );
    }
}
