<p align="center"><img src="assets/demo.gif" alt="ARA 1859 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1859 logo" width="120"></p>

# ARA 1859 — Planificador de Saltos entre Islas

**Saltos en ferry, noches por isla y presupuesto — arco a arco sobre el agua.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1859/actions/workflows/ci.yml/badge.svg)

## Qué hace

Lista cada salto con tiempo de ferry, noches de estadía y costo; el planificador suma tiempo en el agua, noches y gasto, calcula costo por noche y presupuesto restante y marca estadías apuradas de una noche y travesías muy largas.

- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo sin conexión determinista, gráfico SVG del propio código
- Sin dependencias externas. Solo biblioteca estándar. (Rust)

## Interfaz

![ARA 1859](assets/print.png)

## Demo determinista (sin conexión, datos ficticios fijos) — resultados clave

| | |
|---|---|
| Saltos en ferry | 5 |
| Tiempo en ferries (min) | 435 |
| Noches en total | 12 |
| Costo total | 850.0 |
| Costo por noche | 70.83 |
| Presupuesto restante | 50.0 |
| Travesía más larga (min) | 140 |
| Margen total (min) | 225 |

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

```bash
./bin/ara1859 demo
./bin/ara1859 plan exemplo/plano.json
./bin/ara1859 grafico assets/grafico.svg
./bin/ara1859 serve   # http://127.0.0.1:18590
make check           # verificación completa: pruebas + diff del gráfico + demo + ejemplo
```

## API JSON local

- `GET /api/health` → `{"ok":true,"agente":"ara1859","porta":18590}`
- `GET /api/demo` → demo input + result
- `POST /api/plan` with the JSON shape of `exemplo/plano.json`

## Pruebas

```bash
make test
```

Tests cover the domain calculations, the three interface languages (same
i18n key set in EN/PT/ES, selector, saved preference) and that the three
READMEs exist and link to each other.

## Privacidad

Todo corre en tu máquina: el servidor escucha solo en `127.0.0.1:18590`, sin cuentas, sin llamadas a la nube, sin CDN y sin telemetría. Tus datos nunca salen de la computadora.

## Límites honestos

Los horarios de ferry, precios y cancelaciones por clima no se consultan — todo aquí es lo que ingresas. Confirma las travesías con el operador y guarda días de margen para mar agitado.

## Licencia

MIT — ver [LICENSE](LICENSE).
