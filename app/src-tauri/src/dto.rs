use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct MonedaDto {
    pub codigo: String,
    pub nombre: String,
    pub simbolo: String,
    pub decimales: u8,
    pub de_fabrica: bool,
}

#[derive(Serialize)]
pub struct CuentaDto {
    pub id: String,
    pub nombre: String,
    pub tipo: String,
    pub moneda: String,
    pub saldo_actual: String,
}

#[derive(Serialize)]
pub struct SubtotalDto {
    pub moneda: String,
    pub total: String,
}

#[derive(Serialize)]
pub struct ListaCuentasDto {
    pub cuentas: Vec<CuentaDto>,
    pub subtotales: Vec<SubtotalDto>,
}

#[derive(Deserialize)]
pub struct NuevaCuentaDto {
    pub nombre: String,
    pub tipo: String,
    pub moneda: String,
    pub saldo_inicial: String,
}

#[derive(Serialize)]
pub struct ErrorCampo {
    pub campo: Option<String>,
    pub mensaje: String,
}

#[derive(Serialize)]
pub struct ErroresDto {
    pub errores: Vec<ErrorCampo>,
}

impl ErroresDto {
    /// Respuesta de los comandos de la Entrega 3 que aún no están conectados.
    #[allow(dead_code)] // los comandos ya no la usan
    pub fn no_implementado() -> Self {
        ErroresDto {
            errores: vec![ErrorCampo {
                campo: None,
                mensaje: "Esta función todavía no está disponible.".to_string(),
            }],
        }
    }
}

// ---------- Entrega 3: categorías, movimientos y detalle de cuenta ----------
//
// Convenciones (las mismas de la Entrega 2):
// - Todos los montos viajan como texto con punto decimal ("50.00"), nunca como
//   número; la interfaz solo les da formato. Un monto negativo lleva "-" y los
//   positivos no llevan "+".
// - Las fechas viajan como texto AAAA-MM-DD. «Hoy» es la fecha local del dispositivo.
// - Nombres en snake_case. Los errores usan `ErroresDto` con el campo que falla
//   (`cuenta`, `tipo`, `monto`, `fecha`, `categoria`, `nota`, `nombre`).
// - Los campos de entrada tienen valor por defecto para que un dato ausente se
//   rechace con un mensaje por campo y no con un error técnico.

/// Categoría de gasto o de ingreso. `tipo`: "gasto" o "ingreso".
#[derive(Serialize, Clone)]
pub struct CategoriaDto {
    pub id: String,
    pub nombre: String,
    pub tipo: String,
    pub de_fabrica: bool,
    /// Id de la categoría padre; `null` si es de primer nivel.
    pub id_padre: Option<String>,
    /// Alias de `id_padre` esperado por el árbol de categorías del frontend.
    pub padre_id: Option<String>,
    /// `true` si está archivada (ella o su padre): no se ofrece para movimientos nuevos.
    pub archivada: bool,
    /// `true` si existe otra categoría hermana con el mismo nombre normalizado (tras sincronizar).
    pub nombre_repetido: bool,
}

/// Datos para crear una categoría propia. `tipo`: "gasto" o "ingreso".
#[allow(dead_code)] // se leerán al conectar los casos de uso
#[derive(Deserialize)]
pub struct NuevaCategoriaDto {
    #[serde(default)]
    pub nombre: String,
    #[serde(default)]
    pub tipo: String,
    /// Id de la categoría padre para crear una subcategoría; ausente o `null` para una de primer nivel.
    #[serde(default, alias = "padre_id")]
    pub id_padre: Option<String>,
}

/// Datos para renombrar una categoría o subcategoría.
#[derive(Deserialize)]
pub struct RenombrarCategoriaDto {
    #[serde(default, alias = "id")]
    pub categoria_id: String,
    #[serde(default)]
    pub nombre: String,
}

/// Identificador de categoría recibido desde comandos del árbol.
#[derive(Deserialize)]
pub struct IdCategoriaDto {
    #[serde(default, alias = "id")]
    pub categoria_id: String,
}

/// Datos para pedir una sugerencia de categoría mientras se escribe la nota de un gasto.
#[derive(Deserialize)]
pub struct SugerirCategoriaDto {
    #[serde(default)]
    pub nota: String,
}

