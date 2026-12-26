# 2. Tutorial: una lista de tareas

> **En pocas palabras.** Haces una lista de tareas de verdad, en seis pasos cortos. Después de cada uno la aplicación funciona, así que puedes parar y seguir otro día. Si te pierdes, al final está el programa completo para copiar.

Vas a construir una aplicación que añade, completa, borra y filtra tareas, y que las recuerda al recargar la página. Cada paso deja una aplicación que funciona.

```mermaid
flowchart LR
    UI["Vista (input, botones, ui_keyed)"] -->|Msg| UP["update(Modelo, Msg)"]
    UP --> MOD["Modelo { tareas, texto, filtro }"]
    MOD --> UI
    UP -.->|effect| ST["localStorage (tareas_v1)"]
```

> **Consejo:** deja `rtplus dev tareas/app.rt` abierto mientras avanzas. Cada vez que guardes el archivo, verás el resultado en el navegador al instante.

## Preparación

Crea una carpeta `tareas` con este `index.html`. No cambiará en todo el tutorial.

```html
<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Mis tareas</title>
  <style>
    body { font-family: system-ui, sans-serif; max-width: 32rem; margin: 2rem auto; padding: 0 1rem; }
    form { display: flex; gap: .5rem; }
    input { flex: 1; padding: .5rem; }
    ul { list-style: none; padding: 0; }
    li { display: flex; gap: .5rem; align-items: center; padding: .4rem 0; }
    li span { flex: 1; }
    li.hecha span { text-decoration: line-through; opacity: .6; }
    button.activo { font-weight: bold; }
  </style>
</head>
<body>
  <div id="app"></div>
  <script type="module" src="./dist/app.start.js"></script>
</body>
</html>
```

El contenido de `<div id="app">` lo generará RT+.

## Paso 1. Mostrar una lista

Crea `tareas/app.rt`:

```rust
module tareas

import "std/app"
import "std/list"

struct Tarea {
    id: int,
    titulo: str,
    hecha: bool,
}

struct Modelo {
    tareas: [Tarea],
    siguiente_id: int,
}

enum Msg {
    Borrar(int),
}

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Borrar(id) => Modelo { ..m, tareas: list_filter(m.tareas, |t| t.id != id) },
    }
}

fn fila(t: Tarea, send: fn(Msg)) -> VNode {
    ui_keyed("t${t.id}", ui_el("li", "", [
        ui_leaf("span", "", t.titulo),
        ui_btn("borrar", "Borrar", || send(Msg::Borrar(t.id))),
    ]))
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        ui_leaf("h1", "", "Mis tareas"),
        ui_el("ul", "lista", list_map(m.tareas, |t| fila(t, send))),
    ])
}

export fn init() {
    let tareas = [
        Tarea { id: 1, titulo: "Aprender RT+", hecha: false },
        Tarea { id: 2, titulo: "Escribir mi primera app", hecha: false },
    ]
    app_run("#app", Modelo { tareas: tareas, siguiente_id: 3 }, update, view)
}
```

Arranca el servidor y abre <http://127.0.0.1:8080>:

```bash
rtplus dev tareas/app.rt
```

Aparecen dos tareas, y puedes borrarlas. El programa tiene cuatro partes:

- **Modelo.** `struct Modelo` reúne todo el estado de la aplicación. No hay variables sueltas.
- **Mensajes.** `enum Msg` enumera lo que puede pasar. Cada uno lleva sus datos: `Borrar(int)` lleva el `id`.
- **`update`.** Recibe el modelo y un mensaje, y devuelve el modelo nuevo. No cambia el que recibe.
- **`view`.** Convierte el modelo en una descripción de la página. `ui_el` crea un elemento con hijos y `ui_leaf` uno con texto. `send` envía un mensaje.

`app_run` une las partes: dibuja el modelo inicial y, con cada mensaje, llama a `update` y cambia en la página solo lo distinto.

`ui_keyed` da a cada fila una clave única. Así RT+ reconoce la misma fila aunque la lista cambie de orden o pierda elementos.

## Paso 2. Añadir tareas

