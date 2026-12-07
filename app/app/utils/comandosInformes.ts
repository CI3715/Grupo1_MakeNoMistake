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
