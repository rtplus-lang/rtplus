# 9. Tutorial: una app de gastos

> **En pocas palabras.** Tu segunda aplicación, ya con dos páginas, un formulario que avisa de los errores y una tabla con buscador. Es más larga que la lista de tareas: hazla por partes.

Vas a construir una aplicación con dos páginas, un formulario con validación, una tabla que se ordena y se busca, una pregunta antes de borrar y datos guardados en el navegador. Usa [`std/app`](04-referencia-std.md#stdapp), sin variables globales, y los componentes de [aplicaciones de gestión](07-aplicaciones-de-gestion.md).

El resultado está en [`examples/gastos`](../../examples/gastos/). Conviene haber hecho antes el [primer tutorial](02-tutorial-lista-de-tareas.md).

```mermaid
flowchart LR
    R["std/router (/, /nuevo)"] --> V["view(Modelo, send)"]
    F["std/form (reglas + validación)"] --> V
    T["std/table (orden + búsqueda)"] --> V
    V -->|Msg| U["update(Modelo, Msg)"]
    U -.->|effect| S["std/storage (gastos)"]
```

## Preparación

```bash
rtplus new gastos
```

Borra `src/main.rt`, crea `gastos.rt` en la carpeta del proyecto y cambia la entrada en `rt.toml`:

```toml
entry = "gastos.rt"
```

Sustituye `index.html`. Las direcciones empiezan por `/` para que también funcionen en `/nuevo`:

```html
<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Mis gastos</title>
</head>
<body>
  <div id="app"></div>
  <script type="module" src="/dist/gastos.start.js"></script>
</body>
</html>
```

`gastos.rt` se escribe por partes, en el orden de este capítulo. La app compila cuando están todas. Empieza así:

```rust
module gastos

import "std/app"
import "std/form"
import "std/format"
import "std/storage"
import "std/json"
import "std/kit"
import "std/list"
import "std/router"
import "std/table"
import "std/test"
import "std/text"
```

## 1. Los datos

> **Cómo se organiza `gastos.rt`:** `json struct Gasto` genera `gasto_to_json` y `gasto_from_json` automáticamente para guardar y leer la lista en `localStorage` sin escribir código de conversión a mano.

```rust
json struct Gasto {
    id: int,
    concepto: str,
    categoria: str,
    centavos: i64,
}

json struct Libro { gastos: [Gasto] }

struct Modelo {
    ruta: str,
    gastos: [Gasto],
    form: Form,
    tabla: TableState,
    aviso: str,
    borrar: Option<Gasto>,
}

enum Msg {
    Ir(str),
    Ruta(str),
    Campo(FormMsg),
    Guardar,
    Tabla(TableMsg),
    Preguntar(Gasto),
    Borrar(int),
    Conservar,
}
```

- `json struct` crea las funciones que guardan y leen el dato como JSON. Las usarás en el paso 5.
- El dinero va en centavos y en `i64`. Con `float` se pierden centavos.
- `Modelo` reúne todo el estado: la página, los gastos, el formulario, la tabla, el aviso y el gasto que se quiere borrar.
- `Msg` enumera todo lo que puede pasar. `Ir` es un clic en un enlace y `Ruta`, el botón atrás del navegador.

## 2. Los cambios

```rust
fn reglas() -> [FormRule] {
    [
        rule_required("concepto", "Escribe el concepto"),
        rule_required("categoria", "Elige una categoría"),
        rule("importe", "Escribe un importe como 12.50", |v| parse_money(v, 2) != None),
    ]
}

fn form_vacio() -> Form {
    form_new("gasto", [form_field("concepto", ""), form_field("categoria", ""), form_field("importe", "")])
}

fn siguiente_id(gastos: [Gasto]) -> int {
    list_fold(gastos, 0, |mayor, g| if g.id > mayor { g.id } else { mayor }) + 1
}

fn guardar(m: Modelo) -> Modelo {
    let f = form_submit(m.form, reglas())
    match parse_money(form_value(f, "importe"), 2) {
        Some(centavos) if f.sending => {
            let nuevo = Gasto {
                id: siguiente_id(m.gastos),
                concepto: str_trim(form_value(f, "concepto")),
                categoria: form_value(f, "categoria"),
                centavos: centavos,
            }
            Modelo { ..m, gastos: list_add(m.gastos, nuevo), form: form_vacio(), ruta: "/", aviso: "Gasto guardado" }
        },
        _ => Modelo { ..m, form: f },
    }
}

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Ir(ruta) | Msg::Ruta(ruta) => Modelo { ..m, ruta: ruta, aviso: "", borrar: None },
        Msg::Campo(x) => Modelo { ..m, form: form_update(m.form, reglas(), x) },
        Msg::Guardar => guardar(m),
        Msg::Tabla(x) => Modelo { ..m, tabla: table_update(m.tabla, x) },
        Msg::Preguntar(g) => Modelo { ..m, borrar: Some(g) },
        Msg::Conservar => Modelo { ..m, borrar: None },
        Msg::Borrar(id) => Modelo {
            ..m,
            gastos: list_filter(m.gastos, |g| g.id != id),
            borrar: None,
            aviso: "Gasto borrado",
        },
    }
}
```

`update` recibe el modelo y lo que ha pasado, y devuelve el modelo nuevo. No toca la página ni guarda nada.

`form_submit` comprueba las reglas. Si hay errores, `sending` queda en `false` y el formulario los muestra.

## 3. La tabla

> **Sin mutar la lista:** `table_local` filtra, ordena y pagina sobre los datos del modelo y devuelve una `TablePage<Gasto>` lista para `table_view`, dejando intacta la lista original.

```rust
fn dinero(centavos: i64) -> str {
    format_money(centavos, "MXN", "es-MX")
}

fn tabla(send: fn(Msg)) -> Table<Gasto> {
    Table {
        id: "gastos",
        caption: "Gastos",
        columns: [
            table_col("concepto", "Concepto", |g| ui_leaf("span", "", g.concepto), |a, b| str_lower(a.concepto) < str_lower(b.concepto)),
            table_col("categoria", "Categoría", |g| kit_badge(Tone::Info, g.categoria), |a, b| a.categoria < b.categoria),
            table_col("importe", "Importe", |g| ui_leaf("span", "", dinero(g.centavos)), |a, b| a.centavos < b.centavos),
            table_col_plain("acciones", "Acciones", |g| kit_button(Kind::Danger, "Borrar", || send(Msg::Preguntar(g)))),
        ],
        row_key: |g| "${g.id}",
        row_name: |g| g.concepto,
        selectable: false,
        labels: table_labels_es(),
    }
}

fn coincide(g: Gasto, texto: str) -> bool {
    str_contains(str_lower(g.concepto), str_lower(texto))
}
```

Cada columna lleva una clave, un título, una función que dibuja la celda y otra que dice qué fila va antes. `table_col_plain` no se ordena, así que no lleva la última.

## 4. Las páginas

```rust
fn pagina_lista(m: Modelo, send: fn(Msg)) -> VNode {
    let t = tabla(send)
    let pagina = table_local(t, m.tabla, m.gastos, coincide)
    let total = list_fold(m.gastos, 0 as i64, |suma, g| suma + g.centavos)
    let campo = ui_input("gastos-buscar", "Buscar por concepto", m.tabla.query, |q| send(Msg::Tabla(TableMsg::Query(q))), |_tecla| {})
    let buscar = VNode { ..campo, attrs: list_add(campo.attrs, ui_attr("aria-label", "Buscar")) }
    ui_el("section", "", [
        kit_title("Mis gastos"),
        ui_leaf("p", "gastos-total", "Total: ${dinero(total)}"),
        ui_el("p", "", [ui_link("", "/nuevo", "Nuevo gasto", || send(Msg::Ir("/nuevo")))]),
        ui_el("p", "", [buscar]),
        table_view(t, m.tabla, pagina, |x| send(Msg::Tabla(x))),
    ])
}

fn pagina_nuevo(m: Modelo, send: fn(Msg)) -> VNode {
    let campo = |x: FormMsg| send(Msg::Campo(x))
    let categorias = [
        FormOption { value: "", label: "Elige una" },
        FormOption { value: "comida", label: "Comida" },
        FormOption { value: "casa", label: "Casa" },
        FormOption { value: "transporte", label: "Transporte" },
    ]
    ui_el("section", "", [
        kit_title("Nuevo gasto"),
        form_view(m.form, "", || send(Msg::Guardar), [
            form_input(m.form, "concepto", "Concepto", [], campo),
            form_select(m.form, "categoria", "Categoría", categorias, campo),
            form_input(m.form, "importe", "Importe", [ui_attr("inputmode", "decimal")], campo),
            kit_submit("Guardar", m.form.sending),
        ]),
        ui_el("p", "", [ui_link("", "/", "Volver a la lista", || send(Msg::Ir("/")))]),
    ])
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    let nuevo = route_is("/nuevo", m.ruta)
    let pagina = if nuevo { pagina_nuevo(m, send) } else { pagina_lista(m, send) }
    let mut hijos = [
        kit_notice(Tone::Good, m.aviso),
        ui_keyed(if nuevo { "nuevo" } else { "lista" }, pagina),
    ]
    match m.borrar {
        Some(g) => push(hijos, kit_confirm("borrar", "¿Borrar «${g.concepto}»?", "No se puede deshacer.",
            "Sí, borrar", || send(Msg::Borrar(g.id)), "Conservar", || send(Msg::Conservar))),
        None => {},
    }
    ui_el("main", "", hijos)
}
```

- `table_local` busca, ordena y separa en páginas. `table_view` dibuja el resultado.
- Las opciones de `form_select` son `FormOption`, con el valor que se guarda y el texto que se ve.
- `ui_keyed` da una clave a cada página, para que RT+ no aproveche los elementos de una en la otra.
- `hijos` se crea y se completa en la misma función, así que puede usar `let mut` y `push`.
- `kit_notice` está siempre en la vista, aunque el aviso esté vacío. Así lo anuncian los lectores de pantalla.

## 5. Guardar y arrancar

```rust
fn guardar_datos(m: Modelo) {
    storage_set("gastos", json_stringify(libro_to_json(Libro { gastos: m.gastos })))
}

fn effect(m: Modelo, msg: Msg, _send: fn(Msg)) {
    match msg {
        Msg::Ir(ruta) => {
            router_push(ruta)
            dom_focus("titulo")
        },
        Msg::Ruta(_) => dom_focus("titulo"),
        Msg::Guardar => match form_first_error(m.form) {
            Some(id) => dom_focus(id),
            None => {
                guardar_datos(m)
                router_push(m.ruta)
                dom_focus("titulo")
            },
        },
        Msg::Borrar(_) => guardar_datos(m),
        _ => {},
    }
}

fn cargar_datos() -> [Gasto] {
    match json_parse(storage_get("gastos")) {
        Ok(j) => match libro_from_json(j) {
            Ok(libro) => libro.gastos,
            Err(_) => [],
        },
        Err(_) => [],
    }
}

export fn init() {
    kit_start()
    let inicio = Modelo {
        ruta: router_get_path(),
        gastos: cargar_datos(),
        form: form_vacio(),
        tabla: table_state("concepto", false, 10),
        aviso: "",
        borrar: None,
    }
    let send = app_run_fx("#app", inicio, update, view, effect)
    router_on_popstate(|ruta| send(Msg::Ruta(ruta)))
}
```

`effect` se ejecuta después de dibujar. Ahí van las cosas que ocurren fuera del modelo: guardar, cambiar la dirección y mover el foco.

`kit_start` pone los estilos. Llámala antes de `app_run_fx`.

Arráncala desde la carpeta del proyecto y abre <http://127.0.0.1:8080>:

```bash
rtplus dev
```

## 6. Probarla

Estas pruebas pulsan y escriben como una persona, sin abrir el navegador. Añádelas al final:

```rust
test "añade y borra un gasto" {
    init()
    test_click("Nuevo gasto")
    assert(test_path() == "/nuevo", "cambia la dirección")

    test_click("Guardar")
    assert(test_text("#gasto-concepto-error") == "Escribe el concepto", "error del campo")
    assert(test_focused() == "#gasto-concepto", "foco en el primer error")

    test_type("Concepto", "Pan")
    test_type("Categoría", "comida")
    test_type("Importe", "1,250.50")
    test_click("Guardar")
    assert(test_path() == "/", "vuelve a la lista")
    assert(test_text(".gastos-total") == "Total: $1,250.50", "total")
    assert(str_contains(storage_get("gastos"), "\"centavos\":125050"), "se guarda en centavos")

    test_click("Borrar")
    test_click("Sí, borrar")
    assert(test_text(".gastos-total") == "Total: $0.00", "queda en cero")
}

test "busca y ordena" {
    storage_set("gastos", "{\"gastos\":[{\"id\":1,\"concepto\":\"Pan\",\"categoria\":\"comida\",\"centavos\":500},{\"id\":2,\"concepto\":\"Luz\",\"categoria\":\"casa\",\"centavos\":90000}]}")
    init()
    assert(test_text("tbody tr td") == "Luz", "orden por concepto")
    test_click("Importe")
    assert(test_text("tbody tr td") == "Pan", "orden por importe")
    test_type("Buscar", "LUZ")
    assert(test_count("tbody tr") == 1, "una fila")
}
```

```bash
rtplus test
```

```text
  PASS añade y borra un gasto
  PASS busca y ordena
Resumen: 2 pasaron, 0 fallaron
```

## Publicarla

```bash
rtplus build --js
```

Sube `index.html` y `dist`. Tu servidor debe devolver `index.html` en cualquier ruta, como `/nuevo`.

## Qué sigue

- Para guardar en tu servidor en lugar de en el navegador, cambia `guardar_datos` y `cargar_datos` por [`std/api`](07-aplicaciones-de-gestion.md#stdapi). Durante el desarrollo, [conéctalo en `rt.toml`](05-comandos.md#conectar-con-tu-api).
- Para pedir usuario y contraseña, sigue [el ejemplo de sesión](07-aplicaciones-de-gestion.md#ejemplo-de-inicio-de-sesión).
- Para ver combinaciones completas de formularios con API, tablas con exportación CSV, Web Workers y piezas reutilizables, consulta las [recetas prácticas](20-recetas.md).

Volver al [índice](README.md)