/// Categoría propuesta por el motor local (Entrega 9, RF-INF-06).
///
/// `origen`: "historial_exacto", "historial_palabras" o "diccionario". El comando
/// responde `null` cuando ninguna regla coincide.
#[derive(Serialize)]
pub struct SugerenciaCategoriaDto {
    pub categoria_id: String,
    pub ruta: String,
    pub motivo: String,
    pub origen: String,
}

/// Límite de gasto mensual vigente para una categoría o subcategoría.
#[derive(Serialize)]
pub struct LimiteDto {
    pub id_categoria: String,
    pub monto: String,
    pub umbral: u32,
    pub desde: String,
}

/// Datos para definir o actualizar el límite mensual de una categoría de gasto.
#[derive(Deserialize)]
pub struct NuevoLimiteDto {
    #[serde(default)]
    pub id_categoria: String,
    #[serde(default)]
    pub monto: String,
    #[serde(default)]
    pub umbral: Option<u32>,
}

/// Datos de un gasto o un ingreso nuevo (también para previsualizarlo).
/// `tipo`: "gasto" o "ingreso". `monto`: texto positivo ("50.00"); la moneda es
/// siempre la de la cuenta. `fecha`: AAAA-MM-DD. `nota`: opcional ("" si no hay).
#[allow(dead_code)] // se leerán al conectar los casos de uso
#[derive(Deserialize)]
pub struct NuevoMovimientoDto {
    #[serde(default)]
    pub cuenta_id: String,
    #[serde(default)]
    pub tipo: String,
    #[serde(default)]
    pub monto: String,
    #[serde(default)]
    pub fecha: String,
    #[serde(default)]
    pub categoria_id: String,
    #[serde(default)]
    pub nota: String,
}

/// Corrección de un movimiento: el monto correcto (0 lo anula por completo).
#[allow(dead_code)] // se leerán al conectar los casos de uso
#[derive(Deserialize)]
pub struct CorreccionDto {
    #[serde(default)]
    pub movimiento_id: String,
    #[serde(default)]
    pub monto_correcto: String,
}

/// Aviso de presupuesto emitido una sola vez por cruce al registrar un gasto (RF-PRE-03).
#[derive(Serialize)]
pub struct AvisoPresupuestoDto {
    pub tipo: String,
    pub categoria: String,
    pub moneda: String,
    pub gastado: String,
    pub limite: String,
    pub umbral: String,
    pub excedido: Option<String>,
}

/// Un movimiento del libro, listo para mostrar.
///
/// - `tipo`: "gasto" o "ingreso" (el ajuste hereda el del original).
/// - `monto`: valor absoluto registrado ("50.00"). `monto_con_signo`: efecto sobre
///   el saldo ("-50.00" para un gasto, "800.00" para un ingreso; en un ajuste, el
///   efecto del ajuste, por ejemplo "450.00").
/// - `estado`: "vigente", "corregido" (tiene al menos un ajuste) o "ajuste".
/// - `monto_vigente`: valor que hoy cuenta del movimiento (solo en gastos e
///   ingresos; `None` en un ajuste).
/// - `corrige_a`: identificador del original (solo en ajustes).
/// - `ajustes`: identificadores de los ajustes que lo corrigen (solo en originales).
/// - `monto_correcto`: monto que la persona indicó al corregir (solo en ajustes).
#[derive(Serialize)]
pub struct MovimientoDto {
    pub id: String,
    pub cuenta_id: String,
    pub tipo: String,
    pub monto: String,
    pub monto_con_signo: String,
    pub monto_vigente: Option<String>,
    pub fecha: String,
    pub categoria_id: String,
    pub categoria_nombre: String,
    pub nota: String,
    pub estado: String,
    pub corrige_a: Option<String>,
    pub ajustes: Vec<String>,
    pub monto_correcto: Option<String>,
    /// true si el movimiento viene de un gasto de grupo (no se corrige desde el libro).
    pub gasto_de_grupo: bool,
    /// Avisos de presupuesto provocados al registrar este gasto (Entrega 9, RF-PRE-03).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub avisos: Vec<AvisoPresupuestoDto>,
}

/// Cómo se compone el saldo: saldo actual = saldo inicial + ingresos − gastos ± ajustes.
/// `total_ajustes` puede ser negativo ("-20.00").
#[derive(Serialize)]
pub struct ComposicionDto {
    pub saldo_inicial: String,
    pub total_ingresos: String,
    pub total_gastos: String,
    pub total_ajustes: String,
}

