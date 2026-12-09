//! Casos de uso de la aplicación: gestión de cuentas, categorías, registro y
//! corrección de movimientos, previsualización de saldo y consulta de detalles.

use rust_decimal::Decimal;
use std::collections::{HashMap, HashSet};
use std::str::FromStr;

use dominio::{
    Ajuste, Campo, Categoria, Cuenta, CuentaCreada, DECIMALES_MAXIMOS, ErrorDominio,
    EstadoMovimiento, Moneda, Monto, Movimiento, MovimientoCorregido, MovimientoRegistrado,
    TipoCuenta, TipoMovimiento, calcular_saldo_y_composicion, categorias_de_fabrica,
    corregir_movimiento, crear_categoria, crear_moneda,
    diccionario::DICCIONARIO_DE_FABRICA,
    registrar_movimiento_con_monedas, saldo_resultante,
    sugerencias::{self, UsoDeCategoria},
};

use crate::categorias::id_categoria_canonico;
use crate::codec;
use crate::errores::{ErrorAplicacion, ErrorValidacion};
use crate::fusion::{self, InformeFusion};
use crate::proyector::{
    self, TIPO_MONEDA_BASE_CAMBIADA, TIPO_MONEDA_CREADA, TIPO_TASA_ELIMINADA, TIPO_TASA_REGISTRADA,
};
use crate::puertos::{
    DispositivoOrigen, EventoRegistrado, GeneradorIdentificadores, Reloj, RepositorioEventos,
    ResultadoGuardado,
};
use crate::vistas::{
    CategoriaListada, CategoriaResumen, ComposicionVista, CuentaListada, CuentaPatrimonioVista,
    DetalleCuentaVista, ListaCuentas, MonedaDto, MovimientoListado, ParFaltanteVista,
    PatrimonioVista, PrevisualizacionMovimiento, Subtotal, SugerenciaCategoriaVista, TasaListada,
    TasaUsadaVista,
};

/// Identificador de tipo para los eventos de creación de cuenta.
pub const TIPO_CUENTA_CREADA: &str = "CuentaCreada";
/// Identificador de tipo para los eventos de registro de movimiento.
pub const TIPO_MOVIMIENTO_REGISTRADO: &str = "MovimientoRegistrado";
/// Identificador de tipo para los eventos de corrección de movimiento (ajuste).
pub const TIPO_MOVIMIENTO_CORREGIDO: &str = "MovimientoCorregido";
/// Identificador de tipo para los eventos de creación de categoría personalizada.
pub const TIPO_CATEGORIA_CREADA: &str = "CategoriaCreada";
/// Parte de un gasto de grupo aplicada al libro (Entrega 7).
pub const TIPO_GASTO_DE_GRUPO_APLICADO: &str = "GastoDeGrupoAplicado";

/// Máximo de meses que se pueden pedir a la evolución mensual (cinco años).
pub const MESES_MAXIMOS_EVOLUCION: usize = 60;

/// Datos de entrada requeridos para registrar una nueva cuenta.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct NuevaCuenta {
    /// Nombre de la cuenta (obligatorio y único sin distinguir mayúsculas).
    pub nombre: String,
    /// Tipo de cuenta (`"efectivo"`, `"banco"` o `"billetera_digital"`).
    pub tipo: String,
    /// Código de una moneda del catálogo (de fábrica o propia).
    pub moneda: String,
    /// Saldo inicial expresado como cadena decimal (por ejemplo, `"1250.50"`).
    pub saldo_inicial: String,
}

/// Datos de entrada requeridos para registrar una tasa de cambio (RF-CAM-02).
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct NuevaTasa {
    /// Moneda de origen del par (ej. `"USD"`).
    pub moneda_origen: String,
    /// Moneda de destino del par (ej. `"VES"`).
    pub moneda_destino: String,
    /// Valor decimal de la tasa como texto (ej. `"887.00"`).
    pub valor: String,
    /// Fecha de vigencia en formato AAAA-MM-DD.
    pub fecha: String,
    /// Fuente de la cotización (ej. `"BCV"`).
    pub fuente: String,
}

/// Datos de entrada para crear una moneda propia. Los decimales llegan como
/// texto, tal como los escribió la persona, y los valida el dominio.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct NuevaMoneda {
    /// Código de 3 a 5 letras mayúsculas (por ejemplo, `"BTC"`).
    pub codigo: String,
    /// Nombre visible.
    pub nombre: String,
    /// Símbolo con el que se muestran los montos.
    pub simbolo: String,
    /// Número de decimales, de 0 a 8.
    pub decimales: String,
}

/// Datos de entrada requeridos para registrar un movimiento (ingreso o gasto).
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct NuevoMovimiento {
    /// Identificador de la cuenta donde se asienta el movimiento.
    pub cuenta_id: String,
    /// Tipo de movimiento (`"ingreso"` o `"gasto"`).
    pub tipo: String,
    /// Monto positivo expresado como texto con punto o coma decimal.
    pub monto: String,
    /// Fecha del movimiento en formato `"AAAA-MM-DD"`.
    pub fecha: String,
    /// Identificador o nombre de la categoría asociada.
    pub categoria_id: String,
    /// Nota descriptiva opcional.
    pub nota: Option<String>,
}

/// Datos de entrada requeridos para corregir un movimiento existente mediante un ajuste.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct DatosCorregirMovimiento {
    /// Identificador del movimiento original que se desea corregir.
    pub movimiento_id: String,
    /// Nuevo monto correcto expresado como texto decimal (`"0"` o `"0.00"` anula el movimiento).
    pub monto_correcto: String,
}

/// Datos de entrada para previsualizar el efecto de un movimiento sobre el saldo de una cuenta.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct DatosPrevisualizarMovimiento {
    /// Identificador de la cuenta afectada.
    pub cuenta_id: String,
    /// Tipo de movimiento (`"ingreso"` o `"gasto"`).
    pub tipo: String,
    /// Monto expresado como texto decimal.
    pub monto: String,
}

/// Datos para definir el límite de gasto mensual de una categoría o subcategoría.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct NuevoLimite {
    pub id_categoria: String,
    /// Monto positivo en la moneda base (por ejemplo `"60000.00"`).
    pub monto: String,
    /// Umbral de aviso en porcentaje (1 a 99); si falta, 80.
    #[serde(default)]
    pub umbral: Option<u32>,
}

/// Límite que rige en el mes en curso para una categoría.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LimiteListado {
    pub id_categoria: String,
    /// Monto con los decimales de la moneda base.
    pub monto: String,
    pub umbral: u32,
    /// Mes desde el que rige, `AAAA-MM`.
    pub desde: String,
}

/// Datos de entrada requeridos para crear una nueva categoría de usuario.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct NuevaCategoria {
    /// Nombre de la categoría (único dentro de su mismo tipo sin distinguir mayúsculas).
    pub nombre: String,
    /// Tipo de movimiento al que pertenece (`"ingreso"` o `"gasto"`).
    pub tipo: String,
    /// Id de la categoría padre para crear una subcategoría; `None` para una de primer nivel.
    #[serde(default)]
    pub id_padre: Option<String>,
}

/// Registro interno de un movimiento original proyectado junto con su orden de inserción.
#[derive(Debug, Clone)]
struct MovimientoProyectado {
    orden: usize,
    movimiento: Movimiento,
}

/// Registro interno de un ajuste proyectado junto con su fecha y orden de inserción.
#[derive(Debug, Clone)]
struct AjusteProyectado {
    orden: usize,
    fecha: String,
    ajuste: Ajuste,
}

/// Registro interno de una cuenta con su fecha de creación para respetar la fecha de corte en patrimonio.
#[derive(Debug, Clone)]
struct CuentaEnLibro {
    cuenta: CuentaCreada,
    fecha_creacion: String,
}

impl std::ops::Deref for CuentaEnLibro {
    type Target = CuentaCreada;
    fn deref(&self) -> &Self::Target {
        &self.cuenta
    }
}

/// Estado completo proyectado en memoria a partir de la secuencia de eventos del libro.
struct EstadoLibro {
    /// Catálogo de monedas: fábrica más las propias creadas en el libro.
    monedas: Vec<Moneda>,
    cuentas: Vec<CuentaEnLibro>,
    categorias: Vec<Categoria>,
    /// Ids de las categorías archivadas con su propio evento (las subcategorías heredan el archivo).
    archivadas: HashSet<String>,
    /// Historial de cambios de límites de presupuesto, en orden de registro.
    limites: Vec<dominio::CambioLimite>,
    movimientos: Vec<MovimientoProyectado>,
    ajustes: Vec<AjusteProyectado>,
    tasas: Vec<dominio::Tasa>,
    moneda_base: String,
    /// Ids de los movimientos que vienen de un gasto de grupo (no se corrigen desde el libro).
    ids_de_grupo: HashSet<String>,
}

/// Datos de una parte de gasto de grupo que bajó del servidor (Entrega 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatosParteDeGrupo {
    pub evento_servidor_id: String,
    pub grupo_id: String,
    pub gasto_id: String,
    pub cuenta_id: String,
    /// Texto con punto decimal, por ejemplo "33.33".
    pub monto: String,
    pub moneda: String,
    pub fecha: String,
    /// Ya armado: "<grupo> · <gasto>".
    pub concepto: String,
    pub incluye_redondeo: bool,
    /// Categoría elegida para el grupo (Entrega 9). `None`, o una que ya no sirve para un
    /// gasto (archivada o eliminada), hace que la parte entre en «Otros gastos».
    pub categoria_id: Option<String>,
}

/// Una parte tal como la entrega GET /cambios, antes de saber a qué cuenta va (Entrega 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParteDeGrupoEntrante {
    pub evento_servidor_id: String,
    /// Posición del evento en el registro de cambios del usuario.
    pub posicion: i64,
    pub grupo_id: String,
    pub grupo_nombre: String,
    pub gasto_id: String,
    /// Concepto del gasto, sin el nombre del grupo.
    pub concepto: String,
    pub fecha: String,
    pub moneda: String,
    pub monto: String,
    pub incluye_redondeo: bool,
}

impl ParteDeGrupoEntrante {
    /// Los datos para aplicarla a una cuenta; el concepto queda «<grupo> · <gasto>».
    /// La parte entra en «Otros gastos».
    pub fn con_cuenta(&self, cuenta_id: &str) -> DatosParteDeGrupo {
        self.con_cuenta_y_categoria(cuenta_id, None)
    }

    /// Como [`Self::con_cuenta`], con la categoría elegida para el grupo (Entrega 9).
    pub fn con_cuenta_y_categoria(
        &self,
        cuenta_id: &str,
        categoria_id: Option<&str>,
    ) -> DatosParteDeGrupo {
        DatosParteDeGrupo {
            evento_servidor_id: self.evento_servidor_id.clone(),
            grupo_id: self.grupo_id.clone(),
            gasto_id: self.gasto_id.clone(),
            cuenta_id: cuenta_id.to_string(),
            monto: self.monto.clone(),
            moneda: self.moneda.clone(),
            fecha: self.fecha.clone(),
            concepto: format!("{} · {}", self.grupo_nombre, self.concepto),
            incluye_redondeo: self.incluye_redondeo,
            categoria_id: categoria_id.map(str::to_string),
        }
    }
}

/// Qué pasó al aplicar una parte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultadoAplicar {
    Aplicada,
    YaAplicada,
}

/// Datos derivados que la sugerencia reutiliza entre pulsaciones de tecla.
///
/// Se calcula una vez a partir de las proyecciones y se descarta en cuanto el
/// libro cambia (cualquier evento nuevo invalida la caché).
struct IndiceSugerencias {
    historial: Vec<UsoDeCategoria>,
    categorias: Vec<Categoria>,
    archivadas: HashSet<String>,
}

pub struct CasosDeUso {
    repositorio: Box<dyn RepositorioEventos>,
    reloj: Box<dyn Reloj>,
    ids: Box<dyn GeneradorIdentificadores>,
    dispositivo: Box<dyn DispositivoOrigen>,
    /// Caché de solo lectura para `sugerir_categoria`; `None` cuando hay que rearmarla.
    indice_sugerencias: Option<IndiceSugerencias>,
}

