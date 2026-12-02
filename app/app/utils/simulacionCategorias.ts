/**
 * SIMULACIÓN para desarrollo (Entrega 9). Solo se usa con `NEXT_PUBLIC_SIMULAR_CATEGORIAS=1`.
 *
 * Reemplaza a los comandos de Rust de categorías, sugerencia y avisos mientras se integran
 * (Cristina T2, Alejandro T3, Angel T3), para poder construir y probar la interfaz. Vive en
 * memoria: no escribe en el libro, no hace red y se reinicia al recargar la aplicación.
 * Sus reglas imitan las de la especificación (secciones 2.1, 2.2 y 2.4) y NO son las del
 * núcleo: la interfaz de verdad nunca las usa.
 *
 * Importa de otros módulos solo TIPOS (se borran al compilar): no hay ciclo en ejecución.
 */

import type {
  AvisoPresupuestoDto,
  CategoriaNodoDto,
  NuevaSubcategoriaPayload,
  SugerenciaCategoriaDto,
} from './comandosCategorias';
import type { CategoriaDto, MovimientoDto, NuevoMovimientoPayload } from './tauriCommands';

const ESPERA_MS = 120;
const LIMITE_ALIMENTACION = 60000;
const UMBRAL_ALIMENTACION = 80;

const espera = () => new Promise<void>((r) => setTimeout(r, ESPERA_MS));

function rechazo(campo: string | null, mensaje: string, codigo?: string): never {
  throw { errores: [{ campo, mensaje, codigo: codigo ?? null }] };
}

/** Minúsculas, sin acentos ni signos, espacios simples (sección 2.4, paso 1). */
function normalizar(texto: string): string {
  return texto
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9\s]/g, ' ')
    .replace(/\s+/g, ' ')
    .trim();
}

// ---------- Estado en memoria ----------

const DE_FABRICA: [string, string, string][] = [
  ['gasto:alimentacion', 'Alimentación', 'gasto'],
  ['gasto:transporte', 'Transporte', 'gasto'],
  ['gasto:servicios', 'Servicios', 'gasto'],
  ['gasto:salud', 'Salud', 'gasto'],
  ['gasto:educacion', 'Educación', 'gasto'],
  ['gasto:entretenimiento', 'Entretenimiento', 'gasto'],
  ['gasto:otros', 'Otros gastos', 'gasto'],
  ['ingreso:salario', 'Salario', 'ingreso'],
  ['ingreso:ventas', 'Ventas', 'ingreso'],
  ['ingreso:regalos', 'Regalos', 'ingreso'],
  ['ingreso:otros', 'Otros ingresos', 'ingreso'],
];

let categorias: CategoriaNodoDto[] = DE_FABRICA.map(([id, nombre, tipo]) => ({
  id,
  nombre,
  tipo,
  de_fabrica: true,
  padre_id: null,
  archivada: false,
}));

/** Categorías que tuvieron movimientos o presupuesto: no se pueden eliminar. */
const conUso = new Set<string>(['gasto:alimentacion', 'gasto:transporte', 'gasto:salud']);
let contador = 0;

interface Historial {
  texto: string;
  categoriaId: string;
  nota: string;
  orden: number;
}
let ordenHistorial = 0;
const historial: Historial[] = [];

function sembrarHistorial(nota: string, categoriaId: string) {
  historial.push({ texto: normalizar(nota), categoriaId, nota, orden: ordenHistorial++ });
}

function agregarSembrada(nombre: string, padreId: string): string {
  const id = `sim:${++contador}`;
  categorias.push({ id, nombre, tipo: 'gasto', de_fabrica: false, padre_id: padreId, archivada: false });
  return id;
}

// Historial del ejemplo de la sección 2.4.
{
  const mercado = agregarSembrada('Mercado', 'gasto:alimentacion');
  const gasolina = agregarSembrada('Gasolina', 'gasto:transporte');
  const restaurantes = agregarSembrada('Restaurantes', 'gasto:alimentacion');
  conUso.add(mercado).add(gasolina).add(restaurantes);
  sembrarHistorial('Mercado del sábado', mercado);
  sembrarHistorial('Gasolina bomba Las Mercedes', gasolina);
  sembrarHistorial('Pizza con amigos', restaurantes);
}