/// Detalle de una cuenta: saldo actual, composición y movimientos del más
/// reciente al más antiguo (por fecha y, si empatan, por momento de registro).
#[derive(Serialize)]
pub struct DetalleCuentaDto {
    pub cuenta: CuentaDto,
    pub composicion: ComposicionDto,
    pub movimientos: Vec<MovimientoDto>,
}

/// Resultado de previsualizar un movimiento sin guardarlo: el saldo que quedaría
/// y si es negativo (la interfaz advierte antes de confirmar).
#[derive(Serialize)]
pub struct PrevisualizacionDto {
    pub saldo_resultante: String,
    pub deja_saldo_negativo: bool,
}

// ---------- Conversiones desde la capa de aplicación ----------

impl From<aplicacion::MonedaDto> for MonedaDto {
    fn from(m: aplicacion::MonedaDto) -> Self {
        MonedaDto {
            codigo: m.codigo,
            nombre: m.nombre,
            simbolo: m.simbolo,
            decimales: m.decimales,
            de_fabrica: m.de_fabrica,
        }
    }
}

impl From<aplicacion::CuentaListada> for CuentaDto {
    fn from(c: aplicacion::CuentaListada) -> Self {
        CuentaDto {
            id: c.id,
            nombre: c.nombre,
            tipo: c.tipo,
            moneda: c.moneda,
            saldo_actual: c.saldo_actual,
        }
    }
}

impl From<aplicacion::ListaCuentas> for ListaCuentasDto {
    fn from(l: aplicacion::ListaCuentas) -> Self {
        ListaCuentasDto {
            cuentas: l.cuentas.into_iter().map(CuentaDto::from).collect(),
            subtotales: l
                .subtotales
                .into_iter()
                .map(|s| SubtotalDto {
                    moneda: s.moneda,
                    total: s.total,
                })
                .collect(),
        }
    }
}

impl From<NuevaCuentaDto> for aplicacion::NuevaCuenta {
    fn from(d: NuevaCuentaDto) -> Self {
        aplicacion::NuevaCuenta {
            nombre: d.nombre,
            tipo: d.tipo,
            moneda: d.moneda,
            saldo_inicial: d.saldo_inicial,
        }
    }
}

/// Errores de validación (por campo) o un único mensaje general para fallos
/// internos o de almacenamiento. El detalle técnico nunca llega a la pantalla.
impl From<aplicacion::ErrorAplicacion> for ErroresDto {
    fn from(e: aplicacion::ErrorAplicacion) -> Self {
        let errores = match e {
            aplicacion::ErrorAplicacion::Validacion(lista) => lista
                .into_iter()
                .map(|v| ErrorCampo {
                    campo: v.campo,
                    mensaje: v.mensaje,
                })
                .collect(),
            otro => vec![ErrorCampo {
                campo: None,
                mensaje: otro.to_string(),
            }],
        };
        ErroresDto { errores }
    }
}

// ---------- Entrega 3: conversiones desde y hacia la capa de aplicación ----------

impl From<aplicacion::CategoriaListada> for CategoriaDto {
    fn from(c: aplicacion::CategoriaListada) -> Self {
        CategoriaDto {
            id: c.id,
            nombre: c.nombre,
            tipo: c.tipo,
            de_fabrica: c.de_fabrica,
            padre_id: c.id_padre.clone(),
            id_padre: c.id_padre,
            archivada: c.archivada,
            nombre_repetido: false,
        }
    }
}

impl From<aplicacion::SugerenciaCategoriaVista> for SugerenciaCategoriaDto {
    fn from(s: aplicacion::SugerenciaCategoriaVista) -> Self {
        SugerenciaCategoriaDto {
            categoria_id: s.categoria_id,
            ruta: s.ruta,
            motivo: s.motivo,
            origen: s.origen,
        }
    }
}