impl CasosDeUso {
    /// Inicializa el servicio de casos de uso con los adaptadores proporcionados.
    pub fn nuevo(
        repositorio: Box<dyn RepositorioEventos>,
        reloj: Box<dyn Reloj>,
        ids: Box<dyn GeneradorIdentificadores>,
        dispositivo: Box<dyn DispositivoOrigen>,
    ) -> CasosDeUso {
        CasosDeUso {
            repositorio,
            reloj,
            ids,
            dispositivo,
            indice_sugerencias: None,
        }
    }

    /// Catálogo completo de monedas: las cuatro de fábrica más las propias.
    fn catalogo(&self) -> Result<Vec<Moneda>, ErrorAplicacion> {
        Ok(proyector::catalogo_completo(
            &self.repositorio.listar_monedas_propias()?,
        ))
    }

    /// Devuelve el catálogo de monedas: las de fábrica y, después, las propias
    /// en orden de creación.
    pub fn listar_monedas(&self) -> Result<Vec<MonedaDto>, ErrorAplicacion> {
        Ok(self.catalogo()?.into_iter().map(moneda_a_dto).collect())
    }

    /// Valida y crea una moneda propia (RF-CAM-01) registrando el evento
    /// `MonedaCreada`. Desde ese momento puede usarse en una cuenta nueva.
    pub fn crear_moneda(&mut self, entrada: NuevaMoneda) -> Result<MonedaDto, ErrorAplicacion> {
        // Los decimales llegan como texto: si no son un número entero, el
        // dominio valida el resto con 0 y se añade el error del campo.
        let texto_decimales = entrada.decimales.trim();
        let decimales = texto_decimales.parse::<u32>();
        let resultado = crear_moneda(
            &entrada.codigo,
            &entrada.nombre,
            &entrada.simbolo,
            *decimales.as_ref().unwrap_or(&0),
            &self.catalogo()?,
        );
        let error_decimales = decimales.is_err().then(|| ErrorValidacion {
            campo: Some(Campo::Decimales.a_texto().to_string()),
            mensaje: if texto_decimales.is_empty() {
                "Indica cuántos decimales usa la moneda.".to_string()
            } else {
                format!("Los decimales deben ser un número entero de 0 a {DECIMALES_MAXIMOS}.")
            },
        });
        let (moneda, evento_dominio) = match (resultado, error_decimales) {
            (Ok(creada), None) => creada,
            (resultado, error_decimales) => {
                let mut errores = resultado.err().map(convertir_errores).unwrap_or_default();
                errores.extend(error_decimales);
                return Err(ErrorAplicacion::Validacion(errores));
            }
        };

        let evento = EventoRegistrado {
            id: self.ids.nuevo_id(),
            tipo: TIPO_MONEDA_CREADA.to_string(),
            momento_registro: self.reloj.ahora_utc(),
            dispositivo_origen: self.dispositivo.id_dispositivo(),
            datos: codec::serializar_moneda_creada(&evento_dominio),
        };
        self.guardar_evento(&evento)?;
        Ok(moneda_a_dto(moneda))
    }

    /// Identificador de este dispositivo: la sincronización lo usa para su carpeta en el destino.
    pub fn id_dispositivo(&self) -> String {
        self.dispositivo.id_dispositivo()
    }

    /// Todos los eventos del libro en orden de inserción, tal como están guardados.
    /// Solo lee: exportar no modifica el libro (RF-INT-01).
    pub fn eventos_del_libro(
        &self,
    ) -> Result<Vec<crate::puertos::EventoRegistrado>, ErrorAplicacion> {
        Ok(self.repositorio.listar()?)
    }

    /// Arma el archivo de respaldo con todos los eventos del libro: texto plano si
    /// `frase` es `None`, cifrado si lleva frase. Solo lee el libro (RF-INT-01).
    pub fn exportar_copia(
        &self,
        frase: Option<&str>,
        cifrador: &dyn crate::respaldo::Cifrador,
    ) -> Result<Vec<u8>, crate::respaldo::ErrorRespaldo> {
        let eventos = self
            .eventos_del_libro()
            .map_err(|_| crate::respaldo::ErrorRespaldo::LibroNoLegible)?;
        crate::respaldo::exportar_libro(&eventos, &self.reloj.ahora_utc(), frase, cifrador)
    }

    /// Importa una copia: valida y descifra el archivo completo antes de tocar el
    /// libro y aplica los eventos con la fusión de la sección 2.1 (RF-INT-02, ESC-04).
    /// El informe distingue los eventos nuevos, los que ya existían y los rechazados.
    pub fn importar_copia(
        &mut self,
        bytes: &[u8],
        frase: Option<&str>,
        cifrador: &dyn crate::respaldo::Cifrador,
    ) -> Result<InformeFusion, crate::respaldo::ErrorRespaldo> {
        if frase.is_some_and(|f| f.chars().count() < crate::respaldo::LARGO_MINIMO_FRASE) {
            return Err(crate::respaldo::ErrorRespaldo::FraseCorta);
        }
        let eventos = crate::respaldo::leer_libro(bytes, frase, cifrador)?;
        self.fusionar_eventos(&eventos)
            .map_err(|_| crate::respaldo::ErrorRespaldo::LibroNoLegible)
    }

    /// Une eventos entrantes con el libro local por identificador, sin borrar ni
    /// modificar nada, y guarda los nuevos en una sola transacción (INV-13, INV-14).
    pub fn fusionar_eventos(
        &mut self,
        entrantes: &[EventoRegistrado],
    ) -> Result<InformeFusion, ErrorAplicacion> {
        let locales = self.repositorio.listar()?;
        let informe = fusion::fusionar(&locales, entrantes);
        self.guardar_lote(&informe.nuevos)?;
        Ok(informe)
    }

    /// Reconstruye el listado de cuentas con su saldo actual derivado de todos sus
    /// movimientos y ajustes (INV-05), y calcula los subtotales separados por moneda (INV-02).
    pub fn listar_cuentas(&self) -> Result<ListaCuentas, ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        let mut cuentas = Vec::new();
        let mut saldos_por_cuenta = Vec::new();

        for c in &estado.cuentas {
            let comp = calcular_composicion_de_cuenta(c, &estado)?;
            let saldo_actual_dec = comp.saldo_actual.cantidad();
            cuentas.push(CuentaListada {
                id: c.id.clone(),
                nombre: c.nombre.clone(),
                tipo: codec::tipo_a_texto(&c.tipo).to_string(),
                moneda: c.moneda.codigo.clone(),
                saldo_actual: formatear_monto(saldo_actual_dec, c.moneda.decimales),
            });
            saldos_por_cuenta.push((
                c.moneda.codigo.clone(),
                c.moneda.decimales,
                saldo_actual_dec,
            ));
        }

