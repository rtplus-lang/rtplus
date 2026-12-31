# 19. Chuleta de RT+

> **En pocas palabras.** Una hoja para tener al lado mientras escribes. Resume, no explica: si algo no te suena, búscalo en [El lenguaje](08-el-lenguaje.md) o en el [glosario](16-glosario.md).

Resumen rápido de sintaxis, tipos, interfaz con `std/app`, efectos y pruebas. Para explicaciones paso a paso, consulta el [capítulo 8](08-el-lenguaje.md) y la [referencia de la biblioteca estándar](04-referencia-std.md).

## Variables y tipos

| Qué | Cómo se escribe | Ejemplo |
|---|---|---|
| Constante local | `let nombre = valor` | `let total = 42` |
| Variable que cambia | `let mut nombre = valor` | `let mut i = 0` |
| Constante global | `const NOMBRE: tipo = valor` | `const LIMITE: int = 100` |
| Enteros | `int` (32 bits), `i64` (64 bits) | `let n: int = 10`, `let grande = 10i64` |
| Decimales | `float` (64 bits), `f32` | `let precio: float = 19.95` |
| Texto y booleano | `str`, `bool` | `let ok: bool = true` |
| Interpolación | `"texto ${expr}"` | `"Hola, ${nombre} (${total})"` |
| Tupla | `(T1, T2)` | `let par: (str, int) = ("pan", 2)` |
| Lista | `[T]` | `let xs: [int] = [1, 2, 3]` |
| Opcional | `Option<T>` | `Some(5)`, `None` |
| Resultado | `Result<T, E>` | `Ok(dato)`, `Err("fallo")` |

## Estructuras, uniones y `match`

```text
struct Pedido { id: int, pagado: bool }
let nuevo = Pedido { ..pedido, pagado: true }   // copia con cambio

enum Estado { Borrador, Enviado(str), Cancelado }

match estado {
    Estado::Borrador => "pendiente",
    Estado::Enviado(codigo) => "en camino: ${codigo}",
    Estado::Cancelado => "anulado",
}
```

Alternativas y guardas en `match`:

```text
match n {
    1 | 2 | 3 => "bajo",
    x if x < 10 => "medio",
    _ => "alto",
}
```

## Funciones, pipes y bucles

```text
fn doble(x: int) -> int { x * 2 }               // última expresión es el retorno
let inc = |x: int| x + 1                        // función anónima
let sin_args = || send(Msg::Guardar)            // clausura sin parámetros

// Encadenar con |> (el valor entra como primer argumento o en _)
let resultado = [1, 2, 3, 4]
    |> list_filter(_, |x| x > 1)
    |> list_map(_, |x| x * 10)

// Bucles
for x in lista { ... }                          // recorrer elementos
for i in 0..10 { ... }                          // rango [0, 10)
while condicion { ... }                         // repetir mientras se cumpla
```

## JSON automático (`json struct` / `json enum`)

```text
json struct Usuario {
    id: int,
    nombre_completo: str as "nombreCompleto",
    telefono: Option<str>,
}
// Genera: usuario_to_json(u: Usuario) -> Json
//         usuario_from_json(j: Json) -> Result<Usuario, str>
```

## Plantilla mínima de aplicación (`std/app`)

```rust
module chuleta_app

import "std/app"
import "std/list"
import "std/test"

struct Modelo {
    cuenta: int,
    nota: str,
}

enum Msg {
    Sumar,
    CambiarNota(str),
}

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Sumar => Modelo { ..m, cuenta: m.cuenta + 1 },
        Msg::CambiarNota(texto) => Modelo { ..m, nota: texto },
    }
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    ui_el("main", "stack", [
        ui_leaf("h1", "", "Cuenta: ${m.cuenta}"),
        ui_input("input", "Nota", m.nota, |v| send(Msg::CambiarNota(v)), |_k| {}),
        ui_btn("primary", "Sumar", || send(Msg::Sumar)),
    ])
}

export fn init() {
    app_run("#app", Modelo { cuenta: 0, nota: "" }, update, view)
}

test "actualiza modelo y pantalla" {
    init()
    test_type("Nota", "hola")
    test_click("Sumar")
    assert(test_text("h1") == "Cuenta: 1", "incrementa")
    assert(test_value("Nota") == "hola", "conserva la nota")
}
```

## Efectos (`app_run_fx`) y datos guardados

Cuando `update` debe disparar red, almacenamiento o navegación sin ensuciar la lógica pura:

- `let _send = app_run_fx("#app", inicial, update, view, effect)`
- `update(m, msg) -> Modelo` devuelve el modelo nuevo sin tocar nada de fuera.
- `effect(m, msg, send)` se ejecuta **después** de actualizar la pantalla y llama a `send(...)` cuando llega la respuesta.

## Comandos esenciales

| Comando | Para qué |
|---|---|
| `rtplus new mi_app` | Crea proyecto con `rt.toml`, `index.html` y pruebas |
| `rtplus dev` | Servidor local en `:8080` con recarga automática |
| `rtplus check` | Comprueba sintaxis, tipos y avisos |
| `rtplus test` | Ejecuta todos los bloques `test` en Node.js |
| `rtplus build --js --out-dir dist` | Genera `.wasm`, `.mjs` y `.start.js` para publicar. Con `--gzip`, también comprimidos |
| `rtplus fmt --write archivo.rt` | Formatea el código |
| `rtplus guide [módulo]` | Muestra la ayuda rápida o las firmas de `std/<módulo>` |
| `rtplus error <código>` | Traduce un código de error de producción |

## Qué módulo usar

| Para | Módulo | Lo principal |
|---|---|---|
| Botones, avisos y pestañas con estilo | `std/kit` | `kit_start`, `kit_button`, `kit_notice`, `kit_tabs` |
| Partes de una página y cualquier etiqueta HTML | `std/kit` | `kit_main`, `kit_nav`, `kit_details`, `kit_figure`, `kit_html` |
| HTML con funciones | `std/tag`, `std/html` | `tag.p() \|> html.text(_, "Hola")` |
| Formularios | `std/form` | `form_new`, `form_input`, `rule_required` |
| Tablas | `std/table` | `table_view` |
| Varias páginas | `std/router` | `router_push`, `router_resolve`, `router_query` |
| Pedir datos a un servidor | `std/api` | `api_new`, `api_get`, `api_decode` |
| Guardar en el navegador | `std/storage` | `storage_get`, `storage_set` |
| Cálculos largos | `std/task` | `task_run`, `task_all` |
| Título y datos para buscadores | `std/app` | `page_title`, `page_meta`, `page_canonical` |

HTML con alias obligatorio:

```rust
module chuleta_html

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn saludo() -> VNode {
    tag.p() |> html.class(_, "aviso") |> html.text(_, "Hola")
}

test "el párrafo tiene texto" {
    assert(saludo().text == "Hola", "texto")
}
```

`rtplus guide kit` muestra todas las funciones de un módulo, aquí `std/kit`. Están explicadas en la [referencia](04-referencia-std.md) y en [aplicaciones de gestión](07-aplicaciones-de-gestion.md).

Volver al [índice](README.md)
