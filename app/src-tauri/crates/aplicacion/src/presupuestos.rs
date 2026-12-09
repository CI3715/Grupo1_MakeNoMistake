//! Vistas serializables y adaptadores de presentación del motor de presupuestos (Entrega 9).
//!
//! Traduce los resultados exactos de [`dominio::presupuestos`] a estructuras listas para
//! cruzar la frontera Tauri ↔ interfaz con los montos ya formateados como texto (INV-03).

use dominio::Moneda;
use dominio::presupuestos::{
    AvanceCalculado, AvanceSinTasa, AvisoPresupuesto, ContextoPresupuesto, ResultadoAvance,
    TasaFaltante, calcular_avance_mes, calcular_avances_del_mes, detectar_cruces_al_registrar,
};
use rust_decimal::Decimal;
use serde::Serialize;

use crate::vistas::TasaUsadaVista;

/// Tasa de cambio faltante que impide calcular el avance de un presupuesto (INV-02).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TasaFaltantePresupuestoVista {
    pub origen: String,
    pub destino: String,
    pub fecha: String,
}

/// Vista del avance mensual de una categoría con presupuesto (RF-PRE-02, RF-PRE-03).
///
/// Si falta alguna tasa (`faltantes` no vacío), `gastado`, `porcentaje`, `estado` y `excedido`
/// son `None` para nunca mostrar un porcentaje incorrecto (INV-02).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AvancePresupuestoVista {
    pub id_categoria: String,
    pub categoria_ruta: String,
    pub mes: String,
    pub moneda_base: String,
    pub limite: String,
    pub umbral: u32,
    pub gastado: Option<String>,
    pub porcentaje: Option<u32>,
    pub estado: Option<String>,
    pub excedido: Option<String>,
    pub tasas_usadas: Vec<TasaUsadaVista>,
    pub faltantes: Vec<TasaFaltantePresupuestoVista>,
}

/// Aviso de presupuesto emitido una sola vez por cruce al registrar un gasto (RF-PRE-03).
/// Alineado con `AvisoPresupuestoDto` de la interfaz (`tipo`: `"umbral"` o `"limite"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AvisoPresupuestoVista {
    pub tipo: String,
    pub id_categoria: String,
    pub categoria: String,
    pub mes: String,
    pub moneda: String,
    pub gastado: String,
    pub limite: String,
    pub umbral: String,
    pub porcentaje: u32,
    pub excedido: Option<String>,
}

pub(crate) fn decimales_base(moneda_base: &str, catalogo_monedas: &[Moneda]) -> u32 {
    catalogo_monedas
        .iter()
        .find(|m| m.codigo.eq_ignore_ascii_case(moneda_base))
        .map(|m| m.decimales)
        .unwrap_or(2)
}

pub(crate) fn formatear_decimal(valor: Decimal, decimales: u32) -> String {
    let mut d = valor;
    d.rescale(decimales);
    d.to_string()
}

fn tasa_faltante_a_vista(f: TasaFaltante) -> TasaFaltantePresupuestoVista {
    TasaFaltantePresupuestoVista {
        origen: f.moneda_origen,
        destino: f.moneda_destino,
        fecha: f.fecha,
    }
}

/// Convierte un [`AvanceCalculado`] del dominio en su vista de texto formateado.
pub fn avance_calculado_a_vista(
    avance: AvanceCalculado,
    catalogo_monedas: &[Moneda],
) -> AvancePresupuestoVista {
    let decs = decimales_base(&avance.moneda_base, catalogo_monedas);
    AvancePresupuestoVista {
        id_categoria: avance.id_categoria,
        categoria_ruta: avance.categoria_ruta,
        mes: avance.mes,
        moneda_base: avance.moneda_base,
        limite: formatear_decimal(avance.limite, decs),
        umbral: avance.umbral,
        gastado: Some(formatear_decimal(avance.gastado_mostrado, decs)),
        porcentaje: Some(avance.porcentaje_mostrado),
        estado: Some(avance.estado.a_texto().to_string()),
        excedido: avance
            .excedido_mostrado
            .map(|exc| formatear_decimal(exc, decs)),
        tasas_usadas: avance
            .tasas_usadas
            .into_iter()
            .map(|t| TasaUsadaVista {
                origen: t.moneda_origen,
                destino: t.moneda_destino,
                valor: t.valor.to_string(),
                fecha: t.fecha,
                fuente: t.fuente,
                es_inversa: t.es_inversa,
            })
            .collect(),
        faltantes: Vec::new(),
    }
}