El modelo guarda también lo que se va escribiendo, y hay dos mensajes nuevos. Sustituye `Modelo` y `Msg`:

```rust
struct Modelo {
    tareas: [Tarea],
    siguiente_id: int,
    borrador: str,
}

enum Msg {
    Borrar(int),
    Escribir(str),
    Agregar,
}
```

Añade `agregar` antes de `update`:

```rust
fn agregar(m: Modelo) -> Modelo {
    let titulo = str_trim(m.borrador)
    if titulo == "" {
        m
    } else {
        let nueva = Tarea { id: m.siguiente_id, titulo: titulo, hecha: false }
        Modelo { ..m, tareas: list_add(m.tareas, nueva), siguiente_id: m.siguiente_id + 1, borrador: "" }
    }
}
```

Los campos de un `struct` y las listas no se modifican. `Modelo { ..m, borrador: "" }` crea una copia con ese cambio, y `list_add` devuelve otra lista con un elemento más.

Sustituye `update`. Si olvidas un mensaje, el compilador te dice cuál falta:

```rust
fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Borrar(id) => Modelo { ..m, tareas: list_filter(m.tareas, |t| t.id != id) },
        Msg::Escribir(texto) => Modelo { ..m, borrador: texto },
        Msg::Agregar => agregar(m),
    }
}
```

Añade el formulario antes de `view`:

```rust
fn formulario(m: Modelo, send: fn(Msg)) -> VNode {
    ui_form("nueva", || send(Msg::Agregar), [
        ui_input(
            "campo",
            "¿Qué hay que hacer?",
            m.borrador,
            |texto| send(Msg::Escribir(texto)),
            |_tecla| {},
        ),
        ui_btn("", "Añadir", || {}),
    ])
}
```

`ui_input` recibe dos funciones: una se ejecuta al escribir y la otra al pulsar una tecla. La segunda no se usa aquí, porque el formulario ya se envía con Enter. El botón también envía el formulario, así que su propia función queda vacía.

Ponlo en `view`, debajo del título:

```rust
        ui_leaf("h1", "", "Mis tareas"),
        formulario(m, send),
```

Y en `init`, da un valor al campo nuevo: `Modelo { tareas: tareas, siguiente_id: 3, borrador: "" }`.

## Paso 3. Completar

Añade el mensaje `Alternar(int)` a `Msg` y su caso a `update`:

```rust
        Msg::Alternar(id) => Modelo { ..m, tareas: alternar(m.tareas, id) },
```

Añade `alternar` antes de `update`:

```rust
fn alternar(tareas: [Tarea], id: int) -> [Tarea] {
    list_map(tareas, |t| if t.id == id { Tarea { ..t, hecha: not t.hecha } } else { t })
}
```

Sustituye `fila`:

```rust
fn fila(t: Tarea, send: fn(Msg)) -> VNode {
    ui_keyed("t${t.id}", ui_el("li", if t.hecha { "hecha" } else { "" }, [
        ui_leaf("span", "", t.titulo),
        ui_btn("marcar", if t.hecha { "Deshacer" } else { "Hecha" }, || send(Msg::Alternar(t.id))),
        ui_btn("borrar", "Borrar", || send(Msg::Borrar(t.id))),
    ]))
}
```

## Paso 4. Filtrar

El filtro es una de tres opciones, así que es un `enum`. Añádelo antes de `Modelo`, junto con su campo:

```rust
enum Filtro { Todas, Pendientes, Hechas }

struct Modelo {
    tareas: [Tarea],
    siguiente_id: int,
    borrador: str,
    filtro: Filtro,
}
```

Añade el mensaje `Filtrar(Filtro)` a `Msg`, su caso a `update` y `filtro: Filtro::Todas` al modelo de `init`:

```rust
        Msg::Filtrar(filtro) => Modelo { ..m, filtro: filtro },
```

Añade estas funciones antes de `view`:

