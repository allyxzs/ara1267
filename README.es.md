<p align="center"><img src="assets/demo.gif" alt="ARA 1267 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1267 logo" width="120"></p>

# ARA 1267 — Panel de Equipos

**Números y metas de los equipos de un vistazo — cumplimiento, tamaño y quién necesita atención, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1267/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1267 visualiza números y metas de equipos desde datos que tú aportas: cumplimiento por equipo, total de personas, progreso general, equipos en ritmo y el mejor desempeño, con bandas de estado (superada / en ritmo / atención / atrasada).

- Cumplimiento de metas por equipo
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista offline, gráfico SVG del propio código

## Interfaz

![ARA 1267](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1267 demo
./bin/ara1267 painel exemplo/equipes.json
./bin/ara1267 grafico assets/grafico.svg
./bin/ara1267 serve   # http://127.0.0.1:12670
make check
```

## Demo determinista

```text
ARA 1267 — Team Dashboard (demo, 2026-12-17)
- Alpha    12 people   95.0%  on_track  done 114 / goal 120
- Bravo     9 people   70.0%  attention done 63 / goal 90
- Charlie  15 people  108.0%  exceeded  done 162 / goal 150
- Delta     7 people   40.0%  behind    done 28 / goal 70
43 people · overall 85.3% · 2/4 teams on track · best Charlie
```

## Ejemplo de entrada

[`exemplo/equipes.json`](exemplo/equipes.json) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1267","porta":12670}` |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/painel` | análisis principal (cuerpo JSON) |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1`, offline, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Un visor local de los números que aportas. No evalúa personas, no sustituye el juicio de gestión ni los procesos de RR. HH., y la calidad de las metas la defines tú.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
