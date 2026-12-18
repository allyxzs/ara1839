<p align="center"><img src="assets/demo.gif" alt="ARA 1839 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1839 logo" width="120"></p>

# ARA 1839 — Planificador de Base Nómada Digital

**Costo mensual de la base, calidad del espacio de trabajo y margen de estadía de la visa por ciudad — antes de reservar el vuelo.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1839/actions/workflows/ci.yml/badge.svg)

## Qué hace

Nomad base costs, workspace and visa-stay planner. Funciona totalmente en tu máquina (solo 127.0.0.1), solo biblioteca estándar, cero dependencias, sin nube, sin telemetría. Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada; README en los tres idiomas.

- Mapa de cafés con laptop — toca un pin
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interfaz

![ARA 1839](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Rust, standard library only.

```bash
./bin/ara1839 demo
./bin/ara1839 plan exemplo/bases.json
./bin/ara1839 grafico assets/grafico.svg
./bin/ara1839 serve   # http://127.0.0.1:18390
make check
```

## Demo determinista

```text
ARA 1839 — Digital Nomad Base Planner (demo, 2026-12-18)
- Lisbon                 1655.00/month · 55.17/day · workspace 100/100 · visa margin 15d [ok]
- Chiang Mai             880.00/month · 29.33/day · workspace 100/100 · visa margin 2d [tight]
- Mexico City            1365.00/month · 45.50/day · workspace 100/100 · visa margin 60d [ok]
- Tbilisi                1025.00/month · 34.17/day · workspace 93/100 · visa margin 165d [ok]
cheapest Chiang Mai 880.00 · avg 1231.25/month · 0 overstay(s) · best workspace Lisbon
```

## Entrada de ejemplo

[`exemplo/bases.json`](exemplo/bases.json) — Datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1839","porta":18390}` |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/plan` | analiza tu JSON (mismo formato del ejemplo) |

## Pruebas

```bash
make check   # tests (incl. EN/PT/ES coverage) + demo + chart diff
```

## Privacidad

Tus datos nunca salen de la máquina: el servidor escucha solo en 127.0.0.1 y no hace peticiones externas.

## Límites honestos

Las reglas de visa cambian y dependen de la nacionalidad: confirma los límites en fuentes oficiales. Los costos son tus estimaciones.

## Licencia

MIT — ver [LICENSE](LICENSE).
