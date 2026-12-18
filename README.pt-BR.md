<p align="center"><img src="assets/demo.gif" alt="ARA 1839 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1839 logo" width="120"></p>

# ARA 1839 — Planejador de Base Nômade Digital

**Custo mensal da base, qualidade do workspace e margem de permanência do visto por cidade — antes de reservar o voo.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1839/actions/workflows/ci.yml/badge.svg)

## O que faz

Nomad base costs, workspace and visa-stay planner. Roda inteiramente na sua máquina (só 127.0.0.1), só biblioteca padrão, zero dependências, sem nuvem, sem telemetria. Interface trilíngue EN (padrão) / PT / ES com preferência salva; READMEs nos três idiomas.

- Mapa de cafés com laptop — toque num pino
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interface

![ARA 1839](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Rust, standard library only.

```bash
./bin/ara1839 demo
./bin/ara1839 plan exemplo/bases.json
./bin/ara1839 grafico assets/grafico.svg
./bin/ara1839 serve   # http://127.0.0.1:18390
make check
```

## Demo determinística

```text
ARA 1839 — Digital Nomad Base Planner (demo, 2026-12-18)
- Lisbon                 1655.00/month · 55.17/day · workspace 100/100 · visa margin 15d [ok]
- Chiang Mai             880.00/month · 29.33/day · workspace 100/100 · visa margin 2d [tight]
- Mexico City            1365.00/month · 45.50/day · workspace 100/100 · visa margin 60d [ok]
- Tbilisi                1025.00/month · 34.17/day · workspace 93/100 · visa margin 165d [ok]
cheapest Chiang Mai 880.00 · avg 1231.25/month · 0 overstay(s) · best workspace Lisbon
```

## Entrada de exemplo

[`exemplo/bases.json`](exemplo/bases.json) — Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1839","porta":18390}` |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/plan` | analisa seu JSON (mesmo formato do exemplo) |

## Testes

```bash
make check   # tests (incl. EN/PT/ES coverage) + demo + chart diff
```

## Privacidade

Seus dados nunca saem da máquina: o servidor escuta só em 127.0.0.1 e não faz requisições externas.

## Limites honestos

Regras de visto mudam e dependem da nacionalidade: confirme limites de permanência em fontes oficiais. Custos são suas estimativas.

## Licença

MIT — veja [LICENSE](LICENSE).
