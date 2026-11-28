# Risan LMU Data Bridge v0.1.5 — Contract Test

Herramienta separada de validación. No sustituye Risan Telemetry Bridge v0.5, LMU Hub Live Bridge ni Team Bridge.

Cambios de v0.1.5:
- cancela cualquier adelantamiento/pérdida pendiente cuando el jugador entra en boxes;
- añade `POSITION_PENDING_CANCELLED` como evento diagnóstico no elegible para highlight;
- bloquea highlights de posición durante 5 segundos después de `SESSION_CHANGE` o `SESSION_RESET`;
- durante ese guard, los cambios de posición siguen registrándose como `POSITION_CHANGE`, pero nunca como highlight;
- mantiene SESSION_CHANGE / SESSION_RESET, freshness, pits, vueltas, posiciones general/clase, incidentes, deduplicación y driver change.

Salida:
`RisanLmuDataBridgeContract_v0_1_5.jsonl`

Todo local, sin GPU, Internet ni APIs de pago.

## Novedades v0.1.5

PRACTICE_FINISH, QUALIFY_FINISH y RACE_FINISH diferenciados. Los dos primeros son informativos, para valorar junto a la voz en el futuro. TELEMETRY_STALE/RESUMED y source_clock_age_ms distinguen reloj detenido de latencia de transporte. La detección se bloquea cuando el reloj no avanza durante 500 ms. Pendiente validar en LMU. No conecta todavía por LAN ni crea clips.

## Parche v0.1.5

No reutiliza índices antiguos del piloto. Recorre únicamente la parrilla activa y rechaza selecciones ambiguas. Registra scoring_idx, telemetry_idx, scoring_age_ms y scoring_suspect. Una ficha inmóvil mientras el coche circula por encima de 40 km/h durante 1,5 s se considera sospechosa y bloquea highlights. Es una heurística, no una prueba de identidad entre ambas fuentes. Pendiente verificar con LMU. No modifica AutoClips web ni otros bridges.
