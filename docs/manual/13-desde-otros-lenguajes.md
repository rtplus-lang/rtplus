# 13. Si vienes de JavaScript, PHP o Python

> **En pocas palabras.** Un diccionario entre lo que ya sabes y RT+. Si no conoces ninguno de esos lenguajes, sáltatelo: no te pierdes nada.

Cómo se escribe en RT+ lo que ya sabes hacer. Las tablas sirven de consulta. Los [apartados por lenguaje](#si-vienes-de-javascript) avisan de lo que funciona distinto aunque se parezca.

## El mismo programa en cuatro lenguajes

Sumar el importe de los pedidos pagados.

**JavaScript**

```js
function totalPagado(pedidos) {
  return pedidos.filter((p) => p.pagado).reduce((suma, p) => suma + p.importe, 0);
}
```

**PHP**

```php
function totalPagado(array $pedidos): int {
    $pagados = array_filter($pedidos, fn($p) => $p['pagado']);
    return array_sum(array_column($pagados, 'importe'));
}
```

**Python**

```python
def total_pagado(pedidos):
    return sum(p["importe"] for p in pedidos if p["pagado"])
```

**RT+**

```rust
module pagados

import "std/list"

struct Pedido { cliente: str, importe: int, pagado: bool }

fn total_pagado(pedidos: [Pedido]) -> int {
    pedidos
        |> list_filter(_, |p| p.pagado)
        |> list_fold(_, 0, |suma, p| suma + p.importe)
}

test "solo suma los pagados" {
    let pedidos = [
        Pedido { cliente: "Ana", importe: 30, pagado: true },
        Pedido { cliente: "Luis", importe: 80, pagado: false },
        Pedido { cliente: "Eva", importe: 12, pagado: true },
    ]
    assert(total_pagado(pedidos) == 42, "30 + 12")
}
```

Dos diferencias. RT+ necesita saber qué es un pedido, así que lo declaras una vez con `struct`; a cambio, `p.importes` no compila en vez de dar `undefined`. Y las operaciones son funciones que reciben la lista, no métodos.

## Equivalencias

### Variables y funciones

| | JavaScript | PHP | Python | RT+ |
|---|---|---|---|---|
| Valor fijo | `const x = 1` | `$x = 1;` | `x = 1` | `let x = 1` |
| Variable que cambia | `let x = 1` | `$x = 1;` | `x = 1` | `let mut x = 1` |
| Constante global | `const MAX = 10` | `const MAX = 10;` | `MAX = 10` | `const MAX: int = 10` |
| Función | `function f(a) { }` | `function f($a) { }` | `def f(a):` | `fn f(a: int) -> int { }` |
| Función anónima | `(x) => x * 2` | `fn($x) => $x * 2` | `lambda x: x * 2` | `\|x\| x * 2` |
| Devolver | `return x` | `return $x;` | `return x` | `x` en la última línea, o `return x` |
| Sumar a una variable | `x += 1` | `$x += 1;` | `x += 1` | `x += 1`, con `let mut` |
| Comentario | `//` | `//` o `#` | `#` | `//` |

### Condiciones y bucles

| | JavaScript | PHP | Python | RT+ |
|---|---|---|---|---|
| Y, o, no | `&&`, `\|\|`, `!` | `&&`, `\|\|`, `!` | `and`, `or`, `not` | `and`, `or`, `not` |
| Igual | `===` | `===` | `==` | `==`. También compara listas y `struct` por contenido |
| Condición corta | `a ? b : c` | `$a ? $b : $c` | `b if a else c` | `if a { b } else { c }` |
| Si no, si | `else if` | `elseif` | `elif` | `else if` |
| Varios casos | `switch` | `match` | `match` | `match`, sin `break` y con todos los casos |
| Recorrer | `for (const x of xs)` | `foreach ($xs as $x)` | `for x in xs:` | `for x in xs { }` |
| Contar | `for (let i = 0; ...)` | `for ($i = 0; ...)` | `for i in range(n):` | `for i in 0..n { }` |

### Texto

| | JavaScript | PHP | Python | RT+ |
|---|---|---|---|---|
| Insertar un valor | `` `Hola ${n}` `` | `"Hola $n"` | `f"Hola {n}"` | `"Hola ${n}"` |
| Longitud | `s.length` | `strlen($s)` | `len(s)` | `str_len(s)`, en bytes |
| Trozo | `s.slice(0, 3)` | `substr($s, 0, 3)` | `s[0:3]` | `str_slice(s, 0, 3)`, en bytes |
| ¿Contiene? | `s.includes(b)` | `str_contains($s, $b)` | `b in s` | `str_contains(s, b)` |
| Quitar espacios | `s.trim()` | `trim($s)` | `s.strip()` | `str_trim(s)` |
| Minúsculas | `s.toLowerCase()` | `mb_strtolower($s)` | `s.lower()` | `str_lower(s)` |
| Separar | `s.split(",")` | `explode(",", $s)` | `s.split(",")` | `str_split(s, ",")` |
| Unir | `xs.join(", ")` | `implode(", ", $xs)` | `", ".join(xs)` | `str_join(xs, ", ")` |
| A número | `parseInt(s)` | `(int) $s` | `int(s)` | `str_to_int(s)`, que da un `Option` |

`str_lower`, `str_split` y `str_join` están en `std/text`.

### Listas

| | JavaScript | PHP | Python | RT+ |
|---|---|---|---|---|
| Crear | `[1, 2]` | `[1, 2]` | `[1, 2]` | `[1, 2]` |
| Cuántos | `xs.length` | `count($xs)` | `len(xs)` | `len(xs)` |
| El primero | `xs[0]` | `$xs[0]` | `xs[0]` | `xs[0]` |
| Añadir | `[...xs, v]` | `[...$xs, $v]` | `xs + [v]` | `list_add(xs, v)` |
| Transformar | `xs.map(f)` | `array_map($f, $xs)` | `[f(x) for x in xs]` | `list_map(xs, f)` |
| Filtrar | `xs.filter(f)` | `array_filter($xs, $f)` | `[x for x in xs if f(x)]` | `list_filter(xs, f)` |
| Combinar | `xs.reduce(f, 0)` | `array_reduce($xs, $f, 0)` | `reduce(f, xs, 0)` | `list_fold(xs, 0, f)` |
| Buscar | `xs.find(f)` | bucle | `next(...)` | `list_find(xs, f)`, que da un `Option` |
| Ordenar | `xs.toSorted(f)` | `usort($xs, $f)` | `sorted(xs)` | `list_sort(xs, \|a, b\| a < b)` |

Las funciones `list_*` están en `std/list` y siempre devuelven otra lista. La función de `list_sort` contesta con un `bool` si `a` va antes que `b`, no con un número.

### Datos y errores

| | JavaScript | PHP | Python | RT+ |
|---|---|---|---|---|
| Objeto con campos | `{ nombre: "Ana" }` | `['nombre' => 'Ana']` | `{"nombre": "Ana"}` | `struct Cliente { nombre: str }` y `Cliente { nombre: "Ana" }` |
| Copiar con un cambio | `{ ...c, saldo: 5 }` | `[...$c, 'saldo' => 5]` | `{**c, "saldo": 5}` | `Cliente { ..c, saldo: 5 }` |
| Diccionario | `new Map()` | array | `dict` | [`std/map`](04-referencia-std.md#stdmap), de texto a texto, o una lista de `struct` |
| Nada | `null`, `undefined` | `null` | `None` | `None`, dentro de un `Option` |
| Valor si falta | `x ?? 0` | `$x ?? 0` | `x if x is not None else 0` | `match x { Some(v) => v, None => 0 }` |
| Avisar de un error | `throw` | `throw` | `raise` | `return Err("motivo")` |
| Tratar un error | `try`/`catch` | `try`/`catch` | `try`/`except` | `match` con `Ok` y `Err` |
| Traer otro archivo | `import` | `require`, `use` | `import` | `import "./otro.rt"` |
| Método | `c.abonar(5)` | `$c->abonar(5)` | `c.abonar(5)` | `abonar(c, 5)` |

### Web

| | Con JavaScript | RT+ |
|---|---|---|
| Cambiar un texto | `el.textContent = t` | Cambia el modelo; `view` lo dibuja |
| Estado | `useState`, `useReducer` | El modelo y `update` |
| Clic | `onClick={() => borrar(7)}` | `ui_btn("", "Borrar", \|\| send(Msg::Borrar(7)))` |
| Vista en JSX | `<p className="aviso">{texto}</p>` | `tag.p() \|> html.class(_, "aviso") \|> html.text(_, texto)`, con `import "std/tag" as tag` e `import "std/html" as html` |
| Pedir datos | `fetch(url)` | `api_get(api, ruta, al_acabar)` en `effect`, de [`std/api`](07-aplicaciones-de-gestion.md#stdapi) |
| Guardar en el navegador | `localStorage.setItem` | `storage_set(clave, valor)`, de `std/storage` |
| Leer JSON | `JSON.parse(t)` | `json_parse(t)`, y [`json struct`](07-aplicaciones-de-gestion.md#json-desde-un-tipo) para pasarlo a tus tipos |
| Temporizador | `setTimeout(f, 500)` | `time_set_timeout(500, f)`, de `std/time` |
| Escribir en la consola | `console.log(t)` | Declara `import rt.console_log(texto: str)` y llama a `console_log(t)` |
| Usar una biblioteca | `import { Chart } from "..."` | [Una función en un `.js`](17-bibliotecas-de-javascript.md), que declaras con `import` |

## Si vienes de JavaScript

- **`let` no significa lo mismo.** En RT+ es como `const`. Lo que cambia es `let mut`.
- **No hay `undefined`.** Un campo que no existe no compila, y una posición que no existe detiene el programa en lugar de seguir con `undefined`.
- **`7 / 2` da `3`.** Entre enteros, la división no tiene decimales. Escribe `7.0 / 2.0`, o convierte con `as float`.
- **No hay `async` ni promesas.** Una petición recibe la función que se llama al terminar, y esa función envía un mensaje. El resto de la aplicación sigue mientras tanto.
- **Una función anónima no puede cambiar una variable de fuera.** Recibe una copia. Devuelve el valor nuevo o usa `list_fold`.
- **Un `if` da un valor**, así que no hace falta `? :`.
- **Los componentes son funciones** que devuelven un `VNode`. Reciben los datos del modelo. No hay clases ni *hooks*: si uno necesita guardar algo que solo le importa a él, como un texto a medias, usa [`std/part`](07-aplicaciones-de-gestion.md#stdpart).
- **JSX no se escribe dentro del programa.** Un elemento es `tag.p()` y lo que lleva se pone con `html`, siempre con alias: `html.class`, `html.text`, `html.on_click`.

La espera de una respuesta, paso a paso, está en el [ejercicio 9](15-ejercicios.md#9-pedir-datos-al-servidor).

## Si vienes de PHP

- **El programa no se ejecuta en cada petición.** Arranca cuando se abre la página y sigue vivo hasta que se cierra. El modelo se conserva entre un clic y el siguiente; no hace falta una sesión para eso.
- **Se ejecuta en el equipo de quien visita la página.** No puede leer tu base de datos ni tus archivos, y cualquiera puede ver lo que contiene. Las claves y las comprobaciones de permisos se quedan en tu PHP.
- **No mezclas HTML con código.** Los elementos se crean con funciones como `ui_el` y `ui_leaf`. El texto que pones con ellas se muestra tal cual, así que no hace falta `htmlspecialchars`.
- **Un array de PHP son varias cosas aquí.** Con posiciones, una lista `[T]`. Con claves fijas, un `struct`. Con claves que no conoces de antemano, `std/map`.
- **Las variables no llevan `$`** y el texto se une con `+` o `${}`, no con `.`.
- **`"5" + 3` no compila.** Convierte antes con `str_to_int`.
- **`import` no es `include`.** Se resuelve al compilar, con una ruta fija.

Una combinación habitual: tu PHP sigue sirviendo los datos en JSON y RT+ hace la página.

## Si vienes de Python

- **Los bloques van con `{ }`**, no con la sangría. `rtplus fmt` la ajusta por ti.
- **Los tipos se comprueban siempre.** No son anotaciones opcionales como en Python.
- **Los parámetros llevan tipo, y no tienen valor por defecto ni nombre al llamar.** Si una función necesita muchos, pásale un `struct`.
- **`int` tiene límite**: unos 2 000 millones. Para más, `i64`. Si se sale, el programa se detiene.
- **`7 / 2` da `3`**, como `//`. Con negativos cambia: `-7 / 2` da `-3` en RT+ y `-7 // 2` da `-4` en Python.
- **No hay comprensiones de listas.** Usa `list_map` y `list_filter`.
- **No hay `xs[-1]`.** El último es `xs[len(xs) - 1]`.
- **`len(s)` no sirve para textos.** Usa `str_len`, que cuenta bytes: `"año"` son 4.

## Si vienes de TypeScript, Rust o Elm

- **TypeScript**: `enum` es como una unión discriminada (`{ tipo: "ok", valor } | { tipo: "error" }`), y `match`, como un `switch` que comprueba que están todos los casos. Los tipos no se pueden saltar: no hay `any` ni `as` para forzarlos. `as` convierte de un tipo de número a otro.
- **Rust**: la sintaxis te sonará, pero no hay préstamos, referencias `&` ni `trait`, y la memoria se libera sola. No hay `?`: usa `match` con `return Err(...)`. `match` no admite patrones de tuplas, `struct` ni rangos.
- **Elm o Gleam**: `std/app` es la arquitectura de Elm, con los efectos en una función `effect` en lugar de comandos. Los tipos de los parámetros de `fn` se escriben siempre. Hay `while` y `let mut` para usarlos dentro de una función.

Siguiente: [Errores comunes al empezar](14-errores-comunes.md)