/// El núcleo devuelve el efecto con «+» explícito; el acuerdo del equipo dice que
/// los positivos viajan sin «+», así que solo se quita ese carácter (no se calcula nada).
impl From<aplicacion::MovimientoListado> for MovimientoDto {
    fn from(m: aplicacion::MovimientoListado) -> Self {
        MovimientoDto {
            id: m.id,
            cuenta_id: m.cuenta_id,
            tipo: m.tipo,
            monto: m.monto,
            monto_con_signo: m.monto_con_signo.trim_start_matches('+').to_string(),
            monto_vigente: m.monto_vigente,
            fecha: m.fecha,
            categoria_id: m.categoria.id,
            categoria_nombre: m.categoria.nombre,
            nota: m.nota,
            estado: m.estado,
            corrige_a: m.corrige_a,
            ajustes: m.ajustes,
            monto_correcto: None,
            gasto_de_grupo: m.gasto_de_grupo,
            avisos: m
                .avisos
                .into_iter()
                .map(|a| AvisoPresupuestoDto {
                    tipo: a.tipo,
                    categoria: a.categoria,
                    moneda: a.moneda,
                    gastado: a.gastado,
                    limite: a.limite,
                    umbral: a.umbral,
                    excedido: a.excedido,
                })
                .collect(),
        }
    }
}

impl From<aplicacion::ComposicionVista> for ComposicionDto {
    fn from(c: aplicacion::ComposicionVista) -> Self {
        ComposicionDto {
            saldo_inicial: c.saldo_inicial,
            total_ingresos: c.total_ingresos,
            total_gastos: c.total_gastos,
            total_ajustes: c.total_ajustes,
        }
    }
}

impl From<aplicacion::DetalleCuentaVista> for DetalleCuentaDto {
    fn from(d: aplicacion::DetalleCuentaVista) -> Self {
        DetalleCuentaDto {
            cuenta: CuentaDto::from(d.cuenta),
            composicion: ComposicionDto::from(d.composicion),
            movimientos: d.movimientos.into_iter().map(MovimientoDto::from).collect(),
        }
    }
}

impl From<aplicacion::PrevisualizacionMovimiento> for PrevisualizacionDto {
    fn from(p: aplicacion::PrevisualizacionMovimiento) -> Self {
        PrevisualizacionDto {
            saldo_resultante: p.saldo_resultante,
            deja_saldo_negativo: p.deja_saldo_negativo,
        }
    }
}

impl From<NuevoMovimientoDto> for aplicacion::NuevoMovimiento {
    fn from(d: NuevoMovimientoDto) -> Self {
        aplicacion::NuevoMovimiento {
            cuenta_id: d.cuenta_id,
            tipo: d.tipo,
            monto: d.monto,
            fecha: d.fecha,
            categoria_id: d.categoria_id,
            nota: if d.nota.trim().is_empty() {
                None
            } else {
                Some(d.nota)
            },
        }
    }
}

impl From<NuevoMovimientoDto> for aplicacion::DatosPrevisualizarMovimiento {
    fn from(d: NuevoMovimientoDto) -> Self {
        aplicacion::DatosPrevisualizarMovimiento {
            cuenta_id: d.cuenta_id,
            tipo: d.tipo,
            monto: d.monto,
        }
    }
}

impl From<CorreccionDto> for aplicacion::DatosCorregirMovimiento {
    fn from(d: CorreccionDto) -> Self {
        aplicacion::DatosCorregirMovimiento {
            movimiento_id: d.movimiento_id,
            monto_correcto: d.monto_correcto,
        }
    }
}

impl From<NuevaCategoriaDto> for aplicacion::NuevaCategoria {
    fn from(d: NuevaCategoriaDto) -> Self {
        aplicacion::NuevaCategoria {
            nombre: d.nombre,
            tipo: d.tipo,
            id_padre: d.id_padre,
        }
    }
}

impl From<aplicacion::LimiteListado> for LimiteDto {
    fn from(l: aplicacion::LimiteListado) -> Self {
        LimiteDto {
            id_categoria: l.id_categoria,
            monto: l.monto,
            umbral: l.umbral,
            desde: l.desde,
        }
    }
}

impl From<NuevoLimiteDto> for aplicacion::NuevoLimite {
    fn from(d: NuevoLimiteDto) -> Self {
        aplicacion::NuevoLimite {
            id_categoria: d.id_categoria,
            monto: d.monto,
            umbral: d.umbral,
        }
    }
}

// ---------- Entrega 4: tasas de cambio, moneda base y patrimonio ----------
//
// Convenciones (las mismas de las entregas anteriores):
// - Montos y tasas viajan como texto con punto decimal ("887.00"); la interfaz solo
//   les da formato. Una tasa admite hasta 8 decimales.
// - Las fechas viajan como texto AAAA-MM-DD.
// - Los errores usan `ErroresDto` con el campo que falla (`moneda_origen`,
//   `moneda_destino`, `valor`, `fecha`, `fuente`, `moneda`, `codigo`, `nombre`,
//   `simbolo`, `decimales`).
// - Los campos de entrada tienen valor por defecto para que un dato ausente se
//   rechace con un mensaje por campo y no con un error técnico.

