# Risan LMU Data Bridge v0.1.4 — Contract Test

Herramienta separada de validación. No sustituye Risan Telemetry Bridge v0.5, LMU Hub Live Bridge ni Team Bridge.

Cambios de v0.1.4:
- cancela cualquier adelantamiento/pérdida pendiente cuando el jugador entra en boxes;
- añade `POSITION_PENDING_CANCELLED` como evento diagnóstico no elegible para highlight;
- bloquea highlights de posición durante 5 segundos después de `SESSION_CHANGE` o `SESSION_RESET`;
- durante ese guard, los cambios de posición siguen registrándose como `POSITION_CHANGE`, pero nunca como highlight;
- mantiene SESSION_CHANGE / SESSION_RESET, freshness, pits, vueltas, posiciones general/clase, incidentes, deduplicación y driver change.

Salida:
`RisanLmuDataBridgeContract_v0_1_4.jsonl`

Todo local, sin GPU, Internet ni APIs de pago.

## Novedades v0.1.4

PRACTICE_FINISH, QUALIFY_FINISH y RACE_FINISH diferenciados. Los dos primeros son informativos, para valorar junto a la voz en el futuro. TELEMETRY_STALE/RESUMED y source_clock_age_ms distinguen reloj detenido de latencia de transporte. La detección se bloquea cuando el reloj no avanza durante 500 ms. Pendiente validar en LMU. No conecta todavía por LAN ni crea clips.
