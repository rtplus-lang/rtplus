# 18. Uso avanzado

> **En pocas palabras.** Herramientas para casos poco frecuentes. Si no sabes si lo necesitas, no lo necesitas.

Lo de este capítulo no hace falta en una aplicación normal. Cada tarea tiene una forma recomendada, que es la que enseñan los demás capítulos:

| Para | Usa | Y en casos especiales |
|---|---|---|
| Dibujar | [`std/app`](04-referencia-std.md#stdapp) | [`std/dom` y `cmd_*`](#stddom) |
| Llamar a un servidor | [`std/api`](07-aplicaciones-de-gestion.md#stdapi) | [`std/http`](#stdhttp) |
| Repartir el trabajo entre equipos | Un solo programa con [varios archivos](07-aplicaciones-de-gestion.md#repartir-el-estado) | [Módulos separados](#dividir-una-aplicación-en-módulos) |

## std/dom

Cambia la página paso a paso. Para la pantalla de una aplicación usa [`std/app`](04-referencia-std.md#stdapp), que calcula esos cambios por ti. `std/dom` queda para lo que está fuera de ella, como una página que ya existe o una biblioteca de JavaScript. No cambies con `std/dom` lo que dibuja tu `view`: el siguiente dibujo no lo tendría en cuenta. La excepción es `dom_focus`, que va en `effect`.

Hay dos formas de señalar un elemento. Algunas funciones reciben su **`id`**, sin `#`. Otras reciben un **identificador numérico** que devuelven `dom_query` o `dom_create`; `0` significa que no se encontró.

| Con el `id` del elemento | Efecto |
|---|---|
| `dom_set_text(id: str, text: str)` | Cambia el texto |
| `dom_set_int(id: str, val: int)` | Muestra un entero |
| `dom_set_float(id: str, val: float)` | Muestra un decimal |
| `dom_set_html(id: str, html: str)` | Cambia el HTML sin filtrarlo. No lo uses con texto del usuario. [Necesita permiso](05-comandos.md#seguridad) |
| `dom_add_class(id: str, cls: str)` | Añade una clase |
| `dom_remove_class(id: str, cls: str)` | Quita una clase |
| `dom_on_click(id: str, handler: str)` | Al hacer clic, llama a la función exportada con ese nombre |
| `dom_on_input(id: str, handler: str)` | Igual, al escribir |

| Con identificador numérico | Efecto |
|---|---|
| `dom_query(selector: str) -> int` | Busca con un selector CSS |
| `dom_create(tag: str) -> int` | Crea un elemento. `script` y `base` no se crean: en su lugar queda un `template` vacío a la vista |
| `dom_create_in(parent: int, tag: str) -> int` | Igual, para añadirlo dentro de `parent`. Necesario para dibujar SVG |
| `dom_append(parent: int, child: int)` | Lo añade al final |
| `dom_insert_before(parent: int, child: int, ref_child: int)` | Lo inserta antes de otro |
| `dom_remove(handle: int)` | Lo elimina |
| `dom_get_value(handle: int) -> str` | Lee el valor de un campo |
| `dom_set_value(handle: int, val: str)` | Cambia el valor de un campo |
| `dom_on_click_fn(handle: int, cb: fn())` | Añade una función al clic |
| `dom_set_click_fn(handle: int, cb: fn())` | Fija la función del clic y reemplaza la anterior |
| `dom_set_input_fn(handle: int, cb: fn(str))` | Al escribir |
| `dom_set_keydown_fn(handle: int, cb: fn(str))` | Al pulsar una tecla |
| `dom_set_submit_fn(handle: int, cb: fn())` | Al enviar un formulario |
| `dom_set_event_fn(handle: int, slot: int, spec: str, flags: int, cb: fn(str))` | La usa `std/ui` para sus eventos. Fija el evento de la casilla `slot`: `0`, `1`... |
| `dom_clear_events(handle: int, from: int)` | Quita los eventos desde esa casilla |
| `dom_clear_fn(handle: int, kind: int)` | Quita la función fijada con `dom_set_*_fn`: `0` clic, `1` escribir, `2` tecla, `3` enviar |

### Montar una vista sin `std/app`

| Función | Resultado |
|---|---|
| `ui_mount(parent: int, node: VNode) -> MountedNode` | Añade un elemento nuevo |
| `ui_patch(parent: int, old: MountedNode, next: VNode) -> MountedNode` | Actualiza un elemento ya montado |

Las dos son de `std/ui`, que incluye `std/dom`, y van entre `cmd_begin()` y `cmd_flush()`. `ui_render` ya lo hace.

### Cambios en bloque

Las funciones `cmd_*` agrupan varios cambios y los aplican juntos. No necesitan `import`, pero sí un identificador de `std/dom`. Empieza con `cmd_begin()` y termina con `cmd_flush()`.

| Función | Efecto |
|---|---|
| `cmd_set_text(h, texto)`, `cmd_set_int(h, n)`, `cmd_set_html(h, html)` | Cambian el contenido. `cmd_set_html` no filtra el HTML y [necesita permiso](05-comandos.md#seguridad) |
| `cmd_add_class(h, clase)`, `cmd_remove_class(h, clase)` | Cambian las clases |
| `cmd_set_attr(h, nombre, valor)`, `cmd_remove_attr(h, nombre)` | Cambian los atributos. No pone los que ejecutan código, como `onclick` o un enlace `javascript:` |
| `cmd_set_prop_value(h, valor)` | Cambia el valor de un campo |
| `cmd_set_style(h, propiedad, valor)` | Cambia un estilo, o una variable CSS si `propiedad` empieza por `--` |
| `cmd_clear(h)` | Vacía el elemento |
| `cmd_create_append_text(padre, etiqueta, texto, clase)` | Crea un hijo con texto |

```rust
module demo_dom

import "std/dom"

export fn init() {
    let lista = dom_query("#app")
    let campo = dom_create("input")
    dom_append(lista, campo)
    dom_set_value(campo, "hola")

    cmd_begin()
    cmd_set_attr(campo, "placeholder", "Escribe algo")
    cmd_create_append_text(lista, "p", "Primera línea", "linea")
    cmd_create_append_text(lista, "p", "Segunda línea", "linea")
    cmd_set_style(lista, "color", "teal")
    cmd_flush()

    dom_set_keydown_fn(campo, |tecla| {
        if tecla == "Enter" {
            cmd_begin()
            cmd_create_append_text(lista, "p", dom_get_value(campo), "linea")
            cmd_flush()
        }
    })
}
```

## std/http

Para una API que habla JSON usa [`std/api`](07-aplicaciones-de-gestion.md#stdapi), que además reintenta, cancela y distingue los errores. `std/http` sirve cuando la respuesta no es JSON o necesitas sus cabeceras.

| Función | Efecto |
|---|---|
| `http_get(url: str, on_ok: fn(str), on_err: fn(int))` | Petición GET |
| `http_post_json(url: str, body: str, on_ok: fn(str), on_err: fn(int))` | POST con cuerpo JSON |
| `http_post_auth(url: str, token: str, body: str, on_ok: fn(str), on_err: fn(int))` | Igual, con cabecera `Authorization: Bearer` |
| `http_request(method: str, url: str, headers_json: str, body: str, on_ok: fn(str), on_err: fn(int))` | Cualquier método; las cabeceras son un objeto JSON en texto |
| `http_send(method: str, url: str, headers_json: str, body: str, on_done: fn(HttpResponse))` | Cualquier método, con la respuesta completa |
| `http_ok(r: HttpResponse) -> bool` | ¿El código está entre 200 y 299? |
| `http_header(r: HttpResponse, name: str) -> Option<str>` | Lee una cabecera. Escribe el nombre en minúsculas |

`on_ok` recibe el cuerpo de la respuesta. `on_err` recibe el código HTTP, o `0` si no hubo conexión. Un fallo dentro de `on_ok` aparece en la consola y no llama a `on_err`.

`http_send` llama siempre a `on_done`, también si hay un error. `HttpResponse` tiene `status` (`0` si no hubo respuesta), `headers` y `body`. Úsala para saber por qué falló una petición:

```rust
module demo_http_send

import "std/app"
import "std/http"
import "std/test"

enum Msg { Guardar, Respuesta(HttpResponse) }

fn update(_antes: str, msg: Msg) -> str {
    match msg {
        Msg::Guardar => "Guardando...",
        Msg::Respuesta(r) if http_ok(r) => "Guardado",
        Msg::Respuesta(r) if r.status == 422 => "Revisa los datos: " + r.body,
        Msg::Respuesta(r) => "Error ${r.status}",
    }
}

fn view(aviso: str, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        ui_btn("", "Guardar", || send(Msg::Guardar)),
        ui_leaf("p", "aviso", aviso),
    ])
}

fn effect(_aviso: str, msg: Msg, send: fn(Msg)) {
    match msg {
        Msg::Guardar => http_send("PUT", "/api/clientes/7", "{\"Content-Type\":\"application/json\"}", "{\"rfc\":\"X\"}",
            |r| send(Msg::Respuesta(r))),
        _ => {},
    }
}

export fn init() {
    app_run_fx("#app", "", update, view, effect)
}

test "explica por qué no se guardó" {
    test_http("PUT", "/api/clientes/7", 422, "falta el RFC")
    init()
    test_click("Guardar")
    test_wait(0)
    assert(test_text(".aviso") == "Revisa los datos: falta el RFC", "motivo")
}
```

Si la API está en otro dominio, el navegador solo muestra las cabeceras que ese servidor permita.

```rust
module demo_http

import "std/app"
import "std/http"
import "std/test"

json struct Usuario { nombre: str }

json struct Respuesta { usuarios: [Usuario] }

enum Msg { Leer, Crear, Leidos(str), Creado, Fallo(int) }

fn primer_nombre(cuerpo: str) -> Result<str, str> {
    match json_parse(cuerpo) {
        Ok(j) => match respuesta_from_json(j) {
            Ok(r) if len(r.usuarios) > 0 => Ok(r.usuarios[0].nombre),
            Ok(_) => Err("no hay usuarios"),
            Err(motivo) => Err(motivo),
        },
        Err(motivo) => Err("JSON inválido: ${motivo}"),
    }
}

fn update(_antes: str, msg: Msg) -> str {
    match msg {
        Msg::Leer | Msg::Crear => "Un momento...",
        Msg::Leidos(cuerpo) => match primer_nombre(cuerpo) {
            Ok(nombre) => nombre,
            Err(motivo) => motivo,
        },
        Msg::Creado => "Creado",
        Msg::Fallo(codigo) => "Error ${codigo}",
    }
}

fn view(aviso: str, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        ui_btn("", "Leer", || send(Msg::Leer)),
        ui_btn("", "Crear", || send(Msg::Crear)),
        ui_leaf("p", "aviso", aviso),
    ])
}

fn effect(_aviso: str, msg: Msg, send: fn(Msg)) {
    let fallo = |codigo: int| send(Msg::Fallo(codigo))
    match msg {
        Msg::Leer => http_get("/api/usuarios", |cuerpo| send(Msg::Leidos(cuerpo)), fallo),
        Msg::Crear => http_post_json("/api/usuarios", json_stringify(usuario_to_json(Usuario { nombre: "Berta" })),
            |_cuerpo| send(Msg::Creado), fallo),
        _ => {},
    }
}

export fn init() {
    app_run_fx("#app", "", update, view, effect)
}

test "lee, crea y avisa del fallo" {
    test_http("GET", "/api/usuarios", 200, "{\"usuarios\":[{\"nombre\":\"Ana\"}]}")
    test_http("POST", "/api/usuarios", 500, "")
    init()
    test_click("Leer")
    test_wait(0)
    assert(test_text(".aviso") == "Ana", "el primero")
    test_click("Crear")
    test_wait(0)
    assert(test_text(".aviso") == "Error 500", "el código")
}
```

`rtplus dev` no incluye una API: las rutas bajo `/api/` responden 404 hasta que indiques en `rt.toml` [a qué servidor enviarlas](05-comandos.md#conectar-con-tu-api). También puedes usar la dirección completa de tu servidor, que debe permitir CORS si está en otro dominio.

## Nombres anteriores

Estas funciones siguen funcionando, pero el compilador avisa y dice cuál usar. [`rtplus migrate --write`](05-comandos.md#rtplus-migrate) cambia las que puede.

| Antes | Ahora | `migrate` |
|---|---|---|
| `int_to_str(n)`, `float_to_str(x)` | `"${n}"` | La cambia si dentro hay solo una variable, un campo o un número |
| `abs_f64`, `sqrt_f64`, `floor_f64`, `ceil_f64`, `round_f64`, `trunc_f64`, `min_f64`, `max_f64` | `math_abs`, `math_sqrt`..., de `std/math` | La cambia y añade el `import` |
| `can` | `auth_can` | La cambia |
| `perf_now` | `time_perf_ms` | La cambia |
| `timer_timeout` | `time_set_timeout`, de `std/time` | A mano: devuelve un número que hay que guardar con `let` |
| `router_query_param` | `router_query` | A mano: ya da el valor descodificado |

`storage_get`, `storage_set` y `raf_request` se pueden usar todavía con `import "std/http"`, sin aviso. Su sitio ahora es `std/storage` y `std/time`.

### Piezas internas

Los módulos de `std` solo dejan ver lo que está en este manual. Si un programa usaba una pieza interna, como `json_hex_digit`, ahora da el error «es una pieza interna de `std/json`». Copia esa función en tu programa o usa una de las que muestra `rtplus guide json`.

## Dividir una aplicación en módulos

En una aplicación muy grande, cada área puede ser un programa aparte que se descarga al entrar en ella. A esto se le llama *micro-frontends*. Cada módulo tiene su propia memoria: si uno falla, los demás siguen. A cambio, no comparten el modelo, y solo se comunican con avisos de texto.

**Si dudas, no lo uses.** Un solo programa con varios archivos es más sencillo y más pequeño. Compensa cuando varios equipos publican por separado.

Hay un programa principal, `[shell]`, y un bloque `[[modules]]` por módulo:

```toml
[shell]
entry = "src/main.rt"

[[modules]]
name = "facturas"
entry = "src/modules/facturas.rt"
route = "/facturas"
```

Un módulo exporta `mount`, que recibe dónde dibujarse, y `unmount`, que se llama al salir. Aquí avisa a los demás cada vez que se crea una factura:

```rust
module facturas

import "std/app"
import "std/shell"
import "std/test"

enum Msg { Crear }

fn update(n: int, msg: Msg) -> int {
    match msg {
        Msg::Crear => n + 1,
    }
}

fn view(n: int, send: fn(Msg)) -> VNode {
    ui_el("section", "", [
        ui_leaf("p", "cuantas", "Facturas: ${n}"),
        ui_btn("", "Crear factura", || send(Msg::Crear)),
    ])
}

fn effect(n: int, _msg: Msg, _send: fn(Msg)) {
    shell_emit_event("factura:creada", "${n}")
}

export fn mount(sitio: str) {
    app_run_fx(sitio, 0, update, view, effect)
}

export fn unmount() {}

test "crea una factura" {
    mount("#app")
    test_click("Crear factura")
    assert(test_text(".cuantas") == "Facturas: 1", "una más")
}
```

El programa principal lo escucha:

```rust
module portada

import "std/app"
import "std/shell"

enum Msg { Llego(str) }

fn update(_antes: str, msg: Msg) -> str {
    match msg {
        Msg::Llego(cuantas) => "Facturas creadas: " + cuantas,
    }
}

fn view(aviso: str, _send: fn(Msg)) -> VNode {
    ui_el("header", "", [
        ui_leaf("h1", "", "Mi empresa"),
        ui_leaf("p", "aviso", aviso),
    ])
}

export fn init() {
    let send = app_run("#app", "Sin novedades", update, view)
    shell_on_event("factura:creada", |cuantas| send(Msg::Llego(cuantas)))
}
```

`rtplus build` compila todos y deja los módulos en `dist/chunks`, con un archivo `rt-shell.mjs` que los carga. Falta un poco de JavaScript para ponerlo en marcha. Guárdalo como `js/arranque.js`:

```js
import { createShell } from "/dist/chunks/rt-shell.mjs";

const shell = createShell({ session: "ana" });
await import("/dist/main.start.js");
const rutas = await shell.startRouter("#modulo");

document.getElementById("ir-facturas").onclick = () => rutas.navigate("/facturas");
document.getElementById("ir-inicio").onclick = () => rutas.navigate("/");
```

Y en `index.html`, en lugar de la línea que carga `main.start.js`:

```html
<div id="app"></div>
<button id="ir-inicio">Inicio</button>
<button id="ir-facturas">Facturas</button>
<div id="modulo"></div>
<script type="module" src="/js/arranque.js"></script>
```

- **El orden importa**: `createShell` va antes de cargar el programa principal, o sus avisos no llegarían a ninguna parte.
- **`rtplus dev` no compila los módulos**, solo el programa principal. Ejecuta `rtplus build` cada vez que cambies uno.
- **Al salir de un módulo se pierde su estado.** Al volver, empieza de cero. Guarda en el servidor lo que deba durar.
- `route` es el principio de la dirección: `/facturas` vale también para `/facturas/7`. Gana el primer módulo que coincide.
- `session` es el dato común que lee `shell_get_session()`. Se cambia con `shell.setSession("eva")`, y los módulos se enteran con `shell_on_context`.
- `events`, en `[shell]`, es una lista para documentar los temas que usas. Se copia en `dist/chunks/manifest.json` y no limita nada.

## Usar un módulo fuera del navegador

Un módulo que solo calcula se puede describir con WIT, el formato con el que WebAssembly explica a otros lenguajes qué funciones hay y qué datos reciben:

```rust
module precios

export fn con_iva(precio: int) -> int {
    precio + precio * 16 / 100
}

export fn saludo(nombre: str) -> str {
    "Hola, ${nombre}"
}

test "iva" {
    assert(con_iva(100) == 116, "16 %")
}
```

```bash
rtplus build precios.rt --target wasm --wit
```

```text
interface exports {
  con-iva: func(precio: s32) -> s32;
  saludo: func(nombre: string) -> string;
}
```

Hace falta el modo `wasm`: en un proyecto, pon `wasm_gc = false` y `wit = true` en `[build]`.

Con `--component` obtienes además `precios.component.wasm`, un archivo que otros lenguajes pueden usar sin el puente `.mjs`. Por ejemplo, para llamarlo desde Node.js con [`jco`](https://github.com/bytecodealliance/jco):

```bash
rtplus build precios.rt --target wasm --component
npx @bytecodealliance/jco transpile precios.component.wasm -o precios
```

```js
import { conIva, saludo } from "./precios/precios.component.js";

console.log(conIva(100), saludo("Ana")); // 116 Hola, Ana
```

- Las funciones exportadas solo pueden recibir y devolver números, `bool` y `str`.
- El programa no puede usar el navegador ni JavaScript: nada de `import rt.…`, `std/app` ni `[js]`. Si lo hace, `rtplus` dice qué función sobra.
- Para lo demás, otro programa de JavaScript puede [llamar a tus funciones](05-comandos.md#llamar-a-tus-funciones-desde-javascript) con el `.wasm` y el `.mjs` de siempre.

Volver al [índice](README.md)
