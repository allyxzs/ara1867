# ARA 1867 — Aviation Basics Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1867 logo" width="420">

> Cómo funcionan los vuelos — aeronaves, alcance, velocidad y códigos.

## Qué hace

Un cuaderno local de aviación: tipos de aeronave con alcance y velocidad de crucero, años del primer vuelo, códigos de aeropuerto y estimación de tiempo para un salto de 3.000 km en el tipo más rápido del conjunto.

**Alcance (km)** · **Crucero (km/h)** · Horas estimadas p/ 3.000 km en el crucero más rápido: **3.82**

## Datos de la demo (determinista, sin conexión)

| Aviation Basics Notebook | Origen | Alcance (km) | Crucero (km/h) | Año |
|---|---|---:|---:|---:|
| Airbus A350-900 | Europe | 15000 | 903 | 2013 |
| Airbus A380 | Europe | 14800 | 903 | 2005 |
| Boeing 747-8 | United States | 14310 | 903 | 2010 |
| Boeing 787-9 | United States | 14140 | 903 | 2013 |
| Boeing 777-300ER | United States | 13650 | 892 | 2003 |

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```sh
make serve        # or: ./bin/ara1867 serve
./bin/ara1867 demo
./bin/ara1867 estimate exemplo/dados.json
```

Luego abre http://127.0.0.1:18670 — inglés por defecto, con selector PT/ES guardado en el navegador.

## API

`GET /api/health`, `GET /api/demo`, `POST /api/estimate` con `{"threshold": número, "kind": "all"}`. CLI: `demo`, `estimate exemplo/dados.json`, `grafico`, `serve`, `--version`.

## Pruebas

```sh
make check
```

`make check` ejecuta las pruebas (incluida la paridad de claves i18n EN/PT/ES y enlaces de los README), regenera el gráfico y lo compara byte a byte, y ejecuta la demo y el ejemplo.

## Privacidad

Local primero: el servidor escucha solo en `127.0.0.1:18670`, usa solo la biblioteca estándar, cero dependencias, sin CDN y sin telemetría. Nada sale de tu máquina.

## Límites honestos

Alcance y crucero son cifras públicas redondeadas; el tiempo real depende de vientos, ruta, peso y tráfico aéreo. Este cuaderno enseña lo básico — no es software de planificación de vuelo.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
