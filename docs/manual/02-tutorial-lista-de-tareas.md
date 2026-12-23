# 2. Tutorial: una lista de tareas

Vas a construir una aplicación que añade, completa, borra y filtra tareas, y que las recuerda al recargar la página. Cada paso deja una aplicación que funciona.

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
  <script type="module">
    import { loadRtModule } from "./dist/app.mjs";
    const { exports: app } = await loadRtModule("./dist/app.wasm");
    app.init();
  </script>
</body>
</html>
```

El contenido de `<div id="app">` lo generará RT+.

## Paso 1. Mostrar una lista

Crea `tareas/app.rt`:

```rust
module tareas

import "std/ui"

struct Tarea {
    id: int,
    titulo: str,
    hecha: bool,
}

mut raiz: int = 0
mut montado: Option<MountedNode> = None
mut tareas: [Tarea] = []
mut siguiente_id: int = 1

fn agregar(titulo: str) {
    push(tareas, Tarea { id: siguiente_id, titulo: titulo, hecha: false })
    siguiente_id = siguiente_id + 1
}

fn fila(t: Tarea) -> VNode {
    ui_keyed("t${t.id}", ui_el("li", "", [
        ui_leaf("span", "", t.titulo),
    ]))
}

fn vista() -> VNode {
    let filas: [VNode] = []
    for t in tareas {
        push(filas, fila(t))
    }
    ui_el("main", "", [
        ui_leaf("h1", "", "Mis tareas"),
        ui_el("ul", "lista", filas),
    ])
}

fn render() {
    montado = Some(ui_render(raiz, montado, vista()))
}

export fn init() {
    raiz = dom_query("#app")
    tareas = []
    agregar("Aprender RT+")
    agregar("Escribir mi primera app")
    render()
}
```

Arranca el servidor y abre <http://127.0.0.1:8080>:

```bash
rtplus dev tareas/app.rt
```

Aparecen dos tareas. El programa tiene cuatro partes:

- **Datos.** `struct Tarea` describe una tarea. `tareas` es la lista actual.
- **Vista.** `vista()` convierte los datos en una descripción de la página. `ui_el` crea un elemento con hijos y `ui_leaf` uno con texto.
- **Render.** `render()` compara la vista nueva con la anterior y cambia en la página solo lo distinto.
- **Arranque.** `init()` busca el contenedor, prepara los datos y pinta por primera vez.

`ui_keyed` da a cada fila una clave única. Así RT+ reconoce la misma fila aunque la lista cambie de orden o pierda elementos.

## Paso 2. Añadir tareas

Añade esta variable debajo de `siguiente_id`. Guarda lo que se va escribiendo:

```rust
mut borrador: str = ""
```

Añade estas dos funciones después de `agregar`:

```rust
fn enviar() {
    let titulo = str_trim(borrador)
    if titulo != "" {
        agregar(titulo)
        borrador = ""
    }
    render()
}

fn formulario() -> VNode {
    ui_form("nueva", || enviar(), [
        ui_input(
            "campo",
            "¿Qué hay que hacer?",
            borrador,
            |texto: str| {
                borrador = texto
                render()
            },
            |tecla: str| {},
        ),
        ui_btn("", "Añadir", || {}),
    ])
}
```

Y sustituye `vista` para incluir el formulario:

```rust
fn vista() -> VNode {
    let filas: [VNode] = []
    for t in tareas {
        push(filas, fila(t))
    }
    ui_el("main", "", [
        ui_leaf("h1", "", "Mis tareas"),
        formulario(),
        ui_el("ul", "lista", filas),
    ])
}
```

`ui_input` recibe dos funciones: una se ejecuta al escribir y la otra al pulsar una tecla. La segunda no se usa aquí, porque el formulario ya se envía con Enter. El botón también envía el formulario, así que su propia función queda vacía.

Llama a `render()` en cada cambio del campo. Si no lo haces, RT+ no sabrá que el campo tiene texto y no lo vaciará después.

## Paso 3. Completar y borrar

Añade estas funciones después de `agregar`:

```rust
fn posicion(id: int) -> int {
    let mut i = 0
    while i < len(tareas) {
        if tareas[i].id == id {
            return i
        }
        i = i + 1
    }
    -1
}

fn alternar(id: int) {
    let i = posicion(id)
    if i >= 0 {
        let t = tareas[i]
        set_at(tareas, i, Tarea { ..t, hecha: not t.hecha })
    }
}

