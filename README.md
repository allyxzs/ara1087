<p align="center"><img src="assets/logo.svg" width="96" alt="ARA 1087 logo"></p>

# ARA 1087 · Public Lighting Atlas

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

> Every pole on the map, every dark spot in sight.

![Demo](assets/demo.gif)

## What it does

Maps public-lighting data place by place: poles, working coverage, dark spots and density per neighborhood, with a tile map that makes the darkest areas impossible to miss.

- Coverage, density and dark-spot ranking per neighborhood
- Tile map hero: click a neighborhood for its detail card
- JSON in, JSON out — CLI and local API

![Screenshot](assets/print.png)

![Chart](assets/grafico.svg)

## Deterministic demo

Fictional, fixed data (reference date 2026-12-17), fully offline — same output every run.

```console
$ ./bin/ara1087 demo
{
  "agent": "ara1087",
  "reference_date": "2026-12-17",
  "neighborhoods": [
    {
      "name": "Centro",
      "poles": 1240,
      "working": 1205,
      "dark_spots": 14,
      "km": 38.5,
      "coverage_pct": 97.18,
      "density_per_km": 32.21,
      "status": "good"
    },
    {
      "name": "Jardim Aurora",
      "poles": 860,
      "working": 792,
      "dark_spots": 31,
      "km": 29,
      "coverage_pct": 92.09,
      "density_per_km": 29.66,
      "status": "watch"
    },
    {
      "name": "Vila Esperança",
```

## Run it

```console
./bin/ara1087 serve          # http://127.0.0.1:10870
./bin/ara1087 demo           # deterministic offline demo (JSON)
./bin/ara1087 atlas exemplo/bairros.json
./bin/ara1087 grafico assets/grafico.svg
./bin/ara1087 --version
```

Then open http://127.0.0.1:10870 — interface in English, Português and Español (selector in the header, preference saved; English by default).

## Local API

| Route | Description |
|---|---|
| `GET /` | Trilingual interface (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1087","porta":10870}` |
| `GET /api/demo` | Deterministic demo report (JSON) |
| `POST /api/atlas` | Same report for your JSON input |

## Tests

```console
make check
```

Tests cover the core logic, the three interface dictionaries (identical key sets) and that the three READMEs exist and link to each other.

## Privacy

Runs only on `127.0.0.1:10870`. No external network, no CDN, no telemetry, zero dependencies (Rust standard library only). Your data never leaves the machine.

## Honest limits

It maps the data you give it; it does not inspect poles, measure lux, or know about outages nobody reported. Official records stay with the utility/city hall.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