/// Datos para registrar una tasa: 1 `moneda_origen` = `valor` `moneda_destino`.
#[derive(Deserialize)]
pub struct NuevaTasaDto {
    #[serde(default)]
    pub moneda_origen: String,
    #[serde(default)]
    pub moneda_destino: String,
    #[serde(default)]
    pub valor: String,
    #[serde(default)]
    pub fecha: String,
    #[serde(default)]
    pub fuente: String,
}

/// Una tasa registrada.
#[derive(Serialize, Clone)]
pub struct TasaDto {
    pub id: String,
    pub moneda_origen: String,
    pub moneda_destino: String,
    pub valor: String,
    pub fecha: String,
    pub fuente: String,
}

/// Historial de un par de monedas, de la tasa más reciente a la más antigua.
#[derive(Serialize)]
pub struct HistorialParDto {
    pub moneda_origen: String,
    pub moneda_destino: String,
    pub tasas: Vec<TasaDto>,
}

/// Moneda base elegida.
#[derive(Deserialize)]
pub struct CambioMonedaBaseDto {
    #[serde(default)]
    pub moneda: String,
}

/// Respuesta al cambiar la moneda base.
#[derive(Serialize)]
pub struct MonedaBaseDto {
    pub moneda: String,
}

/// Datos de una moneda propia. `decimales` viaja como texto (de 0 a 8).
#[derive(Deserialize)]
pub struct NuevaMonedaDto {
    #[serde(default)]
    pub codigo: String,
    #[serde(default)]
    pub nombre: String,
    #[serde(default)]
    pub simbolo: String,
    #[serde(default)]
    pub decimales: String,
}

/// Fecha de consulta del patrimonio (AAAA-MM-DD); vacía significa hoy.
#[derive(Deserialize)]
pub struct ConsultaPatrimonioDto {
    #[serde(default)]
    pub fecha: String,
}

/// Saldo de una cuenta en su moneda y, si hay tasa, en la moneda base.
#[derive(Serialize)]
pub struct SaldoCuentaDto {
    pub id: String,
    pub nombre: String,
    pub moneda: String,
    pub saldo: String,
    pub en_moneda_base: Option<String>,
}

/// Subtotal de una moneda (nunca se suman monedas distintas sin una tasa).
#[derive(Serialize)]
pub struct SubtotalMonedaDto {
    pub moneda: String,
    pub total: String,
}

/// Tasa que se usó en el total. `inversa` es verdadero si se usó 1 ÷ valor de la
/// tasa de sentido contrario (la tasa mostrada es la registrada).
#[derive(Serialize)]
pub struct TasaUsadaDto {
    pub moneda_origen: String,
    pub moneda_destino: String,
    pub valor: String,
    pub fecha: String,
    pub fuente: String,
    pub inversa: bool,
}

/// Par de monedas cuya tasa falta para consolidar.
#[derive(Serialize)]
pub struct ParFaltanteDto {
    pub moneda_origen: String,
    pub moneda_destino: String,
}

/// Patrimonio a una fecha. Si falta alguna tasa, `total` es `None` y `faltantes`
/// nombra cada par; nunca se muestra un total incorrecto.
#[derive(Serialize)]
pub struct PatrimonioDto {
    pub moneda_base: String,
    pub fecha_consulta: String,
    pub cuentas: Vec<SaldoCuentaDto>,
    pub subtotales: Vec<SubtotalMonedaDto>,
    pub total: Option<String>,
    pub tasas_usadas: Vec<TasaUsadaDto>,
    pub faltantes: Vec<ParFaltanteDto>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn claves(v: &Value) -> Vec<String> {
        let mut c: Vec<String> = v.as_object().expect("objeto").keys().cloned().collect();
        c.sort();
        c
    }

    fn cuenta() -> CuentaDto {
        CuentaDto {
            id: "c1".into(),
            nombre: "Billetera dólares".into(),
            tipo: "banco".into(),
            moneda: "USD".into(),
            saldo_actual: "1750.00".into(),
        }
    }

