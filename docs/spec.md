# Especificación del Lenguaje `rt+` (Rufus y Tito Mejorado) — v0.2

`rt+` es un lenguaje con tipos estáticos, diseñado para ser tan claro y accesible como Python, con la disciplina funcional de Gleam/Elm y compilación directa a WebAssembly 1.0 (MVP) y WebAssembly GC sin dependencias externas.

Es multiparadigma, con preferencia por la programación funcional: datos que no cambian, funciones que devuelven otros datos e interfaces declarativas. El estilo imperativo (`let mut`, `while`, `push`) se reserva para cálculos dentro de una función. El lenguaje permite más de lo que recomienda: las variables globales `mut` y los cambios en listas ajenas compilan con un aviso.

### Flujo de compilación

```mermaid
flowchart LR
    Src["archivo.rt + std/*"] --> Load["loader (módulos y namespaces)"]
    Load --> Lex["lexer + parser (AST)"]
    Lex --> Sema["sema (tipos, genéricos, layouts)"]
    Sema --> Opt["opt (const folding, inline, DCE)"]
    Opt --> Wasm["wasm / wasm-gc (.wasm)"]
    Opt --> Js["js_bridge (.mjs + .start.js + .d.mts)"]
```

---

## 1. Estructura Léxica

- Comentarios: `// ...` y `/* ... */` anidados.
- Palabras reservadas: `module`, `import`, `export`, `fn`, `struct`, `enum`, `match`, `const`, `mut`, `let`, `if`, `else`, `while`, `break`, `return`, `and`, `or`, `not`, `as`, `assert`, `panic`, `true`, `false`.
- Operadores y delimitadores nuevos en v0.2: `[`, `]`, `=>`, `..`, `::`, `|>`, `->`.
- Asignación compuesta: `+=`, `-=`, `*=`, `/=`, `%=`. El signo y el `=` van juntos.

---

## 2. Sistema de Tipos

| Tipo `rt+` | Representación WASM 1.0 | Descripción |
|---|---|---|
| `int` / `i32` | `i32` | Entero 32 bits con signo |
| `i64` | `i64` | Entero 64 bits con signo |
| `f32`, `float` / `f64` | `f32`, `f64` | Coma flotante IEEE 754 |
| `bool`, `str`, `void` | `i32` / vacío | Booleano, cadena `[u32 len][UTF-8]`, vacío |
| `struct S { ... }` | `i32` (puntero en arena) o `ref` en WasmGC | Registro inmutable con spread `{ ..s, campo: val }` |
| `enum E { ... }` | `i32` (puntero `[u32 tag][pad][campos...]`) | Tipo suma algebraico con payloads |
| `Option<T>`, `Result<T, E>` | `i32` (tag + payload) | `Some(v)`, `None`, `Ok(v)`, `Err(e)` |
| `[T]` | `i32` (`[u32 len][u32 cap][u32 data_ptr]`) | Lista dinámica con crecimiento 2x |
| `fn(T1, T2) -> R` | `i32` (puntero a cierre `[table_idx][capturas...]`) | Funciones de primera clase y clausuras `|x: int| x + 1` |

---

## 3. Módulos Multi-archivo y Biblioteca Estándar

- Importación de módulos locales: `import "./state.rt"` o `import "@/types.rt"` (resolución topológica con detección de ciclos; `@/` resuelve desde la carpeta de `[build] entry` en `rt.toml`, por defecto `src/`). La ruta es un texto fijo y se resuelve al compilar. Es un error si es absoluta o una URL, si está vacía o tiene caracteres de control, si usa `@/` sin `rt.toml`, si no lleva a un archivo normal `.rt` o si, con `rt.toml`, el archivo real (tras seguir los enlaces simbólicos) está fuera de su carpeta. Los nombres que empiezan por `std/` están reservados.
- Módulos virtuales integrados:
  - `import "std/dom"`: `dom_query`, `dom_create`, `dom_create_in`, `dom_append`, `dom_remove`, `dom_set_text`, `dom_set_int`, `dom_on_click`, `dom_on_click_fn`, `dom_set_click_fn`, `dom_set_input_fn`, `dom_set_keydown_fn`, `dom_set_submit_fn`, `dom_clear_fn`, `dom_get_value`, `dom_set_value`, `dom_flush`.
  - `import "std/ui"`: UI declarativa en WASM (`Attr`, `VNode`, `MountedNode`, `ui_attr`, `ui_el`, `ui_el_attrs`, `ui_leaf`, `ui_btn`, `ui_input`, `ui_form`, `ui_link`, `ui_var`, `ui_keyed`, `ui_mount`, `ui_patch`, `ui_render`) con reconciliación sobre el Command Buffer (`cmd_remove_attr`, `cmd_set_prop_value`, `cmd_set_style`).
  - `import "std/json"`: parser y serializador JSON puro en WASM (`Json`, `Json::Float`, `JsonEntry`, `json_parse`, `json_stringify`, `json_get`, `json_as_str`, `json_as_int`, `json_as_float`, `json_as_bool`).
  - `import "std/map"`: diccionario `StrMap` (`map_new`, `map_set`, `map_get`, `map_has`, `map_remove`, `map_with`, `map_without`, `map_len`).
  - `import "std/canvas"`: Canvas 2D (`canvas_get`, `canvas_clear`, `canvas_fill_style`, `canvas_fill_rect`, `canvas_fill_circle`, `canvas_stroke_line`, `canvas_fill_text`).
  - `import "std/router"`: enrutado SPA por hash y History API (`router_get_hash`, `router_set_hash`, `router_on_change`, `router_get_path`, `router_push`, `router_on_popstate`, `router_query`).
  - `import "std/storage"`: `storage_get`, `storage_set`.
  - `import "std/http"`: `http_get`, `http_request`, `http_send`, `http_post_json`, `http_post_auth`. Conserva `storage_get`, `storage_set`, `raf_request` y `timer_timeout` para programas anteriores.