        let subtotales = calcular_subtotales(&saldos_por_cuenta);
        Ok(ListaCuentas {
            cuentas,
            subtotales,
        })
    }

    /// Valida los datos de entrada con una única invocación a `Cuenta::crear` (D-10)
    /// y, si son válidos, sella y persiste el evento `CuentaCreada`.
    pub fn crear_cuenta(&mut self, entrada: NuevaCuenta) -> Result<CuentaListada, ErrorAplicacion> {
        let proyectadas = self.repositorio.listar_cuentas()?;
        let nombres_existentes: Vec<String> =
            proyectadas.iter().map(|c| c.nombre.clone()).collect();

        let tipo_resultado = codec::texto_a_tipo(&entrada.tipo);
        let tipo_para_validar = tipo_resultado.clone().unwrap_or(TipoCuenta::Efectivo);
        let saldo_normalizado = normalizar_separador_decimal(&entrada.saldo_inicial);

        // Una sola llamada a Cuenta::crear (D-10).
        let resultado_dominio = Cuenta::crear_con_monedas(
            String::new(),
            &entrada.nombre,
            tipo_para_validar,
            &entrada.moneda,
            &saldo_normalizado,
            &nombres_existentes,
            &self.catalogo()?,
        );

        match (resultado_dominio, tipo_resultado) {
            (Ok((_, mut evento_dominio)), Ok(_)) => {
                evento_dominio.id = self.ids.nuevo_id();
                let evento = EventoRegistrado {
                    id: self.ids.nuevo_id(),
                    tipo: TIPO_CUENTA_CREADA.to_string(),
                    momento_registro: self.reloj.ahora_utc(),
                    dispositivo_origen: self.dispositivo.id_dispositivo(),
                    datos: codec::serializar(&evento_dominio),
                };
                self.guardar_evento(&evento)?;

                Ok(CuentaListada {
                    id: evento_dominio.id.clone(),
                    nombre: evento_dominio.nombre.clone(),
                    tipo: codec::tipo_a_texto(&evento_dominio.tipo).to_string(),
                    moneda: evento_dominio.moneda.codigo.clone(),
                    saldo_actual: formatear_monto(
                        evento_dominio.saldo_inicial,
                        evento_dominio.moneda.decimales,
                    ),
                })
            }
            (res_dom, res_tipo) => {
                let mut errores_validacion = match res_dom {
                    Ok(_) => Vec::new(),
                    Err(errs) => convertir_errores(errs),
                };
                if res_tipo.is_err() {
                    let pos = errores_validacion
                        .iter()
                        .position(|e| e.campo.as_deref() != Some("nombre"))
                        .unwrap_or(errores_validacion.len());
                    errores_validacion.insert(
                        pos,
                        ErrorValidacion {
                            campo: Some("tipo".to_string()),
                            mensaje: "El tipo de cuenta no es válido.".to_string(),
                        },
                    );
                }
                Err(ErrorAplicacion::Validacion(errores_validacion))
            }
        }
    }

    /// Lista todas las categorías disponibles (las 11 de fábrica más las creadas por el usuario).
    pub fn listar_categorias(&self) -> Result<Vec<CategoriaListada>, ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        let archivadas = estado.archivadas;
        Ok(estado
            .categorias
            .into_iter()
            .map(|c| CategoriaListada {
                archivada: archivadas.contains(&c.id)
                    || c.id_padre.as_ref().is_some_and(|p| archivadas.contains(p)),
                id: c.id,
                nombre: c.nombre,
                tipo: codec::tipo_movimiento_a_texto(&c.tipo).to_string(),
                de_fabrica: c.de_fabrica,
                id_padre: c.id_padre,
            })
            .collect())
    }

    /// Sugiere una categoría de gasto para una nota (Entrega 9, RF-INF-06).
    ///
    /// Es una consulta derivada del libro: no crea eventos ni escribe nada. Si
    /// ninguna regla coincide devuelve `None`; nunca se adivina «Otros gastos».
    /// El historial se arma solo con gastos vigentes, manuales y con nota.
    pub fn sugerir_categoria(
        &mut self,
        nota: &str,
    ) -> Result<Option<SugerenciaCategoriaVista>, ErrorAplicacion> {
        if self.indice_sugerencias.is_none() {
            self.indice_sugerencias = Some(self.armar_indice_sugerencias()?);
        }
        let indice = self
            .indice_sugerencias
            .as_ref()
            .expect("la caché se acaba de armar");

        Ok(sugerencias::sugerir_categoria(
            nota,
            &indice.historial,
            &indice.categorias,
            &indice.archivadas,
            DICCIONARIO_DE_FABRICA,
        )
        .map(|sugerencia| SugerenciaCategoriaVista {
            categoria_id: sugerencia.categoria_id,
            ruta: sugerencia.ruta,
            motivo: sugerencia.motivo,
            origen: sugerencia.origen.como_texto().to_string(),
        }))
    }

    /// Arma la caché de sugerencias con las proyecciones del repositorio.
    ///
    /// Se apoya en `listar_categorias` y `gastos_con_nota`, que ya mantienen los
    /// adaptadores: no vuelve a leer ni a decodificar el libro de eventos. Las
    /// categorías de fábrica se mezclan con las proyectadas para que la base
    /// completa exista también en los libros en memoria de las pruebas.
    fn armar_indice_sugerencias(&self) -> Result<IndiceSugerencias, ErrorAplicacion> {
        let proyectadas = self.repositorio.listar_categorias()?;
        let mut categorias = categorias_de_fabrica();
        let mut archivadas = HashSet::new();

        for proyectada in proyectadas {
            if proyectada.estado != "activa" {
                archivadas.insert(proyectada.id.clone());
            }
            let tipo = if proyectada.tipo == "ingreso" {
                TipoMovimiento::Ingreso
            } else {
                TipoMovimiento::Gasto
            };
            let id_padre = proyectada.id_padre;
            if let Some(categoria) = categorias.iter_mut().find(|c| c.id == proyectada.id) {
                categoria.nombre = proyectada.nombre;
                categoria.id_padre = id_padre;
            } else {
                categorias.push(Categoria {
                    id: proyectada.id,
                    nombre: proyectada.nombre,
                    tipo,
                    de_fabrica: proyectada.es_fabrica,
                    id_padre,
                });
            }
        }

        let historial = self
            .repositorio
            .gastos_con_nota()?
            .into_iter()
            .enumerate()
            .map(|(orden, gasto)| UsoDeCategoria::nuevo(gasto.nota, gasto.categoria_id, orden))
            .collect();

        Ok(IndiceSugerencias {
            historial,
            categorias,
            archivadas,
        })
    }

    /// Crea una categoría personalizada validando unicidad por tipo (sin distinguir mayúsculas)
    /// y persiste el evento `CategoriaCreada`.
    pub fn crear_categoria(
        &mut self,
        entrada: NuevaCategoria,
    ) -> Result<CategoriaListada, ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        let id_padre = entrada
            .id_padre
            .as_deref()
            .map(|p| id_categoria_canonico(p.trim()));
        let tipo_res = codec::texto_a_tipo_movimiento(&entrada.tipo);

        match tipo_res {
            Ok(tipo) => {
                let (mut cat, mut ev) = crear_categoria(
                    String::new(),
                    &entrada.nombre,
                    tipo,
                    id_padre.as_deref(),
                    &estado.categorias,
                )
                .map_err(|errs| ErrorAplicacion::Validacion(convertir_errores(errs)))?;

                let id_cat = self.ids.nuevo_id();
                cat.id = id_cat.clone();
                ev.id_categoria = id_cat;

                let evento = EventoRegistrado {
                    id: self.ids.nuevo_id(),
                    tipo: TIPO_CATEGORIA_CREADA.to_string(),
                    momento_registro: self.reloj.ahora_utc(),
                    dispositivo_origen: self.dispositivo.id_dispositivo(),
                    datos: codec::serializar_categoria(&ev),
                };
                self.guardar_evento(&evento)?;

                Ok(CategoriaListada {
                    id: cat.id,
                    nombre: cat.nombre,
                    tipo: codec::tipo_movimiento_a_texto(&cat.tipo).to_string(),
                    de_fabrica: cat.de_fabrica,
                    id_padre: cat.id_padre,
                    archivada: false,
                })
            }
            Err(_) => {
                let mut errs = Vec::new();
                if entrada.nombre.trim().is_empty() {
                    errs.push(ErrorValidacion {
                        campo: Some("nombre".to_string()),
                        mensaje: "El nombre de la categoría no puede estar vacío".to_string(),
                    });
                }
                errs.push(ErrorValidacion {
                    campo: Some("tipo".to_string()),
                    mensaje: "El tipo de movimiento debe ser 'ingreso' o 'gasto'".to_string(),
                });
                Err(ErrorAplicacion::Validacion(errs))
            }
        }
    }

    /// Renombra una categoría o subcategoría registrando el evento `CategoriaRenombrada`.
    pub fn renombrar_categoria(&mut self, id: &str, nombre: &str) -> Result<(), ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        let id = id_categoria_canonico(id.trim());
        let ev = dominio::renombrar_categoria(&id, nombre, &estado.categorias)
            .map_err(|errs| ErrorAplicacion::Validacion(convertir_errores(errs)))?;
        self.guardar_evento_de_categoria(
            crate::proyector::TIPO_CATEGORIA_RENOMBRADA,
            codec::serializar_categoria_renombrada(&ev),
        )
    }

    /// Archiva una categoría (y, por derivación, sus subcategorías) con el evento
    /// `CategoriaArchivada`. Si ya estaba archivada no registra nada.
    pub fn archivar_categoria(&mut self, id: &str) -> Result<(), ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        let id = id_categoria_canonico(id.trim());
        let ev = dominio::archivar_categoria(&id, &estado.categorias)
            .map_err(|errs| ErrorAplicacion::Validacion(convertir_errores(errs)))?;
        if estado.archivadas.contains(&id) {
            return Ok(());
        }
        self.guardar_evento_de_categoria(
            crate::proyector::TIPO_CATEGORIA_ARCHIVADA,
            codec::serializar_categoria_archivada(&ev),
        )
    }

    /// Elimina una categoría que nunca tuvo movimientos ni presupuesto con el evento
    /// `CategoriaEliminada`; si los tuvo, se rechaza y el mensaje ofrece archivarla.
    pub fn eliminar_categoria(&mut self, id: &str) -> Result<(), ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        let id = id_categoria_canonico(id.trim());
        let tuvo_movimientos = estado
            .movimientos
            .iter()
            .any(|m| m.movimiento.id_categoria == id);
        let tuvo_presupuesto = estado.limites.iter().any(|c| c.id_categoria() == id);
        let ev = dominio::eliminar_categoria(
            &id,
            &estado.categorias,
            tuvo_movimientos,
            tuvo_presupuesto,
        )
        .map_err(|errs| ErrorAplicacion::Validacion(convertir_errores(errs)))?;
        self.guardar_evento_de_categoria(
            crate::proyector::TIPO_CATEGORIA_ELIMINADA,
            codec::serializar_categoria_eliminada(&ev),
        )
    }

    fn mes_actual(&self) -> String {
        self.reloj.hoy().get(..7).unwrap_or_default().to_string()
    }

    /// Mes en curso (`AAAA-MM`) según el reloj del libro.
    pub fn mes_en_curso(&self) -> String {
        self.mes_actual()
    }

    /// Define (o cambia) el límite de gasto mensual de una categoría o subcategoría (RF-PRE-01).
    /// Rige desde el mes en curso y se repite cada mes hasta que se cambie o se quite.
    pub fn definir_limite(
        &mut self,
        entrada: NuevoLimite,
    ) -> Result<LimiteListado, ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        let id = id_categoria_canonico(entrada.id_categoria.trim());
        let mes = self.mes_actual();
        let monto_limpio = normalizar_separador_decimal(&entrada.monto);
        let ev = dominio::definir_limite(
            &id,
            &monto_limpio,
            entrada.umbral.unwrap_or(80),
            &mes,
            &estado.categorias,
        )
        .map_err(|errs| ErrorAplicacion::Validacion(convertir_errores(errs)))?;

        let decs = estado
            .monedas
            .iter()
            .find(|m| m.codigo.eq_ignore_ascii_case(&estado.moneda_base))
            .map(|m| m.decimales)
            .unwrap_or(2);
        if ev.monto.scale() > decs {
            return Err(ErrorAplicacion::Validacion(vec![ErrorValidacion {
                campo: Some("monto".to_string()),
                mensaje: format!("El límite admite como máximo {decs} decimales en la moneda base"),
            }]));
        }

        self.guardar_evento_de_categoria(
            crate::proyector::TIPO_LIMITE_DEFINIDO,
            codec::serializar_limite_definido(&ev),
        )?;
        Ok(LimiteListado {
            id_categoria: ev.id_categoria,
            monto: formatear_monto(ev.monto, decs),
            umbral: ev.umbral,
            desde: ev.desde,
        })
    }

    /// Quita el límite de una categoría desde el mes en curso; los meses anteriores lo conservan.
    pub fn quitar_limite(&mut self, id_categoria: &str) -> Result<(), ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        let id = id_categoria_canonico(id_categoria.trim());
        let mes = self.mes_actual();
        let ev = dominio::quitar_limite(&id, &mes, &estado.categorias)
            .map_err(|errs| ErrorAplicacion::Validacion(convertir_errores(errs)))?;
        if dominio::limite_vigente(&estado.limites, &id, &mes).is_none() {
            return Err(ErrorAplicacion::Validacion(vec![ErrorValidacion {
                campo: Some("categoria".to_string()),
                mensaje: "La categoría no tiene un límite activo".to_string(),
            }]));
        }
        self.guardar_evento_de_categoria(
            crate::proyector::TIPO_LIMITE_QUITADO,
            codec::serializar_limite_quitado(&ev),
        )
    }

    /// Límites que rigen en el mes en curso, uno por categoría.
    pub fn listar_limites(&self) -> Result<Vec<LimiteListado>, ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        let mes = self.mes_actual();
        let decs = estado
            .monedas
            .iter()
            .find(|m| m.codigo.eq_ignore_ascii_case(&estado.moneda_base))
            .map(|m| m.decimales)
            .unwrap_or(2);
        let mut ids: Vec<&str> = Vec::new();
        for cambio in &estado.limites {
            if !ids.contains(&cambio.id_categoria()) {
                ids.push(cambio.id_categoria());
            }
        }
        Ok(ids
            .into_iter()
            .filter_map(|id| dominio::limite_vigente(&estado.limites, id, &mes))
            .map(|l| LimiteListado {
                id_categoria: l.id_categoria.clone(),
                monto: formatear_monto(l.monto, decs),
                umbral: l.umbral,
                desde: l.desde.clone(),
            })
            .collect())
    }

    /// Historial completo de cambios de límites, en orden de registro (para el avance de cada mes).
    pub fn historial_de_limites(&self) -> Result<Vec<dominio::CambioLimite>, ErrorAplicacion> {
        Ok(self.proyectar_libro()?.limites)
    }

    /// Calcula el avance del presupuesto mensual de una categoría o subcategoría para `mes`
    /// (`AAAA-MM`), valorando cada gasto con la tasa de su propia fecha (RF-PRE-02, RF-PRE-03).
    /// Devuelve `Ok(None)` si la categoría no tiene un límite vigente en ese mes.
    pub fn calcular_avance_presupuesto(
        &self,
        id_categoria: &str,
        mes: &str,
    ) -> Result<Option<crate::presupuestos::AvancePresupuestoVista>, ErrorAplicacion> {
        dominio::validar_mes(mes)
            .map_err(|e| ErrorAplicacion::Validacion(convertir_errores(vec![e])))?;
        let estado = self.proyectar_libro()?;
        let id = id_categoria_canonico(id_categoria.trim());
        let nodos: Vec<dominio::presupuestos::NodoCategoria> = estado
            .categorias
            .iter()
            .map(dominio::presupuestos::NodoCategoria::from)
            .collect();
        let historial: Vec<dominio::presupuestos::CambioLimitePresupuesto> = estado
            .limites
            .iter()
            .map(dominio::presupuestos::CambioLimitePresupuesto::from)
            .collect();
        let movs: Vec<Movimiento> = estado
            .movimientos
            .iter()
            .map(|m| m.movimiento.clone())
            .collect();
        let ajustes: Vec<Ajuste> = estado.ajustes.iter().map(|a| a.ajuste.clone()).collect();
        let ctx = dominio::presupuestos::ContextoPresupuesto {
            moneda_base: &estado.moneda_base,
            catalogo_monedas: &estado.monedas,
            categorias: &nodos,
            historial_limites: &historial,
            movimientos: &movs,
            ajustes: &ajustes,
            tasas: &estado.tasas,
        };
        Ok(crate::presupuestos::avance_categoria_vista(&id, mes, &ctx))
    }

    /// Calcula el avance de todos los presupuestos vigentes en `mes` (`AAAA-MM`).
    pub fn listar_avances_presupuestos(
        &self,
        mes: &str,
    ) -> Result<Vec<crate::presupuestos::AvancePresupuestoVista>, ErrorAplicacion> {
        dominio::validar_mes(mes)
            .map_err(|e| ErrorAplicacion::Validacion(convertir_errores(vec![e])))?;
        let estado = self.proyectar_libro()?;
        let nodos: Vec<dominio::presupuestos::NodoCategoria> = estado
            .categorias
            .iter()
            .map(dominio::presupuestos::NodoCategoria::from)
            .collect();
        let historial: Vec<dominio::presupuestos::CambioLimitePresupuesto> = estado
            .limites
            .iter()
            .map(dominio::presupuestos::CambioLimitePresupuesto::from)
            .collect();
        let movs: Vec<Movimiento> = estado
            .movimientos
            .iter()
            .map(|m| m.movimiento.clone())
            .collect();
        let ajustes: Vec<Ajuste> = estado.ajustes.iter().map(|a| a.ajuste.clone()).collect();
        let ctx = dominio::presupuestos::ContextoPresupuesto {
            moneda_base: &estado.moneda_base,
            catalogo_monedas: &estado.monedas,
            categorias: &nodos,
            historial_limites: &historial,
            movimientos: &movs,
            ajustes: &ajustes,
            tasas: &estado.tasas,
        };
        Ok(crate::presupuestos::avances_del_mes_vista(mes, &ctx))
    }

    /// Informe de gasto por categoría entre `desde` y `hasta` (`AAAA-MM-DD`, ambos
    /// incluidos), de todas las cuentas o solo de `cuenta_id` (RF-INF-02). Cada gasto se
    /// valora con la tasa de su fecha; si el rango cae dentro de un mismo mes, cada categoría
    /// con presupuesto en ese mes trae también su avance (el del mes entero y de todas las
    /// cuentas, porque así se mide el presupuesto).
    pub fn informe_gasto_por_categoria(
        &self,
        desde: &str,
        hasta: &str,
        cuenta_id: Option<&str>,
    ) -> Result<crate::presupuestos::InformeGastoCategoriaVista, ErrorAplicacion> {
        let desde = desde.trim();
        let hasta = hasta.trim();
        let cuenta_id = cuenta_id.map(str::trim).filter(|c| !c.is_empty());
        let estado = self.proyectar_libro()?;

        let mut errores = Vec::new();
        let mut error = |campo: &str, mensaje: &str| {
            errores.push(ErrorValidacion {
                campo: Some(campo.to_string()),
                mensaje: mensaje.to_string(),
            })
        };
        let desde_ok = dominio::validar_fecha(desde).is_ok();
        let hasta_ok = dominio::validar_fecha(hasta).is_ok();
        if !desde_ok {
            error(
                "desde",
                "La fecha inicial debe tener el formato AAAA-MM-DD.",
            );
        }
        if !hasta_ok {
            error("hasta", "La fecha final debe tener el formato AAAA-MM-DD.");
        }
        if desde_ok && hasta_ok && desde > hasta {
            error(
                "hasta",
                "La fecha final no puede ser anterior a la inicial.",
            );
        }
        if let Some(c) = cuenta_id
            && !estado.cuentas.iter().any(|x| x.cuenta.id == c)
        {
            error("cuenta_id", "La cuenta elegida no existe.");
        }
        if !errores.is_empty() {
            return Err(ErrorAplicacion::Validacion(errores));
        }

        let mes = (desde.get(..7) == hasta.get(..7)).then(|| desde[..7].to_string());
        Ok(con_contexto_presupuesto(&estado, |ctx| {
            let informe = dominio::informes::calcular_gasto_por_categoria(
                dominio::informes::ConsultaGastoPorCategoria {
                    desde,
                    hasta,
                    cuenta_id,
                },
                ctx,
            );
            let nombre = |id: &str| -> (String, bool) {
                let cat = estado.categorias.iter().find(|c| c.id == id);
                let archivada = estado.archivadas.contains(id)
                    || cat
                        .and_then(|c| c.id_padre.as_ref())
                        .is_some_and(|p| estado.archivadas.contains(p));
                (
                    cat.map(|c| c.nombre.clone())
                        .unwrap_or_else(|| id.to_string()),
                    archivada,
                )
            };
            let avance = |id: &str| {
                mes.as_deref()
                    .and_then(|m| crate::presupuestos::avance_categoria_vista(id, m, ctx))
            };
            crate::presupuestos::informe_gasto_a_vista(
                informe,
                &nombre,
                &avance,
                ctx.catalogo_monedas,
            )
        }))
    }

    /// Evolución mensual de ingresos, gastos y neto (Entrega 10): los `meses` meses que
    /// terminan en `hasta_mes` (`AAAA-MM`; sin valor, el mes en curso; sin `meses`, 12), de
    /// todas las cuentas o solo de `cuenta_id`. Cada movimiento se valora con la tasa de su
    /// fecha; un mes con una tasa faltante lo dice y no muestra un neto incorrecto.
    pub fn evolucion_mensual(
        &self,
        hasta_mes: Option<&str>,
        meses: Option<usize>,
        cuenta_id: Option<&str>,
    ) -> Result<crate::presupuestos::EvolucionMensualVista, ErrorAplicacion> {
        let hasta_mes = hasta_mes
            .map(str::trim)
            .filter(|m| !m.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| self.mes_actual());
        let meses = meses.unwrap_or(dominio::evolucion::MESES_POR_DEFECTO);
        let cuenta_id = cuenta_id.map(str::trim).filter(|c| !c.is_empty());
        let estado = self.proyectar_libro()?;

        let mut errores = Vec::new();
        if dominio::validar_mes(&hasta_mes).is_err() {
            errores.push(ErrorValidacion {
                campo: Some("hasta_mes".to_string()),
                mensaje: "El mes final debe tener el formato AAAA-MM.".to_string(),
            });
        }
        if !(1..=MESES_MAXIMOS_EVOLUCION).contains(&meses) {
            errores.push(ErrorValidacion {
                campo: Some("meses".to_string()),
                mensaje: format!(
                    "La cantidad de meses debe estar entre 1 y {MESES_MAXIMOS_EVOLUCION}."
                ),
            });
        }
        if let Some(c) = cuenta_id
            && !estado.cuentas.iter().any(|x| x.cuenta.id == c)
        {
            errores.push(ErrorValidacion {
                campo: Some("cuenta_id".to_string()),
                mensaje: "La cuenta elegida no existe.".to_string(),
            });
        }
        if !errores.is_empty() {
            return Err(ErrorAplicacion::Validacion(errores));
        }

        let movs: Vec<Movimiento> = estado
            .movimientos
            .iter()
            .map(|m| m.movimiento.clone())
            .collect();
        let ajustes: Vec<Ajuste> = estado.ajustes.iter().map(|a| a.ajuste.clone()).collect();
        let evolucion = dominio::evolucion::calcular_evolucion_mensual(
            dominio::evolucion::ConsultaEvolucionMensual {
                hasta_mes: &hasta_mes,
                meses,
                cuenta_id,
            },
            &dominio::evolucion::ContextoEvolucion {
                moneda_base: &estado.moneda_base,
                catalogo_monedas: &estado.monedas,
                movimientos: &movs,
                ajustes: &ajustes,
                tasas: &estado.tasas,
            },
        );
        Ok(crate::presupuestos::evolucion_a_vista(
            evolucion,
            &estado.monedas,
        ))
    }

    /// Evolución del patrimonio al cierre de cada mes y composición por moneda (Entrega 10).
    ///
    /// Calcula los `meses` cierres que terminan en el mes de `fecha` (`AAAA-MM-DD`; sin valor,
    /// hoy; sin `meses`, 12), de todas las cuentas o solo de `cuenta_id`. Cada moneda se
    /// convierte a la moneda base con la tasa de la fecha del cierre; un cierre con una tasa
    /// faltante lo dice y no muestra un total incorrecto (INV-02).
    pub fn evolucion_patrimonio(
        &self,
        fecha: Option<&str>,
        meses: Option<usize>,
        cuenta_id: Option<&str>,
    ) -> Result<crate::patrimonio::EvolucionPatrimonioVista, ErrorAplicacion> {
        let fecha = fecha
            .map(str::trim)
            .filter(|f| !f.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| self.reloj.hoy());
        let meses = meses.unwrap_or(dominio::evolucion::MESES_POR_DEFECTO);
        let cuenta_id = cuenta_id.map(str::trim).filter(|c| !c.is_empty());
        let estado = self.proyectar_libro()?;

        let mut errores = Vec::new();
        if dominio::validar_fecha(&fecha).is_err() {
            errores.push(ErrorValidacion {
                campo: Some("fecha".to_string()),
                mensaje: "La fecha de consulta debe tener el formato AAAA-MM-DD.".to_string(),
            });
        } else if fecha > self.reloj.hoy() {
            errores.push(ErrorValidacion {
                campo: Some("fecha".to_string()),
                mensaje: "La fecha de consulta no puede ser futura.".to_string(),
            });
        }
        if !(1..=MESES_MAXIMOS_EVOLUCION).contains(&meses) {
            errores.push(ErrorValidacion {
                campo: Some("meses".to_string()),
                mensaje: format!(
                    "La cantidad de meses debe estar entre 1 y {MESES_MAXIMOS_EVOLUCION}."
                ),
            });
        }
        if let Some(c) = cuenta_id
            && !estado.cuentas.iter().any(|x| x.cuenta.id == c)
        {
            errores.push(ErrorValidacion {
                campo: Some("cuenta_id".to_string()),
                mensaje: "La cuenta elegida no existe.".to_string(),
            });
        }
        if !errores.is_empty() {
            return Err(ErrorAplicacion::Validacion(errores));
        }

        let cuentas: Vec<dominio::patrimonio::CuentaParaPatrimonio> = estado
            .cuentas
            .iter()
            .map(|c| dominio::patrimonio::CuentaParaPatrimonio {
                id: c.cuenta.id.clone(),
                moneda: c.cuenta.moneda.clone(),
                saldo_inicial: c.cuenta.saldo_inicial,
                fecha_creacion: c.fecha_creacion.clone(),
            })
            .collect();
        let movs: Vec<Movimiento> = estado
            .movimientos
            .iter()
            .map(|m| m.movimiento.clone())
            .collect();
        let ajustes: Vec<dominio::patrimonio::AjusteFechado> = estado
            .ajustes
            .iter()
            .map(|a| dominio::patrimonio::AjusteFechado {
                id_movimiento_original: a.ajuste.id_movimiento_original.clone(),
                fecha: a.fecha.clone(),
                efecto: a.ajuste.efecto,
            })
            .collect();

        let evolucion = dominio::patrimonio::calcular_evolucion_patrimonio(
            dominio::patrimonio::ConsultaEvolucionPatrimonio {
                fecha_consulta: &fecha,
                meses,
                cuenta_id,
            },
            &dominio::patrimonio::ContextoEvolucionPatrimonio {
                moneda_base: &estado.moneda_base,
                cuentas: &cuentas,
                movimientos: &movs,
                ajustes: &ajustes,
                tasas: &estado.tasas,
            },
        );
        Ok(crate::patrimonio::evolucion_patrimonio_a_vista(
            evolucion,
            &estado.monedas,
        ))
    }

    /// Comprueba que `categoria_id` sirve para las partes de un grupo: una categoría de
    /// gasto que existe y no está archivada (RF-LIB-07). Devuelve su id canónico; el error
    /// indica el campo `categoria_id`.
    pub fn validar_categoria_de_grupo(
        &self,
        categoria_id: &str,
    ) -> Result<String, ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        validar_categoria_para_partes(categoria_id, &estado).map_err(|mensaje| {
            ErrorAplicacion::Validacion(vec![ErrorValidacion {
                campo: Some("categoria_id".to_string()),
                mensaje: mensaje.to_string(),
            }])
        })
    }

    /// Guarda un evento e invalida la caché de sugerencias.
    ///
    /// Todas las escrituras del libro pasan por aquí, de modo que la caché nunca
    /// puede quedar desfasada aunque se añada un caso de uso nuevo.
    fn guardar_evento(
        &mut self,
        evento: &EventoRegistrado,
    ) -> Result<ResultadoGuardado, ErrorAplicacion> {
        self.indice_sugerencias = None;
        Ok(self.repositorio.guardar(evento)?)
    }

    /// Guarda un lote (importación o sincronización) e invalida la caché.
    fn guardar_lote(&mut self, eventos: &[EventoRegistrado]) -> Result<(), ErrorAplicacion> {
        self.indice_sugerencias = None;
        Ok(self.repositorio.guardar_lote(eventos)?)
    }

    fn guardar_evento_de_categoria(
        &mut self,
        tipo: &str,
        datos: String,
    ) -> Result<(), ErrorAplicacion> {
        let evento = EventoRegistrado {
            id: self.ids.nuevo_id(),
            tipo: tipo.to_string(),
            momento_registro: self.reloj.ahora_utc(),
            dispositivo_origen: self.dispositivo.id_dispositivo(),
            datos,
        };
        self.guardar_evento(&evento)?;
        Ok(())
    }

    /// Registra un nuevo movimiento (ingreso o gasto) en una cuenta existente,
    /// validando todas las reglas de negocio contra el dominio y la fecha local del reloj.
    pub fn registrar_movimiento(
        &mut self,
        entrada: NuevoMovimiento,
    ) -> Result<MovimientoListado, ErrorAplicacion> {
        let estado = self.proyectar_libro()?;

        let cuenta_ev = estado
            .cuentas
            .iter()
            .find(|c| c.id == entrada.cuenta_id.trim());

        let moneda_codigo = match cuenta_ev {
            Some(c) => c.moneda.codigo.clone(),
            None => "USD".to_string(),
        };

        let tipo_res = codec::texto_a_tipo_movimiento(&entrada.tipo);
        let tipo_val = tipo_res.clone().unwrap_or(TipoMovimiento::Gasto);

        let id_cat_resuelto = resolver_id_categoria(&entrada.categoria_id, &estado.categorias);
        let monto_normalizado = normalizar_separador_decimal(&entrada.monto);
        let fecha_usar = if entrada.fecha.trim().is_empty() {
            self.reloj.hoy()
        } else {
            entrada.fecha.trim().to_string()
        };
        let hoy = self.reloj.hoy();

        let res_dominio = registrar_movimiento_con_monedas(
            String::new(),
            entrada.cuenta_id.clone(),
            tipo_val,
            &monto_normalizado,
            &moneda_codigo,
            &fecha_usar,
            &hoy,
            &id_cat_resuelto,
            entrada.nota.clone(),
            &estado.categorias,
            &estado.monedas,
        );

        let mut errores = Vec::new();
        if cuenta_ev.is_none() {
            errores.push(ErrorValidacion {
                campo: Some("cuenta".to_string()),
                mensaje: "La cuenta indicada no existe.".to_string(),
            });
        }
        if tipo_res.is_err() {
            errores.push(ErrorValidacion {
                campo: Some("tipo".to_string()),
                mensaje: "El tipo de movimiento debe ser 'ingreso' o 'gasto'.".to_string(),
            });
        }

        match res_dominio {
            Err(errs_dom) => {
                for e in convertir_errores(errs_dom) {
                    if e.campo.as_deref() == Some("cuenta") && cuenta_ev.is_none() {
                        continue;
                    }
                    errores.push(e);
                }
                Err(ErrorAplicacion::Validacion(errores))
            }
            Ok((mut mov_nuevo, mut ev_dom)) => {
                if !errores.is_empty() {
                    return Err(ErrorAplicacion::Validacion(errores));
                }

                ev_dom.id_movimiento = self.ids.nuevo_id();
                mov_nuevo.id = ev_dom.id_movimiento.clone();
                let evento = EventoRegistrado {
                    id: self.ids.nuevo_id(),
                    tipo: TIPO_MOVIMIENTO_REGISTRADO.to_string(),
                    momento_registro: self.reloj.ahora_utc(),
                    dispositivo_origen: self.dispositivo.id_dispositivo(),
                    datos: codec::serializar_movimiento(&ev_dom),
                };
                self.guardar_evento(&evento)?;

                // Detectar cruces de presupuesto (RF-PRE-03): no bloqueante y una sola vez por cruce.
                let avisos = if !estado.limites.is_empty() && ev_dom.tipo == TipoMovimiento::Gasto {
                    let nodos: Vec<dominio::presupuestos::NodoCategoria> = estado
                        .categorias
                        .iter()
                        .map(dominio::presupuestos::NodoCategoria::from)
                        .collect();
                    let historial: Vec<dominio::presupuestos::CambioLimitePresupuesto> = estado
                        .limites
                        .iter()
                        .map(dominio::presupuestos::CambioLimitePresupuesto::from)
                        .collect();
                    let movs_previos: Vec<Movimiento> = estado
                        .movimientos
                        .iter()
                        .map(|m| m.movimiento.clone())
                        .collect();
                    let ajustes_previos: Vec<Ajuste> =
                        estado.ajustes.iter().map(|a| a.ajuste.clone()).collect();
                    let ctx_previo = dominio::presupuestos::ContextoPresupuesto {
                        moneda_base: &estado.moneda_base,
                        catalogo_monedas: &estado.monedas,
                        categorias: &nodos,
                        historial_limites: &historial,
                        movimientos: &movs_previos,
                        ajustes: &ajustes_previos,
                        tasas: &estado.tasas,
                    };
                    crate::presupuestos::avisos_al_registrar_vista(&mov_nuevo, &ctx_previo)
                } else {
                    Vec::new()
                };

                let cat = buscar_resumen_categoria(&ev_dom.id_categoria, &estado.categorias);
                let mut listado = armar_movimiento_original_listado(&ev_dom, cat, &[]);
                listado.avisos = avisos;
                Ok(listado)
            }
        }
    }

    /// Aplica al libro la parte de un gasto de grupo que bajó del servidor (Entrega 7).
    ///
    /// El id del evento local se deriva del id del evento del servidor con un
    /// espacio de nombres fijo, para que dos dispositivos que bajaron la misma
    /// parte produzcan el mismo evento. La carga conserva el id del servidor, que
    /// es lo que comprueba la idempotencia (INV-13, INV-15). La cuenta debe
    /// existir y ser de la moneda del grupo (INV-18).
    pub fn aplicar_parte_de_grupo(
        &mut self,
        datos: DatosParteDeGrupo,
    ) -> Result<ResultadoAplicar, ErrorAplicacion> {
        let Some(evento) = self.preparar_parte_de_grupo(datos)? else {
            return Ok(ResultadoAplicar::YaAplicada);
        };
        Ok(match self.guardar_evento(&evento)? {
            crate::puertos::ResultadoGuardado::Guardado => ResultadoAplicar::Aplicada,
            crate::puertos::ResultadoGuardado::YaExistia => ResultadoAplicar::YaAplicada,
        })
    }

    /// Valida una parte y arma el evento local que la aplicaría, sin guardarlo.
    /// `None` si ese evento del servidor ya está aplicado. Permite guardar un lote
    /// entero junto con su cursor en una sola transacción.
    pub fn preparar_parte_de_grupo(
        &self,
        datos: DatosParteDeGrupo,
    ) -> Result<Option<EventoRegistrado>, ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        if estado.ids_de_grupo.contains(&datos.evento_servidor_id) {
            return Ok(None);
        }
        let rechazo = |campo: &str, mensaje: &str| {
            ErrorAplicacion::Validacion(vec![crate::errores::ErrorValidacion {
                campo: Some(campo.to_string()),
                mensaje: mensaje.to_string(),
            }])
        };
        let cuenta = estado
            .cuentas
            .iter()
            .find(|c| c.cuenta.id == datos.cuenta_id)
            .ok_or_else(|| rechazo("cuenta_id", "La cuenta elegida no existe."))?;
        let moneda = cuenta.cuenta.moneda.clone();
        if moneda.codigo != datos.moneda {
            return Err(rechazo(
                "cuenta_id",
                "La cuenta debe estar en la moneda del grupo.",
            ));
        }
        let mut monto: Decimal = datos
            .monto
            .parse()
            .map_err(|_| rechazo("monto", "El monto de la parte no es válido."))?;
        if monto <= Decimal::ZERO || monto.normalize().scale() > moneda.decimales {
            return Err(rechazo(
                "monto",
                "El monto de la parte no es válido para esta moneda.",
            ));
        }
        monto.rescale(moneda.decimales);
        // Nunca se clasifica sola con la sugerencia (RF-INF-06): la elegida o «Otros gastos».
        let id_categoria = datos
            .categoria_id
            .as_deref()
            .and_then(|id| validar_categoria_para_partes(id, &estado).ok())
            .unwrap_or_else(|| dominio::CATEGORIA_PARTES_DE_GRUPO.to_string());
        let parte = dominio::GastoDeGrupoAplicado {
            id_evento_servidor: datos.evento_servidor_id.clone(),
            id_grupo: datos.grupo_id,
            id_gasto: datos.gasto_id,
            id_cuenta: datos.cuenta_id,
            monto,
            moneda,
            fecha: datos.fecha,
            concepto: datos.concepto,
            incluye_redondeo: datos.incluye_redondeo,
            id_categoria,
        };
        let evento = EventoRegistrado {
            id: crate::identificadores::id_evento_parte_de_grupo(&datos.evento_servidor_id),
            tipo: TIPO_GASTO_DE_GRUPO_APLICADO.to_string(),
            momento_registro: self.reloj.ahora_utc(),
            dispositivo_origen: self.dispositivo.id_dispositivo(),
            datos: codec::serializar_gasto_de_grupo(&parte),
        };
        Ok(Some(evento))
    }

    /// Corrige un movimiento registrado creando un movimiento de ajuste por la diferencia
    /// que referencia al original, sin modificar ni borrar el registro original (INV-04).
    pub fn corregir_movimiento(
        &mut self,
        entrada: DatosCorregirMovimiento,
    ) -> Result<MovimientoListado, ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        let id_buscado = entrada.movimiento_id.trim();
        if estado.ids_de_grupo.contains(id_buscado) {
            return Err(ErrorAplicacion::Validacion(vec![
                crate::errores::ErrorValidacion {
                    campo: None,
                    mensaje: "Se corrige en el grupo.".to_string(),
                },
            ]));
        }

        let mut movimientos_para_dominio: Vec<Movimiento> = estado
            .movimientos
            .iter()
            .map(|m| m.movimiento.clone())
            .collect();

        if let Some(aj_existente) = estado
            .ajustes
            .iter()
            .find(|a| a.ajuste.id_ajuste == id_buscado)
            && let Some(orig) = estado
                .movimientos
                .iter()
                .find(|m| m.movimiento.id == aj_existente.ajuste.id_movimiento_original)
        {
            movimientos_para_dominio.push(Movimiento {
                id: aj_existente.ajuste.id_ajuste.clone(),
                id_cuenta: orig.movimiento.id_cuenta.clone(),
                tipo: orig.movimiento.tipo,
                monto: orig.movimiento.monto.clone(),
                fecha: aj_existente.fecha.clone(),
                id_categoria: orig.movimiento.id_categoria.clone(),
                nota: None,
                estado: EstadoMovimiento::Ajuste {
                    id_movimiento_original: orig.movimiento.id.clone(),
                },
            });
        }

        let ajustes_previos: Vec<Ajuste> =
            estado.ajustes.iter().map(|a| a.ajuste.clone()).collect();
        let monto_normalizado = normalizar_separador_decimal(&entrada.monto_correcto);

        let (_ajuste, mut ev_corr) = corregir_movimiento(
            String::new(),
            id_buscado,
            &monto_normalizado,
            &movimientos_para_dominio,
            &ajustes_previos,
        )
        .map_err(|errs| ErrorAplicacion::Validacion(convertir_errores(errs)))?;

        ev_corr.id_ajuste = self.ids.nuevo_id();
        let momento = self.reloj.ahora_utc();
        let fecha_ajuste = if momento.len() >= 10 {
            momento[..10].to_string()
        } else {
            self.reloj.hoy()
        };

        let evento = EventoRegistrado {
            id: self.ids.nuevo_id(),
            tipo: TIPO_MOVIMIENTO_CORREGIDO.to_string(),
            momento_registro: momento,
            dispositivo_origen: self.dispositivo.id_dispositivo(),
            datos: codec::serializar_correccion(&ev_corr),
        };
        self.guardar_evento(&evento)?;

        let orig = estado
            .movimientos
            .iter()
            .find(|m| m.movimiento.id == ev_corr.id_movimiento_original)
            .ok_or_else(|| {
                ErrorAplicacion::Interno("Movimiento original no encontrado".to_string())
            })?;

        let cat = buscar_resumen_categoria(&orig.movimiento.id_categoria, &estado.categorias);
        Ok(armar_ajuste_listado(
            &ev_corr,
            &orig.movimiento,
            cat,
            &fecha_ajuste,
        ))
    }

    /// Simula el efecto de un movimiento sobre el saldo actual de la cuenta sin persistir cambios.
    /// Permite a la interfaz advertir si un gasto deja el saldo en negativo (RF-LIB-04).
    pub fn previsualizar_movimiento(
        &self,
        entrada: DatosPrevisualizarMovimiento,
    ) -> Result<PrevisualizacionMovimiento, ErrorAplicacion> {
        let estado = self.proyectar_libro()?;

        let cuenta_ev = estado
            .cuentas
            .iter()
            .find(|c| c.id == entrada.cuenta_id.trim())
            .ok_or_else(|| {
                ErrorAplicacion::Validacion(vec![ErrorValidacion {
                    campo: Some("cuenta".to_string()),
                    mensaje: "La cuenta indicada no existe.".to_string(),
                }])
            })?;

        let tipo = codec::texto_a_tipo_movimiento(&entrada.tipo).map_err(|_| {
            ErrorAplicacion::Validacion(vec![ErrorValidacion {
                campo: Some("tipo".to_string()),
                mensaje: "El tipo de movimiento debe ser 'ingreso' o 'gasto'.".to_string(),
            }])
        })?;

        let monto_norm = normalizar_separador_decimal(&entrada.monto);
        let mut cantidad = Decimal::from_str(&monto_norm).map_err(|_| {
            ErrorAplicacion::Validacion(vec![ErrorValidacion {
                campo: Some("monto".to_string()),
                mensaje: "El monto no es un número válido".to_string(),
            }])
        })?;

        if cantidad <= Decimal::ZERO {
            return Err(ErrorAplicacion::Validacion(vec![ErrorValidacion {
                campo: Some("monto".to_string()),
                mensaje: "El monto debe ser mayor que cero".to_string(),
            }]));
        }

        let escala = cantidad.normalize().scale();
        if escala > cuenta_ev.moneda.decimales {
            return Err(ErrorAplicacion::Validacion(vec![ErrorValidacion {
                campo: Some("monto".to_string()),
                mensaje: format!(
                    "El monto tiene {} decimales, pero {} solo admite {}",
                    escala, cuenta_ev.moneda.codigo, cuenta_ev.moneda.decimales
                ),
            }]));
        }
        cantidad.rescale(cuenta_ev.moneda.decimales);

        let comp = calcular_composicion_de_cuenta(cuenta_ev, &estado)?;
        let (_, mov_hipotetico) = registrar_movimiento_con_monedas(
            "prev".to_string(),
            cuenta_ev.id.clone(),
            TipoMovimiento::Gasto,
            &cantidad.to_string(),
            &cuenta_ev.moneda.codigo,
            "2026-01-01",
            "2026-01-01",
            "gasto:alimentacion",
            None,
            &categorias_de_fabrica(),
            &estado.monedas,
        )
        .map_err(|errs| ErrorAplicacion::Validacion(convertir_errores(errs)))?;

        let monto_op = Monto::from_evento_interno(&mov_hipotetico, &cuenta_ev.moneda);

        let resultante = match tipo {
            TipoMovimiento::Gasto => saldo_resultante(&comp.saldo_actual, &monto_op)
                .map_err(|e| ErrorAplicacion::Validacion(convertir_errores(vec![e])))?,
            TipoMovimiento::Ingreso => comp
                .saldo_actual
                .sumar(&monto_op)
                .map_err(|e| ErrorAplicacion::Validacion(convertir_errores(vec![e])))?,
        };

        let cant_res = resultante.cantidad();
        let deja_negativo = matches!(tipo, TipoMovimiento::Gasto)
            && cant_res.is_sign_negative()
            && !cant_res.is_zero();

        Ok(PrevisualizacionMovimiento {
            saldo_resultante: formatear_monto(cant_res, cuenta_ev.moneda.decimales),
            deja_saldo_negativo: deja_negativo,
        })
    }

    /// Obtiene el detalle completo de una cuenta: datos generales, composición del saldo
    /// y lista de movimientos y ajustes del más reciente al más antiguo.
    pub fn detalle_cuenta(&self, cuenta_id: &str) -> Result<DetalleCuentaVista, ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        let id_limpio = cuenta_id.trim();

        let cuenta_ev = estado
            .cuentas
            .iter()
            .find(|c| c.id == id_limpio)
            .ok_or_else(|| {
                ErrorAplicacion::Validacion(vec![ErrorValidacion {
                    campo: Some("cuenta".to_string()),
                    mensaje: "La cuenta indicada no existe.".to_string(),
                }])
            })?;

        let comp = calcular_composicion_de_cuenta(cuenta_ev, &estado)?;
        let decs = cuenta_ev.moneda.decimales;

        let cuenta_vista = CuentaListada {
            id: cuenta_ev.id.clone(),
            nombre: cuenta_ev.nombre.clone(),
            tipo: codec::tipo_a_texto(&cuenta_ev.tipo).to_string(),
            moneda: cuenta_ev.moneda.codigo.clone(),
            saldo_actual: formatear_monto(comp.saldo_actual.cantidad(), decs),
        };

        let composicion_vista = ComposicionVista {
            saldo_inicial: formatear_monto(comp.saldo_inicial.cantidad(), decs),
            total_ingresos: formatear_monto(comp.total_ingresos.cantidad(), decs),
            total_gastos: formatear_monto(comp.total_gastos.cantidad(), decs),
            total_ajustes: formatear_monto(comp.total_ajustes.cantidad(), decs),
        };

        let mut items_ordenados: Vec<(String, usize, MovimientoListado)> = Vec::new();

        for mp in estado
            .movimientos
            .iter()
            .filter(|m| m.movimiento.id_cuenta == cuenta_ev.id)
        {
            let ajustes_mov: Vec<Ajuste> = estado
                .ajustes
                .iter()
                .filter(|a| a.ajuste.id_movimiento_original == mp.movimiento.id)
                .map(|a| a.ajuste.clone())
                .collect();

            let cat = buscar_resumen_categoria(&mp.movimiento.id_categoria, &estado.categorias);
            let ev_equiv = MovimientoRegistrado {
                id_movimiento: mp.movimiento.id.clone(),
                id_cuenta: mp.movimiento.id_cuenta.clone(),
                tipo: mp.movimiento.tipo,
                monto: mp.movimiento.monto.cantidad(),
                moneda: mp.movimiento.monto.moneda().clone(),
                fecha: mp.movimiento.fecha.clone(),
                id_categoria: mp.movimiento.id_categoria.clone(),
                nota: mp.movimiento.nota.clone(),
            };
            let mut vista = armar_movimiento_original_listado(&ev_equiv, cat, &ajustes_mov);
            vista.gasto_de_grupo = estado.ids_de_grupo.contains(&mp.movimiento.id);
            items_ordenados.push((mp.movimiento.fecha.clone(), mp.orden, vista));
        }

        for ap in &estado.ajustes {
            if let Some(orig) = estado
                .movimientos
                .iter()
                .find(|m| m.movimiento.id == ap.ajuste.id_movimiento_original)
                && orig.movimiento.id_cuenta == cuenta_ev.id
            {
                let cat =
                    buscar_resumen_categoria(&orig.movimiento.id_categoria, &estado.categorias);
                let ev_corr = MovimientoCorregido {
                    id_ajuste: ap.ajuste.id_ajuste.clone(),
                    id_movimiento_original: ap.ajuste.id_movimiento_original.clone(),
                    monto_correcto: ap.ajuste.monto_correcto,
                    efecto: ap.ajuste.efecto,
                    moneda: ap.ajuste.moneda.clone(),
                };
                let vista = armar_ajuste_listado(&ev_corr, &orig.movimiento, cat, &ap.fecha);
                items_ordenados.push((ap.fecha.clone(), ap.orden, vista));
            }
        }

        items_ordenados.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));

        let movimientos = items_ordenados.into_iter().map(|(_, _, m)| m).collect();

        Ok(DetalleCuentaVista {
            cuenta: cuenta_vista,
            composicion: composicion_vista,
            movimientos,
        })
    }

    /// Recorre todos los eventos del repositorio en orden determinista
    /// (momento de registro, dispositivo e identificador), garantizando
    /// idempotencia por `id` (INV-13) y reconstruyendo el estado de cuentas,
    /// categorías, movimientos y ajustes. Así, dos dispositivos con el mismo
    /// conjunto de eventos derivan los mismos saldos sin importar el orden en
    /// que recibieron los eventos.
    fn proyectar_libro(&self) -> Result<EstadoLibro, ErrorAplicacion> {
        let mut eventos = self.repositorio.listar()?;
        crate::fusion::ordenar_eventos(&mut eventos);
        let mut vistos = HashSet::new();
        let mut monedas = Moneda::catalogo();
        let mut cuentas: Vec<CuentaEnLibro> = Vec::new();
        let mut tasas = Vec::new();
        let mut moneda_base = "USD".to_string();
        let mut categorias = categorias_de_fabrica();
        let mut archivadas: HashSet<String> = HashSet::new();
        let mut limites: Vec<dominio::CambioLimite> = Vec::new();
        let mut movimientos: Vec<MovimientoProyectado> = Vec::new();
        // Posición de cada movimiento en `movimientos`, para que una corrección encuentre su
        // original sin recorrer la lista (con 50.000 movimientos, recorrerla por cada
        // corrección costaba casi un segundo por consulta; Entrega 10).
        let mut posicion_movimiento: HashMap<String, usize> = HashMap::new();
        let mut ajustes: Vec<AjusteProyectado> = Vec::new();
        let mut ids_de_grupo: HashSet<String> = HashSet::new();

        for (indice, e) in eventos.iter().enumerate() {
            if !vistos.insert(e.id.clone()) {
                continue;
            }
            match e.tipo.as_str() {
                TIPO_MONEDA_CREADA => {
                    let ev = codec::deserializar_moneda_creada(&e.datos)?;
                    if Moneda::por_codigo_en(&ev.codigo, &monedas).is_none() {
                        monedas.push(Moneda::nueva_propia(
                            &ev.codigo,
                            &ev.nombre,
                            &ev.simbolo,
                            ev.decimales,
                        ));
                    }
                }
                TIPO_CUENTA_CREADA => {
                    let fecha_creacion = if e.momento_registro.len() >= 10 {
                        e.momento_registro[..10].to_string()
                    } else {
                        "1970-01-01".to_string()
                    };
                    let cuenta = codec::deserializar(&e.datos, &monedas)?;
                    cuentas.push(CuentaEnLibro {
                        cuenta,
                        fecha_creacion,
                    });
                }
                TIPO_CATEGORIA_CREADA => {
                    let ev = codec::deserializar_categoria(&e.datos)?;
                    let id = id_categoria_canonico(&ev.id);
                    if !categorias.iter().any(|c| c.id == id) {
                        let tipo = match ev.tipo.as_str() {
                            "ingreso" => TipoMovimiento::Ingreso,
                            _ => TipoMovimiento::Gasto,
                        };
                        categorias.push(Categoria {
                            id,
                            nombre: ev.nombre,
                            tipo,
                            de_fabrica: ev.es_fabrica,
                            id_padre: ev.id_padre.map(|p| id_categoria_canonico(&p)),
                        });
                    }
                }
                TIPO_MOVIMIENTO_REGISTRADO => {
                    let ev = codec::deserializar_evento_movimiento(&e.datos, &monedas)?;
                    let monto = Monto::from_evento_interno(&ev, &ev.moneda);
                    posicion_movimiento
                        .entry(ev.id_movimiento.clone())
                        .or_insert(movimientos.len());
                    movimientos.push(MovimientoProyectado {
                        orden: indice,
                        movimiento: Movimiento {
                            id: ev.id_movimiento,
                            id_cuenta: ev.id_cuenta,
                            tipo: ev.tipo,
                            monto,
                            fecha: ev.fecha,
                            id_categoria: id_categoria_canonico(&ev.id_categoria),
                            nota: ev.nota,
                            estado: EstadoMovimiento::Vigente,
                        },
                    });
                }
                TIPO_MOVIMIENTO_CORREGIDO => {
                    let ev = codec::deserializar_correccion(&e.datos, &monedas)?;
                    let original = posicion_movimiento.get(&ev.id_movimiento_original).copied();
                    if let Some(i) = original {
                        movimientos[i].movimiento.estado = EstadoMovimiento::Corregido;
                    }
                    let fecha = if e.momento_registro.len() >= 10 {
                        e.momento_registro[..10].to_string()
                    } else if let Some(i) = original {
                        movimientos[i].movimiento.fecha.clone()
                    } else {
                        "2026-10-19".to_string()
                    };
                    ajustes.push(AjusteProyectado {
                        orden: indice,
                        fecha,
                        ajuste: Ajuste {
                            id_ajuste: ev.id_ajuste,
                            id_movimiento_original: ev.id_movimiento_original,
                            monto_correcto: ev.monto_correcto,
                            efecto: ev.efecto,
                            moneda: ev.moneda,
                        },
                    });
                }
                TIPO_GASTO_DE_GRUPO_APLICADO => {
                    let parte = codec::deserializar_gasto_de_grupo(&e.datos, &monedas)?;
                    let ev = parte.como_movimiento();
                    ids_de_grupo.insert(ev.id_movimiento.clone());
                    let monto = Monto::from_evento_interno(&ev, &ev.moneda);
                    posicion_movimiento
                        .entry(ev.id_movimiento.clone())
                        .or_insert(movimientos.len());
                    movimientos.push(MovimientoProyectado {
                        orden: indice,
                        movimiento: Movimiento {
                            id: ev.id_movimiento,
                            id_cuenta: ev.id_cuenta,
                            tipo: ev.tipo,
                            monto,
                            fecha: ev.fecha,
                            id_categoria: id_categoria_canonico(&ev.id_categoria),
                            nota: ev.nota,
                            estado: EstadoMovimiento::Vigente,
                        },
                    });
                }
                TIPO_TASA_REGISTRADA => {
                    let ev = codec::deserializar_tasa_registrada(&e.datos)?;
                    tasas.push(dominio::Tasa {
                        id: ev.id,
                        moneda_origen: ev.moneda_origen,
                        moneda_destino: ev.moneda_destino,
                        valor: ev.valor,
                        fecha: ev.fecha,
                        fuente: ev.fuente,
                    });
                }
                TIPO_TASA_ELIMINADA => {
                    let id_tasa = codec::deserializar_tasa_eliminada(&e.datos)?;
                    tasas.retain(|t| t.id != id_tasa);
                }
                crate::proyector::TIPO_LIMITE_DEFINIDO => {
                    // Un evento malformado (por ejemplo, importado) se ignora: no rompe el libro.
                    if let Ok(l) = codec::deserializar_limite_definido(&e.datos) {
                        limites.push(dominio::CambioLimite::Definido(l));
                    }
                }
                crate::proyector::TIPO_LIMITE_QUITADO => {
                    if let Ok(q) = codec::deserializar_limite_quitado(&e.datos) {
                        limites.push(dominio::CambioLimite::Quitado(q));
                    }
                }
                crate::proyector::TIPO_CATEGORIA_ARCHIVADA => {
                    let id =
                        id_categoria_canonico(&codec::deserializar_categoria_archivada(&e.datos)?);
                    archivadas.insert(id);
                }
                crate::proyector::TIPO_CATEGORIA_RENOMBRADA => {
                    let (id, nombre) = codec::deserializar_categoria_renombrada(&e.datos)?;
                    let id = id_categoria_canonico(&id);
                    if let Some(c) = categorias.iter_mut().find(|c| c.id == id) {
                        c.nombre = nombre;
                    }
                }
                crate::proyector::TIPO_CATEGORIA_ELIMINADA => {
                    let id =
                        id_categoria_canonico(&codec::deserializar_categoria_eliminada(&e.datos)?);
                    categorias.retain(|c| c.id != id || c.de_fabrica);
                }
                TIPO_MONEDA_BASE_CAMBIADA => {
                    let ev = codec::deserializar_moneda_base_cambiada(&e.datos)?;
                    moneda_base = ev;
                }
                _ => continue,
            }
        }

        Ok(EstadoLibro {
            archivadas,
            limites,
            ids_de_grupo,
            monedas,
            cuentas,
            categorias,
            movimientos,
            ajustes,
            tasas,
            moneda_base,
        })
    }
    pub fn registrar_tasa(&mut self, entrada: NuevaTasa) -> Result<TasaListada, ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        let valor_limpio = normalizar_separador_decimal(&entrada.valor);

        let valor = dominio::validar_tasa(
            &entrada.moneda_origen,
            &entrada.moneda_destino,
            &valor_limpio,
            &entrada.fecha,
            &entrada.fuente,
            &self.reloj.hoy(),
            &estado.monedas,
        )
        .map_err(|errs| ErrorAplicacion::Validacion(convertir_errores(errs)))?;

        let id = self.ids.nuevo_id();
        let ev = dominio::TasaRegistrada {
            id: id.clone(),
            moneda_origen: entrada.moneda_origen.trim().to_uppercase(),
            moneda_destino: entrada.moneda_destino.trim().to_uppercase(),
            valor,
            fecha: entrada.fecha.trim().to_string(),
            fuente: entrada.fuente.trim().to_string(),
        };

        let evento = EventoRegistrado {
            id: self.ids.nuevo_id(),
            tipo: TIPO_TASA_REGISTRADA.to_string(),
            momento_registro: self.reloj.ahora_utc(),
            dispositivo_origen: self.dispositivo.id_dispositivo(),
            datos: codec::serializar_tasa(&ev),
        };
        self.guardar_evento(&evento)?;

        let decs = estado
            .monedas
            .iter()
            .find(|m| m.codigo.eq_ignore_ascii_case(&ev.moneda_destino))
            .map(|m| m.decimales)
            .unwrap_or(2);

        Ok(TasaListada {
            id: ev.id,
            moneda_origen: ev.moneda_origen,
            moneda_destino: ev.moneda_destino,
            valor: formatear_monto(ev.valor, decs),
            fecha: ev.fecha,
            fuente: ev.fuente,
        })
    }

    /// Elimina lógicamente una tasa de cambio existente registrando el evento `TasaEliminada` (RF-CAM-02).
    pub fn eliminar_tasa(&mut self, id: &str) -> Result<(), ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        let id_limpio = id.trim();
        if !estado.tasas.iter().any(|t| t.id == id_limpio) {
            return Err(ErrorAplicacion::Validacion(vec![ErrorValidacion {
                campo: Some("tasa".to_string()),
                mensaje: format!("La tasa con id '{id_limpio}' no existe o ya fue eliminada"),
            }]));
        }

        let _ev = dominio::TasaEliminada {
            id: id_limpio.to_string(),
        };

        let evento = EventoRegistrado {
            id: self.ids.nuevo_id(),
            tipo: TIPO_TASA_ELIMINADA.to_string(),
            momento_registro: self.reloj.ahora_utc(),
            dispositivo_origen: self.dispositivo.id_dispositivo(),
            datos: codec::serializar_tasa_eliminada(id_limpio),
        };
        self.guardar_evento(&evento)?;
        Ok(())
    }

    /// Devuelve el historial de tasas de cambio activas (no eliminadas) en orden de registro.
    pub fn listar_tasas(&self) -> Result<Vec<TasaListada>, ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        Ok(estado
            .tasas
            .iter()
            .map(|t| {
                let decs = estado
                    .monedas
                    .iter()
                    .find(|m| m.codigo.eq_ignore_ascii_case(&t.moneda_destino))
                    .map(|m| m.decimales)
                    .unwrap_or(2);
                TasaListada {
                    id: t.id.clone(),
                    moneda_origen: t.moneda_origen.clone(),
                    moneda_destino: t.moneda_destino.clone(),
                    valor: formatear_monto(t.valor, decs),
                    fecha: t.fecha.clone(),
                    fuente: t.fuente.clone(),
                }
            })
            .collect())
    }

    /// Modifica la moneda base utilizada para consolidar el patrimonio (RF-CAM-03).
    pub fn cambiar_moneda_base(&mut self, nueva_base: &str) -> Result<String, ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        let base_limpia = nueva_base.trim().to_uppercase();

        if !estado
            .monedas
            .iter()
            .any(|m| m.codigo.eq_ignore_ascii_case(&base_limpia))
        {
            return Err(ErrorAplicacion::Validacion(vec![ErrorValidacion {
                campo: Some("moneda".to_string()),
                mensaje: format!("La moneda '{base_limpia}' no está en el catálogo"),
            }]));
        }

        let _ev = dominio::MonedaBaseCambiada {
            nueva_moneda_base: base_limpia.clone(),
        };

        let evento = EventoRegistrado {
            id: self.ids.nuevo_id(),
            tipo: TIPO_MONEDA_BASE_CAMBIADA.to_string(),
            momento_registro: self.reloj.ahora_utc(),
            dispositivo_origen: self.dispositivo.id_dispositivo(),
            datos: codec::serializar_moneda_base_cambiada(&base_limpia),
        };
        self.guardar_evento(&evento)?;
        Ok(base_limpia)
    }

    /// Obtiene la moneda base vigente para la consolidación de patrimonio (por defecto `"USD"`).
    pub fn obtener_moneda_base(&self) -> Result<String, ErrorAplicacion> {
        let estado = self.proyectar_libro()?;
        Ok(estado.moneda_base)
    }

    /// Consulta la posición patrimonial consolidada a una fecha dada (o la fecha del sistema).
    ///
    /// Agrupa las cuentas existentes a la fecha, calcula sus saldos, genera subtotales
    /// por moneda y, si existen tasas de cambio aplicables, consolida el total en la
    /// moneda base configurada.
    pub fn consultar_patrimonio(
        &self,
        fecha_consulta: Option<String>,
    ) -> Result<PatrimonioVista, ErrorAplicacion> {
        let fecha = match fecha_consulta {
            Some(f) => {
                let f_limpia = f.trim().to_string();
                dominio::validar_fecha(&f_limpia)
                    .map_err(|e| ErrorAplicacion::Validacion(convertir_errores(vec![e])))?;
                if f_limpia > self.reloj.hoy() {
                    return Err(ErrorAplicacion::Validacion(vec![ErrorValidacion {
                        campo: Some("fecha".to_string()),
                        mensaje: "La fecha de consulta no puede ser futura".to_string(),
                    }]));
                }
                f_limpia
            }
            None => self.reloj.hoy(),
        };

        let estado = self.proyectar_libro()?;
        let mut cuentas_vista = Vec::new();
        let mut saldos_por_cuenta = Vec::new();

        let decimales_base = estado
            .monedas
            .iter()
            .find(|m| m.codigo.eq_ignore_ascii_case(&estado.moneda_base))
            .map(|m| m.decimales)
            .unwrap_or(2);

        for cl in &estado.cuentas {
            // "una cuenta no aparece antes de su fecha de creación"
            if cl.fecha_creacion > fecha {
                continue;
            }

            // Calcular saldo de la cuenta a la fecha de consulta
            let comp = calcular_composicion_a_fecha(&cl.cuenta, &estado, &fecha)?;
            let saldo_dec = comp.saldo_actual.cantidad();
            let saldo_str = formatear_monto(saldo_dec, cl.cuenta.moneda.decimales);

            let en_moneda_base = if cl
                .cuenta
                .moneda
                .codigo
                .eq_ignore_ascii_case(&estado.moneda_base)
            {
                Some(formatear_monto(saldo_dec, decimales_base))
            } else {
                dominio::buscar_tasa_aplicable(
                    &cl.cuenta.moneda.codigo,
                    &estado.moneda_base,
                    &fecha,
                    &estado.tasas,
                )
                .map(|t| {
                    let conv = if t.es_inversa {
                        saldo_dec / t.valor
                    } else {
                        saldo_dec * t.valor
                    };
                    formatear_monto(conv, decimales_base)
                })
            };

            cuentas_vista.push(CuentaPatrimonioVista {
                id: cl.cuenta.id.clone(),
                nombre: cl.cuenta.nombre.clone(),
                moneda: cl.cuenta.moneda.codigo.clone(),
                saldo: saldo_str,
                en_moneda_base,
            });

            saldos_por_cuenta.push((
                cl.cuenta.moneda.codigo.clone(),
                cl.cuenta.moneda.decimales,
                saldo_dec,
            ));
        }

        let subtotales_vista = calcular_subtotales(&saldos_por_cuenta);
        let subtotales_dec: Vec<(String, Decimal)> = subtotales_vista
            .iter()
            .map(|s| {
                let d = Decimal::from_str(&s.total).unwrap_or(Decimal::ZERO);
                (s.moneda.clone(), d)
            })
            .collect();

        let cons = dominio::consolidar_subtotales(
            &estado.moneda_base,
            &fecha,
            &subtotales_dec,
            &estado.tasas,
            &estado.monedas,
        );

        let decimales_base = estado
            .monedas
            .iter()
            .find(|m| m.codigo.eq_ignore_ascii_case(&estado.moneda_base))
            .map(|m| m.decimales)
            .unwrap_or(2);

        let total_str = cons.total.map(|t| formatear_monto(t, decimales_base));

        let tasas_usadas: Vec<TasaUsadaVista> = cons
            .tasas_usadas
            .into_iter()
            .map(|t| {
                let decs = estado
                    .monedas
                    .iter()
                    .find(|m| m.codigo.eq_ignore_ascii_case(&t.moneda_destino))
                    .map(|m| m.decimales)
                    .unwrap_or(2);
                TasaUsadaVista {
                    origen: t.moneda_origen,
                    destino: t.moneda_destino,
                    valor: formatear_monto(t.valor, decs),
                    fecha: t.fecha,
                    fuente: t.fuente,
                    es_inversa: t.es_inversa,
                }
            })
            .collect();

        let faltantes: Vec<ParFaltanteVista> = cons
            .faltantes
            .into_iter()
            .map(|f| ParFaltanteVista {
                origen: f.moneda_origen,
                destino: f.moneda_destino,
            })
            .collect();

        Ok(PatrimonioVista {
            moneda_base: estado.moneda_base,
            fecha_consulta: fecha,
            cuentas: cuentas_vista,
            subtotales: subtotales_vista,
            total: total_str,
            tasas_usadas,
            faltantes,
        })
    }
}

