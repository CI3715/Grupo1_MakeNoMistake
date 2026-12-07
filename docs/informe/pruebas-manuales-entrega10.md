# Pruebas manuales de la Entrega 10 (John, pasos 7 y 11)

Anotar fecha, versión (commit), sistema operativo y resultado de cada paso.

## Paso 7 — Flujo compartido y modo sin servidor

Servidor desplegado: `https://cuentas-claras-servidor.onrender.com` (ADR-019; en el plan gratuito puede tardar ~1 min en despertar).

1. Abrir la app instalada e iniciar sesión con dos usuarios de prueba (A y B), amigos entre sí.
2. A crea un grupo con B, elige para el grupo la categoría «Alimentación» y registra un gasto de 30,00 dividido a partes iguales.
3. En la app de B: sincronizar → la parte de 15,00 aparece en la cuenta elegida, como gasto en «Alimentación», y el saldo baja 15,00. Sincronizar otra vez: no se duplica.
4. B abre **Gasto por categoría** y **Evolución mensual**: la parte aparece en el mes del gasto.
5. **Sin servidor:** desconectar la red (o `CUENTAS_CLARAS_URL=http://localhost:9`). Registrar un gasto, corregirlo, crear una categoría, abrir Presupuestos, Gasto por categoría y Evolución mensual: todo funciona y los informes reflejan el gasto nuevo. Las pantallas sociales muestran que no hay conexión, sin bloquear el resto.
6. Volver a conectar y sincronizar: no se pierde nada.

Respaldo automático: la prueba de arquitectura (`cargo test --test arquitectura`) impide HTTP en los comandos del libro; `flujo_seccion_2_entrega9.rs` y `autonomia_entrega7.rs` cubren el flujo sin red.

## Paso 11 — Informes con 12 meses de datos en la app instalada

1. Generar la copia: `python3 herramientas/generar_libro_grande.py --salida libro-50000.txt` (12 meses hasta 2026-11, 50.000 movimientos). Para un libro más liviano: `--movimientos 3000`.
2. Recomendado: usar un perfil limpio (cerrar la app y renombrar `cuentas_claras.db` del directorio de datos) para no mezclar con datos reales.
3. **Copia de seguridad → Importar**, sin frase de paso. Anotar el tiempo de importación (referencia: ~5 s en la medición automática).
4. Cerrar y volver a abrir la app; anotar el tiempo de arranque (referencia: ~3 s).
5. Recorrer las tres pantallas y anotar el tiempo de respuesta (referencia: < 0,5 s; objetivo < 1 s):
   - **Presupuestos** (noviembre de 2026): Alimentación, Mercado y Transporte con avance.
   - **Gasto por categoría**: rango 01/12/2025 – 30/11/2026, todas las cuentas y luego una.
   - **Evolución mensual**: hasta noviembre de 2026; 12 meses, cada uno con ingresos, gastos y neto.
6. Comprobar con `python3 herramientas/reconstruir_saldos.py libro-50000.txt` que los saldos de Mis cuentas coinciden.

| Paso | Tiempo medido | Resultado | Observaciones |
|---|---|---|---|
| Importar | | | |
| Abrir la app | | | |
| Presupuestos | | | |
| Gasto por categoría (año) | | | |
| Evolución mensual | | | |
