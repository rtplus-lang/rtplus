# 4. Referencia de la biblioteca estándar

> **En pocas palabras.** Es un catálogo: qué funciones trae RT+ y qué hace cada una. No se lee seguido. Búscalo cuando necesites algo concreto, o escribe en la terminal `rtplus guide` y el nombre del módulo, como `rtplus guide list`.

Los módulos se importan con `import "std/nombre"` y sus funciones quedan disponibles directamente.

| Módulo | Para qué sirve |
|---|---|
| [HTML: `std/tag` y `std/html`](#html-stdtag-y-stdhtml) | Elementos HTML con funciones, atributos y eventos |
| [`std/ui`](#stdui) | Interfaces que se actualizan solas a partir del estado |
| [`std/app`](#stdapp) | Aplicaciones sin variables globales: modelo, mensajes y vista |
| [`std/storage`](#stdstorage) | Guardar datos en el navegador |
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
| [`std/gpu`](#stdgpu) | Cálculos en la tarjeta gráfica |
| [`std/webgl`](#stdwebgl) | Gráficos 3D y shaders GLSL con WebGL |
| [`std/shell`](#stdshell) | Avisos entre aplicaciones separadas de una misma página |
| [`std/api`](07-aplicaciones-de-gestion.md#stdapi) | Cliente de una API JSON |
| [`std/auth`](07-aplicaciones-de-gestion.md#stdauth) | Sesión de usuario |
| [`std/form`](07-aplicaciones-de-gestion.md#stdform) | Formularios con validación |
| [`std/part`](07-aplicaciones-de-gestion.md#stdpart) | Componentes con estado propio |
| [`std/combo`](07-aplicaciones-de-gestion.md#stdcombo) | Campo que busca mientras se escribe, en una lista o en un servidor |
| [`std/table`](07-aplicaciones-de-gestion.md#stdtable) | Tablas con orden, filtros, selección y páginas |
| [`std/decimal`](07-aplicaciones-de-gestion.md#stddecimal) | Decimales exactos para importes e impuestos |
| [`std/i18n`](07-aplicaciones-de-gestion.md#stdi18n) | Idiomas, plurales y textos con huecos |
| [`std/kit`](07-aplicaciones-de-gestion.md#stdkit) | Componentes con estilos, tema claro y oscuro e impresión |
| [`std/file`](07-aplicaciones-de-gestion.md#stdfile) | Elegir, subir y leer archivos |
| [`std/csv`](07-aplicaciones-de-gestion.md#stdcsv) | Crear, descargar y leer CSV |
| [`std/task`](07-aplicaciones-de-gestion.md#stdtask) | Cálculos largos en segundo plano, sin congelar la página |
| [`std/report`](07-aplicaciones-de-gestion.md#stdreport) | Enviar los fallos a tu servidor |
| [`std/format`](07-aplicaciones-de-gestion.md#stdformat) | Fechas, números y moneda |
| [`std/date`](07-aplicaciones-de-gestion.md#stddate) | Sumar días y meses, y comparar fechas |
| [`std/test`](#stdtest) | Simular la página, la red y el reloj en las pruebas |
| [`std/dom` y `std/http`](18-uso-avanzado.md) | Uso avanzado: acceso directo a la página y a la red |
| [Funciones integradas](#funciones-integradas) | Texto y listas, sin importar nada |

`Option<T>` significa que el resultado puede faltar: `Some(valor)` o `None`. `Result<T, E>` es `Ok(valor)` o `Err(error)`. Ambos se leen con `match`.

## HTML: `std/tag` y `std/html`

`std/tag` crea un elemento y `std/html` lo completa. Las dos dan un `VNode`, igual que `std/ui`, y se pueden mezclar. El alias es obligatorio: sin él llegarían al programa nombres como `a`, `p` o `data`.

```rust
import "std/html" as html
import "std/tag" as tag
```

No hace falta importar `std/ui`. Cada función de `std/tag` no recibe nada: `tag.p()`, `tag.section()`, `tag.h1()`. `tag.custom("mi-boton")` crea un elemento propio; el nombre lleva un guion. Las de `std/html` reciben primero el elemento y devuelven otro, así que se encadenan con `|>`.

Los nombres son los de HTML, con `_` en lugar de `-`: `html.tabindex`, `html.accept_charset`. `html.for` y `html.as` se escriben así aunque `for` y `as` sean palabras de RT+: detrás de un punto, una palabra reservada es un nombre.

La lista de elementos está en [elementos.md](../html/elementos.md). La de atributos, eventos y ARIA, en [atributos.md](../html/atributos.md).

### Valores

Un atributo tiene el mismo tipo en todos los elementos.

| En HTML | En RT+ | Ejemplo |
|---|---|---|
| Está o no está | `bool` | `html.disabled(_, m.enviando)` |
| `"true"`/`"false"`, `"yes"`/`"no"`, `"on"`/`"off"` | `bool` | `html.draggable(_, true)` |
| Entero | `int` | `html.colspan(_, 2)` |
| Decimal | `float` | `html.low(_, 0.2)` |
| Texto, dirección, lista de valores | `str` | `html.type(_, "email")` |

`value`, `min`, `max` y `step` son `str`, porque en `input` pueden ser fechas. Con `false`, un atributo que está o no está no se escribe. Los de `"true"`/`"false"` se escriben siempre. Los valores fijos son textos: el compilador los comprueba cuando están escritos en el código.

### Texto, hijos y lo que no es un atributo

| Quiero | Escribo |
|---|---|
| Un elemento con texto | `tag.p() \|> html.text(_, "Hola")` |
| Un elemento con hijos | `tag.ul() \|> html.children(_, filas)` |
| Un texto suelto entre hijos | `html.text("Hola")` |

`html.text` admite uno o dos valores. Con uno crea un texto; con dos lo pone dentro del elemento. Usada como valor, `list_map(nombres, html.text)`, es la de uno. `text` y `children` se sustituyen: un elemento tiene lo uno o lo otro.

| Función | Qué hace |
|---|---|
| `html.class(_, "a b")` | Clase. Los avisos de clases sin estilo funcionan igual que con `ui_el` |
| `html.key(_, "id")` | Clave para las listas, como `ui_keyed` |
| `html.dataset(_, "evento", "clic")` | `data-evento="clic"` |
| `html.aria(_, "expanded", "true")` | `aria-expanded="true"`. El valor siempre es `str` |
| `html.role(_, "tab")` | `role` |
| `html.css_var(_, "--avance", "40%")` | Variable de CSS, como `ui_var` |
| `html.attr(_, "nombre", "valor")` | Cualquier otro. Para elementos propios y atributos que aún no están en la tabla |

`html.attr` con un nombre de la tabla se comprueba igual que su función.

### Eventos

`html.on_<evento>(_, función)`, para los eventos que HTML admite en un elemento.

| Evento | Función que recibe |
|---|---|
| `on_input`, `on_change` | `fn(str)`, con el valor del campo |
| `on_check` | `fn(bool)`, al marcar o desmarcar una casilla |
| `on_keydown`, `on_keyup` | `fn(str)`, con la tecla |
| `on_scroll` | `fn(int)`, con la posición |
| Los demás | `fn()` |

`html.on(_, "mi-evento", |v| …)` es para eventos propios. Lo que ya hacen `ui_on_keys`, `ui_stop`, `ui_keep_focus` y `ui_dialog` sigue en [`std/ui`](#stdui).

```rust
module html_campo

import "std/app"
import "std/html" as html
import "std/tag" as tag
import "std/test"

struct Modelo { correo: str }

enum Msg { Correo(str) }

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Correo(texto) => Modelo { correo: texto },
    }
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    tag.div() |> html.class(_, "campo") |> html.children(_, [
        tag.label() |> html.for(_, "correo") |> html.text(_, "Correo"),
        tag.input()
            |> html.id(_, "correo")
            |> html.type(_, "email")
            |> html.required(_, true)
            |> html.value(_, m.correo)
            |> html.on_input(_, |x| send(Msg::Correo(x))),
    ])
}

export fn init() {
    app_run("#app", Modelo { correo: "" }, update, view)
}

test "escribe el correo" {
    init()
    test_type("Correo", "ana@ejemplo.es")
    assert(test_value("Correo") == "ana@ejemplo.es", "guarda lo escrito")
}
```

El compilador avisa o da error cuando el HTML no vale: un atributo que el elemento no tiene, un hijo que no puede ir ahí, un `img` sin `src`. Los más habituales están en [Errores comunes](14-errores-comunes.md).

## std/ui

Estas funciones cambian la página fuera de lo que dibujas. Llámalas desde `effect` o al empezar, en `init`:

| Función | Efecto |
|---|---|
| `page_title(title: str)` | Cambia el título de la pestaña |
| `page_meta(name: str, content: str)` | Pone una etiqueta `<meta>`, como `description` u `og:title`. Con `""` la quita |
| `page_canonical(url: str)` | Dice a los buscadores cuál es la dirección principal de la página |
| `page_json_ld(json: str)` | Datos para buscadores en formato Schema.org, como texto JSON |
| `dom_focus(id: str)` | Da el foco a un campo |

Con [`rtplus prerender --template`](05-comandos.md#rtplus-prerender), lo que pongas en `init` queda escrito en el `<head>` de la página generada. Así lo leen también los buscadores que no ejecutan el programa.

### Crear elementos

| Función | Resultado |
|---|---|
| `ui_el(tag: str, cls: str, children: [VNode]) -> VNode` | Elemento con hijos |
| `ui_el_attrs(tag: str, cls: str, attrs: [Attr], children: [VNode]) -> VNode` | Elemento con atributos e hijos |
| `ui_leaf(tag: str, cls: str, text: str) -> VNode` | Elemento con texto |
| `ui_text(text: str) -> VNode` | Texto sin etiqueta, para mezclarlo con otros elementos: `[ui_text("Lee la "), enlace, ui_text(".")]`. No admite clase, atributos ni eventos. Varios seguidos son un solo texto: si los separa el CSS, con `gap`, usa `ui_leaf("span", ...)` |
| `ui_btn(cls: str, text: str, cb: fn()) -> VNode` | Botón |
| `ui_input(cls: str, placeholder: str, value: str, on_input: fn(str), on_keydown: fn(str)) -> VNode` | Campo de texto |
| `ui_form(cls: str, on_submit: fn(), children: [VNode]) -> VNode` | Formulario; no recarga la página al enviarse |
| `ui_link(cls: str, href: str, text: str, on_click: fn()) -> VNode` | Enlace. A otra página del mismo sitio llama a `on_click` sin recargar |
| `ui_checkbox(cls: str, checked: bool, on_check: fn(bool)) -> VNode` | Casilla. Muestra siempre `checked` |
| `ui_attr(name: str, val: str) -> Attr` | Atributo para `ui_el_attrs` |
| `ui_bool_attr(attrs: [Attr], name: str, on: bool) -> [Attr]` | Devuelve la lista con un atributo de sí o no, como `disabled` u `open`, puesto o quitado según `on` |
| `ui_data(name: str, val: str) -> Attr` | Atributo `data-<name>` |
| `ui_aria(name: str, val: str) -> Attr` | Atributo `aria-<name>` |
| `ui_var(node: VNode, name: str, val: str) -> VNode` | El mismo elemento, con una variable CSS como `"--gastos-avance"`. Mira [Valores calculados](11-css-y-rtplus.md#valores-calculados) |
| `ui_keyed(key: str, node: VNode) -> VNode` | El mismo elemento, con una clave |

`cls` es la clase CSS. Usa `""` si no hay ninguna. [CSS y RT+](11-css-y-rtplus.md) explica cómo nombrarlas. `on_input` recibe el texto completo del campo y `on_keydown` el nombre de la tecla, como `"Enter"` o `"Escape"`.

También puedes crear SVG (empezando por `svg`) y MathML (empezando por `math`) con `ui_el` y `ui_el_attrs`. Para un `select`, copia el elemento y añade `value` y `on_input`:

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
    app_run("#app", "azul", |_antes, elegido| elegido, selector)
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
| `ui_on(node: VNode, event: str, cb: fn(str)) -> VNode` | Con cualquier otro evento, como `"dblclick"`. El texto llega vacío, salvo con `"toggle"` en un `details`: `"true"` si se abre y `"false"` si se cierra |
| `ui_stop(node: VNode) -> VNode` | No llama a nada: los clics de `node` no llegan a los elementos que lo contienen |
| `ui_keep_focus(node: VNode) -> VNode` | No llama a nada: al pulsar `node` con el ratón, el foco se queda donde estaba. El clic funciona igual |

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
    let campo = ui_input("nombre", "Nombre", "", |_s| {}, |_t| {})
    let fila = ui_el("div", "fila", [
        ui_leaf("span", "", "Factura 7"),
        // Sin `ui_stop`, borrar también abriría la fila.
        ui_stop(ui_btn("borrar", "Borrar", || send(Msg::Borrar))),
    ])
    ui_el("main", "", [
        ui_checkbox("activa", m.activa, |si| send(Msg::Activar(si))),
        ui_on_blur(campo, || send(Msg::Salir)),
        VNode { ..fila, on_click: Some(|| send(Msg::Abrir)) },
        ui_on_keys(ui_el_attrs("div", "menu", [ui_attr("tabindex", "0")], []), ["ArrowDown", "ArrowUp"],
            |tecla| send(Msg::Mover(tecla))),
        ui_leaf("p", "", m.aviso),
    ])
}

export fn init() {
    app_run("#app", Modelo { activa: false, abierta: false, aviso: "" }, update, view)
}
```

`ui_on_focus` y `ui_on_blur` valen para el propio campo. Para saber si el foco entra en un grupo, usa `ui_on(grupo, "focusin", ...)`.

`ui_keep_focus` sirve para lo que acompaña a un campo, como una lista de sugerencias. Sin él, pulsar una sugerencia saca el foco del campo antes del clic; si al salir se cierra la lista, el clic se pierde:

```rust
module sugerencias

import "std/app"
import "std/test"

struct Modelo { texto: str, abierta: bool }

enum Msg { Escribir(str), Elegir(str), Salir }

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Escribir(t) => Modelo { texto: t, abierta: true },
        Msg::Elegir(t) => Modelo { texto: t, abierta: false },
        Msg::Salir => Modelo { ..m, abierta: false },
    }
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    let campo = ui_input("ciudad", "Ciudad", m.texto, |t| send(Msg::Escribir(t)), |_k| {})
    let opcion = VNode { ..ui_leaf("p", "opcion", "León"), on_click: Some(|| send(Msg::Elegir("León"))) }
    ui_el("main", "", [
        ui_on_blur(campo, || send(Msg::Salir)),
        ui_keep_focus(ui_el("div", "lista", if m.abierta { [opcion] } else { [] })),
    ])
}

export fn init() {
    app_run("#app", Modelo { texto: "", abierta: false }, update, view)
}

test "elegir con el ratón no saca el foco del campo" {
    init()
    test_type(".ciudad", "le")
    test_click(".opcion")
    assert(test_value(".ciudad") == "León" and test_focused() == "Ciudad", "elegido")
}
```

### Mostrar en la página

| Función | Resultado |
|---|---|
| `ui_render(root_handle: int, prev: Option<MountedNode>, next: VNode) -> MountedNode` | Pinta la vista o la actualiza. `std/app` la llama por ti |

`ui_mount` y `ui_patch`, que cambian un solo elemento, están en [Uso avanzado](18-uso-avanzado.md#stddom).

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
            ui_input("nombre", "Tu nombre", m.nombre, |texto| send(Msg::Nombre(texto)), |tecla| {
                if tecla == "Escape" {
                    send(Msg::Nombre(""))
                }
            }),
            boton_seguro("limpiar", "Limpiar", || send(Msg::Nombre(""))),
            ui_btn("enviar", "Enviar", || {}),
        ]),
        ui_link("ayuda", "#/ayuda", "Ayuda", || {}),
        ui_el("ul", "", list_map(["rojo", "verde", "azul"], |c| ui_keyed(c, ui_leaf("li", "", c)))),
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
import "std/storage"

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
        ui_input("nombre", "Tu nombre", m.nombre, |s| send(Msg::Nombre(s)), |_k| {}),
        ui_leaf("p", "", "${m.nombre}: ${m.cuenta}"),
        ui_btn("sumar", "Sumar", || send(Msg::Sumar(1))),
        ui_btn("reiniciar", "Reiniciar", || send(Msg::Reiniciar)),
    ])
}

fn guardar(m: Modelo, msg: Msg, _send: fn(Msg)) {
    match msg {
        Msg::Sumar(_) | Msg::Reiniciar => storage_set("cuenta", "${m.cuenta}"),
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
- Para avisar desde fuera de la vista, guarda lo que devuelve `app_run`: `let send = app_run(...)` y después `router_on_popstate(|ruta| send(Msg::Ruta(ruta)))`.
- Si `selector` no existe, no se pinta nada.

### Si algo falla

Cuando falla `update` o `view`, ese mensaje se descarta: la pantalla y el modelo se quedan como estaban y la aplicación sigue respondiendo. El campo que se estaba editando vuelve a mostrar lo que guarda el modelo. El error aparece en la consola y llega a [`std/report`](07-aplicaciones-de-gestion.md#stdreport), que sirve para avisar a la persona.

- Si el navegador rechaza un dibujo a medias, por ejemplo por un nombre de atributo no válido, RT+ vacía `selector` y dibuja otra vez el último modelo que se mostró bien. Se pierden el foco y el desplazamiento. No pongas otro contenido dentro de `selector`.
- Si la aplicación se queda sin memoria, en el modo [`wasm`](06-problemas-y-limites.md#memoria) RT+ la limpia y la aplicación sigue respondiendo. En el modo por defecto hay que [recargar la página](06-problemas-y-limites.md#wasmgc).
- `effect` se ejecuta después de dibujar: si falla, el cambio ya está hecho y se conserva.
- Si `update` cambia una lista del modelo con `push` o `set_at`, ese cambio no se puede deshacer. Por eso debe devolver un modelo nuevo.
- Si falla el primer dibujo, no hay nada anterior que mostrar y la página queda vacía. Prueba la vista con el modelo inicial en un `test`.
- Esto solo ocurre con `app_run` y `app_run_fx`. Si llamas tú a `ui_render`, el estado que hayas cambiado antes del fallo se queda cambiado.

Hay una aplicación completa en [`examples/notes`](../../examples/notes/notes.rt).

## std/storage

| Función | Efecto |
|---|---|
| `storage_get(key: str) -> str` | Lee de `localStorage`; `""` si no existe |
| `storage_set(key: str, val: str)` | Guarda en `localStorage`. Si está lleno o bloqueado, avisa en la consola y el programa sigue |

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
| `router_back_history()` | Vuelve atrás en el historial del navegador |
| `router_navigate(path: str, on_change: fn(str))` | Cambia la ruta si es distinta y llama a `on_change` |
| `router_on_popstate(cb: fn(str))` | Avisa al usar atrás y adelante |
| `router_parse_url(raw: str) -> UrlParts` | Separa `path`, `query` y `hash` |
| `router_query(path: str, key: str) -> Option<str>` | Lee un parámetro, ya descodificado: `+` y `%20` son espacios |
| `router_query_all(path: str) -> [RouteParam]` | Lista todos los parámetros de consulta descodificados |
| `router_build_url(path: str, params: [RouteParam]) -> str` | Construye una URL codificando sus parámetros |
| `router_resolve(routes: [Route], path: str) -> Option<RouteHit>` | Resuelve la primera ruta (`Route`) que coincide, con sus `params` |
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
        match router_query(ruta, "id") {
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
    router_on_popstate(|ruta| send(Msg::Ruta(ruta)))
}
```

Si tienes muchas páginas, escribe la lista de rutas una vez y deja que `router_resolve` busque la que toca. Gana la primera que coincide:

```rust
module rutas_tabla

import "std/router"

fn rutas() -> [Route] {
    [
        Route { name: "inicio", pattern: "/" },
        Route { name: "envio", pattern: "/envios/:id" },
    ]
}

fn pagina(direccion: str) -> str {
    match router_resolve(rutas(), direccion) {
        Some(r) if r.name == "envio" => "Envío " + route_param(r.params, "id"),
        Some(_) => "Inicio",
        None => "No existe",
    }
}

test "elige la página" {
    assert(pagina("/envios/7?ver=mapa") == "Envío 7", "con parámetro")
    assert(pagina("/otra") == "No existe", "ninguna coincide")
}

test "separa y construye direcciones" {
    let partes = router_parse_url("/envios?estado=en ruta#fin")
    assert(partes.path == "/envios" and partes.hash == "fin", "partes")
    let url = router_build_url("/envios", [RouteParam { name: "estado", val: "en ruta" }])
    assert(router_query(url, "estado") == Some("en ruta"), "ida y vuelta")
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
    let hallados = list_filter(xs, |c| str_contains(str_lower(c.nombre), t))
    list_sort(hallados, |a, b| a.saldo > b.saldo)
}

test "busca sin distinguir mayúsculas y ordena" {
    let xs = [Cliente { nombre: "Ñandú", saldo: 1 }, Cliente { nombre: "Peña", saldo: 5 }, Cliente { nombre: "Sol", saldo: 9 }]
    let r = buscar(xs, "Ñ")
    assert(str_join(list_map(r, |c| c.nombre), ", ") == "Peña, Ñandú", "de mayor a menor")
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

- **No pongas cajas en el modelo de `std/app`.** El compilador avisa si lo haces. `update` cambiaría el modelo anterior sin crear otro. Además, si la vista falla, `std/app` recupera el modelo anterior, pero no lo que cambió dentro de una caja. Lo que se ve en pantalla va en el modelo y cambia con un mensaje.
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
        |> list_filter(_, |n| n > 0)
        |> list_map(_, |n| n * 10)
        |> list_fold(_, 0, |suma, n| suma + n)
    assert(total == 70, "30 + 40")
    assert(list_any(numeros, |n| n < 0), "hay un negativo")
    assert(list_reverse(numeros)[0] == 4, "invertida")

    let productos = [
        Producto { nombre: "Taza", precio: 6.5 },
        Producto { nombre: "Plato", precio: 9.0 },
    ]
    match list_find(productos, |p| p.precio > 7.0) {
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
| `time_perf_ms() -> float` | Reloj preciso para medir duraciones |
| `time_format_iso(ms: float) -> str` | Fecha en texto ISO, en UTC |
| `time_set_timeout(ms: int, cb: fn()) -> int` | Ejecuta una vez |
| `time_set_interval(ms: int, cb: fn()) -> int` | Repite |
| `time_clear_timer(id: int)` | Cancela cualquiera de los dos |
| `raf_request(cb: fn())` | Ejecuta antes del siguiente repintado |

## std/canvas

| Función | Efecto |
|---|---|
| `canvas_get(selector: str) -> int` | Obtiene el lienzo; `0` si no existe o no es `<canvas>` (reutiliza el mismo identificador si ya se obtuvo) |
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

`on_close` recibe el código de cierre. No hay reconexión automática. Si la URL es inválida o no hay soporte de `WebSocket`, `ws_connect` devuelve `0` sin lanzar excepción, y al cerrarse libera el identificador.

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
            |texto| send(Msg::Llego(texto)),
            |codigo| send(Msg::Cerrada(codigo)),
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

## std/gpu

Hace muchas cuentas a la vez en la tarjeta gráfica, con WebGPU. Solo compensa con miles de números y la misma operación para todos. Para un cálculo largo normal, usa [`std/task`](07-aplicaciones-de-gestion.md#stdtask).

| Función | Efecto |
|---|---|
| `gpu_available(on_done: fn(bool))` | Dice si este navegador puede usar la tarjeta gráfica |
| `gpu_compute(wgsl: str, input: [float], out_len: int, workgroups_x: int, on_done: fn(Result<[float], str>))` | Ejecuta un programa WGSL sobre `input` y entrega `out_len` números |

- **WGSL** es el lenguaje de la tarjeta gráfica, y va dentro de un texto. Su función debe llamarse `main`, leer de `@binding(0)` y escribir en `@binding(1)`, las dos de tipo `array<f32>`.
- **No todos los navegadores tienen WebGPU**, y aunque lo tengan puede faltar una tarjeta compatible. Prepara siempre otro camino: con `gpu_available` en `false`, o si llega un `Err`, haz la cuenta con `std/task`.
- `out_len` y `workgroups_x` deben ser mayores que cero.
- **Los resultados tienen unas 7 cifras exactas**, porque la tarjeta calcula con decimales de 32 bits. No la uses para dinero.
- `rtplus test` no tiene tarjeta gráfica: `gpu_available` da `false`, y así pruebas el otro camino.

[`examples/gpu`](../../examples/gpu/gpu.rt) es una aplicación completa con los dos caminos.

## std/webgl

Dibuja gráficos 3D y ejecuta shaders GLSL en un `<canvas>` mediante WebGL2/WebGL.

| Función | Efecto |
|---|---|
| `webgl_get(selector: str, vert_glsl: str, frag_glsl: str) -> int` | Inicializa el contexto WebGL sobre el `<canvas>` indicado y compila los shaders; devuelve `> 0` o `0` si falla |
| `webgl_clear(ctx: int, r: float, g: float, b: float, a: float)` | Limpia los buffers de color y profundidad con el color RGBA indicado |
| `webgl_viewport(ctx: int, w: int, h: int)` | Ajusta el tamaño del área de dibujo (`gl.viewport`) |
| `webgl_attr_f32(ctx: int, name: str, values: [float], components: int)` | Sube un atributo de vértices (`vec2`/`vec3`/`vec4`) como `Float32Array` |
| `webgl_uniform_f(ctx: int, name: str, v: float)` | Asigna un `uniform float` en el programa activo |
| `webgl_uniform_2f(ctx: int, name: str, x: float, y: float)` | Asigna un `uniform vec2` en el programa activo |
| `webgl_uniform_3f(ctx: int, name: str, x: float, y: float, z: float)` | Asigna un `uniform vec3` en el programa activo |
| `webgl_uniform_mat4(ctx: int, name: str, mat: [float])` | Asigna un `uniform mat4` (16 `float` en orden *column-major*) |
| `webgl_draw_triangles(ctx: int, count: int)` | Dibuja `count` vértices como triángulos (`GL_TRIANGLES`) |
| `webgl_draw_lines(ctx: int, count: int)` | Dibuja `count` vértices como líneas (`GL_LINES`) |
| `webgl_error(ctx: int) -> str` | Devuelve el último mensaje de error del contexto o cadena vacía |

## std/shell

Pasa avisos entre aplicaciones de RT+ que están en la misma página y no comparten memoria. Solo sirve con [`[shell]` y `[[modules]]`](18-uso-avanzado.md#dividir-una-aplicación-en-módulos); en una aplicación normal no hace nada.

| Función | Efecto |
|---|---|
| `shell_get_session() -> str` | Lee el dato común, como el usuario. `""` si no hay |
| `shell_on_context(cb: fn(str))` | Avisa cuando ese dato cambia |
| `shell_emit_event(topic: str, payload: str)` | Envía un aviso con un tema y un texto |
| `shell_on_event(topic: str, cb: fn(str))` | Recibe los avisos de ese tema |

## std/test

Controla el navegador simulado de [`rtplus test`](05-comandos.md#rtplus-test). Úsalo solo dentro de bloques `test`: en la página estas funciones dan un error.

| Función | Efecto |
|---|---|
| `test_http(method: str, url: str, status: int, body: str)` | Prepara una respuesta. Si preparas varias para la misma dirección, se usan en orden y la última se repite. Prepáralas todas antes de la primera petición |
| `test_wait(ms: int)` | Adelanta el reloj, entrega las respuestas pendientes y ejecuta los temporizadores |
| `test_http_after(ms: int, method: str, url: str, status: int, body: str)` | Igual, pero la respuesta tarda `ms` |
| `test_sent_body() -> str`, `test_sent_count() -> int` | Cuerpo de la última petición, y cuántas ha habido |
| `test_go(path: str)`, `test_path() -> str` | Cambia la dirección, como los botones del navegador, y la lee |
| `test_click(target: str)` | Pulsa con el ratón: el foco pasa a lo pulsado y, si no lo admite, el campo que lo tenía lo pierde |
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
