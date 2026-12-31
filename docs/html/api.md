# Cómo se escribe

## Los dos módulos

```rust
import "std/html" as html
import "std/tag" as tag
```

El alias es obligatorio. Sin él llegarían al programa nombres como `a`, `i`, `p` o `data`. El error propone la línea corregida. Se puede elegir otro alias.

- **`std/tag`** tiene una función por elemento, sin parámetros: `tag.a()`, `tag.section()`, `tag.h1()`. Además, `tag.custom("mi-boton")` para elementos propios, que exige un guion en el nombre.
- **`std/html`** tiene lo que se pone a un elemento. Todas reciben primero el elemento y devuelven otro.

No hace falta importar `std/ui`.

## Nombres

Los de HTML, tal cual, con `_` en lugar de `-`: `html.tabindex`, `html.accept_charset`.

`html.for` y `html.as` se llaman como en HTML aunque `for` y `as` sean palabras de RT+: detrás de un punto, una palabra reservada es un nombre.

Varios nombres son a la vez etiqueta y atributo, como `label`, `form` o `data`. Por eso son dos módulos.

## Valores

| En HTML | En RT+ | Ejemplo |
|---|---|---|
| Está o no está | `bool` | `html.disabled(_, m.enviando)` |
| `"true"`/`"false"`, `"yes"`/`"no"`, `"on"`/`"off"` | `bool` | `html.draggable(_, true)` |
| Entero | `int` | `html.colspan(_, 2)` |
| Decimal | `float` | `html.low(_, 0.2)` |
| Texto, dirección, lista de valores | `str` | `html.type(_, "email")` |

- Un atributo tiene el mismo tipo en todos los elementos. `value`, `min`, `max` y `step` son `str` porque en `input` pueden ser fechas; en `meter`, `progress` y `li` se comprueba que sean números.
- Con `false`, un atributo que «está o no está» no se escribe. Los de `"true"`/`"false"` se escriben siempre.
- Los valores fijos son textos, no un `enum`: hay más de 40 listas y casi todas se usan una vez. A cambio, el compilador comprueba el texto cuando está escrito en el código.

## Texto e hijos

| Quiero | Escribo |
|---|---|
| Un elemento con texto | `tag.p() \|> html.text(_, "Hola")` |
| Un elemento con hijos | `tag.ul() \|> html.children(_, filas)` |
| Un texto suelto entre hijos | `html.text("Hola")` |

`html.text` admite uno o dos valores. Con uno crea un texto; con dos lo pone dentro del elemento. RT+ no tiene funciones con dos formas: es una excepción de esta función y la resuelve el compilador por el número de valores. Usada como valor, `list_map(nombres, html.text)`, es la de uno.

`text` y `children` se sustituyen: un elemento tiene lo uno o lo otro. Poner los dos en la misma cadena es un error, porque el primero se perdería.

## Lo que no es un atributo normal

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

## Eventos

`html.on_<evento>(_, función)`, para los eventos que HTML admite en un elemento.

| Evento | Función que recibe |
|---|---|
| `on_input`, `on_change` | `fn(str)`, con el valor del campo |
| `on_check` | `fn(bool)`, al marcar o desmarcar una casilla. Es de RT+, no de HTML |
| `on_keydown`, `on_keyup` | `fn(str)`, con la tecla |
| `on_scroll` | `fn(int)`, con la posición |
| Los demás | `fn()` |

`html.on(_, "mi-evento", |v| …)` es para eventos propios. Lo que ya hacen `ui_on_keys`, `ui_stop`, `ui_keep_focus` y `ui_dialog` sigue en `std/ui`.

## Ejemplo

```rust
fn campo(m: Modelo, send: fn(Msg)) -> VNode {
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
```