fn eliminar(id: int) {
    let i = posicion(id)
    if i >= 0 {
        remove_at(tareas, i)
    }
}
```

Los campos de un `struct` no se modifican. Se crea una copia con el cambio, `Tarea { ..t, hecha: not t.hecha }`, y `set_at` la coloca en la lista.

Sustituye `fila`:

```rust
fn fila(t: Tarea) -> VNode {
    let id = t.id
    let clase = if t.hecha { "hecha" } else { "" }
    let marca = if t.hecha { "Deshacer" } else { "Hecha" }
    ui_keyed("t${id}", ui_el("li", clase, [
        ui_leaf("span", "", t.titulo),
        ui_btn("marcar", marca, || {
            alternar(id)
            render()
        }),
        ui_btn("borrar", "Borrar", || {
            eliminar(id)
            render()
        }),
    ]))
}
```

Cada botón recuerda el `id` de su fila.

## Paso 4. Filtrar

Añade otra variable global:

```rust
mut filtro: str = "todas"
```

Añade estas funciones después de `eliminar`:

```rust
fn visible(t: Tarea) -> bool {
    if filtro == "pendientes" {
        not t.hecha
    } else if filtro == "hechas" {
        t.hecha
    } else {
        true
    }
}

fn pendientes() -> int {
    let mut n = 0
    for t in tareas {
        if not t.hecha {
            n = n + 1
        }
    }
    n
}

fn boton_filtro(nombre: str, texto: str) -> VNode {
    let clase = if filtro == nombre { "activo" } else { "" }
    ui_btn(clase, texto, || {
        filtro = nombre
        render()
    })
}
```

Sustituye `vista`:

```rust
fn vista() -> VNode {
    let filas: [VNode] = []
    for t in tareas {
        if visible(t) {
            push(filas, fila(t))
        }
    }
    let aviso = if len(filas) == 0 { "No hay tareas que mostrar." } else { "" }
    ui_el("main", "", [
        ui_leaf("h1", "", "Mis tareas"),
        formulario(),
        ui_el("nav", "filtros", [
            boton_filtro("todas", "Todas"),
            boton_filtro("pendientes", "Pendientes"),
            boton_filtro("hechas", "Hechas"),
        ]),
        ui_el("ul", "lista", filas),
        ui_leaf("p", "aviso", aviso),
        ui_leaf("p", "resumen", "Pendientes: ${pendientes()} de ${len(tareas)}"),
    ])
}
```

El aviso siempre está en la página, vacío o con texto. Es más sencillo que ponerlo y quitarlo.

## Paso 5. Guardar en el navegador

Añade dos módulos debajo de `import "std/ui"`. El almacenamiento del navegador está en `std/http`:

```rust
import "std/json"
import "std/http"
```

Añade las funciones que convierten las tareas a JSON y de vuelta, después de `boton_filtro`:

```rust
fn tareas_a_json() -> str {
    let items: [Json] = []
    for t in tareas {
        push(items, Json::Obj([
            JsonEntry { key: "id", val: Json::Num(t.id) },
            JsonEntry { key: "titulo", val: Json::Str(t.titulo) },
            JsonEntry { key: "hecha", val: Json::Bool(t.hecha) },
        ]))
    }
    json_stringify(Json::Arr(items))
}

fn campo_int(j: Json, clave: str) -> int {
    match json_get(j, clave) {
        Some(v) => match json_as_int(v) {
            Some(n) => n,
            None => 0,
        },
        None => 0,
    }
}

fn campo_str(j: Json, clave: str) -> str {
    match json_get(j, clave) {
        Some(v) => match json_as_str(v) {
            Some(s) => s,
            None => "",
        },
        None => "",
    }
}

fn campo_bool(j: Json, clave: str) -> bool {
    match json_get(j, clave) {
        Some(v) => match json_as_bool(v) {
            Some(b) => b,
            None => false,
        },
        None => false,
    }
}

fn cargar_json(texto: str) {
    tareas = []
    siguiente_id = 1
    match json_parse(texto) {
        Ok(doc) => match doc {
            Json::Arr(items) => {
                for item in items {
                    let id = campo_int(item, "id")
                    push(tareas, Tarea {
                        id: id,
                        titulo: campo_str(item, "titulo"),
                        hecha: campo_bool(item, "hecha"),
                    })
                    if id >= siguiente_id {
                        siguiente_id = id + 1
                    }
                }
            },
            _ => {},
        },
        Err(_) => {},
    }
}
```

Si no hay datos guardados, `storage_get` devuelve una cadena vacía, `json_parse` da error y la lista queda vacía.

Añade `guardar_y_render` junto a `render`:

```rust
fn render() {
    montado = Some(ui_render(raiz, montado, vista()))
}

