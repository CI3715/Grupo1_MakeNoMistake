//! Categoría con la que entran las partes de cada grupo (Entrega 9, RF-LIB-07).
//!
//!   categoria_del_grupo      la elegida, o «gasto:otros» si no hay elección válida
//!   elegir_categoria_grupo   guarda la elección (solo categorías de gasto activas)
//!
//! La elección se guarda solo en este dispositivo, junto a la cuenta del grupo, y nunca
//! viaja al servidor (INV-16). Afecta a las partes que se apliquen después: las ya
//! aplicadas son eventos y no se reescriben (INV-04). Las partes no se clasifican solas
//! con la sugerencia de categoría. Sin red.

use std::sync::Mutex;

use aplicacion::CasosDeUso;
use infraestructura::sincronizacion::SincronizacionSqlite;
use tauri::State;

use crate::EstadoCasosDeUso;
use crate::cambio_libro::LibroActual;
use crate::cuentas::bloquear;
use crate::dto::{
    CategoriaGrupoDto, ConsultaCategoriaGrupoDto, ElegirCategoriaGrupoDto, ErrorCampo, ErroresDto,
};

fn error(campo: Option<&str>, mensaje: &str) -> ErroresDto {
    ErroresDto {
        errores: vec![ErrorCampo {
            campo: campo.map(str::to_string),
            mensaje: mensaje.to_string(),
        }],
    }
}

fn almacenamiento() -> ErroresDto {
    error(
        None,
        "No se pudo leer o guardar en el almacenamiento del dispositivo. Intenta de nuevo.",
    )
}

fn grupo_valido(grupo_id: &str) -> Result<&str, ErroresDto> {
    let grupo_id = grupo_id.trim();
    if grupo_id.is_empty() {
        return Err(error(Some("grupo_id"), "Falta el grupo."));
    }
    Ok(grupo_id)
}

/// La categoría que usarán las próximas partes del grupo. Una elección que ya no sirve
/// (la categoría se archivó, por ejemplo) se informa como la de por defecto, porque es la
/// que de verdad se usará.
pub(crate) fn categoria_en(
    casos: &Mutex<CasosDeUso>,
    sync: &SincronizacionSqlite,
    grupo_id: &str,
) -> Result<CategoriaGrupoDto, ErroresDto> {
    let grupo_id = grupo_valido(grupo_id)?;
    let elegida = sync
        .categoria_de_grupo(grupo_id)
        .map_err(|_| almacenamiento())?
        .and_then(|id| bloquear(casos).validar_categoria_de_grupo(&id).ok());
    Ok(CategoriaGrupoDto {
        grupo_id: grupo_id.to_string(),
        es_por_defecto: elegida.is_none(),
        categoria_id: elegida.unwrap_or_else(|| dominio::CATEGORIA_PARTES_DE_GRUPO.to_string()),
    })
}

pub(crate) fn elegir_en(
    casos: &Mutex<CasosDeUso>,
    sync: &SincronizacionSqlite,
    grupo_id: &str,
    categoria_id: &str,
) -> Result<CategoriaGrupoDto, ErroresDto> {
    let grupo_id = grupo_valido(grupo_id)?;
    let id = bloquear(casos)
        .validar_categoria_de_grupo(categoria_id)
        .map_err(ErroresDto::from)?;
    sync.elegir_categoria(grupo_id, &id)
        .map_err(|_| almacenamiento())?;
    Ok(CategoriaGrupoDto {
        grupo_id: grupo_id.to_string(),
        categoria_id: id,
        es_por_defecto: false,
    })
}

fn libro_sync(libro: &LibroActual) -> Result<SincronizacionSqlite, ErroresDto> {
    libro.sincronizacion().map_err(|m| error(None, &m))
}

/// Se invoca con `invoke('categoria_del_grupo', { datos: { grupo_id } })`.
#[tauri::command]
pub fn categoria_del_grupo(
    datos: ConsultaCategoriaGrupoDto,
    estado: State<'_, EstadoCasosDeUso>,
    libro: State<'_, LibroActual>,
) -> Result<CategoriaGrupoDto, ErroresDto> {
    categoria_en(&estado, &libro_sync(&libro)?, &datos.grupo_id)
}

