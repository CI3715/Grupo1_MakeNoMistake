import { invoke } from '@tauri-apps/api/core';
import { SIMULAR_PRESUPUESTOS, type TasaFaltanteDto } from './comandosPresupuestos';

/*
 * Comandos de los informes de la Entrega 10. Se reexportan desde `tauriCommands.ts`, que sigue
 * siendo la puerta única hacia Rust.
 *
 *  REAL (John · `src/informes.rs`, registrado en `lib.rs`):
 *   - `evolucion_mensual` { datos: { hasta_mes?, meses?, cuenta_id? } } → EvolucionMensualDto
 *        Sin `hasta_mes`, el mes en curso; sin `meses`, 12; sin cuenta, todas.
 *        Errores con campo `hasta_mes`, `meses` o `cuenta_id`.
 *
 *  PENDIENTE (Alejandro · aún no existe en `src-tauri/src/`):
 *   - `evolucion_patrimonio` { datos: { fecha?, meses?, cuenta_id? } } → EvolucionPatrimonioDto
 *        Contrato propuesto por Katherine; ver `EvolucionPatrimonioDto` más abajo. Mientras no
 *        exista, `evolucionPatrimonioCommand` responde `{ disponible: false }` y las pantallas
 *        lo avisan; con `NEXT_PUBLIC_SIMULAR_PRESUPUESTOS=1` responde datos fijos.
 *
 * La interfaz no suma ni resta: los montos llegan como texto ya formateado (INV-02, INV-03).
 * Con `NEXT_PUBLIC_SIMULAR_PRESUPUESTOS=1` (solo desarrollo) responde una evolución fija.
 */

/** Ingresos, gastos y neto de un mes en moneda base. `null` si falta una tasa (ver `faltantes`). */
export interface MesEvolucionDto {
  /** «AAAA-MM». */
  mes: string;
  ingresos: string | null;
  gastos: string | null;
  neto: string | null;
  faltantes: TasaFaltanteDto[];
}

export interface EvolucionMensualDto {
  desde_mes: string;
  hasta_mes: string;
  moneda_base: string;
  cuenta_id: string | null;
  /** Del mes más antiguo al más reciente. */
  meses: MesEvolucionDto[];
  /** Totales del período; `null` si falta alguna tasa en algún mes. */
  total_ingresos: string | null;
  total_gastos: string | null;
  total_neto: string | null;
}

export interface ConsultaEvolucionPayload {
  hasta_mes?: string | null;
  meses?: number | null;
  cuenta_id?: string | null;
}

export async function evolucionMensualCommand(
  datos: ConsultaEvolucionPayload = {}
): Promise<EvolucionMensualDto> {
  if (SIMULAR_PRESUPUESTOS) return await evolucionSimulada(datos);
  return await invoke<EvolucionMensualDto>('evolucion_mensual', {
    datos: {
      hasta_mes: datos.hasta_mes ?? null,
      meses: datos.meses ?? null,
      cuenta_id: datos.cuenta_id ?? null,
    },
  });
}