/// Extensión auxiliar para obtener un [`Monto`] validado desde un evento de movimiento.
trait MontoDesdeEvento {
    fn from_evento_interno(ev: &MovimientoRegistrado, moneda: &Moneda) -> Monto;
}

impl MontoDesdeEvento for Monto {
    fn from_evento_interno(ev: &MovimientoRegistrado, moneda: &Moneda) -> Monto {
        let (cuenta_base, _) = Cuenta::crear_con_monedas(
            "tmp".to_string(),
            "Tmp",
            TipoCuenta::Efectivo,
            &moneda.codigo,
            &ev.monto.to_string(),
            &[],
            std::slice::from_ref(moneda),
        )
        .expect("monto de evento previamente validado");
        cuenta_base.saldo().clone()
    }
}

/// Calcula la composición y el saldo derivado de una cuenta usando la función pura del dominio.
/// Arma el contexto del motor de presupuestos con el libro proyectado y se lo pasa a `f`.
fn con_contexto_presupuesto<R>(
    estado: &EstadoLibro,
    f: impl FnOnce(&dominio::presupuestos::ContextoPresupuesto<'_>) -> R,
) -> R {
    let nodos: Vec<dominio::presupuestos::NodoCategoria> = estado
        .categorias
        .iter()
        .map(dominio::presupuestos::NodoCategoria::from)
        .collect();
    let historial: Vec<dominio::presupuestos::CambioLimitePresupuesto> = estado
        .limites
        .iter()
        .map(dominio::presupuestos::CambioLimitePresupuesto::from)
        .collect();
    let movs: Vec<Movimiento> = estado
        .movimientos
        .iter()
        .map(|m| m.movimiento.clone())
        .collect();
    let ajustes: Vec<Ajuste> = estado.ajustes.iter().map(|a| a.ajuste.clone()).collect();
    f(&dominio::presupuestos::ContextoPresupuesto {
        moneda_base: &estado.moneda_base,
        catalogo_monedas: &estado.monedas,
        categorias: &nodos,
        historial_limites: &historial,
        movimientos: &movs,
        ajustes: &ajustes,
        tasas: &estado.tasas,
    })
}

/// Una categoría sirve para las partes de un grupo si es de gasto, existe y no está
/// archivada (ni ella ni su padre). Devuelve el id canónico o el mensaje del rechazo.
fn validar_categoria_para_partes(
    categoria_id: &str,
    estado: &EstadoLibro,
) -> Result<String, &'static str> {
    let id = id_categoria_canonico(categoria_id.trim());
    if id.is_empty() {
        return Err("Elige una categoría para las partes de este grupo.");
    }
    let Some(cat) = estado.categorias.iter().find(|c| c.id == id) else {
        return Err("La categoría elegida no existe.");
    };
    if cat.tipo != TipoMovimiento::Gasto {
        return Err("Las partes de un grupo son gastos: elige una categoría de gasto.");
    }
    let archivada = estado.archivadas.contains(&id)
        || cat
            .id_padre
            .as_ref()
            .is_some_and(|p| estado.archivadas.contains(p));
    if archivada {
        return Err("Esa categoría está archivada. Elige otra.");
    }
    Ok(id)
}