const DICCIONARIO: [string, string][] = [
  ['farmacia', 'gasto:salud'],
  ['medicina', 'gasto:salud'],
  ['gasolina', 'gasto:transporte'],
  ['taxi', 'gasto:transporte'],
  ['mercado', 'gasto:alimentacion'],
  ['cine', 'gasto:entretenimiento'],
  ['luz', 'gasto:servicios'],
  ['internet', 'gasto:servicios'],
];

// Gasto del mes de Alimentación (y sus subcategorías) con el límite fijo de la simulación.
let gastadoAlimentacion = 0;
let avisoUmbralDado = false;
let avisoLimiteDado = false;

function marcarDuplicadas() {
  const clave = (c: CategoriaNodoDto) => `${c.padre_id ?? ''}|${c.tipo}|${normalizar(c.nombre)}`;
  const cuenta = new Map<string, number>();
  categorias.filter((c) => !c.archivada).forEach((c) => cuenta.set(clave(c), (cuenta.get(clave(c)) ?? 0) + 1));
  categorias = categorias.map((c) => ({
    ...c,
    nombre_repetido: !c.archivada && (cuenta.get(clave(c)) ?? 0) > 1,
  }));
}

/** Siembra dos hermanas con el mismo nombre, como queda tras sincronizar dos dispositivos. */
export function sembrarDuplicadas(): void {
  if (categorias.some((c) => c.id.startsWith('sim:dup'))) return;
  for (const n of [1, 2]) {
    categorias.push({
      id: `sim:dup${n}`,
      nombre: n === 1 ? 'Mascotas' : 'mascotas',
      tipo: 'gasto',
      de_fabrica: false,
      padre_id: 'gasto:otros',
      archivada: false,
    });
  }
  marcarDuplicadas();
}

// ---------- Comandos simulados ----------

export async function listarArbol(): Promise<CategoriaNodoDto[]> {
  await espera();
  marcarDuplicadas();
  return categorias.map((c) => ({ ...c }));
}

/** Lo que devuelve `listar_categorias` (formularios): solo las que se pueden elegir. */
export async function listarActivas(): Promise<CategoriaDto[]> {
  await espera();
  return categorias
    .filter((c) => !c.archivada && !archivadoElPadre(c))
    .map((c) => ({ id: c.id, nombre: c.nombre, tipo: c.tipo, de_fabrica: c.de_fabrica, padre_id: c.padre_id, archivada: false }));
}

function archivadoElPadre(c: CategoriaNodoDto): boolean {
  const padre = categorias.find((p) => p.id === c.padre_id);
  return padre ? padre.archivada : false;
}

export async function crear(datos: NuevaSubcategoriaPayload): Promise<CategoriaNodoDto> {
  await espera();
  const nombre = datos.nombre.trim();
  if (!nombre) rechazo('nombre', 'El nombre de la categoría no puede estar vacío.');
  let tipo = datos.tipo;
  if (datos.padre_id) {
    const padre = categorias.find((c) => c.id === datos.padre_id);
    if (!padre) rechazo('padre_id', 'La categoría elegida no existe.');
    if (padre.padre_id) {
      rechazo('padre_id', 'Una subcategoría no puede tener otra subcategoría dentro: solo hay dos niveles.');
    }
    tipo = padre.tipo;
  }
  const repetida = categorias.some(
    (c) =>
      !c.archivada &&
      (c.padre_id ?? null) === (datos.padre_id ?? null) &&
      c.tipo === tipo &&
      normalizar(c.nombre) === normalizar(nombre)
  );
  if (repetida) {
    rechazo('nombre', `Ya existe «${nombre}» en este nivel. Elige otro nombre.`);
  }
  const nueva: CategoriaNodoDto = {
    id: `sim:${++contador}`,
    nombre,
    tipo,
    de_fabrica: false,
    padre_id: datos.padre_id ?? null,
    archivada: false,
  };
  categorias.push(nueva);
  return { ...nueva };
}