- **Lo público de `std`** lleva `pub`, también en `pub import rt.x(...)`. Usar lo demás desde un programa es un error. En un programa, `pub` delante de `import rt.x` se admite y no cambia nada: esas funciones siempre se comparten.
- **Nombres anteriores**: `int_to_str`, `float_to_str`, `abs_f64` y las otras siete `*_f64`, `can`, `perf_now`, `timer_timeout` y `router_query_param` funcionan con un aviso que dice cuál usar.

---

## 4. Memoria Dinámica, Cadenas, Command Buffer y Depuración

- **Bucles**: `while cond { ... }`, `for item in lista { ... }` y `for i in a..b { ... }`, con `break` y `continue`. En el último, `a` y `b` son `int`, se evalúan una vez, en ese orden, e `i` va de `a` a `b - 1`. `a..b` no es un valor: solo existe en `for`.
- **Asignación**: `x = v` cambia una variable `let mut` o una global `mut`. `x += v`, `-=`, `*=`, `/=` y `%=` equivalen a `x = x + (v)` y sus variantes, con las mismas comprobaciones y el mismo código, solo si `x` es un número. Son instrucciones: no dan un valor. No se asignan campos ni posiciones de una lista.
- **Arenas (`pay-as-you-go`)**: `arena_mark()`, `arena_reset()`, doble arena (`arena_use_temp()`, `arena_use_main()`, `arena_reset_temp()`, `arena_used()`, `arena_temp_used()`), crecimiento automático vía `memory.grow`.
- **Recolector (los dos targets)**: en `wasm` libera todo el montón; en `wasm-gc`, los textos, que están en memoria lineal, porque lo demás lo recoge el navegador. Marca y barrido conservador, sin mover bloques. Lo inicia el puente en una microtarea, cuando no hay ninguna función WASM a medias, si lo reservado desde la última limpieza supera `max(4 MB, 2 × memoria viva)`. En un módulo sin callbacks lo inicia además, sin esperar, al acabar la llamada más externa a `mod.exports`.
  - **Raíces**: datos estáticos, globales, callbacks de eventos del DOM, temporizadores, `http`, `router`, `ws` y `requestAnimationFrame`; resultados de `writeStr`; valores del montón que devuelve `mod.exports` o que recibe un `import` del usuario.
  - **Se omite** si el módulo no tiene callbacks y exporta una global del montón o si usa `arena_*`, `mem_load_*` o `mem_store_*`. No se activa sin `loadRtModule` ni con `extraImports.rt`.
  - Un puntero obtenido de `instance.exports` solo es válido hasta el final del evento. En un módulo sin callbacks, leer `mod.instance` desactiva la limpieza.
  - `dom_remove(h)` suelta los eventos de ese elemento, que dejan de dispararse.
- **Máximo de memoria**: el módulo lo declara, 512 MB o `[build] max_memory`. Con recolector, el montón usa hasta 3/4 y el resto queda para limpiar. Si una reserva no cabe, se avisa con `rt.__rt_trap(-2, 0, 0)`, y el puente busca la línea en la pila de llamadas, o `unreachable` si el módulo no importa nada de `rt`. En `wasm-gc` el máximo solo cuenta los textos: lo demás lo guarda el navegador.
- **`rt.app_try(draw, undo, again)`**: si `draw` falla llama a `undo` y relanza el error. Si `undo` también falla por memoria, limpia en una microtarea y llama a `again`.
- **Cadenas dinámicas**: `+`, `==`/`!=` UTF-8, `"${n}"`, `str_len`, `str_byte`, `str_slice`, `str_index_of`, `str_contains`, `str_starts_with`, `str_trim`, `str_to_int`, `str_to_float`, `char_to_str`, `str_concat([str])`.
- **Listas**: `[a, b, c]`, `len(xs)`, `push(xs, v)`, `pop(xs)`, `remove_at(xs, i)`, `clear_list(xs)`, `xs[i]`, `set_at(xs, i, v)`. `push`, `pop`, `remove_at`, `clear_list` y `set_at` cambian la lista, que se comparte por referencia. El compilador avisa, sin dar error, si la lista no se creó en la misma función, si también está en otra variable o en otro dato, si pudo guardarla una función que llegó en una variable, si es una variable local declarada sin `mut` y si se declara una global `mut`. También avisa si el modelo de `app_run` o `app_run_fx` lleva una caja `Ref`. `map_set` y `map_remove` siguen las mismas reglas.
- **Otros avisos**: un `Result` que no se lee, un valor que se calcula y no se usa (salvo el que devuelve una función del programa), una línea detrás de `return`, `break` o `continue`, y un caso de `match` detrás de otro que acepta cualquier valor.
- **Modo estricto**: con `[check] strict = true` en `rt.toml` o `--strict`, los avisos son errores en todos los comandos y en el editor. `--no-strict` lo desactiva una vez. No cambia el `.wasm`.
- **Command Buffer DOM**: `cmd_begin()`, `cmd_set_text(h, s)`, `cmd_set_int(h, v)`, `cmd_set_html(h, s)`, `cmd_add_class(h, c)`, `cmd_remove_class(h, c)`, `cmd_set_attr(h, k, v)`, `cmd_clear(h)`, `cmd_create_append_text(p, tag, text, cls)`, `cmd_flush()`.
- **Depuración y Optimización**:
  - `assert(cond, "msg")` y `panic("msg")` con archivo, línea y columna (`rt.__rt_trap`). Con `--release`, un código.
  - Sección Custom `"name"` en modo debug (`--debug`); la versión para publicar la omite y aplica tree-shaking estricto en `.mjs`.
  - `--source-map` genera Source Map v3 (`<modulo>.wasm.map`).
  - `wasm-gc`, el target por defecto, emite tipos `struct` (`0x5F`) y `array` (`0x5E`) nativos de WebAssembly GC.