/// Convierte un [`AvanceSinTasa`] del dominio en su vista con las tasas faltantes explícitas.
pub fn avance_sin_tasa_a_vista(
    avance: AvanceSinTasa,
    catalogo_monedas: &[Moneda],
) -> AvancePresupuestoVista {
    let decs = decimales_base(&avance.moneda_base, catalogo_monedas);
    AvancePresupuestoVista {
        id_categoria: avance.id_categoria,
        categoria_ruta: avance.categoria_ruta,
        mes: avance.mes,
        moneda_base: avance.moneda_base,
        limite: formatear_decimal(avance.limite, decs),
        umbral: avance.umbral,
        gastado: None,
        porcentaje: None,
        estado: None,
        excedido: None,
        tasas_usadas: Vec::new(),
        faltantes: avance
            .faltantes
            .into_iter()
            .map(tasa_faltante_a_vista)
            .collect(),
    }
}

/// Convierte un [`ResultadoAvance`] en vista serializable (`None` si no hay límite vigente).
pub fn resultado_avance_a_vista(
    resultado: ResultadoAvance,
    catalogo_monedas: &[Moneda],
) -> Option<AvancePresupuestoVista> {
    match resultado {
        ResultadoAvance::SinLimite => None,
        ResultadoAvance::Calculado(c) => Some(avance_calculado_a_vista(c, catalogo_monedas)),
        ResultadoAvance::TasaFaltante(s) => Some(avance_sin_tasa_a_vista(s, catalogo_monedas)),
    }
}

/// Convierte un [`AvisoPresupuesto`] en su vista lista para enviar al frontend.
pub fn aviso_a_vista(
    aviso: AvisoPresupuesto,
    catalogo_monedas: &[Moneda],
) -> AvisoPresupuestoVista {
    let decs = decimales_base(&aviso.moneda_base, catalogo_monedas);
    AvisoPresupuestoVista {
        tipo: aviso.tipo.a_texto().to_string(),
        id_categoria: aviso.id_categoria,
        categoria: aviso.categoria_ruta,
        mes: aviso.mes,
        moneda: aviso.moneda_base,
        gastado: formatear_decimal(aviso.gastado_mostrado, decs),
        limite: formatear_decimal(aviso.limite, decs),
        umbral: aviso.umbral.to_string(),
        porcentaje: aviso.porcentaje_mostrado,
        excedido: aviso
            .excedido_mostrado
            .map(|exc| formatear_decimal(exc, decs)),
    }
}

/// Calcula y formatea el avance de una categoría en `mes` (`AAAA-MM`).
pub fn avance_categoria_vista(
    id_categoria: &str,
    mes: &str,
    ctx: &ContextoPresupuesto<'_>,
) -> Option<AvancePresupuestoVista> {
    let res = calcular_avance_mes(id_categoria, mes, ctx);
    resultado_avance_a_vista(res, ctx.catalogo_monedas)
}

/// Calcula y formatea el avance de todas las categorías con presupuesto vigente en `mes`.
pub fn avances_del_mes_vista(
    mes: &str,
    ctx: &ContextoPresupuesto<'_>,
) -> Vec<AvancePresupuestoVista> {
    calcular_avances_del_mes(mes, ctx)
        .into_iter()
        .filter_map(|r| resultado_avance_a_vista(r, ctx.catalogo_monedas))
        .collect()
}

/// Detecta cruces de presupuesto al registrar `nuevo_gasto` y devuelve sus vistas no bloqueantes.
pub fn avisos_al_registrar_vista(
    nuevo_gasto: &dominio::Movimiento,
    ctx_previo: &ContextoPresupuesto<'_>,
) -> Vec<AvisoPresupuestoVista> {
    detectar_cruces_al_registrar(nuevo_gasto, ctx_previo)
        .into_iter()
        .map(|a| aviso_a_vista(a, ctx_previo.catalogo_monedas))
        .collect()
}

// ---------- Informe de gasto por categoría (RF-INF-02) ----------

/// Una subcategoría dentro del desglose del informe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FilaSubcategoriaGastoVista {
    pub id_categoria: String,
    pub nombre: String,
    pub archivada: bool,
    /// `None` si falta una tasa para valorarla.
    pub gastado: Option<String>,
    pub faltantes: Vec<TasaFaltantePresupuestoVista>,
}

/// Una categoría de primer nivel con su gasto en el rango y, si lo tiene, su presupuesto
/// del mes (solo cuando el rango cae dentro de un mismo mes).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FilaCategoriaGastoVista {
    pub id_categoria: String,
    pub nombre: String,
    pub archivada: bool,
    pub gastado: Option<String>,
    pub faltantes: Vec<TasaFaltantePresupuestoVista>,
    pub limite: Option<String>,
    pub umbral: Option<u32>,
    pub porcentaje: Option<u32>,
    pub estado: Option<String>,
    pub excedido: Option<String>,
    pub subcategorias: Vec<FilaSubcategoriaGastoVista>,
}

/// Informe de gasto por categoría listo para la interfaz, con los montos como texto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InformeGastoCategoriaVista {
    pub desde: String,
    pub hasta: String,
    pub moneda_base: String,
    pub cuenta_id: Option<String>,
    /// `None` si falta alguna tasa.
    pub total: Option<String>,
    pub categorias: Vec<FilaCategoriaGastoVista>,
}