export async function renombrar(id: string, nombre: string): Promise<CategoriaNodoDto> {
  await espera();
  const actual = categorias.find((c) => c.id === id);
  if (!actual) rechazo('categoria_id', 'La categoría ya no existe.');
  const limpio = nombre.trim();
  if (!limpio) rechazo('nombre', 'El nombre de la categoría no puede estar vacío.');
  const repetida = categorias.some(
    (c) =>
      c.id !== id &&
      !c.archivada &&
      (c.padre_id ?? null) === (actual.padre_id ?? null) &&
      c.tipo === actual.tipo &&
      normalizar(c.nombre) === normalizar(limpio)
  );
  if (repetida) rechazo('nombre', `Ya existe «${limpio}» en este nivel. Elige otro nombre.`);
  actual.nombre = limpio;
  return { ...actual };
}

export async function archivar(id: string): Promise<CategoriaNodoDto> {
  await espera();
  const actual = categorias.find((c) => c.id === id);
  if (!actual) rechazo('categoria_id', 'La categoría ya no existe.');
  actual.archivada = true;
  categorias.filter((c) => c.padre_id === id).forEach((hija) => (hija.archivada = true));
  return { ...actual };
}

export async function eliminar(id: string): Promise<void> {
  await espera();
  const actual = categorias.find((c) => c.id === id);
  if (!actual) rechazo('categoria_id', 'La categoría ya no existe.');
  const hijas = categorias.filter((c) => c.padre_id === id);
  if (conUso.has(id) || hijas.some((h) => conUso.has(h.id))) {
    rechazo(
      'categoria_id',
      `«${actual.nombre}» tiene movimientos o presupuesto y no se puede eliminar. Puedes archivarla: deja de ofrecerse, pero sus movimientos se conservan.`,
      'categoria_con_movimientos'
    );
  }
  categorias = categorias.filter((c) => c.id !== id && c.padre_id !== id);
}

function rutaDe(id: string): string {
  const c = categorias.find((x) => x.id === id);
  if (!c) return '';
  const padre = categorias.find((p) => p.id === c.padre_id);
  return padre ? `${padre.nombre} › ${c.nombre}` : c.nombre;
}

const PALABRAS_VACIAS = new Set(['de', 'del', 'la', 'el', 'con', 'para', 'por', 'los', 'las', 'una', 'uno', 'que', 'en']);
const palabrasDe = (t: string) => t.split(' ').filter((p) => p.length >= 3 && !PALABRAS_VACIAS.has(p));
const esElegible = (id: string) => {
  const c = categorias.find((x) => x.id === id);
  return !!c && !c.archivada && !archivadoElPadre(c);
};

/** Imita la sección 2.4: exacta → palabras en común → diccionario → nada. */
export async function sugerir(nota: string): Promise<SugerenciaCategoriaDto | null> {
  await espera();
  const texto = normalizar(nota);
  if (!texto) return null;

  const elegir = (candidatos: Historial[]): string | null => {
    const validos = candidatos.filter((h) => esElegible(h.categoriaId));
    if (validos.length === 0) return null;
    const cuentas = new Map<string, { n: number; ultimo: number }>();
    validos.forEach((h) => {
      const previo = cuentas.get(h.categoriaId) ?? { n: 0, ultimo: -1 };
      cuentas.set(h.categoriaId, { n: previo.n + 1, ultimo: Math.max(previo.ultimo, h.orden) });
    });
    return [...cuentas.entries()].sort((a, b) => b[1].n - a[1].n || b[1].ultimo - a[1].ultimo)[0][0];
  };

  const exactos = historial.filter((h) => h.texto === texto);
  const porExacta = elegir(exactos);
  if (porExacta) {
    const origen = [...exactos].reverse().find((h) => h.categoriaId === porExacta)!;
    return {
      categoria_id: porExacta,
      ruta: rutaDe(porExacta),
      motivo: `la usaste en «${origen.nota}»`,
      origen: 'historial_exacto',
    };
  }

  const mias = new Set(palabrasDe(texto));
  const comunes = historial.filter((h) => palabrasDe(h.texto).some((p) => mias.has(p)));
  const porPalabras = elegir(comunes);
  if (porPalabras) {
    const origen = [...comunes].reverse().find((h) => h.categoriaId === porPalabras)!;
    return {
      categoria_id: porPalabras,
      ruta: rutaDe(porPalabras),
      motivo: `la usaste en «${origen.nota}»`,
      origen: 'historial_palabras',
    };
  }

  const palabras = palabrasDe(texto);
  const entrada = DICCIONARIO.find(([clave, id]) => palabras.includes(clave) && esElegible(id));
  if (entrada) {
    return {
      categoria_id: entrada[1],
      ruta: rutaDe(entrada[1]),
      motivo: `«${entrada[0]}» es una palabra clave de ${rutaDe(entrada[1])}`,
      origen: 'diccionario',
    };
  }
  return null;
}

