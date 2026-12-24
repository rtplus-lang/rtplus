# 4. Referencia de la biblioteca estándar

Los módulos se importan con `import "std/nombre"` y sus funciones quedan disponibles directamente.

| Módulo | Para qué sirve |
|---|---|
| [`std/ui`](#stdui) | Interfaces que se actualizan solas a partir del estado |
| [`std/app`](#stdapp) | Aplicaciones sin variables globales: modelo, mensajes y vista |
| [`std/dom`](#stddom) | Acceso directo a la página, para lo que `std/ui` no cubre |
| [`std/http`](#stdhttp) | Peticiones de red y almacenamiento del navegador |
| [`std/json`](#stdjson) | Leer y escribir JSON |
| [`std/router`](#stdrouter) | Rutas y navegación |
| [`std/list`](#stdlist) | Transformar, buscar y ordenar listas |
| [`std/text`](#stdtext) | Mayúsculas, separar, unir y reemplazar texto |
| [`std/ref`](#stdref) | Un valor que varias variables comparten y pueden cambiar |
| [`std/map`](#stdmap) | Diccionario de texto a texto |
| [`std/math`](#stdmath) | Matemáticas |
| [`std/time`](#stdtime) | Reloj y temporizadores |
| [`std/canvas`](#stdcanvas) | Dibujo 2D |
| [`std/ws`](#stdws) | WebSockets |
| [`std/api`](07-aplicaciones-de-gestion.md#stdapi) | Cliente de una API JSON |
| [`std/auth`](07-aplicaciones-de-gestion.md#stdauth) | Sesión de usuario |
| [`std/form`](07-aplicaciones-de-gestion.md#stdform) | Formularios con validación |
| [`std/table`](07-aplicaciones-de-gestion.md#stdtable) | Tablas con orden, filtros, selección y páginas |
| [`std/decimal`](07-aplicaciones-de-gestion.md#stddecimal) | Decimales exactos para importes e impuestos |
| [`std/i18n`](07-aplicaciones-de-gestion.md#stdi18n) | Idiomas, plurales y textos con huecos |
| [`std/kit`](07-aplicaciones-de-gestion.md#stdkit) | Componentes con estilos, tema claro y oscuro e impresión |
| [`std/file`](07-aplicaciones-de-gestion.md#stdfile) | Elegir, subir y leer archivos |
| [`std/csv`](07-aplicaciones-de-gestion.md#stdcsv) | Crear, descargar y leer CSV |
| [`std/task`](07-aplicaciones-de-gestion.md#stdtask) | Cálculos largos en segundo plano, sin congelar la página |
| [`std/report`](07-aplicaciones-de-gestion.md#stdreport) | Enviar los fallos a tu servidor |
| [`std/format`](07-aplicaciones-de-gestion.md#stdformat) | Fechas, números y moneda |
| [`std/test`](#stdtest) | Simular la página, la red y el reloj en las pruebas |
| [Funciones integradas](#funciones-integradas) | Texto y listas, sin importar nada |

`Option<T>` significa que el resultado puede faltar: `Some(valor)` o `None`. `Result<T, E>` es `Ok(valor)` o `Err(error)`. Ambos se leen con `match`.

## std/ui

Incluye `std/dom`, así que no hace falta importar los dos.

### Crear elementos

| Función | Resultado |
|---|---|
| `ui_el(tag: str, cls: str, children: [VNode]) -> VNode` | Elemento con hijos |
| `ui_el_attrs(tag: str, cls: str, attrs: [Attr], children: [VNode]) -> VNode` | Elemento con atributos e hijos |
| `ui_leaf(tag: str, cls: str, text: str) -> VNode` | Elemento con texto |
| `ui_btn(cls: str, text: str, cb: fn()) -> VNode` | Botón |
| `ui_input(cls: str, placeholder: str, value: str, on_input: fn(str), on_keydown: fn(str)) -> VNode` | Campo de texto |
| `ui_form(cls: str, on_submit: fn(), children: [VNode]) -> VNode` | Formulario; no recarga la página al enviarse |
| `ui_link(cls: str, href: str, text: str, on_click: fn()) -> VNode` | Enlace. A otra página del mismo sitio llama a `on_click` sin recargar |
| `ui_checkbox(cls: str, checked: bool, on_check: fn(bool)) -> VNode` | Casilla. Muestra siempre `checked` |
| `ui_attr(name: str, val: str) -> Attr` | Atributo para `ui_el_attrs` |
| `ui_var(node: VNode, name: str, val: str) -> VNode` | El mismo elemento, con una variable CSS como `"--gastos-avance"`. Mira [Valores calculados](11-css-y-rtplus.md#valores-calculados) |
| `ui_keyed(key: str, node: VNode) -> VNode` | El mismo elemento, con una clave |

`cls` es la clase CSS. Usa `""` si no hay ninguna. [CSS y RT+](11-css-y-rtplus.md) explica cómo nombrarlas. `on_input` recibe el texto completo del campo y `on_keydown` el nombre de la tecla, como `"Enter"` o `"Escape"`.

También puedes crear SVG con `ui_el` y `ui_el_attrs`, empezando por la etiqueta `svg`. Para un `select`, copia el elemento y añade `value` y `on_input`:

```rust
module demo_select

import "std/app"

fn opcion(valor: str) -> VNode {
    VNode { ..ui_leaf("option", "", valor), attrs: [ui_attr("value", valor)] }
}

fn selector(color: str, send: fn(str)) -> VNode {
    VNode {
        ..ui_el("select", "", [opcion("rojo"), opcion("azul")]),
        value: color,
        on_input: Some(send),
    }
}

export fn init() {
    app_run("#app", "azul", |_antes: str, elegido: str| elegido, selector)
}
```

### Otros eventos

Estas funciones reciben un elemento y devuelven una copia que además atiende un evento. Se pueden encadenar:

| Función | Cuándo llama a `cb` |
|---|---|
| `ui_on_change(node: VNode, cb: fn(str)) -> VNode` | Al confirmar un cambio, con el valor del campo |
| `ui_on_check(node: VNode, cb: fn(bool)) -> VNode` | Al marcar o desmarcar una casilla o un botón de opción |
| `ui_on_focus(node: VNode, cb: fn()) -> VNode`, `ui_on_blur(...)` | Al entrar en un campo y al salir |
| `ui_on_scroll(node: VNode, cb: fn(int)) -> VNode` | Al desplazar el contenido, con los píxeles desde arriba |
| `ui_on_keys(node: VNode, keys: [str], cb: fn(str)) -> VNode` | Solo con esas teclas. Evita lo que haría el navegador con ellas |
| `ui_on(node: VNode, event: str, cb: fn(str)) -> VNode` | Con cualquier otro evento, como `"dblclick"`. El texto llega vacío |
| `ui_stop(node: VNode) -> VNode` | No llama a nada: los clics de `node` no llegan a los elementos que lo contienen |

```rust
module demo_eventos

import "std/app"

struct Modelo { activa: bool, abierta: bool, aviso: str }

enum Msg { Activar(bool), Abrir, Borrar, Salir, Mover(str) }

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Activar(si) => Modelo { ..m, activa: si },
        Msg::Abrir => Modelo { ..m, abierta: true },
        Msg::Borrar => Modelo { ..m, aviso: "Borrada" },
        Msg::Salir => Modelo { ..m, aviso: "Revisa el nombre" },
        Msg::Mover(tecla) => Modelo { ..m, aviso: tecla },
    }
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    let campo = ui_input("nombre", "Nombre", "", |_s: str| {}, |_t: str| {})
    let fila = ui_el("div", "fila", [
        ui_leaf("span", "", "Factura 7"),
        // Sin `ui_stop`, borrar también abriría la fila.
        ui_stop(ui_btn("borrar", "Borrar", || send(Msg::Borrar))),
    ])
    ui_el("main", "", [
        ui_checkbox("activa", m.activa, |si: bool| send(Msg::Activar(si))),
        ui_on_blur(campo, || send(Msg::Salir)),
        VNode { ..fila, on_click: Some(|| send(Msg::Abrir)) },
        ui_on_keys(ui_el_attrs("div", "menu", [ui_attr("tabindex", "0")], []), ["ArrowDown", "ArrowUp"],
            |tecla: str| send(Msg::Mover(tecla))),
        ui_leaf("p", "", m.aviso),
    ])
}

export fn init() {
    app_run("#app", Modelo { activa: false, abierta: false, aviso: "" }, update, view)
}
```

`ui_on_focus` y `ui_on_blur` valen para el propio campo. Para saber si el foco entra en un grupo, usa `ui_on(grupo, "focusin", ...)`.

### Mostrar en la página

| Función | Resultado |
|---|---|
| `ui_render(root_handle: int, prev: Option<MountedNode>, next: VNode) -> MountedNode` | Pinta la vista o la actualiza. `std/app` la llama por ti |
| `ui_mount(parent: int, node: VNode) -> MountedNode` | Añade un elemento nuevo |
| `ui_patch(parent: int, old: MountedNode, next: VNode) -> MountedNode` | Actualiza un elemento ya montado |

`ui_mount` y `ui_patch` deben ir entre `cmd_begin()` y `cmd_flush()`. `ui_render` ya lo hace.

### Ejemplo

```rust
module demo_ui

import "std/app"
import "std/list"

struct Modelo { nombre: str, avisos: int }

enum Msg { Nombre(str), Avisar }

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Nombre(texto) => Modelo { ..m, nombre: texto },
        Msg::Avisar => Modelo { ..m, avisos: m.avisos + 1 },
    }
}

fn boton_seguro(clase: str, texto: str, al_pulsar: fn()) -> VNode {
    VNode { ..ui_btn(clase, texto, al_pulsar), attrs: [ui_attr("type", "button")] }
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    ui_el("section", "demo", [
        ui_leaf("h2", "titulo", "Hola, ${m.nombre}"),
        ui_el_attrs("div", "caja", [
            ui_attr("role", "status"),
            ui_attr("data-estado", if m.avisos > 0 { "activo" } else { "vacio" }),
        ], [ui_leaf("span", "", "Avisos: ${m.avisos}")]),
        ui_form("datos", || send(Msg::Avisar), [
            ui_input("nombre", "Tu nombre", m.nombre, |texto: str| send(Msg::Nombre(texto)), |tecla: str| {
                if tecla == "Escape" {
                    send(Msg::Nombre(""))
                }
            }),
            boton_seguro("limpiar", "Limpiar", || send(Msg::Nombre(""))),
            ui_btn("enviar", "Enviar", || {}),
        ]),
        ui_link("ayuda", "#/ayuda", "Ayuda", || {}),
        ui_el("ul", "", list_map(["rojo", "verde", "azul"], |c: str| ui_keyed(c, ui_leaf("li", "", c)))),
    ])
}

export fn init() {
    app_run("#app", Modelo { nombre: "", avisos: 0 }, update, view)
}
```

Detalles que conviene conocer:

- Un `ui_btn` dentro de un `ui_form` envía el formulario. `boton_seguro` muestra cómo evitarlo con `type="button"`.
- El texto se inserta como texto, nunca como HTML. Es seguro mostrar lo que escribe el usuario.
- `ui_link` con una dirección como `/productos` no recarga la página: cambia tú la ruta en `on_click`, con `router_push`. Las direcciones `#...` y las de otros sitios siguen su curso normal, y además llaman a `on_click`. Al abrir el enlace con Ctrl, Mayús, Alt o el botón central, el navegador lo trata como siempre y `on_click` no se ejecuta.
- Para descargar un archivo o recargar a propósito, usa `ui_el_attrs("a", ...)` en lugar de `ui_link`.

## std/app

Organiza la aplicación en tres piezas e incluye `std/ui`:

- **Modelo**: un valor con todo el estado, normalmente un `struct`.
- **`update`**: recibe el modelo y un mensaje, y devuelve el modelo nuevo.
- **`view`**: recibe el modelo y una función `send`, y devuelve la vista. Los botones y campos llaman a `send(mensaje)`.

| Función | Efecto |
|---|---|
| `app_run<M, G>(selector: str, init: M, update: fn(M, G) -> M, view: fn(M, fn(G)) -> VNode) -> fn(G)` | Pinta la aplicación dentro de `selector` y la mantiene al día. Devuelve `send` |
| `app_run_fx<M, G>(selector: str, init: M, update: fn(M, G) -> M, view: fn(M, fn(G)) -> VNode, effect: fn(M, G, fn(G))) -> fn(G)` | Igual, y llama a `effect` después de pintar cada mensaje |

`M` es el tipo del modelo y `G` el de los mensajes. `effect` recibe el modelo ya actualizado, el mensaje y `send`. Es el sitio para guardar datos o hacer peticiones.

```rust
module demo_app

import "std/app"
import "std/http"

struct Modelo {
    cuenta: int,
    nombre: str,
}

enum Msg { Sumar(int), Nombre(str), Reiniciar }

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Sumar(n) => Modelo { ..m, cuenta: m.cuenta + n },
        Msg::Nombre(texto) => Modelo { ..m, nombre: texto },
        Msg::Reiniciar => Modelo { ..m, cuenta: 0 },
    }
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        ui_input("nombre", "Tu nombre", m.nombre, |s: str| send(Msg::Nombre(s)), |_k: str| {}),
        ui_leaf("p", "", "${m.nombre}: ${m.cuenta}"),
        ui_btn("sumar", "Sumar", || send(Msg::Sumar(1))),
        ui_btn("reiniciar", "Reiniciar", || send(Msg::Reiniciar)),
    ])
}

fn guardar(m: Modelo, msg: Msg, _send: fn(Msg)) {
    match msg {
        Msg::Sumar(_) | Msg::Reiniciar => storage_set("cuenta", int_to_str(m.cuenta)),
        Msg::Nombre(_) => {},
    }
}

export fn init() {
    let cuenta = match str_to_int(storage_get("cuenta")) {
        Some(n) => n,
        None => 0,
    }
    app_run_fx("#app", Modelo { cuenta: cuenta, nombre: "Ana" }, update, view, guardar)
}

test "sumar y reiniciar" {
    let m = update(Modelo { cuenta: 2, nombre: "Ana" }, Msg::Sumar(3))
    assert(m.cuenta == 5, "2 + 3")
    assert(update(m, Msg::Reiniciar).cuenta == 0, "a cero")
}
```

- Devuelve siempre un modelo nuevo. Si `update` hace `push` o `set_at` sobre una lista del modelo, cambia también el anterior; crea otra con `list_add`, `list_map` o `list_filter`. El compilador avisa.
- Un campo de texto necesita su propio mensaje, como `Nombre`, para que el modelo sepa lo que hay escrito.
- Para avisar desde fuera de la vista, guarda lo que devuelve `app_run`: `let send = app_run(...)` y después `router_on_popstate(|ruta: str| send(Msg::Ruta(ruta)))`.
- Si `selector` no existe, no se pinta nada.

### Si algo falla

Cuando falla `update` o `view`, ese mensaje se descarta: la pantalla y el modelo se quedan como estaban y la aplicación sigue respondiendo. El campo que se estaba editando vuelve a mostrar lo que guarda el modelo. El error aparece en la consola y llega a [`std/report`](07-aplicaciones-de-gestion.md#stdreport), que sirve para avisar a la persona.

- Si el navegador rechaza un dibujo a medias, por ejemplo por un nombre de atributo no válido, RT+ vacía `selector` y dibuja otra vez el último modelo que se mostró bien. Se pierden el foco y el desplazamiento. No pongas otro contenido dentro de `selector`.
- Si la aplicación [se queda sin memoria](06-problemas-y-limites.md#memoria), RT+ la limpia antes de rehacer la pantalla y la aplicación sigue respondiendo.
- `effect` se ejecuta después de dibujar: si falla, el cambio ya está hecho y se conserva.
- Si `update` cambia una lista del modelo con `push` o `set_at`, ese cambio no se puede deshacer. Por eso debe devolver un modelo nuevo.
- Si falla el primer dibujo, no hay nada anterior que mostrar y la página queda vacía. Prueba la vista con el modelo inicial en un `test`.
- Esto solo ocurre con `app_run` y `app_run_fx`. Si llamas tú a `ui_render`, el estado que hayas cambiado antes del fallo se queda cambiado.

Hay una aplicación completa en [`examples/notes`](../../examples/notes/notes.rt).

## std/dom

Cambia la página paso a paso. Para la pantalla de una aplicación usa [`std/app`](#stdapp), que calcula esos cambios por ti. `std/dom` queda para lo que está fuera de ella, como una página que ya existe o una biblioteca de JavaScript. No cambies con `std/dom` lo que dibuja tu `view`: el siguiente dibujo no lo tendría en cuenta. La excepción es `dom_focus`, que va en `effect`.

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

    dom_set_keydown_fn(campo, |tecla: str| {
        if tecla == "Enter" {
            cmd_begin()
            cmd_create_append_text(lista, "p", dom_get_value(campo), "linea")
            cmd_flush()
        }
    })
}
```

## std/http

| Función | Efecto |
|---|---|
| `http_get(url: str, on_ok: fn(str), on_err: fn(int))` | Petición GET |
| `http_post_json(url: str, body: str, on_ok: fn(str), on_err: fn(int))` | POST con cuerpo JSON |
| `http_post_auth(url: str, token: str, body: str, on_ok: fn(str), on_err: fn(int))` | Igual, con cabecera `Authorization: Bearer` |
| `http_request(method: str, url: str, headers_json: str, body: str, on_ok: fn(str), on_err: fn(int))` | Cualquier método; las cabeceras son un objeto JSON en texto |
| `http_send(method: str, url: str, headers_json: str, body: str, on_done: fn(HttpResponse))` | Cualquier método, con la respuesta completa |
| `http_ok(r: HttpResponse) -> bool` | ¿El código está entre 200 y 299? |
| `http_header(r: HttpResponse, name: str) -> Option<str>` | Lee una cabecera. Escribe el nombre en minúsculas |
| `storage_get(key: str) -> str` | Lee de `localStorage`; `""` si no existe |
| `storage_set(key: str, val: str)` | Guarda en `localStorage`. Si está lleno o bloqueado, avisa en la consola y el programa sigue |
| `timer_timeout(ms: int, cb: fn())` | Ejecuta una vez tras una espera |
| `raf_request(cb: fn())` | Ejecuta antes del siguiente repintado |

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
            |r: HttpResponse| send(Msg::Respuesta(r))),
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
        Msg::Leer => http_get("/api/usuarios", |cuerpo: str| send(Msg::Leidos(cuerpo)), fallo),
        Msg::Crear => http_post_json("/api/usuarios", json_stringify(usuario_to_json(Usuario { nombre: "Berta" })),
            |_cuerpo: str| send(Msg::Creado), fallo),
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

## std/json

Un documento es un valor de tipo `Json`: `Json::Null`, `Json::Bool(b)`, `Json::Num(entero)`, `Json::Big(i64)`, `Json::Float(decimal)`, `Json::Str(s)`, `Json::Arr([Json])` o `Json::Obj([JsonEntry])`. Cada `JsonEntry` tiene `key` y `val`.

| Función | Resultado |
|---|---|
| `json_parse(src: str) -> Result<Json, str>` | Lee un texto JSON |
| `json_stringify(j: Json) -> str` | Lo convierte en texto |
| `json_get(obj: Json, key: str) -> Option<Json>` | Busca una clave |
| `json_as_str(j: Json) -> Option<str>` | Lo lee como texto |
| `json_as_int(j: Json) -> Option<int>` | Lo lee como entero |
| `json_as_i64(j: Json) -> Option<i64>` | Lee cualquier entero, como una fecha en milisegundos |
| `json_as_float(j: Json) -> Option<float>` | Lo lee como decimal; acepta enteros |
| `json_as_bool(j: Json) -> Option<bool>` | Lo lee como booleano |
| `json_str(obj: Json, key: str) -> str`, `json_int`, `json_float`, `json_bool` | Leen un campo de una vez. Si falta o es de otro tipo dan `""`, `0`, `0.0` o `false` |
| `json_list(obj: Json, key: str) -> [Json]` | Lee un campo que es una lista; `[]` si falta |
| `json_entry(key: str, val: Json) -> JsonEntry` | Crea un campo para `Json::Obj` |

Para convertir un `struct` entero, usa [`json struct`](07-aplicaciones-de-gestion.md#json-desde-un-tipo).

Hay un ejemplo en [Datos](#ejemplo-de-datos) y otro más completo en el [tutorial](02-tutorial-lista-de-tareas.md#paso-5-guardar-en-el-navegador). Lee también los [límites de JSON y números](06-problemas-y-limites.md#json-y-números).

## std/router

| Función | Efecto |
|---|---|
| `router_get_path() -> str` | Ruta actual con sus parámetros, como `/producto?id=7` |
| `router_push(path: str)` | Cambia la ruta sin recargar |
| `router_on_popstate(cb: fn(str))` | Avisa al usar atrás y adelante |
| `router_query_param(path: str, key: str) -> Option<str>` | Lee un parámetro; no descodifica `%20` ni similares. `router_query` sí lo hace |
| `router_get_hash() -> str` | Parte `#...` de la dirección |
| `router_set_hash(hash: str)` | La cambia |
| `router_on_change(cb: fn(str))` | Avisa cuando cambia |

Para rutas con parámetros, como `/envios/:id`, y páginas que piden sesión, mira [Rutas con parámetros y acceso](07-aplicaciones-de-gestion.md#rutas-con-parámetros-y-acceso).

`router_push` no llama a `router_on_popstate`. Por eso el mensaje `Ir` cambia el modelo y también la dirección, y `Ruta` solo el modelo:

```rust
module demo_router

import "std/app"
import "std/router"

enum Msg { Ir(str), Ruta(str) }

fn update(_antes: str, msg: Msg) -> str {
    match msg {
        Msg::Ir(ruta) | Msg::Ruta(ruta) => ruta,
    }
}

fn titulo(ruta: str) -> str {
    if str_starts_with(ruta, "/producto") {
        match router_query_param(ruta, "id") {
            Some(id) => "Producto ${id}",
            None => "Falta el id",
        }
    } else {
        "Inicio"
    }
}

fn view(ruta: str, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        ui_btn("inicio", "Inicio", || send(Msg::Ir("/"))),
        ui_btn("producto", "Producto 7", || send(Msg::Ir("/producto?id=7"))),
        ui_leaf("h1", "", titulo(ruta)),
    ])
}

fn effect(_ruta: str, msg: Msg, _send: fn(Msg)) {
    match msg {
        Msg::Ir(ruta) => router_push(ruta),
        Msg::Ruta(_) => {},
    }
}

export fn init() {
    let send = app_run_fx("#app", router_get_path(), update, view, effect)
    router_on_popstate(|ruta: str| send(Msg::Ruta(ruta)))
}
```

Con rutas como `/producto`, tu servidor debe devolver `index.html` para cualquier ruta; `rtplus dev` ya lo hace. En `index.html`, usa direcciones que empiecen por `/`, como `/dist/app.start.js`. Si no puedes configurar el servidor, usa las funciones `hash`.

## std/list

| Función | Resultado |
|---|---|
| `list_add<T>(xs: [T], v: T) -> [T]` | Copia con `v` al final |
| `list_concat<T>(a: [T], b: [T]) -> [T]` | Las dos seguidas |
| `list_set<T>(xs: [T], i: int, v: T) -> [T]` | Copia con `v` en la posición `i`. Si no existe, el programa se detiene, como con `xs[i]` |
| `list_remove<T>(xs: [T], i: int) -> [T]` | Copia sin la posición `i`. Si no existe, es igual |
| `list_slice<T>(xs: [T], from: int, to: int) -> [T]` | De `from` a `to`, sin incluir `to`. Ignora las posiciones que no existen |
| `list_map<A, B>(xs: [A], f: fn(A) -> B) -> [B]` | Transforma cada elemento |
| `list_filter<T>(xs: [T], pred: fn(T) -> bool) -> [T]` | Conserva los que cumplen |
| `list_fold<T, Acc>(xs: [T], init: Acc, f: fn(Acc, T) -> Acc) -> Acc` | Los combina en un valor |
| `list_any<T>(xs: [T], pred: fn(T) -> bool) -> bool` | ¿Alguno cumple? |
| `list_find<T>(xs: [T], pred: fn(T) -> bool) -> Option<T>` | El primero que cumple |
| `list_reverse<T>(xs: [T]) -> [T]` | Copia al revés |
| `list_sort<T>(xs: [T], less: fn(T, T) -> bool) -> [T]` | Copia ordenada. `less(a, b)` dice si `a` va antes que `b` |

Todas devuelven un resultado nuevo y no cambian la lista original. `list_sort` conserva el orden de los empates, así que puedes ordenar primero por un campo y después por otro.

`list_add` copia la lista entera. En un cambio del modelo no se nota, pero para llenar una lista larga en un bucle usa `push` sobre una lista nueva: añadir 10 000 elementos de uno en uno con copias agota la memoria.

## std/text

| Función | Resultado |
|---|---|
| `str_lower(s: str) -> str`, `str_upper(s: str) -> str` | En minúsculas o mayúsculas, también con tildes y `ñ` |
| `str_split(s: str, sep: str) -> [str]` | Lo separa. Con `sep` vacío devuelve el texto entero |
| `str_join(parts: [str], sep: str) -> str` | Une los textos |
| `str_replace(s: str, old: str, new: str) -> str` | Cambia todas las apariciones |
| `str_ends_with(s: str, end: str) -> bool` | ¿Termina así? |

```rust
module demo_orden

import "std/list"
import "std/text"

struct Cliente { nombre: str, saldo: int }

fn buscar(xs: [Cliente], texto: str) -> [Cliente] {
    let t = str_lower(texto)
    let hallados = list_filter(xs, |c: Cliente| str_contains(str_lower(c.nombre), t))
    list_sort(hallados, |a: Cliente, b: Cliente| a.saldo > b.saldo)
}

test "busca sin distinguir mayúsculas y ordena" {
    let xs = [Cliente { nombre: "Ñandú", saldo: 1 }, Cliente { nombre: "Peña", saldo: 5 }, Cliente { nombre: "Sol", saldo: 9 }]
    let r = buscar(xs, "Ñ")
    assert(str_join(list_map(r, |c: Cliente| c.nombre), ", ") == "Peña, Ñandú", "de mayor a menor")
}
```

`str_lower` y `str_upper` usan el navegador. Las demás no lo necesitan.

## std/ref

Una caja con un valor dentro. Si guardas la misma caja en dos variables, o la usa una función anónima, todas ven el cambio.

| Función | Resultado |
|---|---|
| `ref_new<T>(value: T) -> Ref<T>` | Crea una caja |
| `ref_get<T>(r: Ref<T>) -> T` | Lee lo que hay ahora |
| `ref_set<T>(r: Ref<T>, value: T)` | Cambia lo que hay |
| `ref_update<T>(r: Ref<T>, f: fn(T) -> T)` | Lee, aplica `f` y guarda el resultado |

Sirve para detalles que no se ven en pantalla, como un temporizador pendiente. Aquí se guarda solo cuando la persona deja de escribir:

```rust
module demo_ref

import "std/ref"
import "std/time"
import "std/test"

fn con_pausa(ms: int, accion: fn()) -> fn() {
    let espera = ref_new(0)
    let avisar = || {
        time_clear_timer(ref_get(espera))
        ref_set(espera, time_set_timeout(ms, accion))
    }
    avisar
}

test "tres teclas, un guardado" {
    let veces = ref_new(0)
    let avisar = con_pausa(800, || ref_set(veces, ref_get(veces) + 1))
    avisar()
    avisar()
    avisar()
    test_wait(1000)
    assert(ref_get(veces) == 1, "solo la última")
}

test "comparar" {
    let a = ref_new(1)
    let b = a
    assert(a == b, "la misma caja")
    assert(a != ref_new(1), "otra caja con lo mismo dentro")
}
```

- **No pongas cajas en el modelo de `std/app`.** Si la vista falla, `std/app` recupera el modelo anterior, pero no lo que cambió dentro de una caja. Lo que se ve en pantalla va en el modelo y cambia con un mensaje.
- `==` pregunta si es la misma caja. Para comparar el contenido, escribe `ref_get(a) == ref_get(b)`.
- Una caja no se puede pasar a JSON. Pasa su contenido con `ref_get`.
- Una variable global no puede empezar con `ref_new(...)`. Crea la caja en `init()` y pásala a quien la necesite.
- En una cuenta con millones de vueltas, `let mut` es más rápido.

## std/map

Diccionario con claves y valores de tipo `str`. Busca recorriendo las entradas una a una, así que va bien para colecciones pequeñas.

| Función | Resultado |
|---|---|
| `map_new() -> StrMap` | Diccionario vacío |
| `map_set(m: StrMap, key: str, val: str)` | Añade o reemplaza |
| `map_with(m: StrMap, key: str, val: str) -> StrMap` | Otro diccionario con ese valor |
| `map_without(m: StrMap, key: str) -> StrMap` | Otro diccionario sin esa clave |
| `map_get(m: StrMap, key: str) -> Option<str>` | Lee un valor |
| `map_has(m: StrMap, key: str) -> bool` | ¿Existe la clave? |
| `map_remove(m: StrMap, key: str)` | Borra una clave |
| `map_len(m: StrMap) -> int` | Número de claves |

`map_set` y `map_remove` cambian el diccionario para todos los que lo tienen. Úsalas solo dentro de la función que lo crea con `let mut`, por ejemplo para agrupar datos. Si llegó de fuera, usa `map_with` y `map_without`, que devuelven otro; el compilador avisa si no. En el modelo de `std/app` guarda una lista de `struct`, y busca en ella con `list_find`.

## std/math

Trabaja con `float`. Constantes: `PI`, `TAU` y `E`.

| Función | Resultado |
|---|---|
| `math_abs(x: float) -> float`, `math_sqrt(x: float) -> float` | Valor absoluto, raíz cuadrada |
| `math_floor(x: float) -> float`, `math_ceil(x: float) -> float` | Redondeo hacia abajo, hacia arriba |
| `math_round(x: float) -> float`, `math_trunc(x: float) -> float` | Al entero más cercano, sin decimales |
| `math_min(a: float, b: float) -> float`, `math_max(a: float, b: float) -> float` | Menor, mayor |
| `math_clamp(x: float, lo: float, hi: float) -> float` | Limita a un intervalo |
| `math_sin(x: float) -> float`, `math_cos(x: float) -> float`, `math_tan(x: float) -> float` | Trigonometría en radianes |
| `math_atan2(y: float, x: float) -> float` | Ángulo de un punto |
| `math_pow(a: float, b: float) -> float`, `math_exp(x: float) -> float`, `math_log(x: float) -> float` | Potencia, exponencial, logaritmo natural |
| `math_random() -> float` | Aleatorio entre 0 y 1 |

Si el número está justo en medio, `math_round` elige el par: `2.5` da `2.0` y `3.5` da `4.0`.

## Ejemplo de datos

Este archivo prueba `std/list`, `std/map`, `std/math`, `std/json` y las funciones integradas. Ejecútalo con `rtplus test`:

```rust
module demo_datos

import "std/list"
import "std/map"
import "std/math"
import "std/json"

struct Producto {
    nombre: str,
    precio: float,
}

test "std/list" {
    let numeros = [3, -1, 4]
    let total = numeros
        |> list_filter(_, |n: int| -> bool { n > 0 })
        |> list_map(_, |n: int| -> int { n * 10 })
        |> list_fold(_, 0, |suma: int, n: int| -> int { suma + n })
    assert(total == 70, "30 + 40")
    assert(list_any(numeros, |n: int| -> bool { n < 0 }), "hay un negativo")
    assert(list_reverse(numeros)[0] == 4, "invertida")

    let productos = [
        Producto { nombre: "Taza", precio: 6.5 },
        Producto { nombre: "Plato", precio: 9.0 },
    ]
    match list_find(productos, |p: Producto| -> bool { p.precio > 7.0 }) {
        Some(p) => assert(p.nombre == "Plato", "el primero que cumple"),
        None => panic("debía encontrarlo"),
    }
}

test "std/map" {
    let mut ajustes = map_new()
    map_set(ajustes, "tema", "claro")
    map_set(ajustes, "tema", "oscuro")
    assert(map_len(ajustes) == 1, "la clave se reemplaza")
    assert(map_has(ajustes, "tema"), "existe")
    match map_get(ajustes, "tema") {
        Some(v) => assert(v == "oscuro", "último valor"),
        None => panic("falta la clave"),
    }
    let con_idioma = map_with(ajustes, "idioma", "es")
    assert(map_len(con_idioma) == 2 and map_len(ajustes) == 1, "map_with crea otro")
    map_remove(ajustes, "tema")
    assert(map_len(ajustes) == 0, "queda vacío")
}

test "std/math" {
    assert(math_floor(2.7) == 2.0, "floor")
    assert(math_ceil(2.1) == 3.0, "ceil")
    assert(math_clamp(15.0, 0.0, 10.0) == 10.0, "clamp")
    assert(math_abs(-3.0) == 3.0, "abs")
    assert(math_sqrt(PI * PI) == PI, "PI es una constante")
}

test "std/json" {
    match json_parse("{\"edad\": 30, \"activo\": true}") {
        Ok(doc) => match json_get(doc, "edad") {
            Some(v) => match json_as_int(v) {
                Some(n) => assert(n == 30, "lee el entero"),
                None => panic("no es un entero"),
            },
            None => panic("falta 'edad'"),
        },
        Err(_) => panic("JSON inválido"),
    }
    let texto = json_stringify(Json::Arr([Json::Num(1), Json::Null, Json::Str("dos")]))
    assert(texto == "[1,null,\"dos\"]", "serializa")
}

test "cadenas y listas integradas" {
    assert(str_trim("  hola ") == "hola", "trim")
    assert(str_slice("hola mundo", 5, 10) == "mundo", "slice")
    assert(str_index_of("abc", "z") == -1, "no encontrado")
    assert(str_contains("teclado", "clad"), "contains")
    assert(str_len("ñ") == 2, "cuenta bytes, no letras")
    assert("${2 + 3} de ${10}" == "5 de 10", "interpolación")

    let mut xs = [10, 20, 30]
    push(xs, 40)
    set_at(xs, 0, 11)
    remove_at(xs, 1)
    assert(len(xs) == 3 and xs[0] == 11 and xs[1] == 30, "listas mutables")
    match pop(xs) {
        Some(n) => assert(n == 40, "pop devuelve el último"),
        None => panic("no estaba vacía"),
    }
}
```

## std/time

| Función | Resultado |
|---|---|
| `time_now_ms() -> float` | Milisegundos desde 1970 |
| `perf_now() -> float` | Reloj preciso para medir duraciones |
| `time_format_iso(ms: float) -> str` | Fecha en texto ISO, en UTC |
| `time_set_timeout(ms: int, cb: fn()) -> int` | Ejecuta una vez |
| `time_set_interval(ms: int, cb: fn()) -> int` | Repite |
| `time_clear_timer(id: int)` | Cancela cualquiera de los dos |
| `raf_request(cb: fn())` | Ejecuta antes del siguiente repintado |

## std/canvas

| Función | Efecto |
|---|---|
| `canvas_get(selector: str) -> int` | Obtiene el lienzo; `0` si no existe |
| `canvas_clear(ctx: int, w: int, h: int)` | Borra |
| `canvas_fill_style(ctx: int, color: str)` | Elige el color de relleno |
| `canvas_fill_rect(ctx: int, x: int, y: int, w: int, h: int)` | Rectángulo |
| `canvas_fill_circle(ctx: int, x: int, y: int, r: int)` | Círculo |
| `canvas_stroke_line(ctx: int, x1: int, y1: int, x2: int, y2: int, w: int)` | Línea de grosor `w` |
| `canvas_fill_text(ctx: int, text: str, x: int, y: int)` | Texto |

Este ejemplo mueve un círculo y se detiene. Necesita `<canvas id="lienzo" width="200" height="100"></canvas>` en la página:

```rust
module demo_canvas

import "std/canvas"
import "std/ref"
import "std/time"

fn dibujar(ctx: int, x: int) {
    canvas_clear(ctx, 200, 100)
    canvas_fill_style(ctx, "#0ea5e9")
    canvas_fill_circle(ctx, x, 50, 10)
    canvas_stroke_line(ctx, 0, 70, 200, 70, 2)
    canvas_fill_text(ctx, "x = ${x}", 10, 20)
}

export fn init() {
    let ctx = canvas_get("#lienzo")
    let x = ref_new(0)
    let reloj = ref_new(0)
    dibujar(ctx, 0)
    ref_set(reloj, time_set_interval(50, || {
        ref_set(x, ref_get(x) + 10)
        dibujar(ctx, ref_get(x))
        if ref_get(x) >= 100 {
            time_clear_timer(ref_get(reloj))
        }
    }))
}

export fn fecha() -> str {
    time_format_iso(0.0)
}
```

## std/ws

| Función | Efecto |
|---|---|
| `ws_connect(url: str, on_open: fn(), on_msg: fn(str), on_close: fn(int)) -> int` | Abre la conexión |
| `ws_send(handle: int, msg: str) -> bool` | Envía; `false` si no está abierta |
| `ws_close(handle: int)` | La cierra |
| `ws_ready_state(handle: int) -> int` | `0` conectando, `1` abierta, `2` cerrando, `3` cerrada |

`on_close` recibe el código de cierre. No hay reconexión automática.

```rust
module demo_ws

import "std/app"
import "std/ws"

struct Modelo { conexion: Option<int>, estado: str, ultimo: str }

enum Msg { Conectar, Creada(int), Abierta, Llego(str), Cerrada(int), Saludar, Salir }

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Conectar => Modelo { ..m, estado: "conectando" },
        Msg::Creada(id) => Modelo { ..m, conexion: Some(id) },
        Msg::Abierta => Modelo { ..m, estado: "conectado" },
        Msg::Llego(texto) => Modelo { ..m, ultimo: texto },
        Msg::Cerrada(codigo) => Modelo { ..m, conexion: None, estado: "cerrado (${codigo})" },
        Msg::Saludar | Msg::Salir => m,
    }
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        ui_leaf("p", "estado", m.estado),
        ui_leaf("p", "ultimo", m.ultimo),
        ui_btn("", "Saludar", || send(Msg::Saludar)),
        ui_btn("", "Salir", || send(Msg::Salir)),
    ])
}

fn effect(m: Modelo, msg: Msg, send: fn(Msg)) {
    match msg {
        Msg::Conectar => send(Msg::Creada(ws_connect(
            "wss://ejemplo.com/chat",
            || send(Msg::Abierta),
            |texto: str| send(Msg::Llego(texto)),
            |codigo: int| send(Msg::Cerrada(codigo)),
        ))),
        Msg::Saludar => match m.conexion {
            Some(id) => {
                let _enviado = ws_send(id, "hola")
            },
            None => {},
        },
        Msg::Salir => match m.conexion {
            Some(id) => ws_close(id),
            None => {},
        },
        _ => {},
    }
}

export fn init() {
    let send = app_run_fx("#app", Modelo { conexion: None, estado: "", ultimo: "" }, update, view, effect)
    send(Msg::Conectar)
}
```

## std/test

Controla el navegador simulado de [`rtplus test`](05-comandos.md#rtplus-test). Úsalo solo dentro de bloques `test`: en la página estas funciones dan un error.

| Función | Efecto |
|---|---|
| `test_http(method: str, url: str, status: int, body: str)` | Prepara una respuesta. Si preparas varias para la misma dirección, se usan en orden y la última se repite. Prepáralas todas antes de la primera petición |
| `test_wait(ms: int)` | Adelanta el reloj, entrega las respuestas pendientes y ejecuta los temporizadores |
| `test_http_after(ms: int, method: str, url: str, status: int, body: str)` | Igual, pero la respuesta tarda `ms` |
| `test_sent_body() -> str`, `test_sent_count() -> int` | Cuerpo de la última petición, y cuántas ha habido |
| `test_go(path: str)`, `test_path() -> str` | Cambia la dirección, como los botones del navegador, y la lee |
| `test_click(target: str)` | Pulsa |
| `test_type(target: str, text: str)` | Sustituye el valor de un campo, o elige la opción con ese `value` |
| `test_key(target: str, key: str)` | Pulsa una tecla: `Enter`, `Escape`, `Tab`, `Shift+Tab`... Con `""` va a lo que tenga el foco |
| `test_text(target) -> str`, `test_value(target) -> str`, `test_attr(target, name) -> str` | Texto, valor (`"true"` o `"false"` en casillas) y atributo |
| `test_file(target: str, name: str, mime: str, text: str)` | Elige un archivo con ese nombre, tipo y contenido en un campo de archivo |
| `test_saved_file() -> str` | Último archivo descargado, por ejemplo con `csv_save`: el nombre, un salto de línea y el contenido |
| `test_count(target: str) -> int` | Cuántos elementos cumplen un selector |
| `test_focused() -> str` | Qué tiene el foco: `#id`, o su nombre si no tiene `id` |

`target` es el nombre que lee la persona, como `Guardar` o la etiqueta de un campo. También vale un selector sencillo: `#id`, `.clase`, `tbody tr`, `[role="alert"]`. El test falla si el elemento no existe o está detrás de un diálogo abierto.

## Funciones integradas

Disponibles siempre, sin `import`. También puedes insertar valores en un texto con `"Total: ${n}"`.

| Texto | Resultado |
|---|---|
| `str_len(s)` | Longitud en bytes |
| `str_slice(s, desde, hasta)` | Fragmento, por posiciones en bytes |
| `str_index_of(s, buscado)` | Posición, o `-1` |
| `str_byte(s, i)` | El byte de esa posición, de 0 a 255 |
| `str_contains(s, buscado)`, `str_starts_with(s, inicio)` | `bool` |
| `str_concat(textos)` | Une una lista `[str]`. Con muchos trozos es mucho más rápido y usa menos memoria que `+` en un bucle |
| `str_trim(s)` | Sin espacios en los extremos |
| `str_to_int(s)`, `str_to_float(s)` | `Option` con el número. `str_to_float` admite exponentes, como `1.5e-3` |
| `char_to_str(n)` | El carácter Unicode número `n`: `233` da `é` |
| `a < b`, `a >= b`... | Comparan por orden de los caracteres. Las mayúsculas van antes que las minúsculas, y `ñ` o `á` después de `z` |
| `int_to_str(n)`, `float_to_str(x)` | Texto |

| Listas | Resultado |
|---|---|
| `len(xs)` | Número de elementos |
| `xs[i]` | Elemento, contando desde 0. Si la posición no existe, detiene el programa |
| `push(xs, v)` | Añade al final |
| `pop(xs)` | Quita el último y lo devuelve en un `Option` |
| `set_at(xs, i, v)` | Reemplaza. Si la posición no existe, detiene el programa |
| `remove_at(xs, i)` | Quita el de esa posición; no lo devuelve |
| `clear_list(xs)` | La vacía |

Siguiente: [Comandos](05-comandos.md)