/** SIMULACIÓN para maquetar sin Tauri: montos fijos en texto, sin aritmética de dinero. */
async function evolucionSimulada(datos: ConsultaEvolucionPayload): Promise<EvolucionMensualDto> {
  await new Promise((r) => setTimeout(r, 120));
  const hasta = datos.hasta_mes ?? '2026-11';
  const [anio, mes] = hasta.split('-').map(Number);
  const meses: MesEvolucionDto[] = [];
  const filas: [string, string, string][] = [
    ['1200.00', '950.40', '249.60'],
    ['1200.00', '1310.75', '-110.75'],
    ['1450.00', '980.00', '470.00'],
  ];
  for (let i = 11; i >= 0; i--) {
    const d = new Date(anio, mes - 1 - i, 1);
    const clave = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}`;
    const [ingresos, gastos, neto] = filas[i % filas.length];
    meses.push(
      i === 4
        ? {
            mes: clave,
            ingresos,
            gastos: null,
            neto: null,
            faltantes: [{ origen: 'EUR', destino: 'USD', fecha: `${clave}-10` }],
          }
        : { mes: clave, ingresos, gastos, neto, faltantes: [] }
    );
  }
  return {
    desde_mes: meses[0].mes,
    hasta_mes: hasta,
    moneda_base: 'USD',
    cuenta_id: datos.cuenta_id ?? null,
    meses,
    total_ingresos: '15400.00',
    total_gastos: null,
    total_neto: null,
  };
}

/* ------------------------------------------------------------------------------------------ */
/*  Evolución del patrimonio (RF-INF-01) — CONTRATO PROPUESTO, comando pendiente (Alejandro)  */
/* ------------------------------------------------------------------------------------------ */

/**
 * Patrimonio total al cierre de un mes, en moneda base: los saldos y las tasas de ESE día, como
 * en `consultar_patrimonio` (Entrega 4). `total` es `null` si falta una tasa; entonces `faltantes`
 * dice cuál (con la fecha de cierre para la que se buscó) y la gráfica no dibuja ese punto.
 */
export interface CierreMesPatrimonioDto {
  /** «AAAA-MM». */
  mes: string;
  /** «AAAA-MM-DD»: último día del mes, o la fecha de consulta si el mes es el último de la serie. */
  fecha_cierre: string;
  total: string | null;
  faltantes: TasaFaltanteDto[];
}

/**
 * Composición del patrimonio de una moneda, ya llevada a moneda base por el núcleo (la interfaz no
 * puede sumar subtotales para esto). Es el desglose por moneda de la barra de composición.
 */
export interface ComposicionMonedaDto {
  moneda: string;
  /** Saldo en la moneda original, con sus decimales (p. ej. «3000.00»). */
  saldo: string;
  /** Equivalente en moneda base; `null` si falta una tasa (ver `faltantes`). */
  en_moneda_base: string | null;
  faltantes: TasaFaltanteDto[];
}

export interface EvolucionPatrimonioDto {
  moneda_base: string;
  /** «AAAA-MM-DD» a la que se calculó `por_moneda` y en la que termina la serie. */
  fecha_consulta: string;
  cuenta_id: string | null;
  /** Del cierre más antiguo al más reciente; `meses` cierres terminando en el mes de `fecha_consulta`. */
  meses: CierreMesPatrimonioDto[];
  /** Una fila por moneda con saldo a `fecha_consulta`. */
  por_moneda: ComposicionMonedaDto[];
}

export interface ConsultaEvolucionPatrimonioPayload {
  /** «AAAA-MM-DD»; vacío o ausente = hoy. */
  fecha?: string | null;
  /** Cuántos cierres de mes; sin valor, 12. */
  meses?: number | null;
  /** Una sola cuenta; sin valor, todas. */
  cuenta_id?: string | null;
}

/** Resultado del adaptador: el comando real puede no estar publicado todavía. */
export type ResultadoEvolucionPatrimonio =
  | { disponible: true; datos: EvolucionPatrimonioDto }
  | { disponible: false };

/** Tauri rechaza un comando que no está registrado con un texto «Command … not found». */
function esComandoInexistente(err: unknown): boolean {
  const texto = typeof err === 'string' ? err : err instanceof Error ? err.message : '';
  return /not found/i.test(texto);
}

/**
 * Pide la evolución del patrimonio al comando `evolucion_patrimonio`. Si el núcleo todavía no lo
 * publica, devuelve `{ disponible: false }` en lugar de un error, para que la pantalla muestre un
 * aviso claro y el resto del informe siga funcionando. Cualquier otro error se propaga tal cual.
 */
export async function evolucionPatrimonioCommand(
  datos: ConsultaEvolucionPatrimonioPayload = {}
): Promise<ResultadoEvolucionPatrimonio> {
  if (SIMULAR_PRESUPUESTOS) return { disponible: true, datos: await evolucionPatrimonioSimulada(datos) };
  try {
    const respuesta = await invoke<EvolucionPatrimonioDto>('evolucion_patrimonio', {
      datos: {
        fecha: datos.fecha ?? '',
        meses: datos.meses ?? null,
        cuenta_id: datos.cuenta_id ?? null,
      },
    });
    return { disponible: true, datos: respuesta };
  } catch (err) {
    if (esComandoInexistente(err)) return { disponible: false };
    throw err;
  }
}

/** SIMULACIÓN para maquetar sin Tauri: montos fijos en texto, sin aritmética de dinero. */
async function evolucionPatrimonioSimulada(
  datos: ConsultaEvolucionPatrimonioPayload
): Promise<EvolucionPatrimonioDto> {
  await new Promise((r) => setTimeout(r, 120));
  const fecha = datos.fecha && datos.fecha !== '' ? datos.fecha : '2026-11-30';
  const [anio, mes] = fecha.split('-').map(Number);
  const totales = [
    '8200.00', '8450.50', '8390.25', '8710.00', '9015.75', '9120.00',
    '9380.40', '9295.10', '9610.00', '9875.30', '10120.00', '10340.60',
  ];
  const meses: CierreMesPatrimonioDto[] = [];
  for (let i = 11; i >= 0; i--) {
    const d = new Date(anio, mes - 1 - i, 1);
    const clave = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}`;
    const ultimo = new Date(d.getFullYear(), d.getMonth() + 1, 0).getDate();
    const fechaCierre = i === 0 ? fecha : `${clave}-${String(ultimo).padStart(2, '0')}`;
    meses.push(
      i === 4
        ? {
            mes: clave,
            fecha_cierre: fechaCierre,
            total: null,
            faltantes: [{ origen: 'EUR', destino: 'USD', fecha: fechaCierre }],
          }
        : { mes: clave, fecha_cierre: fechaCierre, total: totales[11 - i], faltantes: [] }
    );
  }
  return {
    moneda_base: 'USD',
    fecha_consulta: fecha,
    cuenta_id: datos.cuenta_id ?? null,
    meses,
    por_moneda: [
      { moneda: 'USD', saldo: '7000.60', en_moneda_base: '7000.60', faltantes: [] },
      { moneda: 'EUR', saldo: '3000.00', en_moneda_base: '3270.00', faltantes: [] },
      {
        moneda: 'COP',
        saldo: '5000000.00',
        en_moneda_base: null,
        faltantes: [{ origen: 'COP', destino: 'USD', fecha }],
      },
    ],
  };
}
