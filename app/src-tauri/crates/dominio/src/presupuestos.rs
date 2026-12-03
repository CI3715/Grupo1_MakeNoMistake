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
    Ajuste, CambioLimite, Campo, Categoria, ErrorDominio, EstadoMovimiento, LimiteDefinido,
    LimiteQuitado, Moneda, Movimiento, Tasa, TasaUsada, TipoMovimiento, buscar_tasa_aplicable,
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
            id_padre: c.id_padre.clone(),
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

impl From<&LimiteDefinido> for LimitePresupuesto {
    fn from(l: &LimiteDefinido) -> Self {
        Self {
            id_categoria: l.id_categoria.clone(),
            monto: l.monto,
            umbral: l.umbral,
            desde: l.desde.clone(),
        }
    }
}

impl From<&LimiteQuitado> for LimitePresupuestoQuitado {
    fn from(q: &LimiteQuitado) -> Self {
        Self {
            id_categoria: q.id_categoria.clone(),
            desde: q.desde.clone(),
        }
    }
}

impl From<&CambioLimite> for CambioLimitePresupuesto {
    fn from(c: &CambioLimite) -> Self {
        match c {
            CambioLimite::Definido(l) => CambioLimitePresupuesto::Definido(l.into()),
            CambioLimite::Quitado(q) => CambioLimitePresupuesto::Quitado(q.into()),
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

/// Estado del avance de un presupuesto mensual frente a su umbral y su límite (RF-PRE-03).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoPresupuesto {
    /// Gastado estrictamente por debajo del umbral (`gastado * 100 < limite * umbral`).
    EnOrden,
    /// Gastado mayor o igual al umbral y menor o igual al límite.
    CercaDelLimite,
    /// Gastado estrictamente mayor que el límite (`gastado > limite`).
    Excedido,
}

impl EstadoPresupuesto {
    /// Representación textual estable del estado del presupuesto.
    pub fn a_texto(&self) -> &'static str {
        match self {
            EstadoPresupuesto::EnOrden => "en_orden",
            EstadoPresupuesto::CercaDelLimite => "cerca_del_limite",
            EstadoPresupuesto::Excedido => "excedido",
        }
    }
}

/// Clasifica el estado del presupuesto comparando con decimales exactos (INV-03, RF-PRE-03).
///
/// Devuelve el [`EstadoPresupuesto`] y, solo cuando está [`EstadoPresupuesto::Excedido`],
/// el monto exacto excedido (`gastado_exacto - limite`).
///
/// La comparación contra el umbral evita divisiones imprecisas:
/// `gastado_exacto >= limite * umbral / 100` equivale exactamente a
/// `gastado_exacto * 100 >= limite * umbral`.
pub fn clasificar_estado(
    gastado_exacto: Decimal,
    limite: Decimal,
    umbral: u32,
) -> (EstadoPresupuesto, Option<Decimal>) {
    if gastado_exacto > limite {
        return (EstadoPresupuesto::Excedido, Some(gastado_exacto - limite));
    }

    let gastado_por_cien = gastado_exacto * Decimal::from(100);
    let limite_por_umbral = limite * Decimal::from(umbral);
    if gastado_por_cien >= limite_por_umbral {
        (EstadoPresupuesto::CercaDelLimite, None)
    } else {
        (EstadoPresupuesto::EnOrden, None)
    }
}

/// Avance calculado de un presupuesto mensual cuando todas las tasas necesarias existen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvanceCalculado {
    pub id_categoria: String,
    pub categoria_ruta: String,
    pub mes: String,
    pub moneda_base: String,
    pub limite: Decimal,
    pub umbral: u32,
    /// Suma exacta en moneda base (usada en comparaciones exactas, INV-03).
    pub gastado_exacto: Decimal,
    /// Monto gastado redondeado una sola vez a los decimales de la moneda base (para mostrar).
    pub gastado_mostrado: Decimal,
    /// Porcentaje entero redondeado solo para mostrar (INV-03).
    pub porcentaje_mostrado: u32,
    pub estado: EstadoPresupuesto,
    /// Monto exacto excedido (`Some` solo cuando `estado == EstadoPresupuesto::Excedido`).
    pub excedido_exacto: Option<Decimal>,
    /// Monto excedido redondeado a los decimales de la moneda base (para mostrar).
    pub excedido_mostrado: Option<Decimal>,
    pub tasas_usadas: Vec<TasaUsada>,
}