```rust
fn visibles(tareas: [Tarea], filtro: Filtro) -> [Tarea] {
    list_filter(tareas, |t| match filtro {
        Filtro::Todas => true,
        Filtro::Pendientes => not t.hecha,
        Filtro::Hechas => t.hecha,
    })
}

fn boton_filtro(m: Modelo, filtro: Filtro, texto: str, send: fn(Msg)) -> VNode {
    ui_btn(if m.filtro == filtro { "activo" } else { "" }, texto, || send(Msg::Filtrar(filtro)))
}
```

Sustituye `view`:

```rust
fn view(m: Modelo, send: fn(Msg)) -> VNode {
    let filas = visibles(m.tareas, m.filtro)
    let pendientes = len(visibles(m.tareas, Filtro::Pendientes))
    ui_el("main", "", [
        ui_leaf("h1", "", "Mis tareas"),
        formulario(m, send),
        ui_el("nav", "filtros", [
            boton_filtro(m, Filtro::Todas, "Todas", send),
            boton_filtro(m, Filtro::Pendientes, "Pendientes", send),
            boton_filtro(m, Filtro::Hechas, "Hechas", send),
        ]),
        ui_el("ul", "lista", list_map(filas, |t| fila(t, send))),
        ui_leaf("p", "aviso", if len(filas) == 0 { "No hay tareas que mostrar." } else { "" }),
        ui_leaf("p", "resumen", "Pendientes: ${pendientes} de ${len(m.tareas)}"),
    ])
}
```

Las pendientes no están en el modelo: se calculan a partir de las tareas, así que nunca se desfasan. El aviso siempre está en la página, vacío o con texto. Es más sencillo que ponerlo y quitarlo.

## Paso 5. Guardar en el navegador

Añade dos módulos. El almacenamiento del navegador está en `std/storage`:

```rust
import "std/json"
import "std/storage"
```

`json` delante de un `struct` crea las funciones que lo convierten a JSON y de vuelta. Sustituye `Tarea` y añade `Guardado`:

```rust
json struct Tarea {
    id: int,
    titulo: str,
    hecha: bool,
}

json struct Guardado {
    tareas: [Tarea],
}
```

Añade antes de `init`:

```rust
fn a_json(tareas: [Tarea]) -> str {
    json_stringify(guardado_to_json(Guardado { tareas: tareas }))
}

fn desde_json(texto: str) -> [Tarea] {
    match json_parse(texto) {
        Ok(doc) => match guardado_from_json(doc) {
            Ok(guardado) => guardado.tareas,
            Err(_) => [],
        },
        Err(_) => [],
    }
}

fn modelo(tareas: [Tarea]) -> Modelo {
    let mayor = list_fold(tareas, 0, |n, t| if t.id > n { t.id } else { n })
    Modelo { tareas: tareas, siguiente_id: mayor + 1, borrador: "", filtro: Filtro::Todas }
}

fn effect(m: Modelo, msg: Msg, _send: fn(Msg)) {
    match msg {
        Msg::Agregar | Msg::Alternar(_) | Msg::Borrar(_) => storage_set("mis-tareas", a_json(m.tareas)),
        _ => {},
    }
}
```

`update` y `view` solo calculan. Lo que toca algo de fuera, como guardar o pedir datos, va en `effect`, que se llama después de pintar con el modelo nuevo.

Si no hay datos guardados, `storage_get` devuelve una cadena vacía, `json_parse` da error y la lista queda vacía.

Por último, `init` usa `app_run_fx`, que es `app_run` con `effect`, y carga lo guardado en lugar de crear tareas de ejemplo:

```rust
export fn init() {
    app_run_fx("#app", modelo(desde_json(storage_get("mis-tareas"))), update, view, effect)
}
```

Añade una tarea y recarga la página. Sigue ahí.

## Paso 6. Probar

Los bloques `test` se escriben en el mismo archivo y no se incluyen en la aplicación compilada. Como `update` solo calcula, se prueba sin navegador. Con `std/test` también puedes escribir y pulsar en una página simulada. Añade `import "std/test"` y, al final:

