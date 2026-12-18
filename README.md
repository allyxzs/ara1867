# ARA 1867 — Aviation Basics Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1867 logo" width="420">

> How flights work — aircraft, range, speed and airport codes.

## What it does

A local aviation notebook: aircraft types with range and cruise speed, first-flight years, airport-code basics and a flight-time estimate for a 3,000 km hop on the fastest type in the set.

**Range (km)** · **Cruise (km/h)** · Est. hours for 3,000 km at fastest cruise: **3.82**

## Demo data (deterministic, offline)

| Aviation Basics Notebook | Origin | Range (km) | Cruise (km/h) | Year |
|---|---|---:|---:|---:|
| Airbus A350-900 | Europe | 15000 | 903 | 2013 |
| Airbus A380 | Europe | 14800 | 903 | 2005 |
| Boeing 747-8 | United States | 14310 | 903 | 2010 |
| Boeing 787-9 | United States | 14140 | 903 | 2013 |
| Boeing 777-300ER | United States | 13650 | 892 | 2003 |

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Run it

```sh
make serve        # or: ./bin/ara1867 serve
./bin/ara1867 demo
./bin/ara1867 estimate exemplo/dados.json
```

Then open http://127.0.0.1:18670 — English by default, with PT/ES selector saved in your browser.

## API

`GET /api/health`, `GET /api/demo`, `POST /api/estimate` with `{"threshold": number, "kind": "all"}`. CLI: `demo`, `estimate exemplo/dados.json`, `grafico`, `serve`, `--version`.

## Tests

```sh
make check
```

`make check` runs the test suite (including EN/PT/ES i18n key parity and README links), regenerates the chart and diffs it byte-for-byte, and runs the demo and the example file.

## Privacy

Local-first: the server binds only to `127.0.0.1:18670`, uses only the standard library, has zero dependencies, no CDN and no telemetry. Nothing leaves your machine.

## Honest limits

Range and cruise figures are rounded public values; real flight time depends on winds, routing, weight and air traffic. This notebook teaches basics — it is not flight-planning software.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