/// Avance no calculable porque falta al menos una tasa de cambio para valorar un gasto (INV-02).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvanceSinTasa {
    pub id_categoria: String,
    pub categoria_ruta: String,
    pub mes: String,
    pub moneda_base: String,
    pub limite: Decimal,
    pub umbral: u32,
    pub faltantes: Vec<TasaFaltante>,
}

/// Resultado de calcular el avance del presupuesto mensual de una categoría.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoAvance {
    /// La categoría no tiene límite vigente en el mes consultado.
    SinLimite,
    /// Todas las tasas existen y el avance se calculó con precisión exacta.
    Calculado(AvanceCalculado),
    /// Falta al menos una tasa: no se calcula total ni porcentaje (INV-02).
    TasaFaltante(AvanceSinTasa),
}

/// Datos inmutables del libro requeridos por el motor de presupuestos.
#[derive(Debug, Clone, Copy)]
pub struct ContextoPresupuesto<'a> {
    pub moneda_base: &'a str,
    pub catalogo_monedas: &'a [Moneda],
    pub categorias: &'a [NodoCategoria],
    pub historial_limites: &'a [CambioLimitePresupuesto],
    pub movimientos: &'a [Movimiento],
    pub ajustes: &'a [Ajuste],
    pub tasas: &'a [Tasa],
}

fn decimales_de_moneda(codigo: &str, catalogo_monedas: &[Moneda]) -> u32 {
    catalogo_monedas
        .iter()
        .find(|m| m.codigo.eq_ignore_ascii_case(codigo))
        .map(|m| m.decimales)
        .unwrap_or(2)
}

/// Calcula el avance del presupuesto mensual de `id_categoria` en `mes` (`AAAA-MM`).
pub fn calcular_avance_mes(
    id_categoria: &str,
    mes: &str,
    ctx: &ContextoPresupuesto<'_>,
) -> ResultadoAvance {
    let Some(limite) = resolver_limite_vigente(ctx.historial_limites, id_categoria, mes) else {
        return ResultadoAvance::SinLimite;
    };

    let categoria_ruta = ruta_categoria(id_categoria, ctx.categorias);
    let moneda_base = ctx.moneda_base.trim().to_uppercase();
    let decimales_base = decimales_de_moneda(&moneda_base, ctx.catalogo_monedas);
    let limite_formateado = redondear_para_mostrar(limite.monto, decimales_base);

    let gastos = recolectar_gastos_del_mes(
        id_categoria,
        mes,
        ctx.categorias,
        ctx.movimientos,
        ctx.ajustes,
    );

    match valorar_gastos_del_mes(&gastos, &moneda_base, ctx.tasas, ctx.catalogo_monedas) {
        Err(faltantes) => ResultadoAvance::TasaFaltante(AvanceSinTasa {
            id_categoria: id_categoria.to_string(),
            categoria_ruta,
            mes: mes.to_string(),
            moneda_base,
            limite: limite_formateado,
            umbral: limite.umbral,
            faltantes,
        }),
        Ok(val) => {
            let (estado, excedido_exacto) =
                clasificar_estado(val.total_exacto, limite.monto, limite.umbral);
            let excedido_mostrado =
                excedido_exacto.map(|exc| redondear_para_mostrar(exc, decimales_base));
            let porcentaje_mostrado = calcular_porcentaje_mostrado(val.total_exacto, limite.monto);

            ResultadoAvance::Calculado(AvanceCalculado {
                id_categoria: id_categoria.to_string(),
                categoria_ruta,
                mes: mes.to_string(),
                moneda_base,
                limite: limite_formateado,
                umbral: limite.umbral,
                gastado_exacto: val.total_exacto,
                gastado_mostrado: val.total_mostrado,
                porcentaje_mostrado,
                estado,
                excedido_exacto,
                excedido_mostrado,
                tasas_usadas: val.tasas_usadas,
            })
        }
    }
}

