# `rt+` (Rufus y Tito Mejorado)

**`rt+`** es un lenguaje con tipos estáticos, diseñado para ser tan claro y fácil de aprender como Python, con la disciplina funcional de Gleam/Elm y un compilador autocontenido en **Rust 2024 sin dependencias externas** que genera **WebAssembly nativo** (`.wasm`, y `--target wasm-gc` como experimental), texto `.wat`, Source Maps v3, definiciones TypeScript `.d.mts`, SSR estático (`rtplus prerender`) y un micro-puente `.mjs` tree-shaken para la web.

RT+ es multiparadigma, con preferencia por la programación funcional: datos que no cambian, funciones que devuelven otros datos e interfaces declarativas. El estilo imperativo (`let mut`, `while`, `push`) se reserva para cálculos dentro de una función.

---

## Inspiración

RT+ toma ideas de tres lenguajes:

- **Gleam**: el estilo funcional, el operador `|>`, `Option` y `Result` en lugar de `null`, y el `match` que obliga a cubrir todos los casos.
- **Rust**: la sintaxis de `fn`, `struct`, `enum` y `let mut`, y los genéricos.
- **Python**: que el código se lea con facilidad, con `and`, `or`, `not` y `for x in xs`.

---

## Características Principales

- **Sintaxis limpia y funcional**: bloques `{ }`, sin `;` obligatorios, operadores legibles (`and`, `or`, `not`), bucles `for x in xs` con `break`/`continue`, interpolación `"hola ${nombre}"`, tuplas `(A, B)` con `.0` y `let (a, b) = ...`, inmutabilidad por defecto (`let` vs `let mut`) y pipelines `|>` multilínea con marcador `_`.
- **Tipos algebraicos, genéricos y seguridad estática**: `int`/`i32`, `i64`, `f32`, `float`/`f64`, `bool`, `str`, `void`, `struct` con *spread* (`{ ..s, campo: val }`), `enum` con payloads, `Option<T>`, `Result<T, E>`, genéricos monomorfizados (`struct`, `enum`, `fn`) y `match` exhaustivo con patrones anidados, alternativas (`|`) y condiciones (`if`).
- **Módulos con namespaces y visibilidad**: `import "./mod.rt" as mod` con `pub fn`/`pub struct`/`pub enum`/`pub const`, aislamiento higiénico de símbolos privados, diagnósticos multi-archivo y Source Map v3 multi-archivo.
- **Funciones de primera clase y clausuras**: lambdas con captura (`|x: int| x + factor`) compiladas a tablas `funcref` + `call_indirect`.
- **Módulos multi-archivo y biblioteca estándar standalone (`std`)**:
  - `import "std/list"`: Combinadores funcionales genéricos (`list_map`, `list_filter`, `list_fold`, `list_any`, `list_find`, `list_reverse`, `list_sort`) y copias con un cambio (`list_add`, `list_concat`, `list_set`, `list_remove`, `list_slice`).
  - `import "std/text"`: Mayúsculas y minúsculas Unicode, `str_split`, `str_join`, `str_replace` y `str_ends_with`. Separar y reemplazar recorren el texto una sola vez, también si es largo.
  - `import "std/test"`: Página, red y reloj simulados para los bloques `test` (`test_click`, `test_type`, `test_text`, `test_http`, `test_wait`...).
  - `import "std/api"`, `"std/auth"`, `"std/form"`, `"std/table"` y `"std/format"`: Cliente de API, sesión, formularios, tablas y formatos para [aplicaciones de gestión](docs/manual/07-aplicaciones-de-gestion.md). Con `table_state_scroll`, una tabla de miles de filas [solo dibuja las visibles](docs/manual/07-aplicaciones-de-gestion.md#tablas-largas-sin-páginas).
  - `import "std/kit"`, `"std/i18n"`, `"std/decimal"`, `"std/csv"`, `"std/file"` y `"std/report"`: Componentes con temas, idiomas, decimales exactos, CSV, archivos y avisos de fallos. `json struct` crea la conversión a JSON.
  - `import "std/task"`: Cálculos largos en [segundo plano](docs/manual/07-aplicaciones-de-gestion.md#stdtask), en un Web Worker, sin congelar la página (`task_run`, `task_run_progress`, `task_run_file`, `task_cancel`).
  - `import "std/app"`: arquitectura **modelo, update, vista** sobre `std/ui` (`app_run`, `app_run_fx`), sin variables globales en la app.
  - `import "std/ui"`: **UI declarativa con diffing y reconciliación *keyed* real en WASM** (`VNode`, `MountedNode`, `ui_input`, `ui_checkbox`, `ui_form`, `ui_link`, `ui_on_*`, `ui_stop`, `ui_keyed`, `ui_attr`, `ui_render`, `ui_patch`, `dom_insert_before`) sobre el Command Buffer.
  - `import "std/json"`: **Parser y serializador JSON 100% en WASM** (`json_parse`, `json_stringify`, `json_get`, `Json::Big`, `Json::Float`, `json_as_i64`, `json_as_float`).
  - `import "std/ref"`: Cajas con un valor compartido que una función anónima puede cambiar (`ref_new`, `ref_get`, `ref_set`, `ref_update`).
  - `import "std/map"`: Diccionario `StrMap` en WASM (`map_new`, `map_set`, `map_get`, `map_remove`).
  - `import "std/math"`: Constantes (`PI`, `TAU`, `E`), instrucciones WASM nativas (`math_floor`, `math_ceil`, `math_round`, `math_trunc`, `math_min`, `math_max`, `math_clamp`, `math_abs`, `math_sqrt`) y trigonometría/potencias.
  - `import "std/time"` y `import "std/ws"`: Reloj/temporizadores (`time_now_ms`, `time_format_iso`, `time_set_timeout`, `time_set_interval`, `time_clear_timer`) y WebSockets en tiempo real (`ws_connect`, `ws_send`, `ws_close`, `ws_ready_state`).
  - `import "std/canvas"`: Gráficos 2D nativos (`canvas_fill_rect`, `canvas_fill_circle`, `canvas_fill_text`).
  - `import "std/router"`: Enrutado SPA por hash y History API (`router_push`, `router_get_path`, `router_on_popstate`, `router_query_param`).
  - `import "std/dom"` y `import "std/http"`: DOM handles, Command Buffer, `http_get`, `http_request`, `http_send`, `http_post_json`, `http_post_auth`, `localStorage` y timers.
- **Memoria dinámica *pay-as-you-go***: arenas (`arena_mark`/`arena_reset`, doble arena `arena_use_temp`/`arena_reset_temp` con `memory.grow`), cadenas dinámicas (`+`, `==` UTF-8, `int_to_str`, `float_to_str`, `str_slice`, `str_index_of`, `str_contains`, `str_starts_with`, `str_trim`, `str_to_int`, `str_to_float`, `str_concat`) y listas `[T]` (`push`, `pop`, `remove_at`, `clear_list`). Un recolector propio libera la memoria entre eventos o, en un módulo sin eventos, al acabar cada llamada desde JavaScript. El programa tiene un tope de 512 MB, que se cambia con `max_memory` en `rt.toml`.
- **DOM de alto rendimiento**: handles numéricos (`dom_query`, `dom_create`, `dom_on_click_fn`) y **Command Buffer** en memoria lineal (`cmd_begin` ... `cmd_flush`) para actualizar el DOM en un solo cruce WASM ↔ JS.
- **Depuración y optimización**: plegado extendido de constantes (`i32`/`i64`/`f64`/`if`/`and`/`or`), *inlining* de funciones pequeñas, **Dead Code Elimination (DCE)**, optimizador propio del `.wasm` publicado (variables compartidas y funciones idénticas unidas), sección Custom `"name"`, **Source Map v3** (`--source-map`), definiciones TypeScript (`--dts`), tree-shaking automático del puente `.mjs` y modo `--release`.
- **Errores claros**: el compilador da un solo error por cada fallo y, si parece sintaxis de otro lenguaje o una errata, dice qué escribir. Al ejecutar, un índice fuera de la lista, una división entre cero, un entero que no cabe, un `assert`, la falta de memoria o una recursión sin fin detienen el programa con [archivo, línea y causa](docs/manual/06-problemas-y-limites.md#problemas-al-ejecutar). La versión publicada muestra solo un código, que se lee con `rtplus error`.
- **Funcional por defecto**: los datos no cambian, se crean otros. El compilador avisa de las variables globales `mut` y de cambiar una lista ajena, y con el [modo estricto](docs/manual/05-comandos.md#modo-estricto) no deja compilar. `rtplus migrate` ayuda a pasar programas antiguos.
- **Seguridad por defecto**: insertar HTML sin filtrar o tocar la memoria directamente [necesita permiso en `rt.toml`](docs/manual/05-comandos.md#seguridad), y `rtplus dev` envía una política de seguridad (CSP) que puedes copiar en tu servidor.
- **CSS separado**: RT+ declara la estructura y el estado; el aspecto va en tu CSS. Las clases y variables del kit empiezan por `rt-` y `--rt-`, y `ui_var` entrega valores calculados. Mira [CSS y RT+](docs/manual/11-css-y-rtplus.md).
- **Backend experimental `--target wasm-gc`** (congelado; usa `wasm`): `struct` (`0x5F`), `array` (`0x5E`), grupos `rec` (`0x4E`) y subtipado (`0x50`/`0x4F`) para structs recursivos, enums/`Option`/`Result`, listas dinámicas y clausuras recolectadas por el GC nativo de V8. Los textos no se liberan.
- **Herramientas integradas**: `rt.toml`, `rtplus new <nombre> [--template app|lib]`, `rtplus test [ruta]` (bloques `test "..." { ... }` en V8), `rtplus prerender` (SSR estático a HTML), `fmt`, `stats`, servidor de desarrollo `dev` con recarga en vivo (SSE), servidor `lsp` completo (`hover`, `definition`, `completion`, `formatting`) y soporte para **VS Code**, **Zed** y **Emacs** (`editors/`).

---

## Tamaños Reales Medidos

| Ejemplo | Modo | `.wasm` | `.mjs` (puente) |
|---|---|---:|---:|
| `tests/fixtures/v0/counter.rt` (contador sin `std`) | Para publicar | **536 B** | **4,691 B** |
| `examples/counter/counter.rt` (con `std/app`) | `--debug` | 14,631 B | 16,942 B |
| `examples/counter/counter.rt` | Para publicar | **11,113 B** | **11,528 B** |
| `examples/tasks/tasks.rt` (varios archivos) | `--debug` | 18,318 B | 17,022 B |
| `examples/tasks/tasks.rt` | Para publicar | **13,366 B** | **11,568 B** |
| `examples/gastos/gastos.rt` (`std/kit`, formulario y tabla) | `--debug` | 78,496 B | 21,428 B |
| `examples/gastos/gastos.rt` | Para publicar | **59,350 B** | **15,038 B** |
| `examples/envios/envios.rt` (herramienta de gestión completa) | `--debug` | 216,973 B | 32,282 B |
| `examples/envios/envios.rt` | Para publicar | **149,749 B** | **22,672 B** |

Tamaños sin comprimir, del 2026-12-23, con `rtplus build --js`. Repítelos con `rtplus stats <archivo.rt>`.

---

## Inicio Rápido

### Requisitos
- **Rust / Cargo** (edition 2024)
- **Node.js v22+** (opcional, para ejecutar las pruebas E2E en V8 y validar `.wasm` en CLI)

### Compilar y ejecutar pruebas

```bash
cargo build --all-targets
cargo test
```

### Probar la app web interactiva (`examples/tasks`) y utilidades v0.5–v0.7

```bash
# Compilar con WAT, puente JS, definiciones TypeScript (.d.mts) y Source Map
cargo run -- build examples/tasks/tasks.rt --out-dir examples/tasks/dist --wat --js --dts --source-map --debug

# Iniciar el servidor de desarrollo con hot-reload automático (SSE)
cargo run -- dev examples/tasks/tasks.rt --port 8080

# Crear un proyecto nuevo con rt.toml y ejecutar sus tests nativos en V8
cargo run -- new mi_app --template app
cargo run -- test mi_app

# Pre-renderizar una SPA a HTML estático (SSR)
cargo run -- prerender examples/shop/shop.rt --entry init --root "#shop-root" --route "/productos"
```

Luego abre `http://127.0.0.1:8080` en tu navegador.

---

## Tour Rápido del Lenguaje

```rust
module app

import "./state.rt" as st
import "std/list"

pub struct Item<T> {
    nombre: str,
    valor: T,
}

fn procesar(xs: [int]) -> (int, str) {
    let total = xs
        |> list_filter(_, |x: int| -> bool { x > 0 })
        |> list_map(_, |x: int| -> int { x * 2 })
        |> list_fold(_, 0, |acc: int, x: int| -> int { acc + x })
    (total, "Total=${total}")
}

export fn run() -> int {
    let (suma, _etiqueta) = procesar([1, -2, 3])
    suma + st.BASE
}

test "procesar filtra negativos y duplica" {
    let (suma, _msg) = procesar([1, -2, 3])
    assert(suma == 8, "1*2 + 3*2 == 8")
}
```

---

## Apps con `std/app` (modelo, update, vista)

```rust
import "std/app"

enum Msg { Inc }

fn update(n: int, msg: Msg) -> int {
    match msg { Msg::Inc => n + 1, }
}

fn view(n: int, send: fn(Msg)) -> VNode {
    ui_btn("primary", "Clics: ${n}", || send(Msg::Inc))
}

export fn init() {
    app_run("#app", 0, update, view)
}
```

- `update` recibe el modelo actual y un mensaje, y devuelve el modelo nuevo. No debe modificar el anterior.
- `view` describe la interfaz a partir del modelo y usa `send` para emitir mensajes.
- `app_run` devuelve `send`, para conectar router, timers o WebSockets.
- `app_run_fx` añade `effect(modelo, mensaje, send)`, que corre después de dibujar (HTTP, `localStorage`, etc.).

El ejemplo completo está en `examples/notes/`:

```bash
cargo run -- dev examples/notes/notes.rt --port 8080
```

---

## Recursión de cola

Una llamada en posición de cola no consume pila, así que puedes recorrer millones de elementos con recursión:

```rust
fn contar(n: int, total: int) -> int {
    if n == 0 { total } else { contar(n - 1, total + 1) }
}
```

Una llamada es de cola cuando su resultado es el de la función sin más operaciones: la última expresión de `if`, `match` o un bloque, `return f(x)`, el lado derecho de `and`/`or` o la última sentencia de una función `void`. Incluye recursión mutua y llamadas a clausuras. `1 + f(x)` no es de cola.

Funciona en `wasm` y `wasm-gc` con [WebAssembly tail calls](https://web.dev/blog/wasmgc-wasm-tail-call-optimizations-baseline), disponible en Chrome 112, Firefox 121 y Safari 18.2 o posteriores. Para navegadores anteriores, compila con `--no-tail-calls` o pon `tail_calls = false` en `rt.toml`.

---

## Referencia de la CLI (`rtplus`)

En proyectos con `rt.toml`, `[archivo.rt]` es opcional para `check`, `build`, `dev`, `stats`, `emit-wat` y `prerender` (toma `entry` del manifiesto).

| Comando | Descripción |
|---|---|
| `rtplus lex <archivo.rt>` | Lista los tokens léxicos con línea y columna |
| `rtplus parse <archivo.rt>` | Imprime el AST parseado |
| `rtplus check [archivo.rt]` | Verifica sintaxis, módulos y tipos, también en los bloques `test` |
| `rtplus emit-wat [archivo.rt] [-o out.wat]` | Emite código textual WebAssembly (`.wat`) |
| `rtplus build [archivo.rt] [opciones]` | Compila a `.wasm` (y opcionalmente `.wat`, `.mjs`, `.d.mts`, `.map`) |
| `rtplus stats [archivo.rt]` | Muestra métricas de DCE, *inlining*, tamaño debug vs release y subsistemas |
| `rtplus fmt <archivo.rt> [--write]` | Ajusta sangría y espacios; conserva comentarios y saltos de línea |
| `rtplus dev [archivo.rt] [--port 8080] [--out-dir dir]` | Servidor HTTP local: recompila al cambiar `.rt`, recarga también al cambiar `.html`/`.css` y sirve `index.html` en rutas de cliente (`/productos`). Reenvía a otro servidor las rutas de `[dev] proxy` en `rt.toml` y envía las cabeceras de seguridad de `[security]` |
| `rtplus new <nombre> [--template app\|lib]` | Crea un proyecto nuevo con `rt.toml`, código inicial y test |
| `rtplus test [ruta] [--timeout 30] [--target t]` | Ejecuta bloques `test "..." { ... }` compilados a WASM en Node.js / V8, con un límite de segundos por bloque |
| `rtplus migrate <ruta> [--write]` | Reúne los avisos de un archivo o una carpeta y añade los `let mut` que faltan |
| `rtplus guide [módulo]` | Resume el lenguaje, o las funciones de un módulo de `std`. Es lo que conviene dar a una IA |
| `rtplus error <código> [--dir carpeta]` | Dice archivo, línea y causa de un código de error de una versión publicada |
| `rtplus prerender [archivo.rt] [opciones]` | Pre-renderiza SSR a HTML estático sobre DOM virtual en Node.js |
| `rtplus lsp` | Inicia el servidor Language Server Protocol (`hover`, `definition`, `completion`, `formatting`) |

### Opciones de `build`
- `-o <ruta>`: ruta de salida exacta del `.wasm`
- `--out-dir <dir>`: directorio de salida para `.wasm`, `.wat`, `.mjs`, `.start.js`, `.d.mts` y `.wasm.map`
- `--wat`: emite también `<modulo>.wat`, el texto del mismo módulo
- `--js`: emite el micro-puente `<modulo>.mjs` con tree-shaking y `<modulo>.start.js`, que carga el programa y llama a `init()`. La página solo necesita `<script type="module" src="./dist/<modulo>.start.js"></script>`
- `--dts`: emite definiciones TypeScript `<modulo>.d.mts` (`RtExports`, `RtModule`, `loadRtModule`)
- `--debug`: añade la sección `"name"` y las ayudas de depuración del puente. No publiques el resultado
- `--release` (por defecto con `wasm`; en `wasm-gc` hay que pedirlo): omite sección `"name"`, muestra los errores como un código (la tabla va a `<salida>-privado/`), conserva las comprobaciones de índices, `assert` y enteros, y genera puente JS mínimo de navegador
- `--no-dce`: desactiva *inlining* y Dead Code Elimination
- `--source-map`: genera Source Map v3 multi-archivo (`<modulo>.wasm.map`). Contiene el código fuente: sin `--debug` se escribe en `<salida>-privado/`
- `--target wasm|wasm-gc`: selecciona el backend: `wasm` (por defecto) o `wasm-gc` (experimental). `--wasm-gc` equivale a `--target wasm-gc`
- `--simd`: compara y busca textos con SIMD de 128 bits
- `--no-bulk-memory`: no usa `memory.copy` ni `memory.fill`
- `--no-tail-calls`: no emite llamadas de cola

`--target` y las tres últimas sirven también en `check`, `dev`, `test`, `emit-wat`, `stats` y `prerender`, y en `[build]` de `rt.toml` (`wasm_gc`, `simd`, `bulk_memory`, `tail_calls`). `js`, `dts` y `source_map` se eligen igual, y `--no-js`, `--no-dts` y `--no-source-map` los apagan una vez. `--strict` y `--no-strict` deciden, en los mismos comandos que `--target`, si los avisos son errores: es el [modo estricto](docs/manual/05-comandos.md#modo-estricto), que `rtplus new` activa. [Todas las claves](docs/manual/05-comandos.md#todas-las-claves). [Navegadores que pide cada una](docs/manual/10-webassembly.md#elegir-las-instrucciones).

### Opciones de `prerender`
- `--entry <fn>`: función exportada a ejecutar (por defecto `init`)
- `--root <selector>`: selector del contenedor raíz (por defecto `#app`)
- `--route <ruta>`: ruta inicial simulada (por defecto `/`)
- `--template <archivo.html>`: inyecta el HTML en `<!--rt-ssr-->` o en el contenedor `id="..."`
- `-o <salida.html>`: escribe el HTML resultante en archivo
- `--target wasm|wasm-gc`: backend a utilizar para el SSR (`wasm-gc` es experimental)

---

## Estructura del Proyecto

- `docs/manual/` — [Manual de usuario](docs/manual/README.md): [por dónde empezar](docs/manual/12-aprender-rtplus.md), instalación, tutoriales, ejercicios, biblioteca estándar, comandos y límites
- `docs/spec.md` — Especificación formal del lenguaje y ABI
- `AGENTS.md` — Guía técnica y contratos internos para mantenedores y agentes
- `CONTRIBUTING.md` — [Guía para colaborar](CONTRIBUTING.md)
- `src/` — Compilador completo en Rust sin dependencias externas
- `editors/vscode/` — Extensión para VS Code: colores y conexión con `rtplus lsp`. Instalación en su [README](editors/vscode/README.md)
- `editors/zed/` — Extensión para Zed: colores, esquema y conexión con `rtplus lsp`. Instalación en su [README](editors/zed/README.md)
- `editors/tree-sitter-rtplus/` — Gramática Tree-sitter, que usa la extensión de Zed
- `editors/emacs/rt-mode.el` — Modo mayor Emacs `rt-mode` con soporte `eglot`
- `examples/math/` — Módulo puro de cómputo WASM
- `examples/counter/` — Contador con `std/app`
- `examples/tasks/` — Tareas con `std/app` en dos archivos: el modelo y la vista
- `examples/studio/` — Notas y gráfica con `std/app` (`std/json`, `std/canvas`, `std/router`, `std/http`)
- `examples/envios/` — Herramienta de gestión: tres niveles de permisos, envíos, facturas con adjuntos, usuarios, dos idiomas, tema oscuro, CSV e impresión, con pruebas de pantalla
- `examples/gastos/` — App pequeña con `std/kit`, `std/form` y `std/table`: es el [segundo tutorial](docs/manual/09-tutorial-gastos.md) del manual
- `examples/grafico/` — Gráfico hecho por una biblioteca de JavaScript, con la sección `[js]` de `rt.toml` ([capítulo 17](docs/manual/17-bibliotecas-de-javascript.md))
- `examples/notes/` — Notas con `std/app`: `update` y `view` puras, efectos aparte (`localStorage`)
- `examples/shop/` — Tienda con `std/app` (`app_run_fx`, `ui_form`, `ui_input`, `ui_keyed`, `attrs`, `http_post_json`, `Json::Float`, History API)
- `tests/e2e_wasm.rs` — pruebas de integración validadas y ejecutadas en Node.js / V8
- `tests/fixtures/` — Pruebas de la biblioteca estándar escritas en RT+

---

## Licencia y autoría

RT+ es obra de Jorge Hernandez. Copyright (c) 2026 Jorge Hernandez, todos los derechos reservados. La licencia es provisional: consulta [LICENSE](LICENSE).
