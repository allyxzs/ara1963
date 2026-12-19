# ara1963 · Indian Curry Spice Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Um caderno de frigideira de tempero para bases de curry, especiarias e pratos regionais indianos.**

## O que faz

Escolha uma base de curry (tomate-cebola, coco, iogurte, espinafre, dal), porções, nível de picante e estilo de tempero (tadka), e receba quantidades de cebola, tomate, gengibre, alho, cúrcuma, cominho, coentro, garam masala, pimenta, sementes do tempero e líquido, com tempo de preparo e notas de técnica.

A interface web é totalmente trilíngue (inglês padrão, português e espanhol no seletor, preferência salva em localStorage).

## Demo (determinística, offline)

```bash
./bin/ara1963 demo
./bin/ara1963 curry exemplo/curry.json
```

```json
{
  "base": "tomato_onion",
  "servings": 4,
  "onion_g": 400,
  "tomato_g": 320,
  "ginger_g": 40,
  "garlic_g": 40,
  "turmeric_g": 4,
  "cumin_g": 8,
  "coriander_g": 16,
  "garam_g": 8,
  "chili_g": 9.6,
  "tempering_g": 6,
  "liquid_ml": 400,
  "cook_min": 35,
  "warnings": ["bloom_spices", "tempering_hot"]
}
```

![Print da interface](assets/print.png)

Gráfico gerado pela própria ferramenta (`./bin/ara1963 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1963 serve        # http://127.0.0.1:19630
./bin/ara1963 --version
make check
```

## API

API JSON local na mesma porta (`127.0.0.1:19630`):

| Route | Description |
|---|---|
| `GET /` | Trilingual web UI (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1963","porta":19630}` |
| `GET /api/demo` | Deterministic demo result |
| `POST /api/curry` | Main command with a JSON body like `exemplo/curry.json` |

## Testes

Checagem completa (testes, diff do gráfico, demo e comando de exemplo) numa cópia limpa:

```bash
make check
```

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1`, sem telemetria, sem CDN e sem chamadas de rede externas. Zero dependências — só biblioteca padrão.

## Limites honestos

Limites honestos: receitas regionais variam muito por casa e estado; trate como caderno de partida e ajuste sal, picante e acidez ao paladar.

## Licença

MIT — veja [LICENSE](LICENSE).
