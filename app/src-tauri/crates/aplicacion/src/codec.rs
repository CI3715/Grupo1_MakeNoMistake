//! Funciones de codificación y decodificación JSON para eventos de dominio.
//!
//! Aísla los detalles del formato de serialización (`serde_json`) dentro de la
//! capa de aplicación para mantener el dominio libre de dependencias de formato
//! y permitir que la capa de persistencia opere únicamente con cadenas de texto.

use dominio::{
    CategoriaCreada, CuentaCreada, DECIMALES_MAXIMOS, Moneda, MonedaCreada, MovimientoCorregido,
    MovimientoRegistrado, TipoCuenta, TipoMovimiento,
};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use std::str::FromStr;

use crate::errores::ErrorAplicacion;

/// Convierte un valor de [`TipoCuenta`] a su identificador en texto `snake_case`.
pub fn tipo_a_texto(tipo: &TipoCuenta) -> &str {
    match tipo {
        TipoCuenta::Efectivo => "efectivo",
        TipoCuenta::Banco => "banco",
        TipoCuenta::BilleteraDigital => "billetera_digital",
    }
}

/// Convierte una cadena en `snake_case` a su variante correspondiente de [`TipoCuenta`].
pub fn texto_a_tipo(texto: &str) -> Result<TipoCuenta, ErrorAplicacion> {
    match texto.trim() {
        "efectivo" => Ok(TipoCuenta::Efectivo),
        "banco" => Ok(TipoCuenta::Banco),
        "billetera_digital" => Ok(TipoCuenta::BilleteraDigital),
        otro => Err(ErrorAplicacion::Interno(format!(
            "Tipo de cuenta desconocido: {otro}"
        ))),
    }
}

/// Convierte un valor de [`TipoMovimiento`] a su identificador en texto (`"ingreso"` o `"gasto"`).
pub fn tipo_movimiento_a_texto(tipo: &TipoMovimiento) -> &str {
    match tipo {
        TipoMovimiento::Ingreso => "ingreso",
        TipoMovimiento::Gasto => "gasto",
    }
}

/// Convierte una cadena de texto a su variante correspondiente de [`TipoMovimiento`].
pub fn texto_a_tipo_movimiento(texto: &str) -> Result<TipoMovimiento, ErrorAplicacion> {
    match texto.trim().to_lowercase().as_str() {
        "ingreso" => Ok(TipoMovimiento::Ingreso),
        "gasto" | "egreso" => Ok(TipoMovimiento::Gasto),
        otro => Err(ErrorAplicacion::Interno(format!(
            "Tipo de movimiento desconocido: {otro}"
        ))),
    }
}

/// Busca una moneda en el catálogo o devuelve un error interno: un evento ya
/// guardado nunca debería nombrar una moneda desconocida.
fn buscar_moneda(codigo: &str, catalogo: &[Moneda]) -> Result<Moneda, ErrorAplicacion> {
    Moneda::por_codigo_en(codigo, catalogo)
        .ok_or_else(|| ErrorAplicacion::Interno(format!("Moneda desconocida: {codigo}")))
}

/// Extrae una propiedad de tipo cadena desde un valor JSON, devolviendo un error interno si no existe.
fn texto(valor: &Value, clave: &str) -> Result<String, ErrorAplicacion> {
    valor
        .get(clave)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| ErrorAplicacion::Interno(format!("falta el campo {clave} en el evento")))
}

/// Extrae una propiedad probando una clave principal o una alternativa.
fn texto_alternativo(
    valor: &Value,
    clave_1: &str,
    clave_2: &str,
) -> Result<String, ErrorAplicacion> {
    valor
        .get(clave_1)
        .or_else(|| valor.get(clave_2))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| ErrorAplicacion::Interno(format!("falta el campo {clave_1} en el evento")))
}

/// Serializa un evento [`CuentaCreada`] en una cadena JSON con el saldo formateado
/// al número exacto de decimales de la moneda.
pub fn serializar(evento: &CuentaCreada) -> String {
    let saldo_formateado = format!(
        "{:.prec$}",
        evento.saldo_inicial,
        prec = evento.moneda.decimales as usize
    );
    json!({
        "id": evento.id,
        "nombre": evento.nombre,
        "tipo": tipo_a_texto(&evento.tipo),
        "moneda": evento.moneda.codigo,
        "saldo_inicial": saldo_formateado,
    })
    .to_string()
}

/// Deserializa una cadena JSON para reconstruir la estructura [`CuentaCreada`] original.
///
/// `catalogo` son las monedas conocidas en ese punto del libro (fábrica más las
/// propias creadas antes): la cuenta puede usar una moneda propia.
pub fn deserializar(datos: &str, catalogo: &[Moneda]) -> Result<CuentaCreada, ErrorAplicacion> {
    let valor: Value = serde_json::from_str(datos)
        .map_err(|e| ErrorAplicacion::Interno(format!("evento con JSON inválido: {e}")))?;

    let tipo_texto = texto(&valor, "tipo")?;
    let tipo = texto_a_tipo(&tipo_texto)?;

    let saldo_texto = texto(&valor, "saldo_inicial")?;
    let saldo = Decimal::from_str(&saldo_texto)
        .map_err(|e| ErrorAplicacion::Interno(format!("monto inválido: {e}")))?;

    let moneda_str = texto(&valor, "moneda")?;
    let moneda = buscar_moneda(&moneda_str, catalogo)?;

    Ok(CuentaCreada {
        id: texto(&valor, "id")?,
        nombre: texto(&valor, "nombre")?,
        tipo,
        moneda,
        saldo_inicial: saldo,
    })
}