```rust
test "agregar, alternar y borrar" {
    let antes = update(modelo([]), Msg::Escribir("Comprar piñas"))
    let m = update(update(antes, Msg::Agregar), Msg::Alternar(1))
    assert(m.tareas[0].hecha, "la tarea 1 debe quedar hecha")
    assert(m.borrador == "", "vacía el campo")
    assert(len(update(m, Msg::Borrar(1)).tareas) == 0, "no queda ninguna")
    assert(len(antes.tareas) == 0, "el modelo anterior no cambia")
}

test "guardar y cargar conserva los datos" {
    let tareas = [Tarea { id: 7, titulo: "Comprar piñas", hecha: true }]
    let m = modelo(desde_json(a_json(tareas)))
    assert(m.tareas == tareas, "vuelve igual, con acentos")
    assert(m.siguiente_id == 8, "el siguiente id continúa")
}

test "la pantalla" {
    init()
    test_type("¿Qué hay que hacer?", "Regar")
    test_click("Añadir")
    assert(test_text("li span") == "Regar", "aparece")
    test_click("Hechas")
    assert(test_count("li") == 0, "aún no está hecha")
}
```

Ejecútalos:

```bash
rtplus test tareas/app.rt
```

```text
Tests en tareas/app.rt:
  PASS agregar, alternar y borrar
  PASS guardar y cargar conserva los datos
  PASS la pantalla
Resumen: 3 pasaron, 0 fallaron
```

## Publicar

Genera la versión final:

```bash
rtplus build tareas/app.rt --out-dir tareas/dist --js
```

Sube `index.html` y la carpeta `dist` a cualquier servidor web estático. No funciona abriendo `index.html` con doble clic: el navegador necesita recibirlo por HTTP.

## Siguientes retos

Cuando domines este tutorial, prueba a ampliarlo por tu cuenta:

1. **Contador de pendientes:** muestra en un párrafo cuántas tareas quedan sin completar calculándolo en `view` con `list_filter`.
2. **Limpiar completadas:** añade un mensaje `LimpiarHechas` y un botón que deje solo las pendientes.
3. **Editar al hacer doble clic** o conectar la lista a un servidor siguiendo las [recetas prácticas](20-recetas.md).

## Programa completo

<details>
<summary><code>tareas/app.rt</code></summary>

