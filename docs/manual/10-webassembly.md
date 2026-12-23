# 10. Qué WebAssembly usa RT+

Qué características de WebAssembly hay en los archivos que genera `rtplus build` y qué navegador necesita cada modo. Comprobado el 2026-12-23 con `rtplus` 0.1.0.

## Respuesta corta

RT+ no necesita un navegador con todo WebAssembly 3.0. El modo normal, `wasm`, usa WebAssembly 1.0 más dos novedades: copiar memoria en bloque, de la 2.0, y las llamadas de cola, de la 3.0. Con `--no-tail-calls` solo queda la primera.

| Modo | WebAssembly que usa | Chrome y Edge | Firefox | Safari (macOS e iOS) |
|---|---|---|---|---|
| `wasm` (el normal) | 1.0 + memoria en bloque + llamadas de cola | 112 | 121 | 18.2 |
| `wasm` con `--no-tail-calls` | 1.0 + memoria en bloque | 89 | 89 | 15.1 |
| `wasm-gc` (experimental) | GC, referencias con tipo y llamadas de cola | 119 | 121 | 18.2 |
| `wasm-gc` con `--no-tail-calls` | GC y referencias con tipo | 119 | 120 | 18.2 |

- Con `--no-tail-calls`, el límite lo pone el JavaScript que genera RT+, no WebAssembly: el arranque `.start.js` usa `await` fuera de una función. El módulo `.wasm` por sí solo pide Chrome 75, Firefox 79 o Safari 15.1, por la memoria en bloque.
- Si usas `std/kit`, su hoja de estilos necesita `@layer`: Chrome 99, Firefox 97 y Safari 15.4. Esto solo cambia la fila de `wasm` con `--no-tail-calls`.
- [`std/task`](07-aplicaciones-de-gestion.md#stdtask) necesita Firefox 114. Esto solo cambia la fila de `wasm` con `--no-tail-calls`.
- `--no-tail-calls` solo existe en `rtplus build`. `rtplus dev`, `test` y `prerender` siempre usan llamadas de cola.
- En Node.js, `wasm` funciona desde la versión 20 y `wasm-gc` desde la 22.

## Características, una por una

| Característica | Versión | `wasm` | `wasm-gc` |
|---|---|---|---|
| Llamadas de cola (`return_call`, `return_call_indirect`) | 3.0 | Sí, salvo con `--no-tail-calls` | Sí, salvo con `--no-tail-calls` |
| Recolección de basura (`struct`, `array`, `ref.cast`) | 3.0 | No | Sí |
| Referencias con tipo (`ref null $t`) | 3.0 | No | Sí, pero sin `call_ref` |
| Excepciones | 3.0 | No | No |
| Memoria de 64 bits | 3.0 | No | No |
| Varias memorias | 3.0 | No, una sola | No, una sola |
| SIMD y SIMD relajado | 2.0 y 3.0 | No | No |
| Textos de JavaScript integrados | 3.0 | No | No |
| Operaciones de memoria en bloque (`memory.copy`, `memory.fill`) | 2.0 | Sí, para textos y listas | `memory.copy` sí, para textos |
| Tipos de referencia (`ref.null`, `externref`) | 2.0 | No | `ref.null` sí, `externref` no |
| Varios valores de retorno | 2.0 | No | No |
| Conversión de decimales sin error (`trunc_sat`) | 2.0 | No | No |
| Hilos y memoria compartida | Aparte | No | No |

Un programa sin llamadas en posición de cola no contiene `return_call`, aunque no pongas `--no-tail-calls`. Entre los ejemplos, solo le pasa a `math`.

La recolección de memoria del modo `wasm` es código propio de RT+ dentro del módulo. No usa WebAssembly GC.

El modo `wasm` declara un máximo de memoria, [512 MB si no indicas otro](05-comandos.md#memoria-máxima). El navegador no deja pasar de ahí. Es parte de WebAssembly 1.0, así que no cambia los navegadores mínimos. `wasm-gc` no lo declara.

Las funciones exportadas con `i64` se llaman desde JavaScript con `BigInt`: Chrome 85, Firefox 78 y Safari 14.1.

## Cómo se comprobó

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

Los mínimos de Firefox, Safari y Edge no se ejecutaron: salen de los datos de compatibilidad de MDN (`@mdn/browser-compat-data` 8.1.14). Los de `--no-tail-calls` también, a partir de la sintaxis y las funciones que usan `.mjs` y `.start.js`; en ese modo, la versión más antigua ejecutada es Chromium 111.

## Repetir la comprobación

```bash
cargo install wasm-tools --locked
rtplus build examples/notes/notes.rt --out-dir /tmp/notes --js
wasm-tools validate --features mvp,mutable-global,bulk-memory,tail-call /tmp/notes/notes.wasm
wasm-tools print /tmp/notes/notes.wasm | grep -c return_call
```

Fuentes: [Wasm 3.0](https://webassembly.org/news/2025-09-17-wasm-3.0/), [estado de cada característica](https://webassembly.org/docs/future-features/), [llamadas de cola y GC en los navegadores](https://web.dev/blog/wasmgc-wasm-tail-call-optimizations-baseline).