fn guardar_y_render() {
    storage_set("mis-tareas", tareas_a_json())
    render()
}
```

Úsala cuando cambien las tareas. `enviar` queda así:

```rust
fn enviar() {
    let titulo = str_trim(borrador)
    if titulo != "" {
        agregar(titulo)
        borrador = ""
    }
    guardar_y_render()
}
```

`fila` queda así, con el cambio en los dos botones:

```rust
fn fila(t: Tarea) -> VNode {
    let id = t.id
    let clase = if t.hecha { "hecha" } else { "" }
    let marca = if t.hecha { "Deshacer" } else { "Hecha" }
    ui_keyed("t${id}", ui_el("li", clase, [
        ui_leaf("span", "", t.titulo),
        ui_btn("marcar", marca, || {
            alternar(id)
            guardar_y_render()
        }),
        ui_btn("borrar", "Borrar", || {
            eliminar(id)
            guardar_y_render()
        }),
    ]))
}
```

Por último, `init` carga lo guardado en lugar de crear tareas de ejemplo:

```rust
export fn init() {
    raiz = dom_query("#app")
    cargar_json(storage_get("mis-tareas"))
    render()
}
```

Añade una tarea y recarga la página. Sigue ahí.

## Paso 6. Probar la lógica

Los bloques `test` se escriben en el mismo archivo y no se incluyen en la aplicación compilada. Añade al final:

```rust
test "agregar, alternar y eliminar" {
    tareas = []
    siguiente_id = 1
    agregar("a")
    agregar("b")
    alternar(1)
    assert(tareas[0].hecha, "la tarea 1 debe quedar hecha")
    assert(pendientes() == 1, "queda una pendiente")
    eliminar(1)
    assert(len(tareas) == 1, "queda una tarea")
    assert(tareas[0].titulo == "b", "queda la segunda")
}

test "guardar y cargar conserva los datos" {
    tareas = []
    siguiente_id = 1
    agregar("Comprar piñas")
    alternar(1)
    cargar_json(tareas_a_json())
    assert(len(tareas) == 1, "vuelve una tarea")
    assert(tareas[0].titulo == "Comprar piñas", "conserva acentos")
    assert(tareas[0].hecha, "conserva el estado")
    assert(siguiente_id == 2, "el siguiente id continúa")
}
```

Ejecútalos:

```bash
rtplus test tareas/app.rt
```

```text
Tests en tareas/app.rt:
  PASS agregar, alternar y eliminar
  PASS guardar y cargar conserva los datos
Resumen: 2 pasaron, 0 fallaron
```

Los tests de un archivo comparten las variables globales. Por eso cada uno empieza vaciando la lista.

## Publicar

Genera la versión final:

```bash
rtplus build tareas/app.rt --out-dir tareas/dist --js --release
```

Sube `index.html` y la carpeta `dist` a cualquier servidor web estático. No funciona abriendo `index.html` con doble clic: el navegador necesita recibirlo por HTTP.

## Programa completo

<details>
<summary><code>tareas/app.rt</code></summary>

```rust
module tareas

import "std/ui"
import "std/json"
import "std/http"

struct Tarea {
    id: int,
    titulo: str,
    hecha: bool,
}

mut raiz: int = 0
mut montado: Option<MountedNode> = None
mut tareas: [Tarea] = []
mut siguiente_id: int = 1
mut borrador: str = ""
mut filtro: str = "todas"

fn agregar(titulo: str) {
    push(tareas, Tarea { id: siguiente_id, titulo: titulo, hecha: false })
    siguiente_id = siguiente_id + 1
}

fn posicion(id: int) -> int {
    let mut i = 0
    while i < len(tareas) {
        if tareas[i].id == id {
            return i
        }
        i = i + 1
    }
    -1
}

fn alternar(id: int) {
    let i = posicion(id)
    if i >= 0 {
        let t = tareas[i]
        set_at(tareas, i, Tarea { ..t, hecha: not t.hecha })
    }
}

fn eliminar(id: int) {
    let i = posicion(id)
    if i >= 0 {
        remove_at(tareas, i)
    }
}

fn visible(t: Tarea) -> bool {
    if filtro == "pendientes" {
        not t.hecha
    } else if filtro == "hechas" {
        t.hecha
    } else {
        true
    }
}

fn pendientes() -> int {
    let mut n = 0
    for t in tareas {
        if not t.hecha {
            n = n + 1
        }
    }
    n
}

fn boton_filtro(nombre: str, texto: str) -> VNode {
    let clase = if filtro == nombre { "activo" } else { "" }
    ui_btn(clase, texto, || {
        filtro = nombre
        render()
    })
}