    fn movimiento() -> MovimientoDto {
        MovimientoDto {
            id: "m1".into(),
            cuenta_id: "c1".into(),
            tipo: "gasto".into(),
            monto: "500.00".into(),
            monto_con_signo: "-500.00".into(),
            monto_vigente: Some("50.00".into()),
            fecha: "2026-10-19".into(),
            categoria_id: "gasto:alimentacion".into(),
            categoria_nombre: "Alimentación".into(),
            nota: String::new(),
            estado: "corregido".into(),
            corrige_a: None,
            ajustes: vec!["m2".into()],
            monto_correcto: None,
            gasto_de_grupo: false,
            avisos: Vec::new(),
        }
    }

    #[test]
    fn movimiento_tiene_los_campos_acordados() {
        let v = serde_json::to_value(movimiento()).unwrap();
        assert_eq!(
            claves(&v),
            vec![
                "ajustes",
                "categoria_id",
                "categoria_nombre",
                "corrige_a",
                "cuenta_id",
                "estado",
                "fecha",
                "gasto_de_grupo",
                "id",
                "monto",
                "monto_con_signo",
                "monto_correcto",
                "monto_vigente",
                "nota",
                "tipo",
            ]
        );
        assert_eq!(v["corrige_a"], Value::Null);
        assert_eq!(v["monto_con_signo"], "-500.00");
    }

    #[test]
    fn movimiento_corregido_conserva_el_monto_vigente() {
        let listado = aplicacion::MovimientoListado {
            gasto_de_grupo: false,
            id: "m1".into(),
            cuenta_id: "c1".into(),
            tipo: "gasto".into(),
            monto: "100.00".into(),
            monto_con_signo: "-100.00".into(),
            monto_vigente: Some("80.00".into()),
            fecha: "2026-10-19".into(),
            categoria: aplicacion::CategoriaResumen {
                id: "gasto:alimentacion".into(),
                nombre: "Alimentación".into(),
            },
            nota: String::new(),
            estado: "corregido".into(),
            corrige_a: None,
            ajustes: vec!["a1".into()],
            avisos: Vec::new(),
        };

        let dto = MovimientoDto::from(listado);

        assert_eq!(dto.monto, "100.00", "el monto original no se altera");
        assert_eq!(
            dto.monto_vigente.as_deref(),
            Some("80.00"),
            "un movimiento corregido debe viajar con su valor vigente"
        );
    }

    #[test]
    fn movimiento_vigente_expone_su_propio_monto() {
        let listado = aplicacion::MovimientoListado {
            gasto_de_grupo: false,
            id: "m1".into(),
            cuenta_id: "c1".into(),
            tipo: "gasto".into(),
            monto: "100.00".into(),
            monto_con_signo: "-100.00".into(),
            monto_vigente: Some("100.00".into()),
            fecha: "2026-10-19".into(),
            categoria: aplicacion::CategoriaResumen {
                id: "gasto:alimentacion".into(),
                nombre: "Alimentación".into(),
            },
            nota: String::new(),
            estado: "vigente".into(),
            corrige_a: None,
            ajustes: Vec::new(),
            avisos: Vec::new(),
        };

        let dto = MovimientoDto::from(listado);

        assert_eq!(dto.monto_vigente.as_deref(), Some("100.00"));
    }

    #[test]
    fn ajuste_no_expone_monto_vigente() {
        let listado = aplicacion::MovimientoListado {
            gasto_de_grupo: false,
            id: "a1".into(),
            cuenta_id: "c1".into(),
            tipo: "gasto".into(),
            monto: "20.00".into(),
            monto_con_signo: "-20.00".into(),
            monto_vigente: None,
            fecha: "2026-10-19".into(),
            categoria: aplicacion::CategoriaResumen {
                id: "gasto:alimentacion".into(),
                nombre: "Alimentación".into(),
            },
            nota: String::new(),
            estado: "ajuste".into(),
            corrige_a: Some("m1".into()),
            ajustes: Vec::new(),
            avisos: Vec::new(),
        };

        let dto = MovimientoDto::from(listado);

        assert_eq!(
            dto.monto_vigente, None,
            "un ajuste no tiene un valor vigente propio"
        );
    }

