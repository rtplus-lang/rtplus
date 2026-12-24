# Banco de encargos para IAs

Mide cuánto le cuesta a una IA escribir RT+. Sirve para comparar antes y después de cambiar el lenguaje, los errores o la guía.

- `encargos/`: 20 encargos. Cada uno tiene el texto que lee la IA (`encargo.md`), las pruebas que debe pasar (`prueba.rt`) y una solución que funciona (`solucion.rt`).
- `fallos.json`: 25 programas con errores típicos de quien viene de Rust, Python o JavaScript.
- `medir.mjs`: el programa que mide. Necesita Node.js y `cargo build`.

## Sin IA

```bash
node bench/ia/medir.mjs
```

Comprueba que las soluciones funcionan, cuántos errores dicen cómo arreglarlos y cuánto ocupa el manual.

## Con una IA

Sirve cualquier servidor compatible con la API de OpenAI, como el de llama.cpp:

```bash
node bench/ia/medir.mjs --url http://localhost:8080/v1 --modelo mi-modelo --guia guia.md --salida resultado.json
```

La IA recibe la guía y un encargo. Si su programa no compila o no pasa las pruebas, recibe el error y lo corrige, hasta 4 veces.

| Opción | Efecto |
|---|---|
| `--guia archivo` | Lo que lee la IA sobre RT+. Se puede repetir |
| `--rondas 4` | Intentos por encargo |
| `--solo carrito` | Solo los encargos con ese texto en el nombre |
| `--salida archivo` | Guarda el detalle en JSON |

Si el servidor pide clave, ponla en la variable de entorno `RTPLUS_BENCH_KEY`.

El resultado dice cuántos encargos compilan y pasan a la primera, cuántos se resuelven y cuántos tokens se leen. Compara siempre con el mismo modelo.

## Resultado de partida

Medido el 23 de diciembre de 2026, antes de cambiar nada:

| Medida | Valor |
|---|---|
| Soluciones que funcionan | 20 de 20 |
| Errores que dicen cómo arreglarlos | 3 de 25 |
| Manual completo | 174 377 caracteres |

Con errores que sugieren y la guía corta (`rtplus guide`), el mismo día: 25 de 25, y 5 458 caracteres de guía. Los 25 fallos se eligieron antes de escribir las sugerencias, pero las sugerencias se escribieron mirándolos: no dicen cuánto ayudan con otros errores.

Falta la medida con una IA.

## Añadir un encargo

Crea una carpeta con los tres archivos. No des en `encargo.md` nombres de funciones de `std` que la IA debería encontrar sola. `cargo test` comprueba que todas las soluciones pasan sus pruebas.