## Extensiones v0.5

- **Diagnósticos y Source Maps multi-archivo**: `Span.file_id` identifica el archivo de origen; `Diagnostics::render_all_files` muestra la ruta y línea exacta del módulo importado, y Source Map v3 codifica `src_idx = file_id` en VLQ.
- **Namespaces y visibilidad (`pub`)**: `import "./mod.rt" as alias` expone únicamente los símbolos marcados con `pub` (`pub fn`, `pub struct`, `pub enum`, `pub const`, `pub mut`) mediante `alias.simbolo`, `alias.Tipo { ... }` y `alias.Enum::Variante`. Los símbolos de un módulo importado solo con alias se renombran higiénicamente (`m<file_id>__<nombre>`). Cada archivo se carga una sola vez, aunque lo importen varios con alias distintos o sin alias, así que su estado y sus tipos son únicos. Entre módulos importados sin alias, un nombre repetido se renombra igual en todos menos en uno, y cada archivo resuelve primero lo suyo, luego lo `pub` y luego el import más directo; usar un nombre que sigue siendo ambiguo es un error, y dos `export` iguales también. Un alias solo existe en el archivo que lo declara; usar el mismo para dos módulos en un archivo es un error.
- **Ergonomía**:
  - `continue` en bucles `while` y `for..in`.
  - Interpolación de cadenas `"hola ${expr}"` (con escape `\${`).
  - Tuplas `(A, B)`, acceso posicional `.0`/`.1` y desestructuración `let (a, b) = expr`.
  - Patrones `match` anidados (`Some(Boxed::Val(42))`) con evaluación cortocircuitada en WASM.
- **Genéricos monomorfizados y `std/list`**: `struct S<T>`, `enum E<T>` y `fn f<T>(...)` se monomorfizan por cada combinación concreta de tipos. `import "std/list"` provee `list_map`, `list_filter`, `list_fold`, `list_any`, `list_find` y `list_reverse`.
- **Inferencia de parámetros de tipo**: se deducen de los argumentos, también cuando van dentro de un `struct` o `enum` genérico (`fn f<T>(c: Caja<T>)`). Si nada los fija, hay que escribirlos: `f<T>(...)`, `Enum<T>::Variante`.
- **Inferencia de parámetros en lambdas**: `|x| ...` toma el tipo de `x` de la función que espera su contexto. En una llamada genérica se deduce de los argumentos que no son lambdas, después de las lambdas anteriores y, si aún falta, del tipo que se espera del resultado. Si no se puede deducir, es un error. En `fn` los tipos son obligatorios.
- **Inferencia de retorno en lambdas**: una lambda sin `->` toma el tipo que espera su contexto; si ese tipo depende de un parámetro genérico sin deducir, lo fija su primer `return` o su cuerpo. Un cuerpo que no coincide con el retorno es un error.
- **Exhaustividad de `match`**: se comprueba por columnas de patrones, también en patrones anidados y con varios campos.
- **`nombre < a, b > (c)`**: con espacios a ambos lados de `<` y solo nombres dentro se lee como comparación, salvo que `nombre` sea un genérico del mismo archivo.
- **Textos desde JavaScript**: si una función exportada recibe `str`, el módulo exporta `__rt_alloc_str` y `loadRtModule` devuelve `writeStr(texto)`.
- **Sistema de proyectos y tests nativos**: manifiesto `rt.toml`, `rtplus new <nombre> [--template app|lib]` y `rtplus test [ruta] [--timeout s] [--target t]` que ejecuta bloques `test "..." { ... }` compilados a WASM en Node.js/V8 (omitidos en builds de producción; `check` y el LSP sí los revisan).
- **Arranque de la página**: `dev` y `build --js` emiten `<modulo>.start.js`, un ES Module que carga `<modulo>.wasm` con `loadRtModule` (ruta relativa a `import.meta.url`) y llama a la función exportada sin parámetros `init` o, si no existe, `main`. Sin ninguna, `build` no lo emite; `dev`, y `build` si ya había uno, escriben un módulo que lanza un error que lo explica.
- **Módulos de JavaScript**: `[js] nombre = "archivo.js"` en `rt.toml` indica el ES Module con las funciones de `import nombre.f(...)`. `.start.js` lo importa y lo pasa a `loadRtModule` como `js: { nombre }`. El puente convierte los valores: `int`, `float`, `i64` (`bigint`), `bool`, `str` y, solo como parámetro, `fn()`, `fn(int)`, `fn(bool)` y `fn(str)`. Otro tipo es un error de compilación, y un valor de JavaScript que no encaja lanza `TypeError`. Con `extraImports`, las funciones reciben los valores sin convertir.

## `std/app`: modelo, update, vista

`import "std/app"` (incluye `std/ui`) provee:

- `app_run<M, G>(selector: str, init: M, update: fn(M, G) -> M, view: fn(M, fn(G)) -> VNode) -> fn(G)`
- `app_run_fx<M, G>(selector, init, update, view, effect: fn(M, G, fn(G))) -> fn(G)`

`M` es el modelo y `G` el mensaje. Cada `send(msg)` llama a `update`, dibuja con `view` y después ejecuta `effect` con el modelo nuevo. El modelo nuevo se guarda solo después de dibujarlo: si `update`, `view` o el dibujo fallan, se conservan el modelo y la pantalla anteriores, y el error sigue su curso. El dibujo va dentro de `rt.app_try(draw, undo)`; `undo` vacía la raíz y vuelve a dibujar el modelo anterior. Si falla el evento `input` o `change` de un campo, el puente le devuelve el último valor aceptado. El runtime guarda el estado, así que la app no necesita globales `mut`. La inmutabilidad del modelo es una convención: el compilador todavía permite `push` o `set_at` sobre sus listas.