/// Se invoca con `invoke('elegir_categoria_grupo', { datos: { grupo_id, categoria_id } })`.
#[tauri::command]
pub fn elegir_categoria_grupo(
    datos: ElegirCategoriaGrupoDto,
    estado: State<'_, EstadoCasosDeUso>,
    libro: State<'_, LibroActual>,
) -> Result<CategoriaGrupoDto, ErroresDto> {
    elegir_en(
        &estado,
        &libro_sync(&libro)?,
        &datos.grupo_id,
        &datos.categoria_id,
    )
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use aplicacion::{DispositivoFijo, GeneradorSecuencial, NuevaCategoria, RelojFijo};
    use infraestructura::db::BaseDatos;
    use infraestructura::repositorios::RepositorioEventosSqlite;
    use std::path::PathBuf;
    use std::sync::Arc;

    struct Libro {
        casos: Mutex<CasosDeUso>,
        sync: SincronizacionSqlite,
        ruta: PathBuf,
        _base: BaseDatos,
    }

    impl Drop for Libro {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.ruta);
        }
    }

    fn libro(nombre: &str) -> Libro {
        let ruta = std::env::temp_dir().join(format!(
            "cc_categoria_grupo_{}_{nombre}.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&ruta);
        let base = BaseDatos::persistente(&ruta).unwrap();
        let conn = base.conexion();
        let casos = CasosDeUso::nuevo(
            Box::new(RepositorioEventosSqlite::with_conn(Arc::clone(&conn))),
            Box::new(RelojFijo::nuevo("2026-11-20T12:00:00Z")),
            Box::new(GeneradorSecuencial::nuevo()),
            Box::new(DispositivoFijo::nuevo("disp-1")),
        );
        Libro {
            casos: Mutex::new(casos),
            sync: SincronizacionSqlite::nuevo(conn).unwrap(),
            ruta,
            _base: base,
        }
    }

    fn bien<T>(r: Result<T, ErroresDto>) -> T {
        match r {
            Ok(v) => v,
            Err(e) => panic!(
                "se esperaba Ok: {:?}",
                e.errores.iter().map(|x| &x.mensaje).collect::<Vec<_>>()
            ),
        }
    }

    fn campo(r: Result<CategoriaGrupoDto, ErroresDto>) -> Option<String> {
        match r {
            Ok(_) => panic!("se esperaba un error"),
            Err(e) => e.errores[0].campo.clone(),
        }
    }

    #[test]
    fn sin_eleccion_es_otros_gastos_y_al_elegir_se_recuerda() {
        let l = libro("eleccion");
        let antes = bien(categoria_en(&l.casos, &l.sync, "g1"));
        assert_eq!(
            antes,
            CategoriaGrupoDto {
                grupo_id: "g1".into(),
                categoria_id: "gasto:otros".into(),
                es_por_defecto: true,
            }
        );
        bien(elegir_en(&l.casos, &l.sync, "g1", "gasto:transporte"));
        let despues = bien(categoria_en(&l.casos, &l.sync, "g1"));
        assert_eq!(despues.categoria_id, "gasto:transporte");
        assert!(!despues.es_por_defecto);
        // Cada grupo tiene la suya.
        assert!(bien(categoria_en(&l.casos, &l.sync, "g2")).es_por_defecto);
    }

    #[test]
    fn rechaza_categorias_de_ingreso_archivadas_o_inexistentes_en_categoria_id() {
        let l = libro("rechazos");
        let sub = bloquear(&l.casos)
            .crear_categoria(NuevaCategoria {
                nombre: "Taxis".into(),
                tipo: "gasto".into(),
                id_padre: Some("gasto:transporte".into()),
            })
            .unwrap()
            .id;
        bloquear(&l.casos).archivar_categoria(&sub).unwrap();
        for mala in ["ingreso:salario", sub.as_str(), "no-existe", ""] {
            assert_eq!(
                campo(elegir_en(&l.casos, &l.sync, "g1", mala)),
                Some("categoria_id".to_string()),
                "{mala}"
            );
        }
        assert_eq!(
            campo(elegir_en(&l.casos, &l.sync, " ", "gasto:salud")),
            Some("grupo_id".to_string())
        );
        // Nada quedó guardado.
        assert!(bien(categoria_en(&l.casos, &l.sync, "g1")).es_por_defecto);
    }

    #[test]
    fn una_eleccion_que_se_archivo_despues_vuelve_a_otros_gastos() {
        let l = libro("archivada_despues");
        let sub = bloquear(&l.casos)
            .crear_categoria(NuevaCategoria {
                nombre: "Hoteles".into(),
                tipo: "gasto".into(),
                id_padre: Some("gasto:entretenimiento".into()),
            })
            .unwrap()
            .id;
        bien(elegir_en(&l.casos, &l.sync, "g1", &sub));
        bloquear(&l.casos).archivar_categoria(&sub).unwrap();
        let ahora = bien(categoria_en(&l.casos, &l.sync, "g1"));
        assert_eq!(ahora.categoria_id, "gasto:otros");
        assert!(ahora.es_por_defecto);
    }
}
