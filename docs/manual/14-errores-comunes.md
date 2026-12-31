# 14. Errores comunes al empezar

> **En pocas palabras.** Los tropiezos que tiene casi todo el mundo. Lee el primer apartado, que enseña a leer un error, y deja el resto para cuando te haga falta.

Los tropiezos de las primeras semanas, con el mensaje que verás y cómo arreglarlo. Los demás errores, los de ejecución y los límites están en el [capítulo 6](06-problemas-y-limites.md).

## Cómo leer un error

```text
app.rt:4:5: error: no se puede reasignar la variable inmutable 'x'
 4 |     x = 2
   |     ^~~~~
nota: declárala como 'let mut x = ...' si necesita cambiar
```

- **`app.rt:4:5`**: archivo, línea y columna.
- **`error`**: impide compilar. Un **`aviso`** no lo impide, pero léelo. Con el [modo estricto](05-comandos.md#modo-estricto), que tienen los proyectos nuevos, también es un error.
- **La línea marcada**: lo que el compilador no entiende o no acepta.
- **`nota:`**: qué escribir en su lugar. No todos los errores la llevan.

Cuando salgan varios, **arregla el primero y vuelve a compilar**. Un error de escritura desordena lo que viene detrás: «se esperaba una declaración de nivel superior» casi siempre es consecuencia de otro error anterior.

## Escritura

| Escribiste | Mensaje | Escribe |
|---|---|---|
| `x++` | se esperaba una expresión | `x += 1` |
| `texto += "a"` | `+=` solo funciona con números | `texto = texto + "a"` |
| `!listo && activo` | carácter inesperado '!' | `not listo and activo` |
| `a ? 1 : 2` | carácter inesperado '?' | `if a { 1 } else { 2 }` |
| `'hola'` | carácter inesperado ''' | `"hola"` |
| `if n = 1 { }` | se esperaba '{' | `if n == 1 { }` |
| `n === 1` | se esperaba una expresión | `n == 1` |
| `elif` | identificador no definido 'elif', o se esperaba una expresión si detrás hay un `else` | `else if` |
| `var x = 1` | dentro de una función las variables empiezan por 'let' | `let x = 1` |
| `function f()`, `def f():` | se esperaba una declaración de nivel superior | `fn f() { }` |
| `fn f(a)` | se esperaba ':' | `fn f(a: int)` |
| `for i in 0..=10` | no hay rangos con `..=` | `for i in 0..11` |
| `for i, x in xs` | se esperaba 'in' | `for i in 0..len(xs)` y `xs[i]` si necesitas la posición |
| `Some(n) => total = n,` en un `match` | patrón inválido en 'match' | `Some(n) => { total = n },` |
| `[..xs, 2]` | se esperaba una expresión | `list_add(xs, 2)` |
| `let mut n = 3`, y `n` no cambia | aviso: se declaró con 'mut', pero nunca cambia | `let n = 3` |

## Tipos

### «devuelve 'void', pero se esperaba 'int'»

La función promete un `int` y su última línea no da nada. Suele ser un `;` que sobra, un `if` sin `else` o un `while` al final:

```rust
module error_punto_y_coma

fn doble(n: int) -> int {
    n * 2;
}
```

Quita el `;`. Si termina en un bucle, escribe debajo la variable con el resultado.

### «un 'if' sin 'else' debe evaluar a 'void'»

```rust
module error_sin_else

fn signo(n: int) -> int {
    if n < 0 { -1 }
}
```

¿Qué devuelve si `n` es 5? Añade el `else`, o sal antes con `return -1` y escribe el otro valor en la última línea.

### «se esperaba 'int', se encontró 'Option<int>'»

O al revés, «devuelve 'Option<int>', pero se esperaba 'int'». Tienes un valor que puede faltar y lo usas como si no:

```rust
module error_option

fn edad(texto: str) -> int {
    str_to_int(texto)
}
```

Decide qué pasa si falta:

```rust
module con_option

fn edad(texto: str) -> int {
    match str_to_int(texto) {
        Some(n) => n,
        None => 0,
    }
}

test "con y sin número" {
    assert(edad("30") == 30 and edad("treinta") == 0, "0 si no es un número")
}
```

Un `0` puede ocultar un problema. Si quien llama debe saber que falló, devuelve el `Option` o un `Result`.

### «las ramas 'if' y 'else' tienen tipos incompatibles»

Un `if` da un solo tipo, igual que un `match`. Haz que las dos ramas den lo mismo, por ejemplo texto: `if hay { "${n}" } else { "nada" }`.

### «operandos de tipos distintos»

- Texto y otra cosa: `"Total: ${n}"` en lugar de `"Total: " + n`.
- Entero y decimal: decide cuál quieres y convierte el otro, `n as float * 1.5`. La nota sugiere una conversión, que no siempre es la que quieres: `as int` quita los decimales.

### «literal entero fuera de rango para int»

El número pasa de unos 2 000 millones. Pon el tipo en la variable: `let grande: i64 = 3000000000`. `3000000000 as i64` no sirve, porque el número se lee antes como `int`.

### «argumento 3 de 'ui_el': se esperaba '[VNode]', se encontró 'str'»

`ui_el` recibe una lista de hijos. Para un elemento con solo texto está `ui_leaf`:

```rust
module elementos

import "std/app"

fn saludo(nombre: str) -> VNode {
    ui_el("section", "", [
        ui_leaf("h2", "", "Hola"),
        ui_leaf("p", "", "Te llamas ${nombre}"),
    ])
}

test "tiene dos hijos" {
    assert(len(saludo("Ana").children) == 2, "título y párrafo")
}
```

El segundo dato es la clase CSS. Si no quieres ninguna, `""`.

## Nombres

### «identificador no definido»

Mira la nota, porque hay tres causas:

- **Falta un `import`**: «está en `std/list`: añade `import "std/list"`».
- **Es una errata**: «¿querías decir `str_split`?».
- **Es de otro lenguaje**: `print`, `map` o `null`. La nota dice el equivalente.

Si no hay nota, la variable está en otro bloque: solo existe entre sus `{ }`.

### «acceso a campo '.push' requiere un struct»

No hay métodos. `xs.push(2)` es `list_add(xs, 2)`, y `xs.length`, `len(xs)`.

### «el símbolo ... es privado»

Lo importaste con `as` y no lleva `pub`. Añádelo en el archivo donde está definido.

### «no se pudo leer el módulo»

La ruta se cuenta desde el archivo que contiene el `import`, no desde la carpeta en la que estás. Comprueba también que empieza por `./` y termina en `.rt`. Los módulos de la biblioteca van sin `./` y sin `.rt`: `import "std/list"`.

## Compila, pero no hace lo que esperas

Son los más difíciles, porque no hay un error que te pare.

### Aviso «esta línea no continúa la resta»

```rust
module error_resta

test "el menos va al final" {
    let mal = 10
        - 3
    let bien = 10 -
        3
    assert(mal == 10, "el «- 3» se quedó fuera")
    assert(bien == 7, "10 - 3")
}
```

Una línea que empieza por `-` es otra expresión. Deja el operador al final de la línea. Sin el modo estricto el programa compila igual, así que no pases por alto el aviso.

### Cambié una lista y cambió otra

Dos variables tenían la misma lista y usaste `push` o `set_at`. Usa `list_add` o `list_set`. El compilador avisa con «está en dos sitios» o «no se creó en esta función», o con «puede haber guardado» si se la pasaste a una función que no conoce, como `send`. Está explicado en [Datos que no cambian](08-el-lenguaje.md#datos-que-no-cambian).

### Llamé a `list_add` y la lista sigue igual

`list_add`, `list_map` y las demás no cambian la lista: devuelven otra. Guarda el resultado:

```rust
module error_resultado

import "std/list"

test "guarda lo que devuelve" {
    let xs = [1, 2]
    list_add(xs, 3)
    assert(len(xs) == 2, "el resultado se perdió")

    let con_tres = list_add(xs, 3)
    assert(len(con_tres) == 3, "ahora sí")
}
```

Lo mismo pasa con `str_trim`, `str_replace` y con `Modelo { ..m, ... }`: si no lo devuelves o lo guardas, no ocurre nada. El compilador avisa: «se pierde el resultado de 'list_add'».

### Falló y no me enteré

Llamaste a una función que devuelve un `Result` y no leíste lo que devolvió. El compilador avisa: «si falla, no se sabrá». Léelo con `match`.

### Un porcentaje da siempre 0

`3 / 4 * 100` es `0`, porque `3 / 4` entre enteros ya es `0`. Multiplica primero, `3 * 100 / 4`, o usa decimales.

### El campo de texto no guarda lo que escribo

Un campo necesita dos cosas: mostrar un valor del modelo y enviar un mensaje con cada cambio. Si falta la segunda, `update` no se entera de lo escrito. Mira el [paso 2 del tutorial](02-tutorial-lista-de-tareas.md#paso-2-añadir-tareas).

### La petición no se hace, o se hace sin parar

- **No se hace**: arrancaste con `app_run`, que no llama a `effect`. Usa `app_run_fx`. Si debe hacerse al abrir la página, envía el primer mensaje desde `init`, como en el [ejercicio 9](15-ejercicios.md#9-pedir-datos-al-servidor).
- **Se repite**: la petición está en `view`, que se ejecuta en cada dibujo, o `effect` pide con cualquier mensaje, también con el de la respuesta. Pide en `effect`, solo en el brazo del mensaje que lo inicia, y deja `_ => {}` para el resto.

### Las filas se mezclan al borrar una

Usa `ui_keyed` con un `id` que no cambie. La posición no sirve: al borrar la primera, todas cambian. Un texto fijo tampoco, y el compilador avisa: «usa una clave fija dentro de un bucle».

### Los botones del kit salen sin estilo

Falta `kit_start()` al principio de `init`. `build` y `dev` avisan: «importa 'std/kit', pero no llama a 'kit_start()'». También avisan si `index.html` no tiene el `id` que busca tu aplicación. Léelos: [no detienen la compilación](06-problemas-y-limites.md#avisos-sobre-indexhtml-y-rttoml).

### Funciona en `dev` y no publicado

- Ejecutaste `build` sin `--js`, así que faltan `.mjs` y `.start.js`.
- El servidor no envía `.wasm` como `application/wasm`, o devuelve 404 en rutas como `/nuevo`. Mira [Configurar tu servidor](05-comandos.md#configurar-tu-servidor).
- Las rutas `/api` funcionaban por el proxy de `rtplus dev`. En producción las tiene que atender tu servidor.

## Cuando el programa se detiene

Si una lista no tiene la posición que pides, una división es entre cero o un entero no cabe, RT+ se detiene en vez de seguir con un dato falso. Con `rtplus dev` y `rtplus test`, el mensaje lo dice todo:

```text
rt+ se detuvo en pedidos.rt:12:5: índice fuera de la lista
```

En la página publicada solo sale un código, para no enseñar tu programa a quien la visita:

```text
rt+ se detuvo: código 4F2-A91C3F
```

Cópialo entero y ejecuta `rtplus error 4F2-A91C3F` en la carpeta del proyecto. Te da la línea y la causa. Necesita el archivo que `build` dejó en `logs`: guárdalo cada vez que publiques. Más en [`rtplus error`](05-comandos.md#rtplus-error).

Con `std/app`, la aplicación no se queda rota: descarta ese mensaje, conserva la pantalla anterior y sigue respondiendo.

### Errores frecuentes con `json struct` y `std/part`

- **`clientes[2].id: falta` al leer JSON**: la función `*_from_json` generada por `json struct` indica la ruta exacta del campo que falta o tiene otro tipo. Si un campo es opcional en la respuesta, decláralo como `Option<T>`.
- **La pieza `std/part` pierde su estado al actualizar**: asegúrate de pasar una clave estable y única en `app_part(pieza, clave, props)`, nunca la posición de una lista que cambia.

## HTML con `std/tag` y `std/html`

Los dos módulos se importan con alias. El compilador comprueba el HTML cuando puede seguir el elemento en el código. Un aviso, con el [modo estricto](05-comandos.md#modo-estricto), también detiene la compilación.

### «`href` no es un atributo de `span`»

Ese elemento no tiene ese atributo.

```rust
module error_html_href

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn enlace() -> VNode {
    tag.span() |> html.href(_, "/") |> html.text(_, "Ir")
}
```

Pon el atributo en el elemento que lo admite:

```rust
module html_href

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn enlace() -> VNode {
    tag.a() |> html.href(_, "/") |> html.text(_, "Ir")
}

test "el enlace tiene href" {
    assert(enlace().tag == "a", "es un enlace")
}
```

### «`emial` no es un valor de `type` en `input`»

El texto no está en la lista. La nota suele decir cuál querías.

```rust
module error_html_tipo

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn campo() -> VNode {
    tag.input() |> html.type(_, "emial")
}
```

```rust
module html_tipo

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn campo() -> VNode {
    tag.input() |> html.type(_, "email")
}

test "el tipo es email" {
    assert(campo().tag == "input", "es un campo")
}
```

### «`div` no puede ir dentro de `p`»

El navegador cerraría el párrafo antes de ese hijo.

```rust
module error_html_hijo

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn caja() -> VNode {
    tag.p() |> html.children(_, [
        tag.div() |> html.text(_, "dentro"),
    ])
}
```

```rust
module html_hijo

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn caja() -> VNode {
    tag.p() |> html.children(_, [
        tag.span() |> html.text(_, "dentro"),
    ])
}

test "el párrafo tiene un span" {
    assert(len(caja().children) == 1, "un hijo")
}
```

### «`button` no puede estar dentro de `a`»

Ese descendiente no puede estar, a ninguna profundidad. Lo mismo pasa con un formulario dentro de otro.

```rust
module error_html_dentro

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn enlace() -> VNode {
    tag.a() |> html.href(_, "/") |> html.children(_, [
        tag.div() |> html.children(_, [
            tag.button() |> html.text(_, "Ir"),
        ]),
    ])
}
```

```rust
module html_dentro

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn enlace() -> VNode {
    tag.a() |> html.href(_, "/") |> html.children(_, [
        tag.span() |> html.text(_, "Ir"),
    ])
}

test "el enlace no lleva un botón" {
    assert(enlace().tag == "a", "es un enlace")
}
```

### «a `img` le falta `src`»

Falta un atributo obligatorio. El compilador lo mira cuando el elemento ya es hijo de otro, o cuando tiene texto o hijos.

```rust
module error_html_src

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn foto() -> VNode {
    tag.div() |> html.children(_, [
        tag.img() |> html.alt(_, "Plano"),
    ])
}
```

```rust
module html_src

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn foto() -> VNode {
    tag.div() |> html.children(_, [
        tag.img() |> html.src(_, "/plano.png") |> html.alt(_, "Plano"),
    ])
}

test "la imagen tiene src" {
    assert(len(foto().children) == 1, "una imagen")
}
```

### «`text` y `children` no pueden ir en la misma cadena»

El segundo sustituye al primero.

```rust
module error_html_texto

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn caja() -> VNode {
    tag.p() |> html.text(_, "a") |> html.children(_, [])
}
```

```rust
module html_texto

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn caja() -> VNode {
    tag.p() |> html.text(_, "a")
}

test "el párrafo tiene texto" {
    assert(caja().text == "a", "texto")
}
```

### Aviso: «`a` sin `href` no es un enlace»

No se puede pulsar con el teclado. Para una acción, usa `tag.button()`.

```rust
module error_html_sin_href

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn enlace() -> VNode {
    tag.div() |> html.children(_, [
        tag.a() |> html.text(_, "Ir"),
    ])
}
```

```rust
module html_sin_href

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn enlace() -> VNode {
    tag.div() |> html.children(_, [
        tag.a() |> html.href(_, "/") |> html.text(_, "Ir"),
    ])
}

test "el enlace se puede pulsar" {
    assert(len(enlace().children) == 1, "un enlace")
}
```

### Aviso: «a `img` le falta `alt`»

Describe la imagen, o pon `""` si es decorativa.

```rust
module error_html_alt

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn foto() -> VNode {
    tag.div() |> html.children(_, [
        tag.img() |> html.src(_, "/plano.png"),
    ])
}
```

```rust
module html_alt

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn foto() -> VNode {
    tag.div() |> html.children(_, [
        tag.img() |> html.src(_, "/plano.png") |> html.alt(_, ""),
    ])
}

test "la imagen tiene alt" {
    assert(len(foto().children) == 1, "una imagen")
}
```

### Aviso: «`button` sin `type` dentro de `form` envía el formulario»

```rust
module error_html_boton

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn caja() -> VNode {
    tag.form() |> html.children(_, [
        tag.button() |> html.text(_, "Cerrar"),
    ])
}
```

```rust
module html_boton

import "std/app"
import "std/html" as html
import "std/tag" as tag

fn caja() -> VNode {
    tag.form() |> html.children(_, [
        tag.button() |> html.type(_, "button") |> html.text(_, "Cerrar"),
    ])
}

test "el botón no envía" {
    assert(len(caja().children) == 1, "un botón")
}
```

## Si nada de esto te ayuda

1. Reduce el problema a un archivo de diez líneas con un `test`. Muchas veces aparece solo.
2. Muestra los valores con `console_log`, como en [Probar lo que escribes](08-el-lenguaje.md#probar-lo-que-escribes).
3. Busca el mensaje en el [capítulo 6](06-problemas-y-limites.md).
4. Mira cómo lo hace un programa que funciona, en [`examples/`](../../examples/).

Siguiente: [Ejercicios](15-ejercicios.md)
