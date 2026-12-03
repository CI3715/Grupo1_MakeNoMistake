//! Rendimiento de la sugerencia completa (Entrega 9, RF-INF-06).
//!
//! Mide el caso de uso real con 50.000 gastos con nota. Los adaptadores mantienen
//! las proyecciones, así que la sugerencia no vuelve a leer el libro de eventos:
//! recibe solo las categorías y los gastos con nota. La interfaz espera la
//! respuesta en menos de 200 ms.

use std::time::{Duration, Instant};

use aplicacion::{
    CasosDeUso, CategoriaProyectada, CuentaProyectada, DispositivoFijo, ErrorRepositorio,
    EventoRegistrado, GastoParaSugerencia, GeneradorSecuencial, MonedaProyectada,
    MovimientoProyectado, RelojFijo, RepositorioEventos, ResultadoGuardado, TasaProyectada,
};

const AHORA: &str = "2026-11-26T10:00:00Z";

/// Repositorio de solo lectura con las proyecciones ya armadas.
struct RepositorioFijo {
    gastos: Vec<GastoParaSugerencia>,
}

impl RepositorioEventos for RepositorioFijo {
    fn guardar(
        &mut self,
        _evento: &EventoRegistrado,
    ) -> Result<ResultadoGuardado, ErrorRepositorio> {
        unimplemented!("la prueba solo lee")
    }

    fn guardar_lote(&mut self, _eventos: &[EventoRegistrado]) -> Result<(), ErrorRepositorio> {
        unimplemented!("la prueba solo lee")
    }

    fn listar(&self) -> Result<Vec<EventoRegistrado>, ErrorRepositorio> {
        unimplemented!("la prueba solo lee")
    }

    fn listar_cuentas(&self) -> Result<Vec<CuentaProyectada>, ErrorRepositorio> {
        unimplemented!("la prueba solo lee")
    }

    fn listar_categorias(&self) -> Result<Vec<CategoriaProyectada>, ErrorRepositorio> {
        Ok(Vec::new())
    }

    fn listar_movimientos(&self) -> Result<Vec<MovimientoProyectado>, ErrorRepositorio> {
        unimplemented!("la prueba solo lee")
    }

    fn gastos_con_nota(&self) -> Result<Vec<GastoParaSugerencia>, ErrorRepositorio> {
        Ok(self.gastos.clone())
    }

    fn listar_monedas_propias(&self) -> Result<Vec<MonedaProyectada>, ErrorRepositorio> {
        unimplemented!("la prueba solo lee")
    }

    fn listar_tasas(&self) -> Result<Vec<TasaProyectada>, ErrorRepositorio> {
        unimplemented!("la prueba solo lee")
    }

    fn moneda_base(&self) -> Result<Option<String>, ErrorRepositorio> {
        unimplemented!("la prueba solo lee")
    }

    fn reconstruir(&mut self) -> Result<(), ErrorRepositorio> {
        unimplemented!("la prueba solo lee")
    }
}

fn libro_de_cincuenta_mil_gastos() -> CasosDeUso {
    let gastos = (0..50_000)
        .map(|indice| GastoParaSugerencia {
            categoria_id: "gasto:alimentacion".to_string(),
            nota: format!("compra de mercado numero {indice}"),
        })
        .collect();

    CasosDeUso::nuevo(
        Box::new(RepositorioFijo { gastos }),
        Box::new(RelojFijo::nuevo(AHORA)),
        Box::new(GeneradorSecuencial::nuevo()),
        Box::new(DispositivoFijo::nuevo("laptop-ana")),
    )
}

#[test]
fn el_comando_responde_en_menos_de_doscientos_milisegundos_con_cincuenta_mil_gastos() {
    let mut app = libro_de_cincuenta_mil_gastos();

    let inicio = Instant::now();
    let sugerencia = app
        .sugerir_categoria("mercado")
        .unwrap()
        .expect("debe encontrar el historial");
    let duracion = inicio.elapsed();

    assert_eq!(sugerencia.categoria_id, "gasto:alimentacion");
    assert_eq!(sugerencia.origen, "historial_palabras");
    assert!(
        duracion < Duration::from_millis(200),
        "el comando tardó {duracion:?} con 50.000 gastos"
    );
}