fn calcular_composicion_de_cuenta(
    cuenta_ev: &CuentaCreada,
    estado: &EstadoLibro,
) -> Result<dominio::ComposicionSaldo, ErrorAplicacion> {
    calcular_composicion_a_fecha(cuenta_ev, estado, "9999-12-31")
}

/// Calcula la composición y el saldo de una cuenta hasta una fecha de corte dada.
fn calcular_composicion_a_fecha(
    cuenta_ev: &CuentaCreada,
    estado: &EstadoLibro,
    fecha_corte: &str,
) -> Result<dominio::ComposicionSaldo, ErrorAplicacion> {
    let (cuenta_dom, _) = Cuenta::crear_con_monedas(
        cuenta_ev.id.clone(),
        &cuenta_ev.nombre,
        cuenta_ev.tipo,
        &cuenta_ev.moneda.codigo,
        &cuenta_ev.saldo_inicial.to_string(),
        &[],
        std::slice::from_ref(&cuenta_ev.moneda),
    )
    .map_err(|e| ErrorAplicacion::Interno(format!("Cuenta corrupta en proyección: {e:?}")))?;

    let movs_cuenta: Vec<Movimiento> = estado
        .movimientos
        .iter()
        .filter(|m| {
            m.movimiento.id_cuenta == cuenta_ev.id && m.movimiento.fecha.as_str() <= fecha_corte
        })
        .map(|m| m.movimiento.clone())
        .collect();

    let ids_movs_cuenta: HashSet<&str> = movs_cuenta.iter().map(|m| m.id.as_str()).collect();

    let ajustes_cuenta: Vec<Ajuste> = estado
        .ajustes
        .iter()
        .filter(|a| {
            ids_movs_cuenta.contains(a.ajuste.id_movimiento_original.as_str())
                && a.fecha.as_str() <= fecha_corte
        })
        .map(|a| a.ajuste.clone())
        .collect();

    calcular_saldo_y_composicion(&cuenta_dom, &movs_cuenta, &ajustes_cuenta)
        .map_err(|e| ErrorAplicacion::Interno(format!("Error al calcular saldo: {e:?}")))
}