```rust
module tareas

import "std/app"
import "std/list"
import "std/json"
import "std/storage"
import "std/test"

json struct Tarea {
    id: int,
    titulo: str,
    hecha: bool,
}

json struct Guardado {
    tareas: [Tarea],
}

enum Filtro { Todas, Pendientes, Hechas }

struct Modelo {
    tareas: [Tarea],
    siguiente_id: int,
    borrador: str,
    filtro: Filtro,
}

enum Msg {
    Escribir(str),
    Agregar,
    Alternar(int),
    Borrar(int),
    Filtrar(Filtro),
}

fn agregar(m: Modelo) -> Modelo {
    let titulo = str_trim(m.borrador)
    if titulo == "" {
        m
    } else {
        let nueva = Tarea { id: m.siguiente_id, titulo: titulo, hecha: false }
        Modelo { ..m, tareas: list_add(m.tareas, nueva), siguiente_id: m.siguiente_id + 1, borrador: "" }
    }
}

fn alternar(tareas: [Tarea], id: int) -> [Tarea] {
    list_map(tareas, |t| if t.id == id { Tarea { ..t, hecha: not t.hecha } } else { t })
}

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Escribir(texto) => Modelo { ..m, borrador: texto },
        Msg::Agregar => agregar(m),
        Msg::Alternar(id) => Modelo { ..m, tareas: alternar(m.tareas, id) },
        Msg::Borrar(id) => Modelo { ..m, tareas: list_filter(m.tareas, |t| t.id != id) },
        Msg::Filtrar(filtro) => Modelo { ..m, filtro: filtro },
    }
}

fn visibles(tareas: [Tarea], filtro: Filtro) -> [Tarea] {
    list_filter(tareas, |t| match filtro {
        Filtro::Todas => true,
        Filtro::Pendientes => not t.hecha,
        Filtro::Hechas => t.hecha,
    })
}

fn formulario(m: Modelo, send: fn(Msg)) -> VNode {
    ui_form("nueva", || send(Msg::Agregar), [
        ui_input(
            "campo",
            "¿Qué hay que hacer?",
            m.borrador,
            |texto| send(Msg::Escribir(texto)),
            |_tecla| {},
        ),
        ui_btn("", "Añadir", || {}),
    ])
}

fn fila(t: Tarea, send: fn(Msg)) -> VNode {
    ui_keyed("t${t.id}", ui_el("li", if t.hecha { "hecha" } else { "" }, [
        ui_leaf("span", "", t.titulo),
        ui_btn("marcar", if t.hecha { "Deshacer" } else { "Hecha" }, || send(Msg::Alternar(t.id))),
        ui_btn("borrar", "Borrar", || send(Msg::Borrar(t.id))),
    ]))
}

fn boton_filtro(m: Modelo, filtro: Filtro, texto: str, send: fn(Msg)) -> VNode {
    ui_btn(if m.filtro == filtro { "activo" } else { "" }, texto, || send(Msg::Filtrar(filtro)))
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    let filas = visibles(m.tareas, m.filtro)
    let pendientes = len(visibles(m.tareas, Filtro::Pendientes))
    ui_el("main", "", [
        ui_leaf("h1", "", "Mis tareas"),
        formulario(m, send),
        ui_el("nav", "filtros", [
            boton_filtro(m, Filtro::Todas, "Todas", send),
            boton_filtro(m, Filtro::Pendientes, "Pendientes", send),
            boton_filtro(m, Filtro::Hechas, "Hechas", send),
        ]),
        ui_el("ul", "lista", list_map(filas, |t| fila(t, send))),
        ui_leaf("p", "aviso", if len(filas) == 0 { "No hay tareas que mostrar." } else { "" }),
        ui_leaf("p", "resumen", "Pendientes: ${pendientes} de ${len(m.tareas)}"),
    ])
}

fn a_json(tareas: [Tarea]) -> str {
    json_stringify(guardado_to_json(Guardado { tareas: tareas }))
}

fn desde_json(texto: str) -> [Tarea] {
    match json_parse(texto) {
        Ok(doc) => match guardado_from_json(doc) {
            Ok(guardado) => guardado.tareas,
            Err(_) => [],
        },
        Err(_) => [],
    }
}

fn modelo(tareas: [Tarea]) -> Modelo {
    let mayor = list_fold(tareas, 0, |n, t| if t.id > n { t.id } else { n })
    Modelo { tareas: tareas, siguiente_id: mayor + 1, borrador: "", filtro: Filtro::Todas }
}

fn effect(m: Modelo, msg: Msg, _send: fn(Msg)) {
    match msg {
        Msg::Agregar | Msg::Alternar(_) | Msg::Borrar(_) => storage_set("mis-tareas", a_json(m.tareas)),
        _ => {},
    }
}

export fn init() {
    app_run_fx("#app", modelo(desde_json(storage_get("mis-tareas"))), update, view, effect)
}

test "agregar, alternar y borrar" {
    let antes = update(modelo([]), Msg::Escribir("Comprar piñas"))
    let m = update(update(antes, Msg::Agregar), Msg::Alternar(1))
    assert(m.tareas[0].hecha, "la tarea 1 debe quedar hecha")
    assert(m.borrador == "", "vacía el campo")
    assert(len(update(m, Msg::Borrar(1)).tareas) == 0, "no queda ninguna")
    assert(len(antes.tareas) == 0, "el modelo anterior no cambia")
}

test "guardar y cargar conserva los datos" {
    let tareas = [Tarea { id: 7, titulo: "Comprar piñas", hecha: true }]
    let m = modelo(desde_json(a_json(tareas)))
    assert(m.tareas == tareas, "vuelve igual, con acentos")
    assert(m.siguiente_id == 8, "el siguiente id continúa")
}

test "la pantalla" {
    init()
    test_type("¿Qué hay que hacer?", "Regar")
    test_click("Añadir")
    assert(test_text("li span") == "Regar", "aparece")
    test_click("Hechas")
    assert(test_count("li") == 0, "aún no está hecha")
}
```

</details>

Siguiente: [Modelo, mensajes y vista](03-estado-y-render.md)
