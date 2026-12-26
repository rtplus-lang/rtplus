# 3. Modelo, mensajes y vista

> **En pocas palabras.** Toda aplicación de RT+ es una rueda: alguien pulsa algo, llega un mensaje, `update` calcula los datos nuevos y `view` dibuja la página con ellos. Si entiendes esa rueda, puedes leer cualquier aplicación.

Las aplicaciones con `std/app` siguen siempre el mismo ciclo:

```text
evento → mensaje → update → modelo nuevo → view → la página se actualiza
```

```mermaid
flowchart LR
    E["Evento en la página"] -->|send(Msg)| U["update(modelo, msg)"]
    U --> M["Modelo nuevo"]
    M --> V["view(modelo, send)"]
    V --> D["VNode → DOM"]
    D -.-> E
    U -.->|app_run_fx| FX["effect(modelo, fx, send)"]
    FX -.->|respuesta async| U
```

## La plantilla mínima

```rust
module minima

import "std/app"

enum Msg { Sumar }

fn update(cuenta: int, msg: Msg) -> int {
    match msg {
        Msg::Sumar => cuenta + 1,
    }
}

fn view(cuenta: int, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        ui_leaf("p", "", "Cuenta: ${cuenta}"),
        ui_btn("", "Sumar", || send(Msg::Sumar)),
    ])
}

export fn init() {
    app_run("#app", 0, update, view)
}
```

- **Modelo**: un valor con todo el estado. Aquí es un `int`; casi siempre es un `struct`.
- **Mensajes**: un `enum` con todo lo que puede pasar.
- **`update`**: calcula el modelo nuevo. No cambia el que recibe ni toca nada de fuera.
- **`view`**: lee el modelo y devuelve un `VNode`. No cambia nada.
- **`effect`**, con `app_run_fx`: guarda datos, pide a la red o cambia la dirección, después de pintar.

