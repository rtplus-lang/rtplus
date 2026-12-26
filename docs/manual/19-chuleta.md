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
| `rtplus build --js --out-dir dist` | Genera `.wasm`, `.mjs` y `.start.js` para publicar (admite `--wit`, `--component`, `--gzip`) |
| `rtplus fmt --write archivo.rt` | Formatea el código |
| `rtplus guide [módulo]` | Muestra la ayuda rápida o las firmas de `std/<módulo>` |
| `rtplus error <código>` | Traduce un código de error de producción |

## Novedades rápidas: HTML5 (`std/kit`), Router HTTP (`std/router`) y Micro-Frontends (`std/shell`)

- **HTML5 en `std/kit`**: `kit_html`, `kit_html_leaf`, `kit_attr`, `kit_bool_attr`, `kit_data`, `kit_aria`, regiones (`kit_header`, `kit_nav`, `kit_main`, `kit_aside`, `kit_footer`, `kit_article`) y componentes (`kit_details`, `kit_figure`, `kit_meter`, `kit_video`, `kit_audio`, `kit_code`, `kit_pre`, `kit_kbd`, `kit_blockquote`).
- **Router HTTP (`std/router`)**: `router_parse_url`, `router_query_all`, `router_build_url`, `router_resolve`, `router_navigate`, `router_back_history`.
- **Micro-Frontends (`std/shell` + `[shell]` / `[[modules]]` en `rt.toml`)**: `shell_get_session`, `shell_emit_event`, `shell_on_context`, `shell_on_event`, y `rt-shell.mjs` con `createShell` / `startRouter` para carga bajo demanda.