fn resolver_id_categoria(entrada: &str, categorias: &[Categoria]) -> String {
    let limpio = id_categoria_canonico(entrada.trim());
    if limpio.is_empty() {
        return String::new();
    }
    if let Some(c) = categorias.iter().find(|c| c.id == limpio) {
        return c.id.clone();
    }
    let lower = limpio.to_lowercase();
    if let Some(c) = categorias
        .iter()
        .find(|c| c.nombre.trim().to_lowercase() == lower)
    {
        return c.id.clone();
    }
    match lower.as_str() {
        "otros ingresos" | "ingreso:otros_ingresos" => "ingreso:otros".to_string(),
        "alimentacion" => "gasto:alimentacion".to_string(),
        "educacion" => "gasto:educacion".to_string(),
        _ => limpio.to_string(),
    }
}

/// Obtiene el resumen de una categoría por su identificador.
fn buscar_resumen_categoria(id_cat: &str, categorias: &[Categoria]) -> CategoriaResumen {
    if let Some(c) = categorias.iter().find(|c| c.id == id_cat) {
        CategoriaResumen {
            id: c.id.clone(),
            nombre: c.nombre.clone(),
        }
    } else {
        CategoriaResumen {
            id: id_cat.to_string(),
            nombre: id_cat.to_string(),
        }
    }
}