### Componentes con estado propio: `std/part`

`app_part<P, S, G>(part: Part<P, S, G>, key: str, props: P) -> VNode` pone en la vista un componente con su `init`, `update`, `view`, `effect` y `stop`.

- **Identidad**: el dueño (la app u otro componente), `name` y `key`. Dos iguales en un mismo dibujo detienen el programa antes de tocar la pantalla, y la consola dice el nombre y la clave. Si los tipos cambian, es otro componente.
- **Dibujo**: `app_part` deja una marca en la vista y `app_run_parts`, que sustituye a `app_run_fx`, la cambia por lo que dibuja el componente antes de `ui_render`. Un mensaje a un componente vuelve a dibujar toda la app.
- **Estados**: se guardan a la vez que el modelo, cuando el dibujo ya está en pantalla. Un fallo los conserva a todos. El compilador avisa si el estado lleva una caja `Ref`; en los `props` sí puede ir.
- **Cierre**: un componente que ya no aparece recibe `stop(estado)` después del dibujo y antes de `effect`. Los mensajes que le lleguen más tarde se ignoran. Si un `stop` falla, los demás y `effect` se ejecutan igual, y después sale el primer error.
- **Límites**: el nodo no admite atributos ni eventos, solo `ui_keyed`.

## Ámbito de nombres

Un nombre local (parámetro, `let`, variable de `for`, patrón de `match` o parámetro de lambda) oculta al símbolo global o del módulo con el mismo nombre, y a un alias de `import`. Excepción al llamar: si la local no es una función, `nombre(...)` llama a la función global, así que `let len = len(xs)` sigue permitiendo `len(ys)`.

## Límites de `int` y listas globales

`str_to_int` devuelve `None` si el texto no cabe en `int` (i32), y `json_parse` lo lee como `Json::Big(i64)`, y solo devuelve `Err("entero fuera de rango")` si tampoco cabe en `i64`. Un literal fuera de rango es un error de compilación, también en patrones de `match`. Cada variable global inicializada con `[]` tiene su propia lista.

## Comprobaciones en ejecución

En los dos targets, en debug y en `--release`:

- `xs[i]` y `set_at` con un índice fuera de la lista detienen el programa.
- `+`, `-`, `*` y el cambio de signo de `int` e `i64` se detienen si el resultado no cabe, igual que `i64 as int`. Los desplazamientos y las operaciones de bits no se comprueban.
- `/` y `%` de enteros se detienen si el divisor es cero, `/` también si el resultado no cabe, y `as int` o `as i64` si el decimal no cabe o es `NaN`. Un divisor `0` escrito tal cual es un error de compilación.
- El aviso pasa por `rt.__rt_trap(msg, línea, lugar)`. `lugar` lleva la columna en los 16 bits bajos y el número de archivo en los altos. `msg` es el puntero a un texto o un código: `-1` no cabe en `int`, `-2` falta de memoria, `-3` índice fuera de la lista (target `wasm`), `-5` división entre cero, `-6` no cabe en `i64`, `-7` y `-8` decimal que no cabe en `int` o `i64`, y `0` índice en `wasm-gc`. Con `-4` no se detiene nada: `línea` y `lugar` son el índice y la lista del aviso `-3` que viene detrás.
- Con `--release`, `rt.__rt_trap(tipo, número, 0)` recibe el número de la comprobación; `tipo` es `-3` en un índice, `-2` si falta memoria y `0` en lo demás. El mensaje es `código NÚMERO-COMPILACIÓN`, en hexadecimal, y en un índice, con el target `wasm`, lleva detrás `:índice/tamaño`. `CompileOutput.error_codes` tiene la tabla. `rtAt` queda vacío, y `rtLine` y `rtCol` no existen. Los textos de `assert` y `panic` no llegan al `.wasm`.
- **Pila de llamadas**: el `.mjs` lleva una tabla (`CALLS`, `NAMES`) con la línea de cada llamada del programa y el nombre de las funciones recursivas. Con ella convierte los marcos `wasm-function[N]:0x…` en archivo y línea para la recursión sin fin, la falta de memoria y los avisos. El `.wasm` no cambia. Safari no da la posición: ahí la línea es la de la función. Una función que acaba llamando a otra (`return_call`) ya no está en la pila, y se señala la que la llamó.
- **Pila de llamadas con `--release`**: `CALLS` solo lleva posiciones, y cada función y cada llamada es un número de la tabla de `error_codes`. El código lleva detrás `:M` y el tope en MB si falta memoria (`sin memoria, código 1C-A91C3F:M512`), `:R` y el número de la función que se repite en la recursión sin fin, o `:E` si falta un elemento.
- **Elementos que faltan**: `dom_set_text`, `dom_set_int`, `dom_set_float`, `dom_set_html`, `dom_add_class`, `dom_remove_class`, `dom_on_click` y `dom_on_input` avisan con `console.warn`, una vez por `id`, si al acabar lo que se ejecuta el elemento sigue sin existir. No avisan con `env.simulated`, que usan `rtplus test` y `prerender`.
- **Variables por función**: más de 50 000, contando parámetros y las que añade el compilador, es un error de `build` y `test`, porque ningún navegador carga ese `.wasm`. `check` no lo detecta.
- El error de JavaScript lleva `rtWhy` (la causa), `rtAt` (`archivo:línea:columna`, `archivo:línea` o vacío), `rtLine` y `rtCol` (números; `rtCol` es 0 si no se sabe) y `rtMemory`. Los nombres de archivo son relativos a la carpeta del principal.
- Las cuentas no añaden ese import si el módulo no usa nada de `rt`: sin él, el error es el de WebAssembly.
- La recursión sin fin conserva el `RangeError` del navegador, con el mensaje cambiado si se llama con `loadRtModule`.
- En el inicializador de una global, un resultado que no cabe es un error de compilación.

