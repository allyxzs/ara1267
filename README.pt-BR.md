<p align="center"><img src="assets/demo.gif" alt="ARA 1267 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1267 logo" width="120"></p>

# ARA 1267 — Painel de Equipes

**Números e metas das equipes num olhar — atingimento, tamanho e quem precisa de atenção, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1267/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1267 visualiza números e metas de equipes a partir de dados que você fornece: atingimento por equipe, total de pessoas, progresso geral, equipes no ritmo e a melhor performance, com faixas de status (superada / no ritmo / atenção / atrasada).

- Atingimento de metas por equipe
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1267](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1267 demo
./bin/ara1267 painel exemplo/equipes.json
./bin/ara1267 grafico assets/grafico.svg
./bin/ara1267 serve   # http://127.0.0.1:12670
make check
```

## Demo determinística

```text
ARA 1267 — Team Dashboard (demo, 2026-12-17)
- Alpha    12 people   95.0%  on_track  done 114 / goal 120
- Bravo     9 people   70.0%  attention done 63 / goal 90
- Charlie  15 people  108.0%  exceeded  done 162 / goal 150
- Delta     7 people   40.0%  behind    done 28 / goal 70
43 people · overall 85.3% · 2/4 teams on track · best Charlie
```

## Exemplo de entrada

[`exemplo/equipes.json`](exemplo/equipes.json) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1267","porta":12670}` |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/painel` | análise principal (corpo JSON) |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Um visualizador local dos números que você fornece. Não avalia pessoas, não substitui julgamento de gestão nem processos de RH, e a qualidade das metas é você quem define.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