/// Calcula el avance de todas las categorías que tienen límite vigente en `mes` (`AAAA-MM`),
/// preservando el orden determinista de aparición en el historial.
pub fn calcular_avances_del_mes(mes: &str, ctx: &ContextoPresupuesto<'_>) -> Vec<ResultadoAvance> {
    let mut ids: Vec<&str> = Vec::new();
    for cambio in ctx.historial_limites {
        let id = cambio.id_categoria();
        if !ids.contains(&id) {
            ids.push(id);
        }
    }

    ids.into_iter()
        .filter_map(|id| match calcular_avance_mes(id, mes, ctx) {
            ResultadoAvance::SinLimite => None,
            avance => Some(avance),
        })
        .collect()
}

/// Tipo de cruce de presupuesto que dispara un aviso in-app no bloqueante (RF-PRE-03).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoAvisoPresupuesto {
    /// El gasto llevó el acumulado a alcanzar o superar el umbral sin pasar el límite.
    Umbral,
    /// El gasto llevó el acumulado a superar el límite mensual.
    Limite,
}

impl TipoAvisoPresupuesto {
    /// Representación textual esperada por los comandos y la interfaz (`"umbral"` o `"limite"`).
    pub fn a_texto(&self) -> &'static str {
        match self {
            TipoAvisoPresupuesto::Umbral => "umbral",
            TipoAvisoPresupuesto::Limite => "limite",
        }
    }
}

/// Evento de aviso emitido una sola vez por cruce al registrar un gasto (RF-PRE-03).
/// Nunca bloquea el registro del gasto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvisoPresupuesto {
    pub tipo: TipoAvisoPresupuesto,
    pub id_categoria: String,
    pub categoria_ruta: String,
    pub mes: String,
    pub moneda_base: String,
    pub gastado_exacto: Decimal,
    pub gastado_mostrado: Decimal,
    pub limite: Decimal,
    pub umbral: u32,
    pub porcentaje_mostrado: u32,
    /// Monto exacto excedido (`Some` solo en [`TipoAvisoPresupuesto::Limite`]).
    pub excedido_exacto: Option<Decimal>,
    /// Monto excedido redondeado para mostrar (`Some` solo en [`TipoAvisoPresupuesto::Limite`]).
    pub excedido_mostrado: Option<Decimal>,
}

