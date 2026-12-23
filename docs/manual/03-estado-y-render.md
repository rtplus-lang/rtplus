# 3. El patrón de estado y `render()`

Casi todas las aplicaciones con `std/ui` siguen el mismo ciclo:

```text
evento → cambia el estado → render() → vista() → la página se actualiza
```

## La plantilla mínima

```rust
module minima

import "std/ui"

mut raiz: int = 0
mut montado: Option<MountedNode> = None
mut cuenta: int = 0

fn vista() -> VNode {
    ui_el("main", "", [
        ui_leaf("p", "", "Cuenta: ${cuenta}"),
        ui_btn("", "Sumar", || {
            cuenta = cuenta + 1
            render()
        }),
    ])
}

fn render() {
    montado = Some(ui_render(raiz, montado, vista()))
}

export fn init() {
    raiz = dom_query("#app")
    render()
}
```

- **Estado**: variables globales `mut` con los datos de la aplicación.
- **`vista()`**: lee el estado y devuelve un `VNode`. No cambia nada.
- **`render()`**: la única función que toca la página.
- **`montado`**: lo que hay ahora en pantalla. `ui_render` lo necesita para calcular las diferencias, así que guarda siempre su resultado.

## Reglas prácticas

**Cambia el estado y después llama a `render()`.** RT+ no detecta los cambios por sí solo. Si la pantalla no se actualiza, casi siempre falta esa llamada.

**Haz un solo `render()` por evento**, al final, cuando el estado ya esté completo.

**No llames a `render()` desde `vista()`.** Se llamarían la una a la otra sin fin.

**Guarda en el estado lo que se escribe en un campo**, y llama a `render()` en cada cambio. El [paso 2 del tutorial](02-tutorial-lista-de-tareas.md#paso-2-añadir-tareas) lo muestra.

**Usa `ui_keyed` en las listas**, con una clave única y estable, como un `id`. No uses la posición: cambia al borrar. Si dos filas comparten clave, se emparejan en orden.

**Calcula, no dupliques.** Un total o un número de pendientes se obtiene en `vista()` a partir de los datos. Si lo guardas aparte, acabará desfasado.

## Valores y copias

Los números, `bool` y `str` se copian. Las listas se comparten: si pasas una a una función y esta hace `push`, el cambio se ve fuera.

Los campos de un `struct` no se pueden reasignar. Crea una copia con `..`:

```rust
        set_at(tareas, i, Tarea { ..t, hecha: not t.hecha })
```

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

Una función anónima copia las variables locales que usa en el momento de crearse. Las variables globales, en cambio, se leen cuando se ejecuta:

```rust
module cierres

mut global: int = 1

test "qué valor ve una función anónima" {
    let mut local = 1
    let leer_local = || -> int { local }
    let leer_global = || -> int { global }
    local = 5
    global = 5
    assert(leer_local() == 1, "copió el valor antiguo")
    assert(leer_global() == 5, "lee el valor actual")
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

Las respuestas de red y los temporizadores siguen el mismo ciclo. Guarda el resultado y llama a `render()`:

```rust
module tarde

import "std/ui"
import "std/http"

mut raiz: int = 0
mut montado: Option<MountedNode> = None
mut mensaje: str = "Cargando..."

fn render() {
    montado = Some(ui_render(raiz, montado, ui_leaf("p", "", mensaje)))
}

export fn init() {
    raiz = dom_query("#app")
    render()
    http_get(
        "/api/usuarios",
        |cuerpo: str| {
            mensaje = "Recibido: ${str_len(cuerpo)} bytes"
            render()
        },
        |codigo: int| {
            mensaje = "Error ${codigo}"
            render()
        },
    )
}
```

## Sin variables globales: `std/app`

`std/app` se encarga del ciclo por ti: guarda el estado, llama a tu vista y actualiza la página. Tú escribes una función que calcula el estado nuevo a partir de un mensaje. Conviene cuando la aplicación crece, porque esa función se prueba sin navegador. La explicación está en la [referencia](04-referencia-std.md#stdapp).

## Varias partes en un archivo grande

Divide la vista en funciones que devuelven `VNode`, como `formulario()` o `fila(t)` en el tutorial. También puedes repartir el código en varios archivos:

- `import "./estado.rt"` añade todo su contenido a tu programa.
- `import "./estado.rt" as estado` obliga a escribir `estado.nombre` y solo da acceso a lo marcado con `pub`.

Si dos archivos importados sin alias tienen algo con el mismo nombre, cada uno usa lo suyo, y lo que declara tu archivo tapa lo importado. Si usas desde fuera un nombre repetido, gana el que lleva `pub`; si ninguno o varios lo llevan, el compilador pide que uses un alias.

El alias solo vale en el archivo que lo escribe: otro archivo puede usar `estado` para un módulo distinto. Si varios archivos importan el mismo módulo, todos comparten sus variables y sus tipos, aunque cada uno le dé otro alias.

`pub` y `export` son distintos: `pub` abre un símbolo a otros archivos RT+ y `export` lo abre a JavaScript.

Siguiente: [Tutorial: una app de gastos](09-tutorial-gastos.md), o la [referencia de la biblioteca estándar](04-referencia-std.md)
