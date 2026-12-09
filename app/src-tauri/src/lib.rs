#[cfg(test)]
mod autonomia;
mod cambio_libro;
mod categoria_grupo;
mod cuentas;
mod dto;
mod dto_sincronizacion;
mod dto_social;
mod informes;
mod libros;
mod movimientos;
mod ping;
mod previsualizacion;
mod respaldo;
mod sesion;
mod sincronizacion;
mod sincronizacion_cliente;
mod sincronizacion_destino;
mod sincronizacion_libro;
mod social;
mod social_cliente;
mod social_envio;
mod social_fijo;
mod social_real;
mod tasas;

use std::sync::{Arc, Mutex};

use aplicacion::CasosDeUso;
use infraestructura::db::BaseDatos;
use infraestructura::dispositivo::DispositivoOrigenSqlite;
use infraestructura::id_gen::GeneradorUuid;
use infraestructura::reloj::RelojSistema;
use infraestructura::repositorios::RepositorioEventosSqlite;
use tauri::Manager;

/// Estado compartido de Tauri. El `Arc<Mutex<>>` vive solo aquí (crate `app`),
/// como indica la Guía: dominio y aplicación no lo conocen.
pub type EstadoCasosDeUso = Arc<Mutex<CasosDeUso>>;

/// Arma los casos de uso para las pruebas de los comandos: repositorio en
/// memoria (no toca el disco) y un dispositivo fijo, sin base de datos.
#[cfg(test)]
fn crear_casos_de_uso() -> CasosDeUso {
    use aplicacion::{DispositivoOrigen, RepositorioEnMemoria};

    struct DispositivoDePrueba;

    impl DispositivoOrigen for DispositivoDePrueba {
        fn id_dispositivo(&self) -> String {
            "dispositivo-de-prueba".to_string()
        }
    }

    CasosDeUso::nuevo(
        Box::new(RepositorioEnMemoria::nuevo()),
        Box::new(RelojSistema::nuevo()),
        Box::new(GeneradorUuid::nuevo()),
        Box::new(DispositivoDePrueba),
    )
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            ping::ping_servidor,
            sesion::registrar_usuario,
            sesion::iniciar_sesion,
            sesion::obtener_perfil,
            sesion::cerrar_sesion,
            sesion::estado_sesion,
            social::buscar_usuario,
            social::invitar_amigo,
            social::responder_amistad,
            social::listar_amistades,
            social::eliminar_amistad,
            social::crear_grupo,
            social::listar_grupos,
            social::invitar_al_grupo,
            social::responder_invitacion_grupo,
            social::registrar_gasto_grupo,
            social::ver_grupo,
            social::previsualizar_division,
            sincronizacion::sincronizar,
            sincronizacion::estado_sincronizacion,
            sincronizacion::registrar_gasto_grupo_con_cola,
            sincronizacion::cuentas_para_grupo,
            sincronizacion::elegir_cuenta_grupo,
            sincronizacion::listar_partes_pendientes,
            sincronizacion::reiniciar_cursor,
            cuentas::listar_monedas,
            cuentas::listar_cuentas,
            cuentas::crear_cuenta,
            movimientos::registrar_movimiento,
            movimientos::corregir_movimiento,
            movimientos::previsualizar_movimiento,
            movimientos::sugerir_categoria,
            movimientos::listar_categorias,
            movimientos::listar_arbol_categorias,
            movimientos::crear_categoria,
            movimientos::renombrar_categoria,
            movimientos::archivar_categoria,
            movimientos::eliminar_categoria,
            movimientos::definir_limite,
            movimientos::quitar_limite,
            movimientos::listar_limites,
            informes::avance_presupuestos_del_mes,
            informes::gasto_por_categoria,
            informes::evolucion_mensual,
            informes::evolucion_patrimonio,
            categoria_grupo::categoria_del_grupo,
            categoria_grupo::elegir_categoria_grupo,
            movimientos::detalle_cuenta,
            tasas::registrar_tasa,
            tasas::eliminar_tasa,
            tasas::listar_tasas,
            tasas::cambiar_moneda_base,
            tasas::crear_moneda,
            tasas::consultar_patrimonio,
            respaldo::exportar_copia,
            respaldo::importar_copia,
            respaldo::importar_copia_bytes,
            sincronizacion_destino::estado_sincronizacion_libro,
            sincronizacion_destino::configurar_destino_sincronizacion,
            sincronizacion_destino::actualizar_credenciales_destino,
            sincronizacion_destino::quitar_destino_sincronizacion,
            sincronizacion_destino::sincronizar_libro
        ])
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            // Base de datos local persistente (SQLite embebido).
            // El archivo vive en el directorio de datos de la aplicación y
            // sobrevive al cierre y reapertura.
            let carpeta = app.path().app_data_dir()?;
            std::fs::create_dir_all(&carpeta)?;
            let ruta = carpeta.join("cuentas_claras.db");
            let base_datos = BaseDatos::persistente(&ruta)?;
            log::info!("Base de datos local lista en {}", ruta.display());

            // Cablea los casos de uso con sus adaptadores reales sobre la misma
            // conexión: repositorio de eventos y proyección, reloj, identificadores
            // y el identificador persistente de este dispositivo.
            let conexion = base_datos.conexion();
            let repositorio = RepositorioEventosSqlite::with_conn(Arc::clone(&conexion));

            // `BaseDatos::persistente` ya reconstruyó las proyecciones desde el
            // libro de eventos; no hace falta repetirlo aquí.

            let dispositivo = DispositivoOrigenSqlite::nuevo(Arc::clone(&conexion))?;
            let casos = CasosDeUso::nuevo(
                Box::new(repositorio),
                Box::new(RelojSistema::nuevo()),
                Box::new(GeneradorUuid::nuevo()),
                Box::new(dispositivo),
            );

            let estado: EstadoCasosDeUso = Arc::new(Mutex::new(casos));
            app.manage(estado);
            app.manage(cambio_libro::LibroActual::nuevo(ruta, base_datos));
            cambio_libro::alinear_con_sesion(app.handle())?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