En `wasm-gc` el error de un índice no dice la posición pedida ni el tamaño de la lista.

El puente no pone atributos que empiecen por `on`, `srcdoc` ni valores `javascript:`, `vbscript:` o `data:text/html`; quita el atributo y escribe un error en la consola. Un nombre que empiece por `--` es una variable CSS: va a `style.setProperty`, no a un atributo. Las etiquetas `script` y `base` se cambian por `template`, con un error en la consola.

## Permisos y seguridad

`dom_set_html` y `cmd_set_html` no filtran nada, y `mem_load_*` y `mem_store_*` no comprueban la dirección. Usarlas, guardarlas como valor o exportarlas es un error de compilación sin `[security] allow = ["html"]` o `["memory"]` en `rt.toml`; declarar el import, no. `arena_*` no necesita permiso.

`rtplus dev` envía `Content-Security-Policy` con `csp = "strict"`, `Content-Security-Policy-Report-Only` con `"report"` (el valor por defecto) y ninguna con `"off"`. `csp_add` añade fuentes a la política. Las respuestas del proxy no se tocan.

`std/json` escribe y lee los decimales con `rt.text_float` y `rt.text_to_float`, que conservan el valor exacto.

## Patrones de `match`

- `p1 | p2` acepta cualquiera de los dos, también dentro de otro patrón: `F::Rect(1 | 2, _)`. Todas las alternativas deben dar los mismos nombres con los mismos tipos.
- `patrón if condición => ...`: la condición ve los nombres del patrón. Un brazo con condición no cuenta para la exhaustividad.
- Un identificador suelto que empieza en minúscula es la variante de ese nombre si el tipo la tiene; si no, guarda el valor. Si empieza en mayúscula, siempre es una variante.
- `return`, `break` y `continue` pueden ser el cuerpo de un brazo sin llaves.
- Un nombre no puede aparecer dos veces en un patrón.

## Nombres y repeticiones

Los identificadores admiten letras Unicode (`año`, `Niño`). Son errores de compilación los campos, variantes, parámetros y parámetros de tipo repetidos, dos exportaciones con el mismo nombre, exportar `memory` o un nombre que empiece por `__rt_`, y un `struct` o `enum` del que no se puede construir ningún valor (`struct N { next: N }`).

## Constantes globales

El valor inicial de una global puede ser un literal, `None`, `[]` o una expresión con literales y constantes declaradas antes: aritmética, comparaciones, `and`/`or`/`not`, `as`, `+` de textos e interpolación. Se calcula al compilar, con el mismo resultado que al ejecutarse; dividir entre cero es un error.

## Orden de evaluación

Los operandos, argumentos y campos se evalúan de izquierda a derecha, en el orden en que están escritos. En `P { ..base, b: f(), a: g() }` van `base`, `f()` y `g()`.

## Funciones genéricas como valor

El nombre de una función genérica vale como valor donde el contexto fija sus tipos: `let f: fn(int) -> int = id` o `list_map(xs, id)`. Sin contexto es un error.

## Números y textos

`"${x}"` admite `int`, `i64`, `f32`, `float`, `bool` y `str`. `str_to_float` acepta signo, decimales y exponente (`-1.5e3`). `char_to_str(n)` devuelve en UTF-8 el carácter `n`; si `n` no es un carácter Unicode, devuelve U+FFFD. `<`, `<=`, `>` y `>=` ordenan textos por sus bytes UTF-8, que es el orden de sus caracteres Unicode. Una expresión admite hasta 10 000 niveles de anidación.

## Funciones integradas con el mismo nombre

Una función del programa llamada como una integrada (`len`, `str_trim`...) la sustituye solo en los archivos que la ven: el suyo y los que lo importan sin alias. La biblioteca estándar sigue usando la integrada.

## `rt.toml`

Se lee la parte de TOML con secciones, textos de una línea, números, `true` y `false`, listas y tablas en línea; listas y tablas pueden ocupar varias líneas. Una sección o clave desconocida, una clave repetida y un texto sin comillas son errores. `entry` no puede salir de la carpeta del proyecto, tampoco por un enlace simbólico.

## Proxy de desarrollo

`rtplus dev` reenvía a otro servidor las rutas de `rt.toml`: `[dev] proxy = { "/ruta" = "http://host:puerto" }`, o una tabla `[dev.proxy]` con una ruta por línea. El prefijo cubre segmentos completos (`/api` no cubre `/apis`) y gana el más largo. Se conservan método, ruta, cabeceras (también `Host`), cuerpo y respuesta; una ruta en el destino se antepone. Admite WebSocket y respuestas progresivas, no `https`.

## Referencias: `std/ref`

`Ref<T>` es una caja mutable con un solo valor: `ref_new`, `ref_get`, `ref_set` y `ref_update`. Asignarla, pasarla como argumento o capturarla copia la referencia, no el contenido. No hay punteros ni cajas vacías. Se guarda como un `struct` con una lista de un elemento, así que no necesita instrucciones de WebAssembly nuevas y el recolector libera también los ciclos. No se puede convertir a JSON ni usar en el valor inicial de una global.

## Argumentos vacíos en funciones genéricas

`None` y `[]` toman su tipo del parámetro si ya se conoce, por los tipos escritos (`f<Option<P>>(None)`) o por un argumento anterior (`ref_set(r, None)`).

## Texto `.wat`

`--wat` y `emit-wat` desensamblan el `.wasm` emitido, así que contienen el módulo completo en ambos targets, con las funciones auxiliares. Los caracteres que WAT no admite en un identificador se escriben con su código: `año` es `$a<f1>o`.

El texto del target `wasm` se ensambla con `wat2wasm` (WABT 1.0.42) y da el mismo módulo, sin la sección `"name"`. Esa versión de WABT no admite los grupos `rec` de `wasm-gc`.

