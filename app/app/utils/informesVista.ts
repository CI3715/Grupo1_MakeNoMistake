import type { BarraGrafica, GrupoMensual, PuntoLinea } from '../components/graficas/tipos';
import type {
  CierreMesPatrimonioDto,
  ComposicionMonedaDto,
  MesEvolucionDto,
} from './comandosInformes';
import type { FilaCategoriaGastoDto, FilaSubcategoriaDto } from './comandosPresupuestos';
import { formatearFechaDDMMYYYY, formatearMontoTexto } from './formato';
import { ETIQUETA_ESTADO, nombreDelMes } from './presupuestosVista';
import type { PatrimonioDto } from './tauriCommands';

/*
 * Adaptadores de los DTO del núcleo a los datos de las gráficas (Entrega 10). Solo reorganizan y
 * redactan textos: no suman, restan ni redondean montos (RES-06, RNF-08, INV-02, INV-03). Cada
 * monto pasa tal como llegó del núcleo; las gráficas lo muestran con `formatearMontoTexto`.
 */

/** Máximo de meses que el núcleo acepta en una evolución (`MESES_MAXIMOS_EVOLUCION`). */
export const MESES_MAXIMOS_INFORME = 60;

/** «2026-11» y 3 → «2026-08». Aritmética de calendario, no de dinero. */
export function mesesAtras(mes: string, n: number): string {
  const m = /^(\d{4})-(\d{2})$/.exec(mes);
  if (!m) return mes;
  const indice = Number(m[1]) * 12 + (Number(m[2]) - 1) - n;
  return `${Math.floor(indice / 12)}-${String((indice % 12) + 1).padStart(2, '0')}`;
}

/** Cuántos meses hay de `desde` a `hasta`, ambos incluidos («2026-01» a «2026-12» → 12). */
export function cantidadDeMeses(desde: string, hasta: string): number {
  const a = /^(\d{4})-(\d{2})$/.exec(desde);
  const b = /^(\d{4})-(\d{2})$/.exec(hasta);
  if (!a || !b) return 0;
  return (Number(b[1]) - Number(a[1])) * 12 + (Number(b[2]) - Number(a[2])) + 1;
}

/**
 * Deja un rango de meses siempre válido (de 1 a `MESES_MAXIMOS_INFORME`) tras cambiar uno de sus
 * extremos: el otro se mueve lo mínimo necesario para que `desde` no pase de `hasta` ni el rango
 * supere el máximo del núcleo.
 */
export function ajustarRangoDeMeses(
  desde: string,
  hasta: string,
  cambio: 'desde' | 'hasta'
): { desde: string; hasta: string } {
  if (cantidadDeMeses(desde, hasta) < 1) {
    return cambio === 'desde' ? { desde, hasta: desde } : { desde: hasta, hasta };
  }
  if (cantidadDeMeses(desde, hasta) > MESES_MAXIMOS_INFORME) {
    return cambio === 'desde'
      ? { desde, hasta: mesesAtras(desde, -(MESES_MAXIMOS_INFORME - 1)) }
      : { desde: mesesAtras(hasta, MESES_MAXIMOS_INFORME - 1), hasta };
  }
  return { desde, hasta };
}

/** «2026-11» → «nov.» para el pie de una columna estrecha. */
export function etiquetaCortaMes(mes: string): string {
  const m = /^(\p{L}+) de \d{4}$/u.exec(nombreDelMes(mes));
  return m ? `${m[1].slice(0, 3)}.` : mes;
}

/** Aviso de una tasa que no se encontró «con fecha igual o anterior» (patrimonio, Entrega 4). */
export function textoTasaPatrimonio(f: { origen: string; destino: string; fecha: string }): string {
  return `Falta una tasa de ${f.origen} a ${f.destino} con fecha igual o anterior al ${formatearFechaDDMMYYYY(f.fecha)}.`;
}

