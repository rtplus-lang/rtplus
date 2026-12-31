# RT+ en una página

RT+ compila a WebAssembly y hace interfaces web. Es un lenguaje funcional con tipos: los datos no cambian, se crean otros. Para ver las funciones de un módulo ejecuta `rtplus guide table`, con el nombre de la lista de «Módulos».

## Seis reglas

1. El estado de la app vive en el modelo de `std/app`. No uses variables globales `mut`.
2. `update` devuelve un modelo nuevo: `Modelo { ..m, texto: t }`. Un campo no se cambia.
3. Las listas se tratan como valores: `list_add(xs, v)`, `list_map(xs, f)`. `push` cambia la lista de todos los que la tienen, así que úsalo solo con una lista que creaste con `let mut` en esa misma función y que aún no guardaste ni diste a otra función. En un `std/map`, usa `map_with` y `map_without`.
4. `let` no cambia. `let mut` es solo para contadores y acumuladores dentro de una función.
5. Lo que puede faltar es `Option<T>` y lo que puede fallar es `Result<T, E>`. Se leen con `match`. No dejes un `Result` sin leer.
6. La red, el almacenamiento y la dirección se tocan en `effect`, no en `update` ni en `view`. Una caja `Ref`, de `std/ref`, tampoco va en el modelo: créala en `init` y úsala en `effect`.

El compilador avisa si no las cumples, salvo lo de la red, el almacenamiento y la dirección, que no lo vigila. Los proyectos de `rtplus new` llevan `strict = true` en `rt.toml`, y ahí un aviso es un error.

## Una app completa

```rust
module app

import "std/app"
import "std/list"

struct Tarea { id: int, texto: str, hecha: bool }

struct Modelo { borrador: str, siguiente: int, tareas: [Tarea] }

enum Msg { Escribir(str), Agregar, Marcar(int), Borrar(int) }

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Escribir(texto) => Modelo { ..m, borrador: texto },
        Msg::Agregar => if str_trim(m.borrador) == "" {
            m
        } else {
            let nueva = Tarea { id: m.siguiente, texto: str_trim(m.borrador), hecha: false }
            Modelo { borrador: "", siguiente: m.siguiente + 1, tareas: list_add(m.tareas, nueva) }
        },
        Msg::Marcar(id) => Modelo {
            ..m,
            tareas: list_map(m.tareas, |t| if t.id == id { Tarea { ..t, hecha: not t.hecha } } else { t }),
        },
        Msg::Borrar(id) => Modelo { ..m, tareas: list_filter(m.tareas, |t| t.id != id) },
    }
}

fn fila(t: Tarea, send: fn(Msg)) -> VNode {
    ui_keyed("${t.id}", ui_el("li", if t.hecha { "hecha" } else { "" }, [
        ui_checkbox("", t.hecha, |_x| send(Msg::Marcar(t.id))),
        ui_leaf("span", "", t.texto),
        ui_btn("", "Borrar", || send(Msg::Borrar(t.id))),
    ]))
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        ui_leaf("h1", "", "Tareas: ${len(m.tareas)}"),
        ui_form("", || send(Msg::Agregar), [
            ui_input("", "Nueva tarea", m.borrador, |s| send(Msg::Escribir(s)), |_tecla| {}),
            ui_btn("", "Añadir", || {}),
        ]),
        ui_el("ul", "", list_map(m.tareas, |t| fila(t, send))),
    ])
}

export fn init() {
    let vacia: [Tarea] = []
    app_run("#app", Modelo { borrador: "", siguiente: 1, tareas: vacia }, update, view)
}
```

`std/app` incluye `std/ui`. Para pedir datos usa `app_run_fx`, que añade `effect(modelo, msg, send)` y lo llama después de pintar:

```rust
// En Msg: Llego(Result<Datos, ApiError>), con `json struct Datos` e `import "std/api"`.
fn effect(_m: Modelo, msg: Msg, send: fn(Msg)) {
    match msg {
        Msg::Cargar => {
            let _p = api_get(api_new("/api"), "/x", |r| send(Msg::Llego(api_decode(r, datos_from_json))))
        },
        _ => {},
    }
}
```