## Igualdad

`==` y `!=` comparan por contenido en ambos targets. Para `struct`, `enum`, `Option`, `Result`, tuplas y listas el compilador genera una función `__rt_eq_<tipo>` por cada tipo comparado (solo si se usa). Comparar un tipo que contiene funciones es un error de compilación. Las cajas `Ref<T>` de `std/ref` se comparan por identidad, también dentro de otro tipo y aunque guarden funciones. `f32` y `f64` siguen IEEE 754: `NaN != NaN`.

## Formato

`rtplus fmt` y el formateo del LSP solo cambian sangría y espacios, y dejan como máximo una línea en blanco. No reescriben expresiones, así que conservan comentarios, paréntesis, argumentos de tipo, `|>` y los saltos de línea del autor.

## Llamadas de cola

Las llamadas directas e indirectas en posición de cola se emiten como `return_call` (`0x12`) y `return_call_indirect` (`0x13`) en ambos targets. En `wasm`, las llamadas a un import son siempre `call`. Están activas por defecto; `--no-tail-calls` (`CompileOptions::tail_calls`) vuelve a `call`. Los módulos que las usan requieren un motor con la propuesta *tail call*, así que ya no son WebAssembly 1.0 estricto. Tampoco lo son los que copian textos o listas: usan `memory.copy` y, con recolector, `memory.fill`, salvo con `--no-bulk-memory`.

## Características opcionales

`CompileOptions::features` decide qué instrucciones puede usar el código auxiliar (`src/codegen/text_ops.rs`) en los dos targets. Apagadas, no aparecen en el módulo.

| Característica | Por defecto | Efecto |
|---|---|---|
| `bulk_memory` | Sí | `memory.copy` y `memory.fill`. Sin ella, bucles de 8 bytes, o de 16 con `simd` |
| `simd` | No | `v128` en `__rt_str_eq`, `__rt_str_starts_with` y `__rt_str_index_of`. No lee fuera del texto |

Junto con el target (`wasm_gc`) y las llamadas de cola (`tail_calls`), se eligen en `[build]` de `rt.toml` y con `--[no-]bulk-memory`, `--[no-]simd`, `--[no-]wasm-gc` y `--[no-]tail-calls`. `WasmFlags` aplica la línea de comandos sobre `rt.toml`.

## Extensiones v0.6 (Ola 3)

- **Backend `--target wasm-gc`** (target por defecto; `--target wasm` / `--no-wasm-gc` selecciona el modo en memoria lineal):
  - Grupo `rec` (`0x4E`) y subtipado (`0x50`/`0x4F`) para `struct` (incluyendo recursivos), tuplas, `enum`, `Option<T>`, `Result<T, E>`, listas dinámicas `[T]` (`push`, `pop`, `remove_at`, `clear_list`, `set_at` con `array.new_default` / `array.copy`) y entornos de clausura (`$EnvBase` + `table.get` + `call_ref`/`return_call_ref` + `__rt_invoke_*`), recolectados automáticamente por V8. Soporta `max_memory`, comprobación de enteros, códigos de error `--release`, tabla `CALLS`, `[js]`, `std/part`, `std/combo` y `std/task`.
  - Modelo híbrido: `StringPool`, cadenas dinámicas `str` (las libera el recolector: `__rt_gc_begin` marca desde las globales, `__rt_gc_visit(anyref)` desde lo que guarda JavaScript y `__rt_gc_end` recorre las estructuras) y Command Buffer DOM (`16..1024`) permanecen en memoria lineal para mantener compatibilidad 100% con el puente `.mjs`.
- **Reconciliación *keyed* real en `std/ui`**: `dom_insert_before(parent, child, ref_child)` en `std/dom` y el puente `.mjs`; `ui_patch` detecta hijos con `key != ""` y reutiliza/mueve nodos DOM existentes conservando su identidad y estado interno. Los nodos que ya están en orden no se mueven, y si se mueve el que tiene el foco, el puente se lo devuelve. Cada hijo nuevo toma el primer nodo libre con su misma clave y etiqueta; si no es el primero libre, se busca en un índice por *hash*, así que el coste crece en proporción al número de hijos.
- **Nuevos módulos estándar web**:
  - `import "std/math"`: constantes `PI`, `TAU`, `E`, instrucciones WASM nativas (`math_abs`, `math_sqrt`, `math_floor`, `math_ceil`, `math_round`, `math_trunc`, `math_min`, `math_max`, `math_clamp`) y trigonometría/potencias (`math_sin`, `math_cos`, `math_tan`, `math_atan2`, `math_pow`, `math_log`, `math_exp`, `math_random`).
  - `import "std/time"`: `time_now_ms`, `time_perf_ms`, `time_format_iso`, `time_set_timeout`, `time_set_interval`, `time_clear_timer`, `raf_request`.
  - `import "std/ws"`: `ws_connect`, `ws_send`, `ws_close`, `ws_ready_state`.

## Extensiones v0.7 (Ola 4)