fn tareas_a_json() -> str {
    let items: [Json] = []
    for t in tareas {
        push(items, Json::Obj([
            JsonEntry { key: "id", val: Json::Num(t.id) },
            JsonEntry { key: "titulo", val: Json::Str(t.titulo) },
            JsonEntry { key: "hecha", val: Json::Bool(t.hecha) },
        ]))
    }
    json_stringify(Json::Arr(items))
}

fn campo_int(j: Json, clave: str) -> int {
    match json_get(j, clave) {
        Some(v) => match json_as_int(v) {
            Some(n) => n,
            None => 0,
        },
        None => 0,
    }
}

fn campo_str(j: Json, clave: str) -> str {
    match json_get(j, clave) {
        Some(v) => match json_as_str(v) {
            Some(s) => s,
            None => "",
        },
        None => "",
    }
}

fn campo_bool(j: Json, clave: str) -> bool {
    match json_get(j, clave) {
        Some(v) => match json_as_bool(v) {
            Some(b) => b,
            None => false,
        },
        None => false,
    }
}

fn cargar_json(texto: str) {
    tareas = []
    siguiente_id = 1
    match json_parse(texto) {
        Ok(doc) => match doc {
            Json::Arr(items) => {
                for item in items {
                    let id = campo_int(item, "id")
                    push(tareas, Tarea {
                        id: id,
                        titulo: campo_str(item, "titulo"),
                        hecha: campo_bool(item, "hecha"),
                    })
                    if id >= siguiente_id {
                        siguiente_id = id + 1
                    }
                }
            },
            _ => {},
        },
        Err(_) => {},
    }
}

fn enviar() {
    let titulo = str_trim(borrador)
    if titulo != "" {
        agregar(titulo)
        borrador = ""
    }
    guardar_y_render()
}

fn formulario() -> VNode {
    ui_form("nueva", || enviar(), [
        ui_input(
            "campo",
            "¿Qué hay que hacer?",
            borrador,
            |texto: str| {
                borrador = texto
                render()
            },
            |tecla: str| {},
        ),
        ui_btn("", "Añadir", || {}),
    ])
}

fn fila(t: Tarea) -> VNode {
    let id = t.id
    let clase = if t.hecha { "hecha" } else { "" }
    let marca = if t.hecha { "Deshacer" } else { "Hecha" }
    ui_keyed("t${id}", ui_el("li", clase, [
        ui_leaf("span", "", t.titulo),
        ui_btn("marcar", marca, || {
            alternar(id)
            guardar_y_render()
        }),
        ui_btn("borrar", "Borrar", || {
            eliminar(id)
            guardar_y_render()
        }),
    ]))
}

fn vista() -> VNode {
    let filas: [VNode] = []
    for t in tareas {
        if visible(t) {
            push(filas, fila(t))
        }
    }
    let aviso = if len(filas) == 0 { "No hay tareas que mostrar." } else { "" }
    ui_el("main", "", [
        ui_leaf("h1", "", "Mis tareas"),
        formulario(),
        ui_el("nav", "filtros", [
            boton_filtro("todas", "Todas"),
            boton_filtro("pendientes", "Pendientes"),
            boton_filtro("hechas", "Hechas"),
        ]),
        ui_el("ul", "lista", filas),
        ui_leaf("p", "aviso", aviso),
        ui_leaf("p", "resumen", "Pendientes: ${pendientes()} de ${len(tareas)}"),
    ])
}

fn render() {
    montado = Some(ui_render(raiz, montado, vista()))
}

fn guardar_y_render() {
    storage_set("mis-tareas", tareas_a_json())
    render()
}

export fn init() {
    raiz = dom_query("#app")
    cargar_json(storage_get("mis-tareas"))
    render()
}

test "agregar, alternar y eliminar" {
    tareas = []
    siguiente_id = 1
    agregar("a")
    agregar("b")
    alternar(1)
    assert(tareas[0].hecha, "la tarea 1 debe quedar hecha")
    assert(pendientes() == 1, "queda una pendiente")
    eliminar(1)
    assert(len(tareas) == 1, "queda una tarea")
    assert(tareas[0].titulo == "b", "queda la segunda")
}

test "guardar y cargar conserva los datos" {
    tareas = []
    siguiente_id = 1
    agregar("Comprar piñas")
    alternar(1)
    cargar_json(tareas_a_json())
    assert(len(tareas) == 1, "vuelve una tarea")
    assert(tareas[0].titulo == "Comprar piñas", "conserva acentos")
    assert(tareas[0].hecha, "conserva el estado")
    assert(siguiente_id == 2, "el siguiente id continúa")
}
```

</details>

Siguiente: [El patrón de estado y `render()`](03-estado-y-render.md)
