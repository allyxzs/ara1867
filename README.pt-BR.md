# ARA 1867 — Aviation Basics Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1867 logo" width="420">

> Como os voos funcionam — aeronaves, alcance, velocidade e códigos.

## O que faz

Um caderno local de aviação: tipos de aeronave com alcance e velocidade de cruzeiro, anos do primeiro voo, códigos de aeroporto e estimativa de tempo para um salto de 3.000 km no tipo mais rápido do conjunto.

**Alcance (km)** · **Cruzeiro (km/h)** · Horas estimadas p/ 3.000 km no cruzeiro mais rápido: **3.82**

## Dados da demo (determinística, offline)

| Aviation Basics Notebook | Origem | Alcance (km) | Cruzeiro (km/h) | Ano |
|---|---|---:|---:|---:|
| Airbus A350-900 | Europe | 15000 | 903 | 2013 |
| Airbus A380 | Europe | 14800 | 903 | 2005 |
| Boeing 747-8 | United States | 14310 | 903 | 2010 |
| Boeing 787-9 | United States | 14140 | 903 | 2013 |
| Boeing 777-300ER | United States | 13650 | 892 | 2003 |

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Como rodar

```sh
make serve        # or: ./bin/ara1867 serve
./bin/ara1867 demo
./bin/ara1867 estimate exemplo/dados.json
```

Depois abra http://127.0.0.1:18670 — inglês por padrão, com seletor PT/ES salvo no navegador.

## API

`GET /api/health`, `GET /api/demo`, `POST /api/estimate` com `{"threshold": número, "kind": "all"}`. CLI: `demo`, `estimate exemplo/dados.json`, `grafico`, `serve`, `--version`.

## Testes

```sh
make check
```

`make check` roda os testes (incluindo paridade de chaves i18n EN/PT/ES e links dos READMEs), regenera o gráfico e compara byte a byte, e executa a demo e o exemplo.

## Privacidade

Local primeiro: o servidor escuta só em `127.0.0.1:18670`, usa só a biblioteca padrão, zero dependências, sem CDN e sem telemetria. Nada sai da sua máquina.

## Limites honestos

Alcance e cruzeiro são valores públicos arredondados; o tempo real depende de ventos, rota, peso e tráfego aéreo. Este caderno ensina o básico — não é software de planejamento de voo.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