- **LSP Completo (`rtplus lsp`)**: `publishDiagnostics` multi-archivo, `hover`, `definition` (navegando entre módulos importados vía `Span.file_id`), `completion` (contexto `alias.` solo símbolos `pub`, campos de `struct`, locales y keywords), `codeAction` (añadir `mut` o un `import` de `std`, corregir una errata) y `formatting`.
- **Generador TypeScript `.d.mts` (`--dts`)**: `rtplus build ... --dts` emite `<modulo>.d.mts`, que es el que TypeScript busca para `<modulo>.mjs`, con `RtExports`, `RtEnvOptions`, `RtModule`, `loadRtModule`, `createRtImports` y `readStr` para integración directa en Astro, React, Angular, Next.js o Vite.
- **Editores (`editors/`)**: extensión VS Code (`editors/vscode/`, colores y cliente de `rtplus lsp`), extensión Zed (`editors/zed/`, con la gramática de `editors/tree-sitter-rtplus/`) y modo mayor Emacs (`editors/emacs/rt-mode.el` con `eglot`).
- **Pre-renderizado SSR (`rtplus prerender`)**: ejecuta una app `rt+` en Node.js sobre un DOM virtual serializable a HTML estático (`--entry`, `--root`, `--route`, `--template`, `-o`).
- **Optimizaciones avanzadas (`opt.rs`)**: plegado extendido de constantes (`i64`, `f64`, `if true`/`if false`, simplificación `and`/`or`) e *inlining* de funciones privadas pequeñas antes del DCE.
- **Código publicado (`shrink.rs`)**: con `--release` y target `wasm`, quita el código que no se ejecuta y los valores que nadie lee, da el mismo sitio a variables que no se usan a la vez y une las funciones idénticas. No cambia ningún resultado ni ninguna comprobación.

## Extensiones v0.8

- **Eventos de `std/ui`**: `VNode.events: Option<[UiEvent]>`. Cada `UiEvent` tiene `spec` (tipo de evento y, tras saltos de línea, las teclas que atiende), `flags` (`1` cancela la acción del navegador, `2` detiene la propagación, `4` navegación de `ui_link`, `8` casilla de `ui_checkbox`, `16` diálogo, `32` filas visibles de `table_view`) y `cb: fn(str)`. El puente guarda un evento por posición de la lista. El texto es el valor del campo en `change` e `input` (`"true"`/`"false"` en casillas y botones de opción), la tecla en `key*`, `scrollTop` en `scroll` y vacío en el resto.
- Un evento que el navegador dispara porque el dibujo quita o mueve un elemento no llama al programa.
- **`ui_link`** cancela la navegación solo en un clic normal, sin teclas, a una dirección del mismo origen que no empiece por `#` y sin otro `target`. Con teclas o el botón central no llama a `on_click`.
- **Atributo `checked`**: `cmd_set_attr` y `cmd_remove_attr` cambian también la propiedad.
- **`http_send`**: `on_done` recibe `HttpResponse { status, headers, body }` también con códigos de error; `status` es `0` si no hubo respuesta completa.
- **`std/text`**: `str_lower`, `str_upper`, `str_split`, `str_join`, `str_replace`, `str_ends_with`. **`std/list`**: `list_sort`, estable; `list_add`, `list_concat`, `list_set`, `list_remove` y `list_slice` devuelven una lista nueva.
- **`rtplus test`** usa el puente real con un navegador simulado: reloj fijo que empieza el 2026-01-01, almacenamiento vacío y red sin conexión en cada prueba. `std/test` añade `test_http`, `test_wait` y `test_sent_body`; llamarlas fuera de `rtplus test` lanza un error de JavaScript. Los imports de `std/test` y `std/text` que no se usan no llegan al `.wasm`.

## Extensiones v0.9

- **Módulos nuevos**: `std/api`, `std/auth`, `std/form`, `std/table` y `std/format`. `std/router` añade `route_match`, `route_param`, `route_is`, `route_guard`, `route_back`, `router_query`, `router_replace`, `url_encode` y `url_decode`. `std/json` añade `json_str`, `json_int`, `json_float`, `json_bool`, `json_list` y `json_entry`.
- **`std/task`**: `task_run`, `task_run_progress` y `task_run_file` ejecutan una función `fn(str) -> str` sin capturas en un Web Worker, con otra instancia del módulo. La entrada y la salida se copian como bytes UTF-8; no hay memoria compartida. En una tarea solo existen los imports `rt` que calculan (`TASK_SAFE` en `js_bridge.rs`); los demás lanzan un error. La directiva `trusted-types` de la política de seguridad permite `rt-task`, que solo da la dirección del propio `.mjs`.
- **`ui_dialog`** crea un `<dialog>` y lo abre con `showModal()` al terminar el dibujo (`flags` `16` en `UiEvent`). Al quitarlo de la vista se llama antes a `close()`, que devuelve el foco.
- **Imports `rt` nuevos**: `http_start(method, url, headers, body, timeout_ms, cb) -> int` y `http_abort(id)`; el estado es `-1` si se agota el tiempo, y una petición cancelada no llama a `cb`. `fmt_number`, `fmt_money` y `fmt_date` usan `Intl`. `format_money` pasa los importes desde 10^15 como texto (`fmt_money_big`), para no perder céntimos. `dom_focus`, `page_title`, `page_warn`, `router_replace`, `text_url_encode`, `text_url_decode` y `text_query_decode`.
- Los imports `test_*`, `text_*`, `fmt_*`, `page_*`, `router_replace`, `http_start`, `http_abort` y `dom_focus` que no se usan no llegan al `.wasm`.
- **`rtplus test`** simula también la página y la dirección. La zona horaria es UTC. `std/test` añade `test_http_after`, `test_sent_count`, `test_go`, `test_path`, `test_click`, `test_type`, `test_key`, `test_text`, `test_value`, `test_attr`, `test_count` y `test_focused`.

## Extensiones v0.10

- **`json struct` y `json enum`**: `json` es una palabra clave solo delante de `struct` o `enum`. Por cada tipo `T` se crean `t_to_json(v: T) -> Json` y `t_from_json(j: Json) -> Result<T, str>`, con el nombre del tipo en minúsculas y guiones bajos (`EnvioNuevo` da `envio_nuevo_to_json`), y con el mismo `pub`. El archivo importa `std/json` por sí solo.
  - `campo: T as "otro"` y `Variante as "texto"` fijan el nombre en JSON. Sin `as` se usa el del código.
  - Tipos admitidos: `int`, `i64`, `float`, `bool`, `str`, `Json`, listas, `Option` y otros tipos `json`. No admite genéricos, tuplas, funciones ni variantes con datos.
  - Al leer, un `Option` ausente o `null` es `None`, lo que sobra se ignora y lo que falta es un error con su ruta: `clientes[2].id: falta`. Al escribir, `None` es `null`.
