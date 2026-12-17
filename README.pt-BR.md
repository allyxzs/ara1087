<p align="center"><img src="assets/logo.svg" width="96" alt="ARA 1087 logo"></p>

# ARA 1087 · Atlas de Iluminação Pública

[English](README.md) · **Português** · [Español](README.es.md)

> Cada poste no mapa, cada ponto escuro à vista.

![Demo](assets/demo.gif)

## O que faz

Mapeia dados e lugares de iluminação pública: postes, cobertura funcionando, pontos escuros e densidade por bairro, com um mapa de blocos que deixa as áreas mais escuras impossíveis de ignorar.

- Cobertura, densidade e ranking de pontos escuros por bairro
- Mapa de blocos: clique num bairro para o cartão de detalhe
- JSON entra, JSON sai — CLI e API local

![Screenshot](assets/print.png)

![Chart](assets/grafico.svg)

## Demo determinística

Dados fictícios e fixos (data de referência 2026-12-17), totalmente offline — mesma saída em toda execução.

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

## Como rodar

```console
./bin/ara1087 serve          # http://127.0.0.1:10870
./bin/ara1087 demo           # deterministic offline demo (JSON)
./bin/ara1087 atlas exemplo/bairros.json
./bin/ara1087 grafico assets/grafico.svg
./bin/ara1087 --version
```

Depois abra http://127.0.0.1:10870 — interface em inglês, português e espanhol (seletor no topo, preferência salva; inglês é o padrão).

## API local

| Route | Description |
|---|---|
| `GET /` | Trilingual interface (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1087","porta":10870}` |
| `GET /api/demo` | Deterministic demo report (JSON) |
| `POST /api/atlas` | Same report for your JSON input |

## Testes

```console
make check
```

Os testes cobrem o núcleo, os três dicionários da interface (mesmo conjunto de chaves) e a existência/link dos três READMEs.

## Privacidade

Roda só em `127.0.0.1:10870`. Sem rede externa, sem CDN, sem telemetria, zero dependências (só biblioteca padrão de Rust). Seus dados nunca saem da máquina.

## Limites honestos

Mapeia os dados que você entrega; não inspeciona postes, não mede lux e não sabe de apagão que ninguém registrou. O registro oficial continua com a concessionária/prefeitura.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
