# Fases

Cada fase deja RT+ funcionando y se puede usar sin la siguiente.

| Fase | Qué | Está hecha cuando |
|---|---|---|
| 1 ✓ | Tabla, funciones generadas, alias obligatorio, palabras reservadas detrás de `.` y las dos formas de `html.text` | El ejemplo del [README](README.md) genera su HTML, en los dos `--target`, y todas las funciones compilan |
| 2 ✓ | Comprobaciones de un elemento: E1 a E5, E10, E11, E13, E14, A5, A7, A8 y A9 | Cada una tiene un caso que falla y otro que no |
| 3 ✓ | Comprobaciones entre elementos: E6 a E9, E12, A1 a A4 y A6 | Igual, y siguen funciones, `if`, `match` y `list_map` |
| 4 ✓ | Fusión | Una cadena no pesa más que lo mismo escrito con `std/ui` |
| 5 ✓ | Comprobación al ejecutar, en `test` y `prerender` | `examples/` y la web de RFJ pasan, o sus avisos son ciertos |
| 6 ✓ | Editor, `rtplus guide`, manual y gramática | El editor completa `html.` y `tag.`, y el manual enseña primero esta forma |

La web de RFJ ya usa `std/tag` y `std/html`: 28 páginas idénticas a las anteriores, línea a línea.