/** Evolución mensual → una columna por mes. */
export function gruposDeEvolucion(meses: MesEvolucionDto[]): GrupoMensual[] {
  return meses.map((m) => ({
    id: m.mes,
    etiqueta: etiquetaCortaMes(m.mes),
    etiquetaLarga: nombreDelMes(m.mes),
    ingresos: m.ingresos,
    gastos: m.gastos,
    neto: m.neto,
    faltantes: m.faltantes,
  }));
}

/** El estado del presupuesto (lo decide el núcleo) → color de la barra. */
function tonoDeEstado(estado: FilaCategoriaGastoDto['estado']): BarraGrafica['tono'] {
  if (estado === 'excedido') return 'excedido';
  if (estado === 'cerca_del_limite') return 'cerca';
  return 'normal';
}

function nombreConArchivada(nombre: string, archivada: boolean): string {
  return archivada ? `${nombre} (archivada)` : nombre;
}

/** Gasto por categoría → una barra por categoría, con su límite cuando tiene presupuesto. */
export function barrasDeCategorias(categorias: FilaCategoriaGastoDto[]): BarraGrafica[] {
  return categorias.map((c) => ({
    id: c.id_categoria,
    etiqueta: nombreConArchivada(c.nombre, c.archivada),
    valor: c.gastado,
    limite: c.limite,
    tono: tonoDeEstado(c.estado),
    detalle:
      c.estado !== null && c.porcentaje !== null
        ? `${c.porcentaje}% del límite · ${ETIQUETA_ESTADO[c.estado]}`
        : undefined,
    faltantes: c.faltantes,
  }));
}

/** Desglose de una categoría → una barra por subcategoría. */
export function barrasDeSubcategorias(subcategorias: FilaSubcategoriaDto[]): BarraGrafica[] {
  return subcategorias.map((s) => ({
    id: s.id_categoria,
    etiqueta: nombreConArchivada(s.nombre, s.archivada),
    valor: s.gastado,
    faltantes: s.faltantes,
  }));
}

/** Patrimonio actual → una barra por cuenta, en moneda base (`en_moneda_base` del núcleo). */
export function barrasDeCuentas(patrimonio: PatrimonioDto): BarraGrafica[] {
  return patrimonio.cuentas.map((c) => ({
    id: c.id,
    etiqueta: `${c.nombre} · ${c.moneda}`,
    valor: c.en_moneda_base,
    detalle:
      c.moneda !== patrimonio.moneda_base ? `Saldo ${formatearMontoTexto(c.saldo, c.moneda)}` : undefined,
    avisos:
      c.en_moneda_base === null
        ? [
            textoTasaPatrimonio({
              origen: c.moneda,
              destino: patrimonio.moneda_base,
              fecha: patrimonio.fecha_consulta,
            }),
          ]
        : undefined,
  }));
}

/** Composición por moneda (calculada por el núcleo) → una barra por moneda, en moneda base. */
export function barrasDeMonedas(porMoneda: ComposicionMonedaDto[]): BarraGrafica[] {
  return porMoneda.map((m) => ({
    id: m.moneda,
    etiqueta: m.moneda,
    valor: m.en_moneda_base,
    detalle: `Saldo ${formatearMontoTexto(m.saldo, m.moneda)}`,
    avisos: m.faltantes.length > 0 ? m.faltantes.map(textoTasaPatrimonio) : undefined,
  }));
}

/** Cierres de mes del patrimonio → puntos de la línea (un `null` queda como hueco). */
export function puntosDeEvolucionPatrimonio(meses: CierreMesPatrimonioDto[]): PuntoLinea[] {
  return meses.map((m) => ({
    id: m.mes,
    etiqueta: etiquetaCortaMes(m.mes),
    etiquetaLarga: nombreDelMes(m.mes),
    valor: m.total,
    faltantes: [],
    avisos: m.faltantes.map(textoTasaPatrimonio),
  }));
}