    #[test]
    fn detalle_de_cuenta_tiene_los_campos_acordados() {
        let detalle = DetalleCuentaDto {
            cuenta: cuenta(),
            composicion: ComposicionDto {
                saldo_inicial: "1000.00".into(),
                total_ingresos: "800.00".into(),
                total_gastos: "500.00".into(),
                total_ajustes: "450.00".into(),
            },
            movimientos: vec![movimiento()],
        };
        let v = serde_json::to_value(detalle).unwrap();
        assert_eq!(claves(&v), vec!["composicion", "cuenta", "movimientos"]);
        assert_eq!(
            claves(&v["composicion"]),
            vec![
                "saldo_inicial",
                "total_ajustes",
                "total_gastos",
                "total_ingresos"
            ]
        );
    }

    #[test]
    fn previsualizacion_tiene_los_campos_acordados() {
        let p = PrevisualizacionDto {
            saldo_resultante: "-50.00".into(),
            deja_saldo_negativo: true,
        };
        let v = serde_json::to_value(p).unwrap();
        assert_eq!(claves(&v), vec!["deja_saldo_negativo", "saldo_resultante"]);
    }

    #[test]
    fn categoria_tiene_los_campos_acordados() {
        let c = CategoriaDto {
            id: "gasto:alimentacion".into(),
            nombre: "Alimentación".into(),
            tipo: "gasto".into(),
            de_fabrica: true,
            id_padre: None,
            padre_id: None,
            archivada: false,
            nombre_repetido: false,
        };
        let v = serde_json::to_value(c).unwrap();
        assert_eq!(
            claves(&v),
            vec![
                "archivada",
                "de_fabrica",
                "id",
                "id_padre",
                "nombre",
                "nombre_repetido",
                "padre_id",
                "tipo"
            ]
        );
        // `id_padre` y `padre_id` viajan siempre: `null` en las de primer nivel.
        assert!(v["id_padre"].is_null());
        assert!(v["padre_id"].is_null());
        assert_eq!(v["archivada"], json!(false));
    }

    #[test]
    fn una_subcategoria_lleva_el_id_de_su_padre_en_el_json() {
        let c = CategoriaDto {
            id: "sub-1".into(),
            nombre: "Mercado".into(),
            tipo: "gasto".into(),
            de_fabrica: false,
            id_padre: Some("gasto:alimentacion".into()),
            padre_id: Some("gasto:alimentacion".into()),
            archivada: true,
            nombre_repetido: false,
        };
        let v = serde_json::to_value(c).unwrap();
        assert_eq!(v["id_padre"], json!("gasto:alimentacion"));
        assert_eq!(v["padre_id"], json!("gasto:alimentacion"));
        assert_eq!(v["archivada"], json!(true));
    }

    #[test]
    fn la_entrada_de_categoria_acepta_id_padre_y_es_opcional() {
        let sin: NuevaCategoriaDto = serde_json::from_value(json!({"nombre": "Hogar"})).unwrap();
        assert!(sin.id_padre.is_none());
        let nulo: NuevaCategoriaDto =
            serde_json::from_value(json!({"nombre": "Hogar", "id_padre": null})).unwrap();
        assert!(nulo.id_padre.is_none());
        let con: NuevaCategoriaDto = serde_json::from_value(
            json!({"nombre": "Mercado", "tipo": "gasto", "id_padre": "gasto:alimentacion"}),
        )
        .unwrap();
        assert_eq!(con.id_padre.as_deref(), Some("gasto:alimentacion"));
    }

    #[test]
    fn los_datos_de_entrada_ausentes_no_fallan_al_leerse() {
        let m: NuevoMovimientoDto = serde_json::from_value(json!({})).unwrap();
        assert!(m.monto.is_empty() && m.nota.is_empty());
        let c: CorreccionDto = serde_json::from_value(json!({})).unwrap();
        assert!(c.movimiento_id.is_empty());
        let k: NuevaCategoriaDto = serde_json::from_value(json!({"nombre": "Mascotas"})).unwrap();
        assert_eq!(k.nombre, "Mascotas");
        assert!(k.tipo.is_empty());
    }

    #[test]
    fn limite_tiene_los_campos_acordados() {
        let l = LimiteDto {
            id_categoria: "gasto:alimentacion".into(),
            monto: "60000.00".into(),
            umbral: 80,
            desde: "2026-11".into(),
        };
        let v = serde_json::to_value(l).unwrap();
        assert_eq!(claves(&v), vec!["desde", "id_categoria", "monto", "umbral"]);
    }

