//! Vistas serializables de la evolución del patrimonio (Entrega 10).
//!
//! Traduce los resultados exactos de [`dominio::patrimonio`] a estructuras listas para
//! cruzar la frontera Tauri ↔ interfaz con los montos ya formateados como texto (INV-03).

use dominio::Moneda;
use dominio::patrimonio::{ComposicionMoneda, EvolucionPatrimonio, TasaFaltante};

use crate::presupuestos::{decimales_base, formatear_decimal};
use serde::Serialize;

/// Tasa que falta para valorar una moneda en un cierre del patrimonio (INV-02).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TasaFaltantePatrimonioVista {
    pub origen: String,
    pub destino: String,
    pub fecha: String,
}

/// Patrimonio total al cierre de un mes, ya formateado para la interfaz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CierreMesPatrimonioVista {
    pub mes: String,
    pub fecha_cierre: String,
    /// `None` si falta alguna tasa del cierre; nunca se muestra un total incorrecto.
    pub total: Option<String>,
    pub faltantes: Vec<TasaFaltantePatrimonioVista>,
}

/// Composición del patrimonio de una moneda a la fecha de consulta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComposicionMonedaVista {
    pub moneda: String,
    /// Saldo en la moneda original, con sus decimales.
    pub saldo: String,
    /// Equivalente en moneda base; `None` si falta la tasa.
    pub en_moneda_base: Option<String>,
    pub faltantes: Vec<TasaFaltantePatrimonioVista>,
}

/// Evolución del patrimonio lista para la interfaz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EvolucionPatrimonioVista {
    pub moneda_base: String,
    pub fecha_consulta: String,
    pub cuenta_id: Option<String>,
    /// Del cierre más antiguo al más reciente.
    pub meses: Vec<CierreMesPatrimonioVista>,
    /// Una fila por moneda con saldo a `fecha_consulta`.
    pub por_moneda: Vec<ComposicionMonedaVista>,
}

fn tasa_faltante_a_vista(faltante: TasaFaltante) -> TasaFaltantePatrimonioVista {
    TasaFaltantePatrimonioVista {
        origen: faltante.moneda_origen,
        destino: faltante.moneda_destino,
        fecha: faltante.fecha,
    }
}

fn decimales_de(moneda: &str, catalogo_monedas: &[Moneda]) -> u32 {
    catalogo_monedas
        .iter()
        .find(|m| m.codigo.eq_ignore_ascii_case(moneda))
        .map(|m| m.decimales)
        .unwrap_or(2)
}

fn composicion_a_vista(
    composicion: ComposicionMoneda,
    catalogo_monedas: &[Moneda],
    decimales_base: u32,
) -> ComposicionMonedaVista {
    ComposicionMonedaVista {
        saldo: formatear_decimal(
            composicion.saldo,
            decimales_de(&composicion.moneda, catalogo_monedas),
        ),
        en_moneda_base: composicion
            .en_moneda_base
            .map(|valor| formatear_decimal(valor, decimales_base)),
        faltantes: composicion
            .faltantes
            .into_iter()
            .map(tasa_faltante_a_vista)
            .collect(),
        moneda: composicion.moneda,
    }
}

/// Convierte la evolución exacta del dominio a la vista con montos como texto.
pub fn evolucion_patrimonio_a_vista(
    evolucion: EvolucionPatrimonio,
    catalogo_monedas: &[Moneda],
) -> EvolucionPatrimonioVista {
    let decimales_base = decimales_base(&evolucion.moneda_base, catalogo_monedas);
    EvolucionPatrimonioVista {
        meses: evolucion
            .meses
            .into_iter()
            .map(|mes| CierreMesPatrimonioVista {
                total: mes
                    .total
                    .map(|valor| formatear_decimal(valor, decimales_base)),
                faltantes: mes
                    .faltantes
                    .into_iter()
                    .map(tasa_faltante_a_vista)
                    .collect(),
                mes: mes.mes,
                fecha_cierre: mes.fecha_cierre,
            })
            .collect(),
        por_moneda: evolucion
            .por_moneda
            .into_iter()
            .map(|composicion| composicion_a_vista(composicion, catalogo_monedas, decimales_base))
            .collect(),
        moneda_base: evolucion.moneda_base,
        fecha_consulta: evolucion.fecha_consulta,
        cuenta_id: evolucion.cuenta_id,
    }
}