/// Contenido de un evento `CategoriaCreada`, ya validado para la proyección.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoriaDatos {
    pub id: String,
    pub nombre: String,
    pub tipo: String,
    pub es_fabrica: bool,
    /// Id de la categoría padre; `None` si es de primer nivel.
    pub id_padre: Option<String>,
}

/// Deserializa y valida la carga de un evento `CategoriaCreada` para la proyección.
pub fn deserializar_categoria(datos: &str) -> Result<CategoriaDatos, ErrorAplicacion> {
    let valor: Value = serde_json::from_str(datos)
        .map_err(|e| ErrorAplicacion::Interno(format!("evento con JSON inválido: {e}")))?;

    let tipo_raw = texto(&valor, "tipo")?;
    let tipo = match tipo_raw.as_str() {
        "ingreso" => "ingreso".to_string(),
        "egreso" | "gasto" => "egreso".to_string(),
        otro => {
            return Err(ErrorAplicacion::Interno(format!(
                "tipo de categoría desconocido: {otro}"
            )));
        }
    };

    Ok(CategoriaDatos {
        id: texto_alternativo(&valor, "id", "id_categoria")?,
        nombre: texto(&valor, "nombre")?,
        tipo,
        es_fabrica: valor
            .get("es_fabrica")
            .or_else(|| valor.get("de_fabrica"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        id_padre: valor
            .get("id_padre")
            .and_then(|v| v.as_str())
            .map(String::from),
    })
}

/// Contenido de un evento de movimiento (`MovimientoRegistrado` o
/// `MovimientoCorregido`), ya validado para la proyección.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovimientoDatos {
    pub id: String,
    pub cuenta_id: String,
    pub tipo: String,
    pub monto: String,
    pub fecha: String,
    pub categoria_id: String,
    pub nota: Option<String>,
    /// Presente en `MovimientoCorregido`: el movimiento original que se corrige.
    pub movimiento_original_id: Option<String>,
}

/// Deserializa y valida la carga de un evento de movimiento para la proyección.
pub fn deserializar_movimiento(datos: &str) -> Result<MovimientoDatos, ErrorAplicacion> {
    let valor: Value = serde_json::from_str(datos)
        .map_err(|e| ErrorAplicacion::Interno(format!("evento con JSON inválido: {e}")))?;

    let tipo_raw = texto(&valor, "tipo")?;
    let tipo = match tipo_raw.as_str() {
        "ingreso" => "ingreso".to_string(),
        "egreso" | "gasto" => "egreso".to_string(),
        otro => {
            return Err(ErrorAplicacion::Interno(format!(
                "tipo de movimiento desconocido: {otro}"
            )));
        }
    };

    let monto = texto_alternativo(&valor, "monto", "monto_correcto")?;
    let decimal = Decimal::from_str(&monto)
        .map_err(|e| ErrorAplicacion::Interno(format!("monto inválido: {e}")))?;

    let orig_id = valor
        .get("movimiento_original_id")
        .or_else(|| valor.get("id_movimiento_original"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    if orig_id.is_none() && decimal <= Decimal::new(0, 0) {
        return Err(ErrorAplicacion::Interno(
            "el monto del movimiento debe ser positivo".to_string(),
        ));
    }

    Ok(MovimientoDatos {
        id: texto_alternativo(&valor, "id", "id_movimiento")
            .or_else(|_| texto(&valor, "id_ajuste"))?,
        cuenta_id: texto_alternativo(&valor, "cuenta_id", "id_cuenta")?,
        tipo,
        monto,
        fecha: texto(&valor, "fecha")?,
        categoria_id: texto_alternativo(&valor, "categoria_id", "id_categoria")?,
        nota: valor
            .get("nota")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .filter(|s| !s.is_empty()),
        movimiento_original_id: orig_id,
    })
}

/// Serializa un evento [`MovimientoRegistrado`] en una cadena JSON compatible con
/// el dominio y con las proyecciones de almacenamiento.
pub fn serializar_movimiento(evento: &MovimientoRegistrado) -> String {
    let monto_formateado = format!(
        "{:.prec$}",
        evento.monto,
        prec = evento.moneda.decimales as usize
    );
    let tipo_dom = tipo_movimiento_a_texto(&evento.tipo);
    let tipo_proy = match evento.tipo {
        TipoMovimiento::Ingreso => "ingreso",
        TipoMovimiento::Gasto => "egreso",
    };
    let mut obj = serde_json::Map::new();
    obj.insert("id".into(), Value::String(evento.id_movimiento.clone()));
    obj.insert(
        "id_movimiento".into(),
        Value::String(evento.id_movimiento.clone()),
    );
    obj.insert("cuenta_id".into(), Value::String(evento.id_cuenta.clone()));
    obj.insert("id_cuenta".into(), Value::String(evento.id_cuenta.clone()));
    obj.insert("tipo".into(), Value::String(tipo_proy.into()));
    obj.insert("tipo_dominio".into(), Value::String(tipo_dom.into()));
    obj.insert("monto".into(), Value::String(monto_formateado));
    obj.insert("moneda".into(), Value::String(evento.moneda.codigo.clone()));
    obj.insert("fecha".into(), Value::String(evento.fecha.clone()));
    obj.insert(
        "categoria_id".into(),
        Value::String(evento.id_categoria.clone()),
    );
    obj.insert(
        "id_categoria".into(),
        Value::String(evento.id_categoria.clone()),
    );
    if let Some(ref n) = evento.nota {
        obj.insert("nota".into(), Value::String(n.clone()));
    }
    Value::Object(obj).to_string()
}

/// Deserializa una cadena JSON para reconstruir un [`MovimientoRegistrado`] de dominio.
pub fn deserializar_evento_movimiento(
    datos: &str,
    catalogo: &[Moneda],
) -> Result<MovimientoRegistrado, ErrorAplicacion> {
    let valor: Value = serde_json::from_str(datos)
        .map_err(|e| ErrorAplicacion::Interno(format!("evento con JSON inválido: {e}")))?;

    let tipo_str = valor
        .get("tipo_dominio")
        .or_else(|| valor.get("tipo"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| ErrorAplicacion::Interno("falta el campo tipo en el evento".to_string()))?;
    let tipo = texto_a_tipo_movimiento(tipo_str)?;

    let moneda_str = valor
        .get("moneda")
        .and_then(|v| v.as_str())
        .unwrap_or("USD");
    let moneda = buscar_moneda(moneda_str, catalogo)?;

    let monto_str = texto(&valor, "monto")?;
    let mut monto = Decimal::from_str(&monto_str)
        .map_err(|e| ErrorAplicacion::Interno(format!("monto inválido: {e}")))?;
    monto.rescale(moneda.decimales);

    let nota = valor
        .get("nota")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    Ok(MovimientoRegistrado {
        id_movimiento: texto_alternativo(&valor, "id_movimiento", "id")?,
        id_cuenta: texto_alternativo(&valor, "id_cuenta", "cuenta_id")?,
        tipo,
        monto,
        moneda,
        fecha: texto(&valor, "fecha")?,
        id_categoria: texto_alternativo(&valor, "id_categoria", "categoria_id")?,
        nota,
    })
}

/// Serializa un evento [`MovimientoCorregido`] en una cadena JSON.
pub fn serializar_correccion(evento: &MovimientoCorregido) -> String {
    let prec = evento.moneda.decimales as usize;
    let monto_correcto = format!("{:.prec$}", evento.monto_correcto, prec = prec);
    let efecto = format!("{:.prec$}", evento.efecto, prec = prec);
    json!({
        "id_ajuste": evento.id_ajuste,
        "id_movimiento_original": evento.id_movimiento_original,
        "monto_correcto": monto_correcto,
        "efecto": efecto,
        "moneda": evento.moneda.codigo,
    })
    .to_string()
}

/// Deserializa una cadena JSON para reconstruir un [`MovimientoCorregido`] de dominio.
pub fn deserializar_correccion(
    datos: &str,
    catalogo: &[Moneda],
) -> Result<MovimientoCorregido, ErrorAplicacion> {
    let valor: Value = serde_json::from_str(datos)
        .map_err(|e| ErrorAplicacion::Interno(format!("evento con JSON inválido: {e}")))?;

    let moneda_str = valor
        .get("moneda")
        .and_then(|v| v.as_str())
        .unwrap_or("USD");
    let moneda = buscar_moneda(moneda_str, catalogo)?;

    let monto_str = texto_alternativo(&valor, "monto_correcto", "monto")?;
    let mut monto_correcto = Decimal::from_str(&monto_str)
        .map_err(|e| ErrorAplicacion::Interno(format!("monto_correcto inválido: {e}")))?;
    monto_correcto.rescale(moneda.decimales);

    let efecto_str = valor
        .get("efecto")
        .and_then(|v| v.as_str())
        .unwrap_or("0.00");
    let mut efecto = Decimal::from_str(efecto_str.trim().trim_start_matches('+'))
        .map_err(|e| ErrorAplicacion::Interno(format!("efecto inválido: {e}")))?;
    efecto.rescale(moneda.decimales);

    Ok(MovimientoCorregido {
        id_ajuste: texto_alternativo(&valor, "id_ajuste", "id")?,
        id_movimiento_original: texto_alternativo(
            &valor,
            "id_movimiento_original",
            "movimiento_original_id",
        )?,
        monto_correcto,
        efecto,
        moneda,
    })
}

/// Serializa un evento [`CategoriaCreada`] en una cadena JSON compatible con el
/// dominio y con la proyección de almacenamiento.
pub fn serializar_categoria(evento: &CategoriaCreada) -> String {
    let tipo_proy = match evento.tipo {
        TipoMovimiento::Ingreso => "ingreso",
        TipoMovimiento::Gasto => "egreso",
    };
    let mut valor = json!({
        "id": evento.id_categoria,
        "id_categoria": evento.id_categoria,
        "nombre": evento.nombre,
        "tipo": tipo_proy,
        "es_fabrica": false,
    });
    // Solo las subcategorías llevan `id_padre`: los eventos de primer nivel no cambian.
    if let Some(padre) = &evento.id_padre {
        valor["id_padre"] = json!(padre);
    }
    valor.to_string()
}

/// Deserializa una cadena JSON para reconstruir una [`CategoriaCreada`] de dominio.
pub fn deserializar_evento_categoria(datos: &str) -> Result<CategoriaCreada, ErrorAplicacion> {
    let valor: Value = serde_json::from_str(datos)
        .map_err(|e| ErrorAplicacion::Interno(format!("evento con JSON inválido: {e}")))?;

    let tipo = texto_a_tipo_movimiento(&texto(&valor, "tipo")?)?;
    Ok(CategoriaCreada {
        id_categoria: texto_alternativo(&valor, "id_categoria", "id")?,
        nombre: texto(&valor, "nombre")?,
        tipo,
        id_padre: valor
            .get("id_padre")
            .and_then(|v| v.as_str())
            .map(String::from),
    })
}

/// Serializa un evento [`MonedaCreada`].
pub fn serializar_moneda_creada(evento: &MonedaCreada) -> String {
    json!({
        "codigo": evento.codigo,
        "nombre": evento.nombre,
        "simbolo": evento.simbolo,
        "decimales": evento.decimales,
    })
    .to_string()
}

/// Deserializa y valida la carga de un evento `MonedaCreada`.
pub fn deserializar_moneda_creada(datos: &str) -> Result<MonedaCreada, ErrorAplicacion> {
    let valor: Value = serde_json::from_str(datos)
        .map_err(|e| ErrorAplicacion::Interno(format!("evento con JSON inválido: {e}")))?;

    let codigo = texto(&valor, "codigo")?;
    let formato_ok =
        (3..=5).contains(&codigo.len()) && codigo.chars().all(|c| c.is_ascii_uppercase());
    if !formato_ok {
        return Err(ErrorAplicacion::Interno(format!(
            "código de moneda inválido: {codigo}"
        )));
    }
    let decimales = valor
        .get("decimales")
        .and_then(|v| v.as_u64())
        .filter(|d| *d <= u64::from(DECIMALES_MAXIMOS))
        .ok_or_else(|| {
            ErrorAplicacion::Interno(format!("decimales inválidos en la moneda {codigo}"))
        })?;

    Ok(MonedaCreada {
        codigo,
        nombre: texto(&valor, "nombre")?,
        simbolo: texto(&valor, "simbolo")?,
        decimales: decimales as u32,
    })
}

/// Contenido de un evento `TasaRegistrada`: 1 `moneda_origen` = `valor` `moneda_destino`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TasaRegistradaDatos {
    pub id: String,
    pub moneda_origen: String,
    pub moneda_destino: String,
    /// Valor exacto, mayor que cero y con hasta 8 decimales.
    pub valor: Decimal,
    pub fecha: String,
    pub fuente: String,
}

/// Serializa un evento `TasaRegistrada`; el valor viaja como texto canónico.
pub fn serializar_tasa_registrada(tasa: &TasaRegistradaDatos) -> String {
    json!({
        "id": tasa.id,
        "moneda_origen": tasa.moneda_origen,
        "moneda_destino": tasa.moneda_destino,
        "valor": crate::unidades::texto_tasa(tasa.valor),
        "fecha": tasa.fecha,
        "fuente": tasa.fuente,
    })
    .to_string()
}

/// Deserializa y valida la carga de un evento `TasaRegistrada`.
///
/// Comprueba lo que toda proyección necesita para ser coherente: monedas
/// distintas, valor positivo con hasta 8 decimales, fecha y fuente presentes.
/// Las reglas que dependen del contexto (fecha futura, monedas del catálogo)
/// son del dominio y del adaptador.
pub fn deserializar_tasa_registrada(datos: &str) -> Result<TasaRegistradaDatos, ErrorAplicacion> {
    let valor_json: Value = serde_json::from_str(datos)
        .map_err(|e| ErrorAplicacion::Interno(format!("evento con JSON inválido: {e}")))?;

    let moneda_origen = texto(&valor_json, "moneda_origen")?.trim().to_uppercase();
    let moneda_destino = texto(&valor_json, "moneda_destino")?.trim().to_uppercase();
    if moneda_origen == moneda_destino {
        return Err(ErrorAplicacion::Interno(format!(
            "una tasa necesita dos monedas distintas ({moneda_origen})"
        )));
    }

    let valor_texto = texto(&valor_json, "valor")?;
    let valor = Decimal::from_str(valor_texto.trim())
        .map_err(|e| ErrorAplicacion::Interno(format!("valor de tasa inválido: {e}")))?;
    if valor <= Decimal::ZERO || valor.normalize().scale() > DECIMALES_MAXIMOS {
        return Err(ErrorAplicacion::Interno(format!(
            "valor de tasa inválido: {valor_texto}"
        )));
    }

    let fecha = texto(&valor_json, "fecha")?;
    dominio::validar_fecha(&fecha)
        .map_err(|e| ErrorAplicacion::Interno(format!("fecha de tasa inválida: {}", e.mensaje)))?;

    let fuente = texto(&valor_json, "fuente")?.trim().to_string();
    if fuente.is_empty() {
        return Err(ErrorAplicacion::Interno(
            "una tasa necesita una fuente".to_string(),
        ));
    }

    Ok(TasaRegistradaDatos {
        id: texto(&valor_json, "id")?,
        moneda_origen,
        moneda_destino,
        valor,
        fecha,
        fuente,
    })
}

/// Serializa un evento `CategoriaRenombrada`.
pub fn serializar_categoria_renombrada(evento: &dominio::CategoriaRenombrada) -> String {
    json!({ "id_categoria": evento.id_categoria, "nombre": evento.nombre }).to_string()
}

/// Deserializa un evento `CategoriaRenombrada`: devuelve `(id_categoria, nombre)`.
pub fn deserializar_categoria_renombrada(datos: &str) -> Result<(String, String), ErrorAplicacion> {
    let valor: Value = serde_json::from_str(datos)
        .map_err(|e| ErrorAplicacion::Interno(format!("evento con JSON inválido: {e}")))?;
    Ok((texto(&valor, "id_categoria")?, texto(&valor, "nombre")?))
}

/// Serializa un evento `CategoriaArchivada`.
pub fn serializar_categoria_archivada(evento: &dominio::CategoriaArchivada) -> String {
    json!({ "id_categoria": evento.id_categoria }).to_string()
}

/// Deserializa un evento `CategoriaArchivada` y devuelve el id de la categoría.
pub fn deserializar_categoria_archivada(datos: &str) -> Result<String, ErrorAplicacion> {
    let valor: Value = serde_json::from_str(datos)
        .map_err(|e| ErrorAplicacion::Interno(format!("evento con JSON inválido: {e}")))?;
    texto(&valor, "id_categoria")
}

/// Serializa un evento `CategoriaEliminada`.
pub fn serializar_categoria_eliminada(evento: &dominio::CategoriaEliminada) -> String {
    json!({ "id_categoria": evento.id_categoria }).to_string()
}

/// Deserializa un evento `CategoriaEliminada` y devuelve el id de la categoría.
pub fn deserializar_categoria_eliminada(datos: &str) -> Result<String, ErrorAplicacion> {
    let valor: Value = serde_json::from_str(datos)
        .map_err(|e| ErrorAplicacion::Interno(format!("evento con JSON inválido: {e}")))?;
    texto(&valor, "id_categoria")
}

/// Serializa un evento `LimiteDefinido`.
pub fn serializar_limite_definido(evento: &dominio::LimiteDefinido) -> String {
    json!({
        "id_categoria": evento.id_categoria,
        "monto": evento.monto.to_string(),
        "umbral": evento.umbral,
        "desde": evento.desde,
    })
    .to_string()
}

/// Deserializa y valida un evento `LimiteDefinido` (monto positivo, umbral de 1 a 99, mes válido).
pub fn deserializar_limite_definido(
    datos: &str,
) -> Result<dominio::LimiteDefinido, ErrorAplicacion> {
    let valor: Value = serde_json::from_str(datos)
        .map_err(|e| ErrorAplicacion::Interno(format!("evento con JSON inválido: {e}")))?;
    let monto: rust_decimal::Decimal = texto(&valor, "monto")?
        .parse()
        .map_err(|_| ErrorAplicacion::Interno("monto de límite inválido".to_string()))?;
    if monto <= rust_decimal::Decimal::ZERO {
        return Err(ErrorAplicacion::Interno(
            "el monto del límite debe ser positivo".to_string(),
        ));
    }
    let umbral = valor
        .get("umbral")
        .and_then(|v| v.as_u64())
        .and_then(|u| u32::try_from(u).ok())
        .filter(|u| (1..=99).contains(u))
        .ok_or_else(|| ErrorAplicacion::Interno("umbral de límite fuera de 1 a 99".to_string()))?;
    let desde = texto(&valor, "desde")?;
    dominio::validar_mes(&desde).map_err(|e| ErrorAplicacion::Interno(e.mensaje))?;
    Ok(dominio::LimiteDefinido {
        id_categoria: texto(&valor, "id_categoria")?,
        monto,
        umbral,
        desde,
    })
}

/// Serializa un evento `LimiteQuitado`.
pub fn serializar_limite_quitado(evento: &dominio::LimiteQuitado) -> String {
    json!({ "id_categoria": evento.id_categoria, "desde": evento.desde }).to_string()
}

/// Deserializa y valida un evento `LimiteQuitado`.
pub fn deserializar_limite_quitado(datos: &str) -> Result<dominio::LimiteQuitado, ErrorAplicacion> {
    let valor: Value = serde_json::from_str(datos)
        .map_err(|e| ErrorAplicacion::Interno(format!("evento con JSON inválido: {e}")))?;
    let desde = texto(&valor, "desde")?;
    dominio::validar_mes(&desde).map_err(|e| ErrorAplicacion::Interno(e.mensaje))?;
    Ok(dominio::LimiteQuitado {
        id_categoria: texto(&valor, "id_categoria")?,
        desde,
    })
}

/// Serializa un evento `TasaEliminada`.
pub fn serializar_tasa_eliminada(tasa_id: &str) -> String {
    json!({ "tasa_id": tasa_id }).to_string()
}

/// Deserializa un evento `TasaEliminada` y devuelve el identificador de la tasa.
pub fn deserializar_tasa_eliminada(datos: &str) -> Result<String, ErrorAplicacion> {
    let valor: Value = serde_json::from_str(datos)
        .map_err(|e| ErrorAplicacion::Interno(format!("evento con JSON inválido: {e}")))?;
    texto(&valor, "tasa_id")
}

/// Serializa un evento `MonedaBaseCambiada`.
pub fn serializar_moneda_base_cambiada(moneda: &str) -> String {
    json!({ "moneda": moneda }).to_string()
}

/// Deserializa un evento `MonedaBaseCambiada` y devuelve el código de la nueva base.
pub fn deserializar_moneda_base_cambiada(datos: &str) -> Result<String, ErrorAplicacion> {
    let valor: Value = serde_json::from_str(datos)
        .map_err(|e| ErrorAplicacion::Interno(format!("evento con JSON inválido: {e}")))?;
    Ok(texto(&valor, "moneda")?.trim().to_uppercase())
}

impl From<dominio::TasaRegistrada> for TasaRegistradaDatos {
    fn from(t: dominio::TasaRegistrada) -> Self {
        TasaRegistradaDatos {
            id: t.id,
            moneda_origen: t.moneda_origen,
            moneda_destino: t.moneda_destino,
            valor: t.valor,
            fecha: t.fecha,
            fuente: t.fuente,
        }
    }
}

pub fn serializar_tasa(t: &dominio::TasaRegistrada) -> String {
    serializar_tasa_registrada(&TasaRegistradaDatos {
        id: t.id.clone(),
        moneda_origen: t.moneda_origen.clone(),
        moneda_destino: t.moneda_destino.clone(),
        valor: t.valor,
        fecha: t.fecha.clone(),
        fuente: t.fuente.clone(),
    })
}

pub use deserializar as deserializar_con_catalogo;
pub use deserializar_correccion as deserializar_correccion_con_catalogo;
pub use deserializar_evento_movimiento as deserializar_evento_movimiento_con_catalogo;

/// Serializa un [`dominio::GastoDeGrupoAplicado`] (Entrega 7).
pub fn serializar_gasto_de_grupo(evento: &dominio::GastoDeGrupoAplicado) -> String {
    let monto = format!(
        "{:.prec$}",
        evento.monto,
        prec = evento.moneda.decimales as usize
    );
    let mut obj = serde_json::Map::new();
    obj.insert(
        "id_evento_servidor".into(),
        Value::String(evento.id_evento_servidor.clone()),
    );
    obj.insert("id_grupo".into(), Value::String(evento.id_grupo.clone()));
    obj.insert("id_gasto".into(), Value::String(evento.id_gasto.clone()));
    obj.insert("id_cuenta".into(), Value::String(evento.id_cuenta.clone()));
    obj.insert("monto".into(), Value::String(monto));
    obj.insert("moneda".into(), Value::String(evento.moneda.codigo.clone()));
    obj.insert("fecha".into(), Value::String(evento.fecha.clone()));
    obj.insert("concepto".into(), Value::String(evento.concepto.clone()));
    obj.insert(
        "incluye_redondeo".into(),
        Value::Bool(evento.incluye_redondeo),
    );
    obj.insert(
        "id_categoria".into(),
        Value::String(evento.id_categoria.clone()),
    );
    Value::Object(obj).to_string()
}

/// Reconstruye un [`dominio::GastoDeGrupoAplicado`] a partir de su JSON.
pub fn deserializar_gasto_de_grupo(
    datos: &str,
    catalogo: &[Moneda],
) -> Result<dominio::GastoDeGrupoAplicado, ErrorAplicacion> {
    let valor: Value = serde_json::from_str(datos)
        .map_err(|e| ErrorAplicacion::Interno(format!("evento con JSON inválido: {e}")))?;
    let moneda = buscar_moneda(&texto(&valor, "moneda")?, catalogo)?;
    let mut monto = Decimal::from_str(&texto(&valor, "monto")?)
        .map_err(|e| ErrorAplicacion::Interno(format!("monto inválido: {e}")))?;
    monto.rescale(moneda.decimales);
    Ok(dominio::GastoDeGrupoAplicado {
        id_evento_servidor: texto(&valor, "id_evento_servidor")?,
        id_grupo: texto(&valor, "id_grupo")?,
        id_gasto: texto(&valor, "id_gasto")?,
        id_cuenta: texto(&valor, "id_cuenta")?,
        monto,
        moneda,
        fecha: texto(&valor, "fecha")?,
        concepto: texto(&valor, "concepto")?,
        incluye_redondeo: valor
            .get("incluye_redondeo")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        id_categoria: categoria_de_parte(&valor),
    })
}

/// Categoría de una parte de grupo guardada: los eventos de la Entrega 7 no la traen y
/// entran en «Otros gastos». Se devuelve con su id canónico.
pub fn categoria_de_parte(valor: &Value) -> String {
    valor
        .get("id_categoria")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(crate::categorias::id_categoria_canonico)
        .unwrap_or_else(|| dominio::CATEGORIA_PARTES_DE_GRUPO.to_string())
}

#[cfg(test)]
mod pruebas_gasto_de_grupo {
    use super::*;

    fn evento() -> dominio::GastoDeGrupoAplicado {
        let usd = Moneda::catalogo()
            .into_iter()
            .find(|m| m.codigo == "USD")
            .expect("USD está en el catálogo de fábrica");
        dominio::GastoDeGrupoAplicado {
            id_evento_servidor: "e-100".into(),
            id_grupo: "g1".into(),
            id_gasto: "x1".into(),
            id_cuenta: "c1".into(),
            monto: Decimal::from_str("33.33").unwrap(),
            moneda: usd,
            fecha: "2026-11-20".into(),
            concepto: "Viaje a Mérida · Hotel".into(),
            incluye_redondeo: true,
            id_categoria: "gasto:transporte".into(),
        }
    }

    #[test]
    fn ida_y_vuelta_conserva_el_evento() {
        let original = evento();
        let json = serializar_gasto_de_grupo(&original);
        let vuelta = deserializar_gasto_de_grupo(&json, &Moneda::catalogo()).unwrap();
        assert_eq!(vuelta, original);
    }

    #[test]
    fn el_json_guarda_el_id_del_evento_del_servidor_y_el_monto_como_texto() {
        let v: Value = serde_json::from_str(&serializar_gasto_de_grupo(&evento())).unwrap();
        assert_eq!(v["id_evento_servidor"], "e-100");
        assert_eq!(v["monto"], "33.33");
    }

    #[test]
    fn una_parte_de_la_entrega_7_sin_categoria_entra_en_otros_gastos() {
        let json = r#"{"id_evento_servidor":"e-1","id_grupo":"g","id_gasto":"x","id_cuenta":"c","monto":"5.00","moneda":"USD","fecha":"2026-11-20","concepto":"G · X"}"#;
        let parte = deserializar_gasto_de_grupo(json, &Moneda::catalogo()).unwrap();
        assert_eq!(parte.id_categoria, "gasto:otros");
    }

    #[test]
    fn un_json_sin_monto_es_un_error_interno() {
        let json = r#"{"id_evento_servidor":"e-1","moneda":"USD"}"#;
        assert!(deserializar_gasto_de_grupo(json, &Moneda::catalogo()).is_err());
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use rust_decimal_macros::dec;

    fn evento_ejemplo() -> CuentaCreada {
        CuentaCreada {
            id: "id-1".to_string(),
            nombre: "Cartera".to_string(),
            tipo: TipoCuenta::Efectivo,
            moneda: Moneda::por_codigo("VES").unwrap(),
            saldo_inicial: dec!(1250.50),
        }
    }

    #[test]
    fn ida_y_vuelta_conserva_el_evento() {
        let original = evento_ejemplo();
        let recuperado = deserializar(&serializar(&original), &Moneda::catalogo()).unwrap();
        assert_eq!(recuperado, original);
    }

    #[test]
    fn el_json_lleva_el_monto_formateado_como_texto() {
        let json = serializar(&evento_ejemplo());
        assert!(json.contains("\"saldo_inicial\":\"1250.50\""));
        assert!(json.contains("\"moneda\":\"VES\""));
    }

    #[test]
    fn ida_y_vuelta_conserva_movimiento_correccion_y_categoria() {
        let usd = Moneda::por_codigo("USD").unwrap();
        let mov = MovimientoRegistrado {
            id_movimiento: "m-1".to_string(),
            id_cuenta: "c-1".to_string(),
            tipo: TipoMovimiento::Gasto,
            monto: dec!(50.00),
            moneda: usd.clone(),
            fecha: "2026-10-19".to_string(),
            id_categoria: "gasto:alimentacion".to_string(),
            nota: Some("Cena".to_string()),
        };
        let json_mov = serializar_movimiento(&mov);
        assert_eq!(
            deserializar_evento_movimiento(&json_mov, &Moneda::catalogo()).unwrap(),
            mov
        );
        assert_eq!(deserializar_movimiento(&json_mov).unwrap().id, "m-1");

        let corr = MovimientoCorregido {
            id_ajuste: "a-1".to_string(),
            id_movimiento_original: "m-1".to_string(),
            monto_correcto: dec!(40.00),
            efecto: dec!(10.00),
            moneda: usd,
        };
        assert_eq!(
            deserializar_correccion(&serializar_correccion(&corr), &Moneda::catalogo()).unwrap(),
            corr
        );

        let cat = CategoriaCreada {
            id_categoria: "cat-1".to_string(),
            nombre: "Mascotas".to_string(),
            tipo: TipoMovimiento::Gasto,
            id_padre: None,
        };
        let json_cat = serializar_categoria(&cat);
        assert_eq!(deserializar_evento_categoria(&json_cat).unwrap(), cat);
        assert_eq!(deserializar_categoria(&json_cat).unwrap().id, "cat-1");
        // Una categoría de primer nivel no escribe la clave `id_padre`.
        assert!(!json_cat.contains("id_padre"));

        // Una subcategoría hace ida y vuelta con su padre.
        let sub = CategoriaCreada {
            id_categoria: "cat-2".to_string(),
            nombre: "Mercado".to_string(),
            tipo: TipoMovimiento::Gasto,
            id_padre: Some("gasto:alimentacion".to_string()),
        };
        let json_sub = serializar_categoria(&sub);
        assert_eq!(deserializar_evento_categoria(&json_sub).unwrap(), sub);
        assert_eq!(
            deserializar_categoria(&json_sub)
                .unwrap()
                .id_padre
                .as_deref(),
            Some("gasto:alimentacion")
        );
    }

    #[test]
    fn errores_de_deserializacion_son_internos() {
        assert!(matches!(
            deserializar("no es json", &Moneda::catalogo()),
            Err(ErrorAplicacion::Interno(_))
        ));
        assert!(matches!(
            deserializar("{}", &Moneda::catalogo()),
            Err(ErrorAplicacion::Interno(_))
        ));
        let tipo_malo =
            r#"{"id":"1","nombre":"A","tipo":"tarjeta","moneda":"VES","saldo_inicial":"1.00"}"#;
        assert!(matches!(
            deserializar(tipo_malo, &Moneda::catalogo()),
            Err(ErrorAplicacion::Interno(_))
        ));
        let monto_malo =
            r#"{"id":"1","nombre":"A","tipo":"banco","moneda":"VES","saldo_inicial":"abc"}"#;
        assert!(matches!(
            deserializar(monto_malo, &Moneda::catalogo()),
            Err(ErrorAplicacion::Interno(_))
        ));
        let moneda_mala =
            r#"{"id":"1","nombre":"A","tipo":"banco","moneda":"XYZ","saldo_inicial":"1.00"}"#;
        assert!(matches!(
            deserializar(moneda_mala, &Moneda::catalogo()),
            Err(ErrorAplicacion::Interno(_))
        ));
        assert!(matches!(
            deserializar_movimiento("no es json"),
            Err(ErrorAplicacion::Interno(_))
        ));
        assert!(matches!(
            deserializar_correccion("no es json", &Moneda::catalogo()),
            Err(ErrorAplicacion::Interno(_))
        ));
        assert!(matches!(
            deserializar_categoria("no es json"),
            Err(ErrorAplicacion::Interno(_))
        ));
    }

    #[test]
    fn una_cuenta_puede_usar_una_moneda_propia_del_catalogo() {
        let datos = r#"{"id":"c1","nombre":"Fría","tipo":"billetera_digital","moneda":"BTC","saldo_inicial":"0.00012345"}"#;
        assert!(deserializar(datos, &Moneda::catalogo()).is_err());

        let mut catalogo = Moneda::catalogo();
        catalogo.push(Moneda::nueva_propia("BTC", "Bitcoin", "â‚¿", 8));
        let cuenta = deserializar(datos, &catalogo).unwrap();
        assert_eq!(cuenta.moneda.decimales, 8);
        assert_eq!(
            deserializar(&serializar(&cuenta), &catalogo).unwrap(),
            cuenta
        );
    }

    #[test]
    fn ida_y_vuelta_de_los_eventos_de_tasas_y_monedas() {
        let moneda = MonedaCreada {
            codigo: "BTC".into(),
            nombre: "Bitcoin".into(),
            simbolo: "â‚¿".into(),
            decimales: 8,
        };
        assert_eq!(
            deserializar_moneda_creada(&serializar_moneda_creada(&moneda)).unwrap(),
            moneda
        );

        let tasa = TasaRegistradaDatos {
            id: "t1".into(),
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: dec!(887.00),
            fecha: "2026-10-20".into(),
            fuente: "BCV".into(),
        };
        let json_tasa = serializar_tasa_registrada(&tasa);
        assert!(json_tasa.contains(r#""valor":"887""#), "{json_tasa}");
        assert_eq!(deserializar_tasa_registrada(&json_tasa).unwrap(), tasa);

        assert_eq!(
            deserializar_tasa_eliminada(&serializar_tasa_eliminada("t1")).unwrap(),
            "t1"
        );
        assert_eq!(
            deserializar_moneda_base_cambiada(&serializar_moneda_base_cambiada("VES")).unwrap(),
            "VES"
        );
    }

    #[test]
    fn una_tasa_incoherente_no_se_deserializa() {
        let base = |origen: &str, destino: &str, valor: &str, fecha: &str, fuente: &str| {
            format!(
                r#"{{"id":"t","moneda_origen":"{origen}","moneda_destino":"{destino}","valor":"{valor}","fecha":"{fecha}","fuente":"{fuente}"}}"#
            )
        };
        assert!(
            deserializar_tasa_registrada(&base("USD", "VES", "887", "2026-10-20", "BCV")).is_ok()
        );
        for malo in [
            base("USD", "usd", "887", "2026-10-20", "BCV"),
            base("USD", "VES", "0", "2026-10-20", "BCV"),
            base("USD", "VES", "-1", "2026-10-20", "BCV"),
            base("USD", "VES", "1.123456789", "2026-10-20", "BCV"),
            base("USD", "VES", "887", "2026-02-30", "BCV"),
            base("USD", "VES", "887", "2026-10-20", "  "),
        ] {
            assert!(deserializar_tasa_registrada(&malo).is_err(), "{malo}");
        }
        assert!(
            deserializar_moneda_creada(
                r#"{"codigo":"btc","nombre":"B","simbolo":"B","decimales":2}"#
            )
            .is_err()
        );
        assert!(
            deserializar_moneda_creada(
                r#"{"codigo":"BTC","nombre":"B","simbolo":"B","decimales":9}"#
            )
            .is_err()
        );
    }
}

#[cfg(test)]
mod pruebas_eventos_categoria {
    use super::*;

    #[test]
    fn renombrar_archivar_y_eliminar_hacen_ida_y_vuelta() {
        let ren = dominio::CategoriaRenombrada {
            id_categoria: "sub-1".to_string(),
            nombre: "Supermercado".to_string(),
        };
        assert_eq!(
            deserializar_categoria_renombrada(&serializar_categoria_renombrada(&ren)).unwrap(),
            ("sub-1".to_string(), "Supermercado".to_string())
        );
        let arc = dominio::CategoriaArchivada {
            id_categoria: "sub-2".to_string(),
        };
        assert_eq!(
            deserializar_categoria_archivada(&serializar_categoria_archivada(&arc)).unwrap(),
            "sub-2"
        );
        let eli = dominio::CategoriaEliminada {
            id_categoria: "sub-3".to_string(),
        };
        assert_eq!(
            deserializar_categoria_eliminada(&serializar_categoria_eliminada(&eli)).unwrap(),
            "sub-3"
        );
    }

    #[test]
    fn un_evento_sin_id_o_sin_nombre_se_rechaza() {
        assert!(deserializar_categoria_renombrada("{}").is_err());
        assert!(deserializar_categoria_renombrada(r#"{"id_categoria":"x"}"#).is_err());
        assert!(deserializar_categoria_archivada("{}").is_err());
        assert!(deserializar_categoria_eliminada("no es json").is_err());
    }
}

#[cfg(test)]
mod pruebas_eventos_limite {
    use super::*;

    #[test]
    fn los_eventos_de_limite_hacen_ida_y_vuelta() {
        let definido = dominio::LimiteDefinido {
            id_categoria: "gasto:alimentacion".to_string(),
            monto: rust_decimal_macros::dec!(60000.00),
            umbral: 80,
            desde: "2026-11".to_string(),
        };
        assert_eq!(
            deserializar_limite_definido(&serializar_limite_definido(&definido)).unwrap(),
            definido
        );
        let quitado = dominio::LimiteQuitado {
            id_categoria: "gasto:alimentacion".to_string(),
            desde: "2026-12".to_string(),
        };
        assert_eq!(
            deserializar_limite_quitado(&serializar_limite_quitado(&quitado)).unwrap(),
            quitado
        );
    }

    #[test]
    fn un_limite_malformado_se_rechaza() {
        let con = |monto: &str, umbral: u32, desde: &str| {
            format!(
                r#"{{"id_categoria":"c","monto":"{monto}","umbral":{umbral},"desde":"{desde}"}}"#
            )
        };
        assert!(deserializar_limite_definido(&con("100.00", 80, "2026-11")).is_ok());
        assert!(deserializar_limite_definido(&con("-5", 80, "2026-11")).is_err());
        assert!(deserializar_limite_definido(&con("0", 80, "2026-11")).is_err());
        assert!(deserializar_limite_definido(&con("abc", 80, "2026-11")).is_err());
        assert!(deserializar_limite_definido(&con("100", 0, "2026-11")).is_err());
        assert!(deserializar_limite_definido(&con("100", 100, "2026-11")).is_err());
        assert!(deserializar_limite_definido(&con("100", 80, "2026-13")).is_err());
        assert!(deserializar_limite_definido("{}").is_err());
        assert!(deserializar_limite_quitado(r#"{"id_categoria":"c"}"#).is_err());
    }
}