    #[test]
    fn el_error_no_implementado_va_en_espanol_y_sin_campo() {
        let e = ErroresDto::no_implementado();
        assert_eq!(e.errores.len(), 1);
        assert!(e.errores[0].campo.is_none());
        assert_eq!(
            e.errores[0].mensaje,
            "Esta función todavía no está disponible."
        );
    }
}

// ---------- Entrega 5: registro e inicio de sesión ----------
//
// - Las estructuras con contraseña NO derivan `Debug`: así ningún `{:?}`,
//   `dbg!` ni log puede imprimirla (RNF-05).
// - El token nunca llega a la interfaz: se queda en Rust y en el almacén de
//   secretos. La interfaz solo recibe el estado de la sesión.

/// Formulario de registro (y cuerpo de POST /usuarios).
#[derive(Deserialize, Serialize)]
pub struct RegistroDto {
    #[serde(default)]
    pub nombre_usuario: String,
    #[serde(default)]
    pub nombre_visible: String,
    #[serde(default)]
    pub correo: String,
    #[serde(default)]
    pub contrasena: String,
}

/// Formulario de inicio de sesión (y cuerpo de POST /sesiones).
#[derive(Deserialize, Serialize)]
pub struct IniciarSesionDto {
    #[serde(default)]
    pub correo: String,
    #[serde(default)]
    pub contrasena: String,
}

/// Estado de la sesión del dispositivo.
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EstadoSesion {
    SinSesion,
    Vigente,
    Vencida,
}

/// Lo único de la sesión que ve la interfaz (nunca el token).
#[derive(Serialize, Debug, Clone)]
pub struct SesionDto {
    pub estado: EstadoSesion,
    pub nombre_visible: Option<String>,
    pub vence_en: Option<String>,
}

/// Usuario que devuelven el registro y el perfil (nunca lleva contraseña ni hash).
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UsuarioDto {
    pub id: String,
    pub nombre_usuario: String,
    pub nombre_visible: String,
    pub correo: String,
    pub fecha_alta: String,
}

// ---------- Entrega 9: informes y categoría de los grupos ----------
//
// El avance de los presupuestos y el informe de gasto por categoría viajan tal cual los
// arma la aplicación (`AvancePresupuestoVista`, `InformeGastoCategoriaVista`): ya traen
// los montos como texto. Los tipos de TypeScript están en `utils/comandosPresupuestos.ts`.

/// `avance_presupuestos_del_mes`: sin `mes` (o vacío), el mes en curso.
#[derive(Deserialize, Default)]
pub struct ConsultaAvanceDto {
    #[serde(default)]
    pub mes: Option<String>,
}

/// `gasto_por_categoria`: rango `AAAA-MM-DD` (ambos incluidos) y, si se quiere, una cuenta.
#[derive(Deserialize)]
pub struct ConsultaGastoCategoriaDto {
    #[serde(default)]
    pub desde: String,
    #[serde(default)]
    pub hasta: String,
    #[serde(default)]
    pub cuenta_id: Option<String>,
}

/// `evolucion_mensual`: sin `hasta_mes`, el mes en curso; sin `meses`, 12; sin cuenta, todas.
#[derive(Deserialize, Default)]
pub struct ConsultaEvolucionDto {
    #[serde(default)]
    pub hasta_mes: Option<String>,
    #[serde(default)]
    pub meses: Option<usize>,
    #[serde(default)]
    pub cuenta_id: Option<String>,
}

/// `evolucion_patrimonio`: sin `fecha`, hoy; sin `meses`, 12; sin cuenta, todas.
#[derive(Deserialize, Default)]
pub struct ConsultaEvolucionPatrimonioDto {
    #[serde(default)]
    pub fecha: Option<String>,
    #[serde(default)]
    pub meses: Option<usize>,
    #[serde(default)]
    pub cuenta_id: Option<String>,
}

/// `categoria_del_grupo`.
#[derive(Deserialize)]
pub struct ConsultaCategoriaGrupoDto {
    #[serde(default)]
    pub grupo_id: String,
}

/// `elegir_categoria_grupo`.
#[derive(Deserialize)]
pub struct ElegirCategoriaGrupoDto {
    #[serde(default)]
    pub grupo_id: String,
    #[serde(default)]
    pub categoria_id: String,
}

/// Categoría con la que entran las partes de un grupo. Sin elección, «gasto:otros».
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct CategoriaGrupoDto {
    pub grupo_id: String,
    pub categoria_id: String,
    pub es_por_defecto: bool,
}
