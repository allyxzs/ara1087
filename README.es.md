<p align="center"><img src="assets/logo.svg" width="96" alt="ARA 1087 logo"></p>

# ARA 1087 · Atlas de Alumbrado Público

[English](README.md) · [Português](README.pt-BR.md) · **Español**

> Cada poste en el mapa, cada punto oscuro a la vista.

![Demo](assets/demo.gif)

## Qué hace

Mapea datos y lugares de alumbrado público: postes, cobertura en funcionamiento, puntos oscuros y densidad por barrio, con un mapa de bloques que hace imposibles de ignorar las zonas más oscuras.

- Cobertura, densidad y ranking de puntos oscuros por barrio
- Mapa de bloques: haz clic en un barrio para su tarjeta de detalle
- JSON entra, JSON sale — CLI y API local

![Screenshot](assets/print.png)

![Chart](assets/grafico.svg)

## Demo determinista

Datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión — misma salida en cada ejecución.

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

## Cómo ejecutarlo

```console
./bin/ara1087 serve          # http://127.0.0.1:10870
./bin/ara1087 demo           # deterministic offline demo (JSON)
./bin/ara1087 atlas exemplo/bairros.json
./bin/ara1087 grafico assets/grafico.svg
./bin/ara1087 --version
```

Luego abre http://127.0.0.1:10870 — interfaz en inglés, portugués y español (selector arriba, preferencia guardada; inglés por defecto).

## API local

| Route | Description |
|---|---|
| `GET /` | Trilingual interface (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1087","porta":10870}` |
| `GET /api/demo` | Deterministic demo report (JSON) |
| `POST /api/atlas` | Same report for your JSON input |

## Pruebas

```console
make check
```

Las pruebas cubren el núcleo, los tres diccionarios de la interfaz (mismo conjunto de claves) y que los tres README existen y se enlazan.

## Privacidad

Corre solo en `127.0.0.1:10870`. Sin red externa, sin CDN, sin telemetría, cero dependencias (solo biblioteca estándar de Rust). Tus datos nunca salen de la máquina.

## Límites honestos

Mapea los datos que le entregas; no inspecciona postes, no mide lux ni conoce apagones que nadie registró. El registro oficial sigue en la concesionaria/ayuntamiento.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