`app_run` y `app_run_fx` devuelven `send`: guárdalo con `let send = ...` para enviar el primer mensaje o avisar de `router_on_popstate`.

## El lenguaje

```rust
const MAX: int = 10                     // fuera de las funciones, con su tipo
json struct Punto { x: int, y: int }    // `json` crea punto_to_json y punto_from_json
enum Forma { Nada, Circulo(float) }

fn area(f: Forma) -> float {            // la última expresión es el resultado
    match f {
        Forma::Nada => 0.0,
        Forma::Circulo(r) => 3.14 * r * r,
    }
}

fn primeros(n: int) -> [int] {
    let mut out: [int] = []
    for i in 0..n {
        push(out, i)
    }
    out
}
```

- Tipos: `int` (32 bits), `i64`, `float`, `bool`, `str`, `[T]`, `(A, B)`, `Option<T>`, `Result<T, E>` y `fn(A) -> B`. Los números no se convierten solos: `n as float`. Un literal `i64` se escribe `0 as i64`.
- Operadores: `+ - * / %` (con números, `n += 1`), `== != < <= > >=`, `and`, `or`, `not`, `|>`. `==` compara el contenido.
- Texto: `"Hola ${nombre}"` admite cualquier número o `bool`. `str_len` y `str_slice` cuentan bytes.
- `if` y `match` dan un valor. `match` cubre todos los casos, con `_` para el resto y `A | B` para varios.
- Una lista vacía necesita tipo: `let xs: [int] = []`.
- Funciones anónimas: `|x| x + 1`, `|| hacer()`. El tipo sale de donde se usan; en `let f = |x: int| x + 1` hay que escribirlo. Con `{ ... }` admiten varias líneas.
- Recorrer: `for x in lista`, `for i in 0..n` (sin llegar a `n`), `while`, `break`, `continue`.
- `xs[i]` detiene el programa si `i` no existe. `list_find` da un `Option`.
- Sin importar nada: `len`, `push`, `set_at`, `pop`, `remove_at`, `str_trim`, `str_contains`, `str_starts_with`, `str_index_of`, `str_to_int`, `str_to_float`.
- Módulos: `import "std/list"`, `import "./otro.rt"`. En el otro archivo, lo que se comparte lleva `pub`.
- JavaScript: `import mapa.pintar(id: str, al_elegir: fn(str))`, con `mapa = "js/mapa.js"` en la sección `[js]` de `rt.toml` y `export function pintar` en ese archivo. Pasan `int`, `i64`, `float`, `bool`, `str` y funciones sin resultado; lo demás, como JSON.

## Módulos

- Pantalla: `app`, `ui`, `tag`, `html` (con alias), `kit` (piezas con estilo; tema en `[css] theme` de rt.toml), `form`, `combo`, `table`, `router`, `shell`, `i18n`, `canvas`, `webgl`.
- Datos: `list`, `map`, `text`, `json`, `format` (fechas y dinero), `decimal`, `math`, `time`, `date` (sumar y contar días), `csv`.
- Fuera de la app: `api` (servidor), `auth` (sesión), `storage` (navegador), `file`, `ws`, `task` (cálculo largo sin parar la pantalla), `gpu` (WebGPU), `report` (fallos).
- Casos especiales: `part` (piezas con estado propio), `ref`, `dom`, `http`. Para lo normal usa `app` y `api`.

Si un aviso dice que un nombre es anterior, usa el que indica; `rtplus migrate --write` cambia los que puede.

## No existe

`++`, `!`, `&&`, `||`, `?`, `null`, clases, métodos (`xs.len()`), excepciones, `var`, comillas simples, parámetros por defecto ni rangos fuera de `for`. El error del compilador dice qué escribir en su lugar.

## Probar

```rust
import "./app.rt"
import "std/test"

test "añade una tarea" {
    init()
    test_type("Nueva tarea", "Pan")
    test_click("Añadir")
    assert(test_count("li") == 1, "hay una")
}
```

`rtplus check` comprueba tipos, `rtplus test` ejecuta pruebas, `rtplus new` crea proyecto y `rtplus dev` recarga al guardar.