/// Construye la vista de un movimiento original registrado, calculando su valor vigente
/// a partir de su monto original y el efecto acumulado de sus ajustes.
fn armar_movimiento_original_listado(
    ev: &MovimientoRegistrado,
    categoria: CategoriaResumen,
    ajustes_mov: &[Ajuste],
) -> MovimientoListado {
    let decs = ev.moneda.decimales;
    let monto_str = formatear_monto(ev.monto, decs);
    let monto_con_signo = match ev.tipo {
        TipoMovimiento::Ingreso => format!("+{monto_str}"),
        TipoMovimiento::Gasto => format!("-{monto_str}"),
    };

    let suma_efectos: Decimal = ajustes_mov.iter().map(|a| a.efecto).sum();
    let vigente_dec = match ev.tipo {
        TipoMovimiento::Gasto => ev.monto - suma_efectos,
        TipoMovimiento::Ingreso => ev.monto + suma_efectos,
    };
    let monto_vigente_str = formatear_monto(vigente_dec, decs);

    let ajustes: Vec<String> = ajustes_mov.iter().map(|a| a.id_ajuste.clone()).collect();
    let estado = if ajustes.is_empty() {
        "vigente".to_string()
    } else {
        "corregido".to_string()
    };

    MovimientoListado {
        gasto_de_grupo: false,
        id: ev.id_movimiento.clone(),
        cuenta_id: ev.id_cuenta.clone(),
        tipo: codec::tipo_movimiento_a_texto(&ev.tipo).to_string(),
        monto: monto_str,
        monto_con_signo,
        monto_vigente: Some(monto_vigente_str),
        fecha: ev.fecha.clone(),
        categoria,
        nota: ev.nota.clone().unwrap_or_default(),
        estado,
        corrige_a: None,
        ajustes,
        avisos: Vec::new(),
    }
}