- **Módulos nuevos**: `std/decimal`, `std/i18n`, `std/kit`, `std/csv`, `std/file` y `std/report`. `std/auth` añade `auth_can`, `route_need` y `route_allowed`; `std/form`, `form_lock` y `form_locked`; `std/api`, `api_decode` y `api_stop`; `std/table`, `table_labels_en`; `std/format`, `format_relative` y `format_size`.
- **`std/combo`**: `combo_view` es un componente con estado propio (`std/part`), así que una app que lo usa lleva `app_run_parts`. Usa el import `page_reveal(id)`, que desplaza lo justo para que se vea un elemento.
- **`FormField`** tiene un campo más, `locked: bool`.
- **`std/form`** añade `rule_api`, `form_effect`, `form_checking` y `form_busy`. `FormMsg` tiene una variante más, `Checked(str, str)`; `FormField`, los campos `remote` y `checking`; `Form`, `waiting`, `checks`, `calls` y `checking_label`; `FormRule`, `remote`. Un `match` sobre `FormMsg` sin `_` debe añadir la variante, y estos tipos se crean con `form_new`, `form_field` y las funciones `rule*`.
- **Imports `rt` nuevos**: `file_upload`, `file_text`, `file_url`, `file_release`, `file_save`, `page_style`, `page_theme`, `page_print`, `page_langs`, `page_set_lang`, `page_report`, `page_report_note`, `fmt_decimal`, `fmt_plural` y `fmt_relative`. Los que no se usan no llegan al `.wasm`.
- En un campo de archivo, y en `drop`, el texto del evento es una línea por archivo con número, tamaño, tipo y nombre separados por tabuladores. El `File` se queda en JavaScript hasta `file_release`.
- **`readStr`** conserva la marca U+FEFF al principio de un texto. Antes se perdía al pasar a JavaScript.
- **`rtplus test`**: `test_file` elige un archivo, `test_saved_file` da el último descargado y los selectores alcanzan también `html`. El idioma del navegador es `es-MX`.
- **`std/date`**: `Date { year, month, day }`, un día del calendario gregoriano entre los años 1 y 9999, y las funciones `date_*`. Las cuentas se hacen en RT+ con el número de día, sin zonas; solo `date_today` y `date_of` piden la zona, con el import `rt.fmt_day(ms, zone) -> str`, que da `AAAA-MM-DD`, o vacío fuera de esos años.

## Extensiones v0.11

- **HTML5 en `std/kit` y `std/ui`**: `std/ui` añade `ui_bool_attr`, `ui_data` y `ui_aria`; el runtime DOM sincroniza propiedades booleanas (`checked`, `selected`, `muted`, `open`), soporta MathML (`http://www.w3.org/1998/Math/MathML`) y eventos `toggle`. `std/kit` añade `kit_html`, `kit_html_leaf`, `kit_attr`, `kit_bool_attr`, `kit_data`, `kit_aria`, regiones semánticas (`kit_header`, `kit_nav`, `kit_main`, `kit_aside`, `kit_footer`, `kit_article`) y componentes (`kit_details`, `kit_figure`, `kit_meter`, `kit_video`, `kit_audio`, `kit_code`, `kit_pre`, `kit_kbd`, `kit_blockquote`), manteniendo bloqueados `<script>`, `<base>`, `on*`, `srcdoc` y `javascript:`.
- **WebAssembly Component Model (WIT)**: `--wit` y `--component` (y `[build] wit` / `component` sobre `--target wasm`) emiten contratos `.wit`, `cabi_realloc`, wrappers Canonical ABI `__wit_*` y el binario Component (`\0asm\x0d\x00\x01\x00`) sin dependencias externas. El binario exporta funciones con números, `bool` y `str`, y no admite importaciones: `jco` 1.44.0 lo convierte y lo ejecuta (2026-12-26).
- **Micro-Frontends (`std/shell` y `[shell]` + `[[modules]]` en `rt.toml`)**: `std/shell` expone `shell_get_session`, `shell_emit_event`, `shell_on_context` y `shell_on_event`. `rtplus build` genera `chunks/*.wasm`, `chunks/manifest.json`, `chunks/shell.wit` y `chunks/rt-shell.mjs` con carga bajo demanda, aislamiento *shared-nothing* (`mount`/`unmount`) y `startRouter`.
- **Enrutador HTTP/SPA (`std/router`)**: añade `UrlParts`, `Route`, `RouteHit`, `router_parse_url`, `router_query_all`, `router_build_url`, `router_resolve`, `router_navigate` y `router_back_history`.
- **Sección `producers`**: los módulos `.wasm` y `wasm-gc` emiten la Custom Section estándar `producers` (`processed-by`: `rtplus` y versión), desactivable con `--no-producer` o `[build] producer = false`.
- **Endurecimiento OWASP**: `dom_flush` bloquea `http-equiv`, `vbscript:`, `data:text/html`, `data:image/svg+xml`, `data:application/xhtml+xml` y `data:text|application/xml` además de `javascript:`, `on*` y `srcdoc`; `SecurityConfig::headers()` incluye `X-Frame-Options: DENY` (en `strict`), `Permissions-Policy` y `Cross-Origin-Resource-Policy: same-origin`; y `rtplus build` emite `dist/_headers` (cuando `csp = "strict"` o `[security] headers = true`), inyecta `<meta http-equiv="Content-Security-Policy">` en `dist/index.html`, avisa si una app omite `csp = "strict"` y genera plantillas de servidor (`nginx.conf`, `Caddyfile`, `.htaccess`, `_redirects`) con `--deploy` o `[build] deploy`.
