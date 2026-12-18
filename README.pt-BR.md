<p align="center"><img src="assets/demo.gif" alt="ARA 1859 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1859 logo" width="120"></p>

# ARA 1859 — Planejador de Rota entre Ilhas

**Travessias de balsa, noites por ilha e orçamento — arco a arco sobre a água.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1859/actions/workflows/ci.yml/badge.svg)

## O que faz

Liste cada travessia com tempo de balsa, noites de estadia e custo; o planejador soma tempo na água, noites e gasto, calcula custo por noite e orçamento restante e sinaliza estadias corridas de uma noite e travessias muito longas.

- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística, gráfico SVG do próprio código
- Sem dependências externas. Só biblioteca padrão. (Rust)

## Interface

![ARA 1859](assets/print.png)

## Demo determinística (offline, dados fictícios fixos) — resultados principais

| | |
|---|---|
| Travessias de balsa | 5 |
| Tempo em balsas (min) | 435 |
| Noites no total | 12 |
| Custo total | 850.0 |
| Custo por noite | 70.83 |
| Orçamento restante | 50.0 |
| Travessia mais longa (min) | 140 |
| Folga total (min) | 225 |

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

```bash
./bin/ara1859 demo
./bin/ara1859 plan exemplo/plano.json
./bin/ara1859 grafico assets/grafico.svg
./bin/ara1859 serve   # http://127.0.0.1:18590
make check           # verificação completa: testes + diff do gráfico + demo + exemplo
```

## API JSON local

- `GET /api/health` → `{"ok":true,"agente":"ara1859","porta":18590}`
- `GET /api/demo` → demo input + result
- `POST /api/plan` with the JSON shape of `exemplo/plano.json`

## Testes

```bash
make test
```

Tests cover the domain calculations, the three interface languages (same
i18n key set in EN/PT/ES, selector, saved preference) and that the three
READMEs exist and link to each other.

## Privacidade

Tudo roda na sua máquina: o servidor escuta só em `127.0.0.1:18590`, sem contas, sem chamadas à nuvem, sem CDN e sem telemetria. Seus dados nunca saem do computador.

## Limites honestos

Horários de balsa, preços e cancelamentos por clima não são buscados — tudo aqui é o que você informa. Confirme as travessias com a operadora e guarde dias de folga para mar agitado.

## Licença

MIT — veja [LICENSE](LICENSE).
