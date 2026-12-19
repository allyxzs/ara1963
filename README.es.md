# ara1963 · Indian Curry Spice Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Un cuaderno de sartén de templado para bases de curry, especias y platos regionales indios.**

## Qué hace

Elige una base de curry (tomate-cebolla, coco, yogur, espinaca, dal), porciones, nivel de picante y estilo de templado (tadka), y obtén cantidades de cebolla, tomate, jengibre, ajo, cúrcuma, comino, cilantro, garam masala, chile, semillas del templado y líquido, con tiempo de preparación y notas de técnica.

La interfaz web es totalmente trilingüe (inglés por defecto, portugués y español en el selector, preferencia guardada en localStorage).

## Demo (determinista, sin conexión)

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

![Captura de la interfaz](assets/print.png)

Gráfico generado por la propia herramienta (`./bin/ara1963 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1963 serve        # http://127.0.0.1:19630
./bin/ara1963 --version
make check
```

## API

API JSON local en el mismo puerto (`127.0.0.1:19630`):

| Route | Description |
|---|---|
| `GET /` | Trilingual web UI (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1963","porta":19630}` |
| `GET /api/demo` | Deterministic demo result |
| `POST /api/curry` | Main command with a JSON body like `exemplo/curry.json` |

## Pruebas

Comprobación completa (pruebas, diff del gráfico, demo y comando de ejemplo) en una copia limpia:

```bash
make check
```

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1`, sin telemetría, sin CDN y sin llamadas de red externas. Cero dependencias — solo biblioteca estándar.

## Límites honestos

Límites honestos: las recetas regionales varían mucho por hogar y estado; trátalo como cuaderno de partida y ajusta sal, picante y acidez al gusto.

## Licencia

MIT — ver [LICENSE](LICENSE).
