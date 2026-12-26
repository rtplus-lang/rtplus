# 10. Qué WebAssembly usa RT+

> **En pocas palabras.** Trata de qué navegadores pueden abrir tu aplicación y por qué. Con uno actualizado, funciona. Puedes saltarte este capítulo: no hace falta para programar.

Qué características de WebAssembly hay en los archivos que genera `rtplus build` y qué navegador necesita cada modo. Revisado el 2026-12-26 con `rtplus` 0.1.0.

## Respuesta corta

Tu aplicación funciona en Chrome y Edge 119, Firefox 121 y Safari 18.2, o versiones posteriores.

RT+ puede compilar de dos modos. No cambian el lenguaje ni el resultado, solo cómo se guarda la memoria:

- **`wasm-gc`**, el normal. El navegador libera las listas, los `struct` y las funciones con su propio recolector, WebAssembly GC, de la versión 3.0.
- **`wasm`**, con `wasm_gc = false`. RT+ lleva su recolector dentro del programa. Admite navegadores más antiguos y también libera los textos: [cuándo elegirlo](#cuándo-elegir-el-modo-wasm).

SIMD está apagado: [lo activas tú](#elegir-las-instrucciones).

| Modo | WebAssembly que usa | Chrome y Edge | Firefox | Safari (macOS e iOS) |
|---|---|---|---|---|
| `wasm-gc` (por defecto) | GC, referencias con tipo, memoria en bloque y llamadas de cola | 119 | 121 | 18.2 |
| `wasm-gc` con `--no-tail-calls` | Lo mismo, sin llamadas de cola | 119 | 120 | 18.2 |
| `wasm` (`--no-wasm-gc`) | 1.0 + memoria en bloque + llamadas de cola | 112 | 121 | 18.2 |
| `wasm` con `--no-tail-calls` | 1.0 + memoria en bloque | 89 | 89 | 15.1 |
| `wasm` con `--simd` | Lo mismo que `wasm` + SIMD | 112 | 121 | 18.2 |
| `wasm` con `--simd --no-tail-calls` | 1.0 + memoria en bloque + SIMD | 91 | 89 | 16.4 |

- **Para llegar a navegadores más antiguos hacen falta las dos opciones**, `wasm_gc = false` y `tail_calls = false`. Con una sola, el mínimo apenas baja.
- En `wasm` con `--no-tail-calls`, el límite lo pone el JavaScript que genera RT+, no WebAssembly: el arranque `.start.js` usa `await` fuera de una función. El módulo `.wasm` por sí solo pide Chrome 75, Firefox 79 o Safari 15.1, por la memoria en bloque.
- Si usas `std/kit`, su hoja de estilos necesita `@layer`: Chrome 99, Firefox 97 y Safari 15.4. Esto solo cambia la fila de `wasm` con `--no-tail-calls`.
- [`std/task`](07-aplicaciones-de-gestion.md#stdtask) necesita Firefox 114. Esto solo cambia la fila de `wasm` con `--no-tail-calls`.
- `--simd` no cambia los mínimos de `wasm-gc`, ni los de `wasm` con llamadas de cola: las llamadas de cola y GC ya piden navegadores más nuevos.
- Pon estas opciones en `[build]` de `rt.toml`, no en el comando. Así `dev`, `test` y `prerender` usan lo mismo que publicas.
- En Node.js, `wasm` funciona desde la versión 20 y `wasm-gc` desde la 22.

## Elegir las instrucciones

Cuatro características se activan o se quitan al compilar:

| Característica | Por defecto | En `rt.toml`, sección `[build]` | En la línea de comandos |
|---|---|---|---|
| Memoria en bloque | Activada | `bulk_memory = false` | `--no-bulk-memory` o `--bulk-memory` |
| SIMD de 128 bits | Desactivada | `simd = true` | `--simd` o `--no-simd` |
| Llamadas de cola | Activadas | `tail_calls = false` | `--no-tail-calls` o `--tail-calls` |
| WebAssembly GC | Activada | `wasm_gc = false` | `--no-wasm-gc` o `--wasm-gc` |

```toml
[build]
simd = true
```

- Las opciones sirven en `build`, `check`, `dev`, `test`, `emit-wat`, `stats` y `prerender`. La línea de comandos manda sobre `rt.toml` y, si dos opciones se contradicen, vale la última.
- `--wasm-gc` es lo mismo que `--target wasm-gc`, que sigue funcionando.
- Si una característica está desactivada, el `.wasm` no contiene ninguna de sus instrucciones.
- Un navegador que no admite una instrucción rechaza el `.wasm` entero, aunque tu programa no llegue a usarla. RT+ no genera una segunda versión para ellos.

### Cuándo activar SIMD

Con `simd`, el programa compara y busca textos de 16 en 16 bytes. Lo aprovechan `==` entre textos, `match` con textos, `str_index_of`, `str_contains` y `str_starts_with`, y lo que los usa por dentro, como el filtro de una tabla. No cambia los resultados ni añade funciones al lenguaje. Tampoco acelera las cuentas, ordenar textos ni leer JSON.

**Actívalo si tu programa busca en muchos textos o en textos largos** y te sirven los navegadores de la tabla. En una aplicación pequeña no notarás la diferencia.

| Operación | Sin SIMD | Con SIMD |
|---|---|---|
| Comparar dos textos iguales de 8 bytes | 5,1 ns | 4,5 ns |
| Comparar dos textos iguales de 40 bytes | 16 ns | 4 ns |
| Comparar dos textos iguales de 1000 bytes | 456 ns | 89 ns |
| Buscar en un texto de 40 bytes | 57 ns | 5 ns |
| Buscar en un texto de 1000 bytes | 1235 ns | 86 ns |
| Buscar en un texto de 100 000 bytes | 0,124 ms | 0,007 ms |
| Filtrar 10 000 filas de unos 70 bytes con `str_contains` | 0,65 ms | 0,13 ms |

El `.wasm` crece como mucho 456 bytes en los ejemplos.

### Cuándo quitar la memoria en bloque

Casi nunca. Copiar 1000 bytes pasa de 23 a 57 ns, y vaciar por delante una lista de 20 000 elementos, de 9,9 a 33 ms. Con textos de menos de 64 bytes, en cambio, ahorra entre 1 y 3 ns por copia. Con SIMD activado se pierde menos: 32 ns y 17 ms.

Solo te hace falta si cargas el `.wasm` en un motor muy antiguo con tu propio código. Con `--no-bulk-memory --no-tail-calls`, el módulo es WebAssembly 1.0 estricto. Los archivos `.mjs` y `.start.js` siguen pidiendo un navegador más moderno.

### Cuándo elegir el modo `wasm`

Con `wasm_gc = false`, en tres casos:

- **La aplicación pasa muchas horas abierta y dibuja listas largas**, o cambia muchos textos a la vez. En `wasm-gc` los textos no se liberan hasta recargar la página, y al llegar al tope la aplicación deja de responder. Mira [cuánto ocupan](06-problemas-y-limites.md#wasmgc).
- **Necesitas navegadores más antiguos** que los de la primera fila.
- **Generas un componente** con [`--wit` o `--component`](18-uso-avanzado.md#usar-un-módulo-fuera-del-navegador).

```toml
[build]
wasm_gc = false
```

En lo demás son iguales: la misma biblioteca, los mismos avisos y las mismas comprobaciones. `simd` y `bulk_memory` funcionan en los dos.

## Características, una por una

| Característica | Versión | `wasm` | `wasm-gc` |
|---|---|---|---|
| Llamadas de cola (`return_call`, `return_call_indirect`) | 3.0 | Sí, salvo con `--no-tail-calls` | Sí, salvo con `--no-tail-calls` |
| Recolección de basura (`struct`, `array`, `ref.cast`) | 3.0 | No | Sí |
| Referencias con tipo (`ref null $t`, `call_ref`, `return_call_ref`) | 3.0 | No | Sí |
| Excepciones | 3.0 | No | No |
| Memoria de 64 bits | 3.0 | No | No |
| Varias memorias | 3.0 | No, una sola | No, una sola |
| SIMD de 128 bits | 2.0 | Solo con `--simd`, para textos | Solo con `--simd`, para textos |
| SIMD relajado | 3.0 | No | No |
| Textos de JavaScript integrados | 3.0 | No | No |
| Operaciones de memoria en bloque (`memory.copy`, `memory.fill`) | 2.0 | Sí, para textos y listas, salvo con `--no-bulk-memory` | `memory.copy` sí, para textos, salvo con `--no-bulk-memory` |
| Tipos de referencia (`ref.null`, `externref`) | 2.0 | No | `ref.null` sí, `externref` no |
| Varios valores de retorno | 2.0 | No | No |
| Conversión de decimales sin error (`trunc_sat`) | 2.0 | No | No |
| Hilos y memoria compartida | Aparte | No | No |

Un programa sin llamadas en posición de cola no contiene `return_call`, aunque no pongas `--no-tail-calls`. Entre los ejemplos, solo le pasa a `math`.

La recolección de memoria del modo `wasm` es código propio de RT+ dentro del módulo. No usa WebAssembly GC.

Los dos modos declaran un máximo de memoria, [512 MB si no indicas otro](05-comandos.md#memoria-máxima). El navegador no deja pasar de ahí. Es parte de WebAssembly 1.0, así que no cambia los navegadores mínimos. En `wasm-gc` ese tope solo cuenta los textos: lo demás lo guarda el navegador aparte.

Cada `.wasm` lleva una sección estándar, `producers`, que dice que se hizo con `rtplus` y su versión. No contiene nada de tu programa. Se quita con [`producer = false`](05-comandos.md#todas-las-claves).

Las funciones exportadas con `i64` se llaman desde JavaScript con `BigInt`: Chrome 85, Firefox 78 y Safari 14.1.

## Cómo se comprobó

Las mediciones son del 2026-12-23, cuando `wasm` era el modo por defecto. Después, `wasm-gc` empezó a usar `call_ref`, que llegó a los navegadores con las referencias con tipo. Su mínimo no cambia, pero las pruebas en versiones antiguas no se han repetido.

1. **Código.** Se revisaron las instrucciones que escriben `wasm_binary.rs`, `runtime_wasm.rs`, `gc_linear.rs` y `wasm_gc.rs`.
2. **Ejemplos.** Los 8 ejemplos se compilaron en 4 configuraciones de `wasm`, con y sin `--release` y `--no-tail-calls`. Binaryen validó los 32 módulos activando solo las características de la tabla. Los de `wasm-gc` se validaron con `wasm-tools` 1.264.0, antes de añadir `memory.copy`.
3. **Navegadores.** Se ejecutaron versiones reales de Chromium a los dos lados de cada límite, antes de añadir la memoria en bloque, que Chromium admite desde la 75:

   | Chromium | `wasm` | `wasm --no-tail-calls` | `wasm-gc` |
   |---|---|---|---|
   | 111 | Falla: `Invalid opcode 0x12` | Funciona | Falla |
   | 112 | Funciona | Funciona | Falla: `Unknown type code 0x4e` |
   | 118 | Módulos válidos | Módulos válidos | Módulos no válidos |
   | 119 | Funciona | Funciona | Funciona |

   "Funciona" quiere decir que los 8 módulos son válidos y que el ejemplo `notes` arranca y se dibuja. En la 118 solo se validaron los módulos: la página de prueba no terminó de cargar.

4. **Node.js.** Los 8 módulos `wasm` son válidos en Node 20.0 y fallan 7 de 8 en Node 18.20 (pasa `math`). Los 8 de `wasm-gc` son válidos en Node 22.24 y fallan en 21.0.

5. **SIMD y memoria en bloque.** Los 8 ejemplos se compilaron en 32 configuraciones: los dos modos, con `--release` o `--debug`, y con y sin `--no-tail-calls`, `--no-bulk-memory` y `--simd`. `wasm-tools` 1.264.0 validó los 256 módulos activando solo las características de cada configuración. `notes`, `gastos`, `shop` y `studio` arrancan y muestran lo mismo con y sin SIMD en Chromium 159. El mínimo de SIMD sale de los datos de MDN; no se ejecutaron versiones antiguas.
6. **Tiempos.** Se midieron en Node.js 22.24 con un procesador Xeon a 2,3 GHz, en el modo `wasm`: es el mejor valor de varias repeticiones. En tu equipo serán otros; fíjate en la proporción.

Los mínimos de Firefox, Safari y Edge no se ejecutaron: salen de los datos de compatibilidad de MDN (`@mdn/browser-compat-data` 8.1.14). Los de `--no-tail-calls` también, a partir de la sintaxis y las funciones que usan `.mjs` y `.start.js`; en ese modo, la versión más antigua ejecutada es Chromium 111.

## Repetir la comprobación

```bash
cargo install wasm-tools --locked
rtplus build examples/notes/notes.rt --out-dir /tmp/notes --js --no-wasm-gc
wasm-tools validate --features mvp,mutable-global,bulk-memory,tail-call /tmp/notes/notes.wasm
wasm-tools print /tmp/notes/notes.wasm | grep -c return_call
```

Para comprobar que no queda ninguna instrucción de SIMD, busca `v128`. Debe dar 0 sin `--simd`:

```bash
rtplus emit-wat examples/notes/notes.rt | grep -c v128
```

## Qué usa de WebAssembly 3.0

De lo que WebAssembly 2.0 y 3.0 añadieron, RT+ usa lo que sirve en una aplicación web:

| Característica | Estado en RT+ |
|---|---|
| WasmGC (`rec`, `sub`, `struct`, `array`) | Activada en `wasm-gc`, el modo por defecto |
| Referencias de función con tipo (`call_ref`, `return_call_ref`) | Activada en `wasm-gc`, el modo por defecto |
| Llamadas de cola (`return_call`) | Activada por defecto en ambos modos (`--no-tail-calls` para quitarla) |
| Memoria en bloque (`memory.copy` / `memory.fill`) | Activada por defecto (`--no-bulk-memory` para quitarla) |
| SIMD de 128 bits (`v128`) | Opcional con `--simd` |
| Excepciones (`try_table`), multi-memoria, Memory64 y `wasm:js-string` | No se emiten (el lenguaje usa `Result`, una memoria de 32 bits y cadenas en memoria lineal) |

Fuentes: [Wasm 3.0](https://webassembly.org/news/2025-09-17-wasm-3.0/), [estado de cada característica](https://webassembly.org/docs/future-features/), [llamadas de cola y GC en los navegadores](https://web.dev/blog/wasmgc-wasm-tail-call-optimizations-baseline).