/// Detecta los cruces de umbral o límite provocados al registrar `nuevo_gasto` (RF-PRE-03).
///
/// Reglas garantizadas:
/// - **No bloqueante**: devuelve siempre un `Vec<AvisoPresupuesto>` y nunca falla ni impide el
///   registro (tampoco si falta una tasa o si la categoría no tiene límite).
/// - **Una vez por cruce**: solo emite aviso cuando el estado cambia de `EnOrden` a
///   `CercaDelLimite` (`TipoAvisoPresupuesto::Umbral`) o cuando pasa a `Excedido` desde un estado
///   no excedido (`TipoAvisoPresupuesto::Limite` con el monto excedido). Si ya estaba en
///   `CercaDelLimite` o `Excedido`, no repite el aviso.
/// - **Jerarquía de dos niveles**: si `nuevo_gasto` está en una subcategoría, evalúa tanto el
///   presupuesto propio de la subcategoría como el de su categoría padre.
/// - **Ingresos y ajustes excluidos**: un ingreso nunca dispara avisos de presupuesto.
pub fn detectar_cruces_al_registrar(
    nuevo_gasto: &Movimiento,
    ctx_previo: &ContextoPresupuesto<'_>,
) -> Vec<AvisoPresupuesto> {
    if nuevo_gasto.tipo != TipoMovimiento::Gasto
        || matches!(nuevo_gasto.estado, EstadoMovimiento::Ajuste { .. })
    {
        return Vec::new();
    }

    let Some(mes) = mes_de_fecha(&nuevo_gasto.fecha) else {
        return Vec::new();
    };

    // Categorías potencialmente afectadas: la del gasto y, si es subcategoría, su padre.
    let mut categorias_afectadas: Vec<String> = vec![nuevo_gasto.id_categoria.clone()];
    if let Some(cat) = ctx_previo
        .categorias
        .iter()
        .find(|c| c.id == nuevo_gasto.id_categoria)
        && let Some(ref id_padre) = cat.id_padre
        && !categorias_afectadas.iter().any(|id| id == id_padre)
    {
        categorias_afectadas.push(id_padre.clone());
    }

    // Construimos el estado posterior sin duplicar si el movimiento ya estuviera en la lista.
    let mut movimientos_despues: Vec<Movimiento> = ctx_previo.movimientos.to_vec();
    if !movimientos_despues.iter().any(|m| m.id == nuevo_gasto.id) {
        movimientos_despues.push(nuevo_gasto.clone());
    }
    let ctx_despues = ContextoPresupuesto {
        movimientos: &movimientos_despues,
        ..*ctx_previo
    };

    let mut avisos = Vec::new();
    for id_cat in &categorias_afectadas {
        let antes = calcular_avance_mes(id_cat, mes, ctx_previo);
        let despues = calcular_avance_mes(id_cat, mes, &ctx_despues);

        if let (ResultadoAvance::Calculado(a), ResultadoAvance::Calculado(d)) = (antes, despues) {
            let tipo_aviso = match (a.estado, d.estado) {
                (EstadoPresupuesto::EnOrden, EstadoPresupuesto::CercaDelLimite) => {
                    Some(TipoAvisoPresupuesto::Umbral)
                }
                (
                    EstadoPresupuesto::EnOrden | EstadoPresupuesto::CercaDelLimite,
                    EstadoPresupuesto::Excedido,
                ) => Some(TipoAvisoPresupuesto::Limite),
                _ => None,
            };

            if let Some(tipo) = tipo_aviso {
                avisos.push(AvisoPresupuesto {
                    tipo,
                    id_categoria: d.id_categoria,
                    categoria_ruta: d.categoria_ruta,
                    mes: d.mes,
                    moneda_base: d.moneda_base,
                    gastado_exacto: d.gastado_exacto,
                    gastado_mostrado: d.gastado_mostrado,
                    limite: d.limite,
                    umbral: d.umbral,
                    porcentaje_mostrado: d.porcentaje_mostrado,
                    excedido_exacto: d.excedido_exacto,
                    excedido_mostrado: d.excedido_mostrado,
                });
            }
        }
    }

    avisos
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
            id_categoria: "gasto:otros".into(),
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

    #[test]
    fn clasificar_estado_compara_con_decimales_exactos_sin_redondeo_prematuro() {
        // Límite 1000, umbral 80% -> umbral exacto = 800.00
        // 799.99 redondea a 80% para mostrar, pero sigue EnOrden porque 799.99 < 800.00
        assert_eq!(
            calcular_porcentaje_mostrado(dec!(799.99), dec!(1000.00)),
            80
        );
        assert_eq!(
            clasificar_estado(dec!(799.99), dec!(1000.00), 80),
            (EstadoPresupuesto::EnOrden, None)
        );

        // Cruce exacto del umbral: 800.00 -> CercaDelLimite
        assert_eq!(
            clasificar_estado(dec!(800.00), dec!(1000.00), 80),
            (EstadoPresupuesto::CercaDelLimite, None)
        );

        // Exacto en el límite: 1000.00 -> sigue CercaDelLimite (sin pasar el límite)
        assert_eq!(
            clasificar_estado(dec!(1000.00), dec!(1000.00), 80),
            (EstadoPresupuesto::CercaDelLimite, None)
        );

        // Un céntimo sobre el límite -> Excedido por 0.01
        assert_eq!(
            clasificar_estado(dec!(1000.01), dec!(1000.00), 80),
            (EstadoPresupuesto::Excedido, Some(dec!(0.01)))
        );
    }

    #[test]
    fn detectar_cruces_emite_una_vez_por_cruce_y_evalua_subcategoria_y_padre() {
        let categorias = vec![
            NodoCategoria::raiz("gasto:alimentacion", "Alimentación"),
            NodoCategoria::subcategoria("sub:delivery", "Delivery", "gasto:alimentacion"),
        ];
        let historial = vec![
            CambioLimitePresupuesto::Definido(LimitePresupuesto {
                id_categoria: "gasto:alimentacion".into(),
                monto: dec!(60000.00),
                umbral: 80,
                desde: "2026-11".into(),
            }),
            CambioLimitePresupuesto::Definido(LimitePresupuesto {
                id_categoria: "sub:delivery".into(),
                monto: dec!(10000.00),
                umbral: 80,
                desde: "2026-11".into(),
            }),
        ];

        let mut movimientos = vec![gasto(
            "m-1",
            "gasto:alimentacion",
            dec!(46000.00),
            "2026-11-05",
        )];

        let monedas = Moneda::catalogo();
        let detectar = |nuevo: &Movimiento, movs: &[Movimiento]| {
            let ctx = ContextoPresupuesto {
                moneda_base: "VES",
                catalogo_monedas: &monedas,
                categorias: &categorias,
                historial_limites: &historial,
                movimientos: movs,
                ajustes: &[],
                tasas: &[],
            };
            detectar_cruces_al_registrar(nuevo, &ctx)
        };

        // Gasto de 8.500 en Delivery: cruza umbral de Delivery (85%) Y umbral de Alimentación (91%)
        let g2 = gasto("m-2", "sub:delivery", dec!(8500.00), "2026-11-10");
        let avisos_1 = detectar(&g2, &movimientos);
        assert_eq!(avisos_1.len(), 2);
        assert_eq!(avisos_1[0].id_categoria, "sub:delivery");
        assert_eq!(avisos_1[0].categoria_ruta, "Alimentación › Delivery");
        assert_eq!(avisos_1[0].tipo, TipoAvisoPresupuesto::Umbral);
        assert_eq!(avisos_1[1].id_categoria, "gasto:alimentacion");
        assert_eq!(avisos_1[1].tipo, TipoAvisoPresupuesto::Umbral);
        movimientos.push(g2);

        // Otro gasto pequeño de 500 en Delivery: ambos siguen CercaDelLimite -> NO repite avisos
        let g3 = gasto("m-3", "sub:delivery", dec!(500.00), "2026-11-12");
        assert!(detectar(&g3, &movimientos).is_empty());
        movimientos.push(g3);

        // Gasto de 6.000 en Delivery: ambos superan su límite -> 2 avisos de tipo Limite
        let g4 = gasto("m-4", "sub:delivery", dec!(6000.00), "2026-11-15");
        let avisos_3 = detectar(&g4, &movimientos);
        assert_eq!(avisos_3.len(), 2);
        assert_eq!(avisos_3[0].tipo, TipoAvisoPresupuesto::Limite);
        assert_eq!(avisos_3[0].excedido_mostrado, Some(dec!(5000.00)));
        assert_eq!(avisos_3[1].tipo, TipoAvisoPresupuesto::Limite);
        assert_eq!(avisos_3[1].excedido_mostrado, Some(dec!(1000.00)));
        movimientos.push(g4);

        // Gasto adicional ya excedido -> NO vuelve a avisar
        let g5 = gasto("m-5", "sub:delivery", dec!(1000.00), "2026-11-20");
        assert!(detectar(&g5, &movimientos).is_empty());
    }

    #[test]
    fn detectar_cruces_salto_directo_de_en_orden_a_excedido_emite_solo_limite() {
        let categorias = vec![NodoCategoria::raiz("gasto:alimentacion", "Alimentación")];
        let historial = vec![CambioLimitePresupuesto::Definido(LimitePresupuesto {
            id_categoria: "gasto:alimentacion".into(),
            monto: dec!(10000.00),
            umbral: 80,
            desde: "2026-11".into(),
        })];
        let ctx = ContextoPresupuesto {
            moneda_base: "VES",
            catalogo_monedas: &Moneda::catalogo(),
            categorias: &categorias,
            historial_limites: &historial,
            movimientos: &[],
            ajustes: &[],
            tasas: &[],
        };
        let gasto_grande = gasto("m-1", "gasto:alimentacion", dec!(12500.00), "2026-11-02");
        let avisos = detectar_cruces_al_registrar(&gasto_grande, &ctx);
        assert_eq!(avisos.len(), 1);
        assert_eq!(avisos[0].tipo, TipoAvisoPresupuesto::Limite);
        assert_eq!(avisos[0].excedido_mostrado, Some(dec!(2500.00)));
    }
}