// ---------- Registro con avisos ----------

function esAlimentacion(id: string): boolean {
  return id === 'gasto:alimentacion' || categorias.find((c) => c.id === id)?.padre_id === 'gasto:alimentacion';
}

function textoMonto(n: number): string {
  return n.toFixed(2);
}

/**
 * Con categoría de fábrica llama al comando real (y le añade los avisos); con una categoría
 * simulada (id «sim:…») responde un movimiento inventado, que no queda en el libro.
 */
export async function registrarMovimiento(
  datos: NuevoMovimientoPayload,
  real: () => Promise<MovimientoDto>
): Promise<MovimientoDto> {
  let movimiento: MovimientoDto;
  if (datos.categoria_id.startsWith('sim:')) {
    await espera();
    movimiento = {
      id: `sim-mov-${++contador}`,
      cuenta_id: datos.cuenta_id,
      tipo: datos.tipo,
      monto: datos.monto,
      monto_con_signo: datos.tipo === 'gasto' ? `-${datos.monto}` : datos.monto,
      monto_vigente: datos.monto,
      fecha: datos.fecha,
      categoria_id: datos.categoria_id,
      categoria_nombre: categorias.find((c) => c.id === datos.categoria_id)?.nombre ?? '',
      nota: datos.nota,
      estado: 'vigente',
      corrige_a: null,
      ajustes: [],
      monto_correcto: null,
      gasto_de_grupo: false,
    };
  } else {
    movimiento = await real();
  }

  conUso.add(datos.categoria_id);
  if (datos.tipo === 'gasto' && datos.nota.trim()) {
    sembrarHistorial(datos.nota, datos.categoria_id);
  }

  const avisos: AvisoPresupuestoDto[] = [];
  const monto = Number(datos.monto);
  if (datos.tipo === 'gasto' && esAlimentacion(datos.categoria_id) && Number.isFinite(monto)) {
    gastadoAlimentacion += monto;
    const base = {
      categoria: 'Alimentación',
      moneda: 'VES',
      gastado: textoMonto(gastadoAlimentacion),
      limite: textoMonto(LIMITE_ALIMENTACION),
      umbral: String(UMBRAL_ALIMENTACION),
    };
    if (gastadoAlimentacion > LIMITE_ALIMENTACION && !avisoLimiteDado) {
      avisoLimiteDado = true;
      avisoUmbralDado = true;
      avisos.push({ ...base, tipo: 'limite', excedido: textoMonto(gastadoAlimentacion - LIMITE_ALIMENTACION) });
    } else if (
      gastadoAlimentacion >= (LIMITE_ALIMENTACION * UMBRAL_ALIMENTACION) / 100 &&
      !avisoUmbralDado
    ) {
      avisoUmbralDado = true;
      avisos.push({ ...base, tipo: 'umbral', excedido: null });
    }
  }
  return { ...movimiento, avisos };
}