La [referencia](04-referencia-std.md#stdapp) explica cada función y qué ocurre si algo falla.

## Reglas prácticas

**Todo lo que cambia va en el modelo.** Si la pantalla no se actualiza, casi siempre es porque el dato está en otro sitio, o porque `update` cambió una lista en vez de devolver otra. La excepción son los detalles de una pieza que nadie más necesita, como si un menú está abierto: pueden ir en un [componente con estado propio](07-aplicaciones-de-gestion.md#stdpart).

**Guarda en el modelo lo que se escribe en un campo**, con un mensaje en cada cambio. El [paso 2 del tutorial](02-tutorial-lista-de-tareas.md#paso-2-añadir-tareas) lo muestra.

**Usa `ui_keyed` en las listas**, con una clave única y estable, como un `id`. No uses la posición: cambia al borrar. Si dos filas comparten clave, se emparejan en orden.

**Calcula, no dupliques.** Un total o un número de pendientes se obtiene en `view` a partir de los datos. Si lo guardas aparte, acabará desfasado.

**No uses variables globales `mut`.** Cualquier función puede cambiarlas, y ni la pantalla ni las pruebas se enteran. El compilador avisa si declaras una.

## Valores y copias

Los campos de un `struct` no se pueden reasignar. Crea una copia con `..`:

```rust
Tarea { ..t, hecha: not t.hecha }
```

Con las listas haz lo mismo: `list_add`, `list_set`, `list_remove`, `list_map` y las demás de [`std/list`](04-referencia-std.md#stdlist) devuelven otra lista.

`push`, `set_at`, `pop`, `remove_at` y `clear_list` sí cambian la lista, y las listas se comparten: el cambio lo ven todos los que la tienen. En `update`, eso estropea el modelo anterior. Úsalas solo para llenar una lista que acabas de crear en esa función con `let mut`:

```rust
module pares

fn pares(hasta: int) -> [int] {
    let mut salida: [int] = []
    let mut n = 0
    while n <= hasta {
        push(salida, n)
        n = n + 2
    }
    salida
}

test "pares" {
    assert(pares(6) == [0, 2, 4, 6], "hasta 6")
}
```

El compilador avisa si cambias una lista que llegó como parámetro, que está en un campo, que tiene otra variable o que ya guardaste en otro sitio. También si te la devolvió una función que la sacó de ahí. Y si la función a la que se la pasaste la guardó, o la usa una función anónima, y después usas ese valor. Si la función te llegó en una variable, como `send`, no puede saber qué hace con la lista. Entonces avisa si no devuelve nada, o si devuelve algo que puede llevar la lista dentro y después lo usas.

## Elegir con `match`

Cada brazo puede reunir varios casos con `|` y añadir una condición con `if`. Un nombre suelto en minúscula guarda el valor:

```rust
module elegir

enum Orden { Subir(int), Bajar(int), Parar }

fn pasos(o: Orden) -> int {
    match o {
        Orden::Subir(n) | Orden::Bajar(n) if n > 10 => 10,
        Orden::Subir(n) | Orden::Bajar(n) => n,
        Orden::Parar => 0,
    }
}

fn talla(n: int) -> str {
    match n {
        1 | 2 | 3 => "pequeña",
        otro if otro < 10 => "mediana",
        _ => "grande",
    }
}

test "alternativas y condiciones" {
    assert(pasos(Orden::Bajar(40)) == 10, "como máximo 10")
    assert(talla(2) == "pequeña" and talla(7) == "mediana", "tallas")
}
```

- Las alternativas de un `|` deben guardar los mismos nombres, con los mismos tipos.
- Un brazo con condición no cuenta para cubrir todos los casos: añade otro sin ella.
- Un brazo también puede ser `return valor`, `break` o `continue`, sin llaves.

## Funciones anónimas

Una función anónima copia las variables que usa en el momento de crearse:

```rust
module cierres

test "qué valor ve una función anónima" {
    let mut local = 1
    let leer = || -> int { local }
    local = 5
    assert(leer() == 1, "copió el valor antiguo")
}
```

Dentro de una función anónima no se puede reasignar una variable local de fuera. Si necesita cambiar un valor, guárdalo en una caja de `std/ref`:

```rust
module contador

import "std/ref"

fn contador() -> fn() -> int {
    let n = ref_new(0)
    let siguiente = || -> int {
        ref_set(n, ref_get(n) + 1)
        ref_get(n)
    }
    siguiente
}

test "recuerda el valor entre llamadas" {
    let siguiente = contador()
    siguiente()
    assert(siguiente() == 2, "segunda llamada")
}
```

La función copia la caja, no su contenido, así que todas las copias ven el mismo valor. Cambiar una caja no vuelve a dibujar la pantalla: lo que se ve va en el estado. Más en la [referencia](04-referencia-std.md#stdref).

## Eventos que llegan más tarde

Las respuestas de red y los temporizadores son mensajes como los demás. `app_run_fx` devuelve `send`, que también sirve para enviar el primero:

```rust
module tarde

import "std/api"
import "std/app"

json struct Respuesta { usuarios: [str] }

enum Msg { Pedir, Llego(Result<Respuesta, ApiError>) }

fn update(_antes: str, msg: Msg) -> str {
    match msg {
        Msg::Pedir => "Cargando...",
        Msg::Llego(Ok(r)) => "Hay ${len(r.usuarios)} usuarios",
        Msg::Llego(Err(ApiError::Offline)) => "No hay conexión",
        Msg::Llego(Err(_)) => "No se pudo cargar",
    }
}

fn view(mensaje: str, _send: fn(Msg)) -> VNode {
    ui_leaf("p", "", mensaje)
}

fn effect(_mensaje: str, msg: Msg, send: fn(Msg)) {
    match msg {
        Msg::Pedir => {
            let _peticion = api_get(api_new("/api"), "/usuarios", |r| {
                send(Msg::Llego(api_decode(r, respuesta_from_json)))
            })
        },
        _ => {},
    }
}

export fn init() {
    let send = app_run_fx("#app", "", update, view, effect)
    send(Msg::Pedir)
}
```

`api_get` devuelve la petición, por si hay que cancelarla. `api_decode` la convierte con la función que crea `json struct`.

## Pasar un programa antiguo

`rtplus migrate app.rt` dice qué partes usan variables globales, cambian listas ajenas o tienen cualquier otro aviso. Con `--write` añade además los `let mut` que faltan y cambia los [nombres anteriores](18-uso-avanzado.md#nombres-anteriores). El resto se pasa a mano:

1. Reúne las variables globales en un `struct Modelo`.
2. Convierte cada función que las cambia en un mensaje y un caso de `update`.
3. Pasa `m` y `send` a las funciones de la vista, y cambia `render()` por `send(...)`.
4. Lleva a `effect` lo que guarda, pide o navega.

Los programas con variables globales y `ui_render` siguen funcionando: el compilador solo avisa. Cuando no quede ningún aviso, activa el [modo estricto](05-comandos.md#modo-estricto) para que no vuelvan.

## Varias partes en un archivo grande

Divide la vista en funciones que devuelven `VNode`, como `formulario(m, send)` o `fila(t, send)` en el tutorial. También puedes repartir el código en varios archivos:

- `import "./estado.rt"` añade todo su contenido a tu programa.
- `import "./estado.rt" as estado` obliga a escribir `estado.nombre` y solo da acceso a lo marcado con `pub`.

La ruta se escribe desde el archivo que importa y se lee al compilar: la app publicada no carga archivos `.rt`. Si el proyecto tiene `rt.toml`, solo se puede importar lo que está dentro de su carpeta. Más en [Seguridad de los `import`](05-comandos.md#seguridad-de-los-import).

Si dos archivos importados sin alias tienen algo con el mismo nombre, cada uno usa lo suyo, y lo que declara tu archivo tapa lo importado. Si usas desde fuera un nombre repetido, gana el que lleva `pub`; si ninguno o varios lo llevan, el compilador pide que uses un alias.

El alias solo vale en el archivo que lo escribe: otro archivo puede usar `estado` para un módulo distinto. Si varios archivos importan el mismo módulo, todos comparten sus variables y sus tipos, aunque cada uno le dé otro alias.

`pub` y `export` son distintos: `pub` abre un símbolo a otros archivos RT+ y `export` lo abre a JavaScript.

Siguiente: [Tutorial: una app de gastos](09-tutorial-gastos.md), o la [referencia de la biblioteca estándar](04-referencia-std.md)
