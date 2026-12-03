//! Comandos de los informes del libro personal (Entrega 9).
//!
//!   avance_presupuestos_del_mes   avance de todos los límites vigentes en un mes
//!   gasto_por_categoria           gasto de un rango de fechas por categoría y subcategoría
//!
//! Solo traducen DTO ↔ casos de uso: el cálculo (tasa de la fecha de cada gasto, redondeo
//! único, tasas faltantes) es del núcleo. Funcionan sin red y sin sesión (RNF-03, INV-16).

use std::sync::Mutex;

use aplicacion::CasosDeUso;
use aplicacion::presupuestos::{AvancePresupuestoVista, InformeGastoCategoriaVista};
use tauri::State;

use crate::EstadoCasosDeUso;
use crate::cuentas::bloquear;
use crate::dto::{ConsultaAvanceDto, ConsultaGastoCategoriaDto, ErroresDto};

pub(crate) fn avance_del_mes(
    casos: &Mutex<CasosDeUso>,
    datos: ConsultaAvanceDto,
) -> Result<Vec<AvancePresupuestoVista>, ErroresDto> {
    let casos = bloquear(casos);
    let mes = datos
        .mes
        .map(|m| m.trim().to_string())
        .filter(|m| !m.is_empty())
        .unwrap_or_else(|| casos.mes_en_curso());
    casos
        .listar_avances_presupuestos(&mes)
        .map_err(ErroresDto::from)
}

pub(crate) fn gasto_por_categoria_en(
    casos: &Mutex<CasosDeUso>,
    datos: ConsultaGastoCategoriaDto,
) -> Result<InformeGastoCategoriaVista, ErroresDto> {
    bloquear(casos)
        .informe_gasto_por_categoria(&datos.desde, &datos.hasta, datos.cuenta_id.as_deref())
        .map_err(ErroresDto::from)
}

/// Avance de los presupuestos del mes (`AAAA-MM`); sin mes, el en curso (RF-PRE-02).
/// Se invoca con `invoke('avance_presupuestos_del_mes', { datos: { mes } })`.
#[tauri::command]
pub fn avance_presupuestos_del_mes(
    estado: State<'_, EstadoCasosDeUso>,
    datos: Option<ConsultaAvanceDto>,
) -> Result<Vec<AvancePresupuestoVista>, ErroresDto> {
    avance_del_mes(&estado, datos.unwrap_or_default())
}

/// Gasto por categoría entre dos fechas, de todas las cuentas o de una (RF-INF-02).
/// Se invoca con `invoke('gasto_por_categoria', { datos: { desde, hasta, cuenta_id } })`.
#[tauri::command]
pub fn gasto_por_categoria(
    estado: State<'_, EstadoCasosDeUso>,
    datos: ConsultaGastoCategoriaDto,
) -> Result<InformeGastoCategoriaVista, ErroresDto> {
    gasto_por_categoria_en(&estado, datos)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use aplicacion::{NuevaCuenta, NuevoMovimiento};

    fn bien<T>(r: Result<T, ErroresDto>) -> T {
        match r {
            Ok(v) => v,
            Err(e) => panic!(
                "se esperaba Ok: {:?}",
                e.errores.iter().map(|x| &x.mensaje).collect::<Vec<_>>()
            ),
        }
    }

    fn campos(r: Result<InformeGastoCategoriaVista, ErroresDto>) -> Vec<Option<String>> {
        match r {
            Ok(_) => panic!("se esperaba un error"),
            Err(e) => e.errores.into_iter().map(|x| x.campo).collect(),
        }
    }

    fn casos_con_un_gasto() -> (Mutex<CasosDeUso>, String) {
        let mut c = crate::crear_casos_de_uso();
        let cuenta = c
            .crear_cuenta(NuevaCuenta {
                nombre: "Efectivo".into(),
                tipo: "efectivo".into(),
                moneda: "USD".into(),
                saldo_inicial: "100.00".into(),
            })
            .unwrap()
            .id;
        let hoy = format!("{}-01", c.mes_en_curso());
        c.registrar_movimiento(NuevoMovimiento {
            cuenta_id: cuenta.clone(),
            tipo: "gasto".into(),
            monto: "12.30".into(),
            fecha: hoy,
            categoria_id: "gasto:salud".into(),
            nota: None,
        })
        .unwrap();
        (Mutex::new(c), cuenta)
    }

    #[test]
    fn el_informe_viaja_con_los_campos_que_espera_la_interfaz() {
        let (casos, cuenta) = casos_con_un_gasto();
        let mes = bloquear(&casos).mes_en_curso();
        let inf = bien(gasto_por_categoria_en(
            &casos,
            ConsultaGastoCategoriaDto {
                desde: format!("{mes}-01"),
                hasta: format!("{mes}-28"),
                cuenta_id: Some(cuenta),
            },
        ));
        let json = serde_json::to_value(&inf).unwrap();
        for campo in [
            "desde",
            "hasta",
            "moneda_base",
            "cuenta_id",
            "total",
            "categorias",
        ] {
            assert!(json.get(campo).is_some(), "falta {campo}");
        }
        let fila = &json["categorias"][0];
        for campo in [
            "id_categoria",
            "nombre",
            "archivada",
            "gastado",
            "faltantes",
            "limite",
            "umbral",
            "porcentaje",
            "estado",
            "excedido",
            "subcategorias",
        ] {
            assert!(fila.get(campo).is_some(), "falta {campo} en la fila");
        }
        assert_eq!(fila["gastado"], "12.30");
        assert_eq!(json["total"], "12.30");
    }

    #[test]
    fn el_informe_rechaza_un_rango_invertido_en_el_campo_hasta() {
        let (casos, _) = casos_con_un_gasto();
        assert_eq!(
            campos(gasto_por_categoria_en(
                &casos,
                ConsultaGastoCategoriaDto {
                    desde: "2026-11-30".into(),
                    hasta: "2026-11-01".into(),
                    cuenta_id: None,
                },
            )),
            vec![Some("hasta".to_string())]
        );
    }

    #[test]
    fn sin_mes_el_avance_es_el_del_mes_en_curso() {
        let (casos, _) = casos_con_un_gasto();
        bien(
            bloquear(&casos)
                .definir_limite(aplicacion::NuevoLimite {
                    id_categoria: "gasto:salud".into(),
                    monto: "100.00".into(),
                    umbral: None,
                })
                .map_err(ErroresDto::from),
        );
        let mes = bloquear(&casos).mes_en_curso();
        let avances = bien(avance_del_mes(&casos, ConsultaAvanceDto { mes: None }));
        assert_eq!(avances.len(), 1);
        assert_eq!(avances[0].mes, mes);
        assert_eq!(avances[0].gastado.as_deref(), Some("12.30"));
        assert_eq!(avances[0].porcentaje, Some(12));
        // Un mes sin límites vigentes (antes de definirlo) no trae avances.
        let antes = bien(avance_del_mes(
            &casos,
            ConsultaAvanceDto {
                mes: Some("2000-01".into()),
            },
        ));
        assert!(antes.is_empty());
    }
}