/// Traduce el informe del dominio a su vista. `nombre` da el nombre y si está archivada
/// cada categoría; `avance`, el presupuesto del mes de una categoría si lo tiene.
pub fn informe_gasto_a_vista(
    informe: dominio::informes::InformeGastoPorCategoria,
    nombre: &dyn Fn(&str) -> (String, bool),
    avance: &dyn Fn(&str) -> Option<AvancePresupuestoVista>,
    catalogo_monedas: &[Moneda],
) -> InformeGastoCategoriaVista {
    let decs = decimales_base(&informe.moneda_base, catalogo_monedas);
    let texto = |v: Option<Decimal>| v.map(|d| formatear_decimal(d, decs));
    let faltantes = |l: Vec<TasaFaltante>| l.into_iter().map(tasa_faltante_a_vista).collect();
    let categorias = informe
        .categorias
        .into_iter()
        .map(|c| {
            let (nombre_cat, archivada) = nombre(&c.id_categoria);
            let presupuesto = avance(&c.id_categoria);
            FilaCategoriaGastoVista {
                nombre: nombre_cat,
                archivada,
                gastado: texto(c.gastado_mostrado),
                faltantes: faltantes(c.faltantes),
                limite: presupuesto.as_ref().map(|p| p.limite.clone()),
                umbral: presupuesto.as_ref().map(|p| p.umbral),
                porcentaje: presupuesto.as_ref().and_then(|p| p.porcentaje),
                estado: presupuesto.as_ref().and_then(|p| p.estado.clone()),
                excedido: presupuesto.and_then(|p| p.excedido),
                subcategorias: c
                    .subcategorias
                    .into_iter()
                    .map(|s| {
                        let (nombre_sub, archivada_sub) = nombre(&s.id_categoria);
                        FilaSubcategoriaGastoVista {
                            id_categoria: s.id_categoria,
                            nombre: nombre_sub,
                            archivada: archivada_sub,
                            gastado: texto(s.gastado_mostrado),
                            faltantes: faltantes(s.faltantes),
                        }
                    })
                    .collect(),
                id_categoria: c.id_categoria,
            }
        })
        .collect();
    InformeGastoCategoriaVista {
        desde: informe.desde,
        hasta: informe.hasta,
        moneda_base: informe.moneda_base,
        cuenta_id: informe.cuenta_id,
        total: texto(informe.total_mostrado),
        categorias,
    }
}

// ---------- Evolución mensual (Entrega 10) ----------

/// Ingresos, gastos y neto de un mes, como texto en la moneda base. Si falta una tasa, el
/// lado afectado y el neto llegan en `None` y `faltantes` dice cuáles faltan (INV-02).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MesEvolucionVista {
    /// `AAAA-MM`.
    pub mes: String,
    pub ingresos: Option<String>,
    pub gastos: Option<String>,
    pub neto: Option<String>,
    pub faltantes: Vec<TasaFaltantePresupuestoVista>,
}

/// Evolución mensual lista para la interfaz, del mes más antiguo al más reciente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EvolucionMensualVista {
    pub desde_mes: String,
    pub hasta_mes: String,
    pub moneda_base: String,
    pub cuenta_id: Option<String>,
    pub meses: Vec<MesEvolucionVista>,
    /// Totales del período; `None` si falta alguna tasa en algún mes.
    pub total_ingresos: Option<String>,
    pub total_gastos: Option<String>,
    pub total_neto: Option<String>,
}

/// Traduce la evolución del dominio a su vista con los montos como texto.
pub fn evolucion_a_vista(
    evolucion: dominio::evolucion::EvolucionMensual,
    catalogo_monedas: &[Moneda],
) -> EvolucionMensualVista {
    let decs = decimales_base(&evolucion.moneda_base, catalogo_monedas);
    let texto = |c: dominio::evolucion::Cifra| c.mostrado.map(|d| formatear_decimal(d, decs));
    EvolucionMensualVista {
        meses: evolucion
            .meses
            .into_iter()
            .map(|m| MesEvolucionVista {
                ingresos: texto(m.ingresos),
                gastos: texto(m.gastos),
                neto: texto(m.neto),
                faltantes: m.faltantes.into_iter().map(tasa_faltante_a_vista).collect(),
                mes: m.mes,
            })
            .collect(),
        total_ingresos: texto(evolucion.total_ingresos),
        total_gastos: texto(evolucion.total_gastos),
        total_neto: texto(evolucion.total_neto),
        desde_mes: evolucion.desde_mes,
        hasta_mes: evolucion.hasta_mes,
        moneda_base: evolucion.moneda_base,
        cuenta_id: evolucion.cuenta_id,
    }
}