/// Construye la vista de un movimiento de ajuste que referencia a un movimiento original.
fn armar_ajuste_listado(
    ev: &MovimientoCorregido,
    original: &Movimiento,
    categoria: CategoriaResumen,
    fecha: &str,
) -> MovimientoListado {
    let decs = ev.moneda.decimales;
    let monto_abs = formatear_monto(ev.efecto.abs(), decs);
    let monto_con_signo = if ev.efecto.is_sign_negative() && !ev.efecto.is_zero() {
        format!("-{monto_abs}")
    } else {
        format!("+{monto_abs}")
    };

    MovimientoListado {
        gasto_de_grupo: false,
        id: ev.id_ajuste.clone(),
        cuenta_id: original.id_cuenta.clone(),
        tipo: codec::tipo_movimiento_a_texto(&original.tipo).to_string(),
        monto: monto_abs,
        monto_con_signo,
        monto_vigente: None,
        fecha: fecha.to_string(),
        categoria,
        nota: String::new(),
        estado: "ajuste".to_string(),
        corrige_a: Some(original.id.clone()),
        ajustes: Vec::new(),
        avisos: Vec::new(),
    }
}

/// Normaliza un monto escrito con coma decimal para que pueda ser parseado por `Decimal`.
fn normalizar_separador_decimal(texto: &str) -> String {
    let limpio = texto.trim();
    if limpio.contains(',') && !limpio.contains('.') {
        limpio.replace(',', ".")
    } else {
        limpio.to_string()
    }
}

/// Formatea una cantidad decimal con el número exacto de decimales definidos para su moneda.
fn formatear_monto(cantidad: Decimal, decimales: u32) -> String {
    format!("{:.prec$}", cantidad, prec = decimales as usize)
}

/// Calcula la suma exacta de saldos actuales por cada moneda presente, conservando el orden de aparición.
fn calcular_subtotales(saldos: &[(String, u32, Decimal)]) -> Vec<Subtotal> {
    let mut monedas_orden: Vec<(String, u32)> = Vec::new();
    let mut sumas: HashMap<String, Decimal> = HashMap::new();

    for (cod, decs, saldo) in saldos {
        if !sumas.contains_key(cod) {
            monedas_orden.push((cod.clone(), *decs));
        }
        let actual = sumas
            .entry(cod.clone())
            .or_insert_with(|| Decimal::new(0, 0));
        *actual += *saldo;
    }

    let mut subtotales = Vec::new();
    for (m, decimales) in monedas_orden {
        subtotales.push(Subtotal {
            moneda: m.clone(),
            total: formatear_monto(sumas[&m], decimales),
        });
    }
    subtotales
}

/// Convierte una moneda del dominio al modelo de lectura de la interfaz.
fn moneda_a_dto(m: Moneda) -> MonedaDto {
    MonedaDto {
        codigo: m.codigo,
        nombre: m.nombre,
        simbolo: m.simbolo,
        decimales: m.decimales as u8,
        de_fabrica: m.de_fabrica,
    }
}

/// Transforma la lista de errores de dominio al tipo [`ErrorValidacion`] de la capa de aplicación.
fn convertir_errores(errores: Vec<ErrorDominio>) -> Vec<ErrorValidacion> {
    errores
        .into_iter()
        .map(|e| ErrorValidacion {
            campo: Some(Campo::a_texto(&e.campo).to_string()),
            mensaje: e.mensaje,
        })
        .collect()
}
