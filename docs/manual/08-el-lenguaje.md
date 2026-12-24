# 8. El lenguaje en 15 minutos

Lo que necesitas para leer y escribir RT+. Cada ejemplo es un archivo completo: guárdalo y ejecútalo con `rtplus test archivo.rt`. Los detalles están en la [especificación](../spec.md).

## Qué estilo usar

RT+ permite varios estilos, pero no los trata igual. Empieza por el primero que sirva:

| Estilo | Para qué | Con qué |
|---|---|---|
| Funcional | Calcular y transformar datos. Es lo normal | Funciones, `list_map`, `list_filter`, `list_fold`, `match`, `\|>` |
| Declarativo | La pantalla y el estado de la aplicación | [`std/app`](04-referencia-std.md#stdapp) y [`std/ui`](04-referencia-std.md#stdui) |
| Imperativo | Un cálculo que se lee mejor, o va más rápido, paso a paso | `let mut`, `while` y `push`, sin salir de la función |

No hay clases ni herencia. Los datos se agrupan con `struct`, sus casos se separan con `enum` y las funciones van aparte.

Una función puede usar un bucle por dentro y seguir siendo funcional por fuera: con los mismos datos da el mismo resultado y no cambia los que recibe.

## Un archivo

Empieza con `module` y un nombre. Después van los `import` y el resto. No hace falta `;` al final de las líneas. `//` escribe un comentario.

```rust
module basico

const IVA: int = 16

fn con_iva(precio: int) -> int {
    precio + precio * IVA / 100
}

test "funciones y variables" {
    let precio = 200
    let total = con_iva(precio)
    let con_envio = total + 10
    assert(con_envio == 242, "232 + 10")
}
```

- `let` crea un valor que no cambia. Para el paso siguiente, crea otro con su nombre, como `con_envio`. `let mut` permite reasignar: déjalo para los [bucles](#decidir-y-repetir).
- Fuera de las funciones se usa `const`, con su tipo. También existe `mut`, que puede cambiar, pero el compilador avisa: el estado va en el [modelo](03-estado-y-render.md).
- Una función devuelve su última expresión. `return valor` sale antes. Sin `->`, no devuelve nada.
- Los parámetros siempre llevan tipo. En un `let` casi nunca hace falta.

## Tipos

| Tipo | Ejemplo | Para qué |
|---|---|---|
| `int` | `42` | Enteros hasta unos 2 000 millones |
| `i64` | `42 as i64` | Enteros grandes, como dinero en centavos |
| `float` | `3.5` | Decimales |
| `bool` | `true`, `false` | Sí o no |
| `str` | `"hola"` | Texto |
| `[int]` | `[1, 2, 3]` | Lista |
| `(str, int)` | `("Ana", 30)` | Tupla: varios valores juntos |
| `Option<int>` | `Some(3)`, `None` | Un valor que puede faltar |
| `Result<int, str>` | `Ok(3)`, `Err("motivo")` | Un resultado o un error |
| `fn(int) -> str` | `\|n: int\| "${n}"` | Una función |

RT+ no mezcla tipos por su cuenta: `1 + 2.0` es un error. Convierte con `as`, como en `n as float`.

## Texto y operaciones

```rust
module operaciones

test "texto y cuentas" {
    let nombre = "Ana"
    let edad = 30
    assert("${nombre} tiene ${edad + 1}" == "Ana tiene 31", "un valor dentro de un texto")
    assert("a" + "b" == "ab", "unir")

    assert(7 / 2 == 3, "entre enteros, sin decimales")
    assert(7 % 2 == 1, "resto")
    assert(7 as float / 2.0 == 3.5, "con decimales")

    assert(edad >= 18 and not (nombre == ""), "and, or y not")
}
```

## Decidir y repetir

`if` da un valor, así que sirve dentro de un `let`. Todas las ramas deben dar el mismo tipo.

```rust
module control

fn talla(n: int) -> str {
    if n < 10 {
        "pequeña"
    } else if n < 20 {
        "mediana"
    } else {
        "grande"
    }
}

fn primero_mayor(xs: [int], limite: int) -> int {
    for x in xs {
        if x > limite {
            return x
        }
    }
    -1
}

test "if, for y while" {
    let aviso = if talla(15) == "mediana" { "cabe" } else { "no cabe" }
    assert(aviso == "cabe", "if con valor")
    assert(primero_mayor([3, 8, 12], 5) == 8, "sale al encontrarlo")

    let mut i = 0
    let mut suma = 0
    while i < 5 {
        i = i + 1
        if i == 3 {
            continue
        }
        suma = suma + i
    }
    assert(suma == 12, "1 + 2 + 4 + 5")
}
```

`break` termina el bucle y `continue` pasa a la vuelta siguiente. `for` solo recorre listas; para contar, usa `while`.

`i` y `suma` cambian, pero solo dentro de su función: es el uso normal de `let mut`. Para transformar, filtrar o sumar una lista, prefiere las [funciones de lista](#listas-y-funciones-anónimas).

## Agrupar datos: `struct`

```rust
module datos

struct Cliente {
    nombre: str,
    saldo: int,
}

fn abonar(c: Cliente, cantidad: int) -> Cliente {
    Cliente { ..c, saldo: c.saldo + cantidad }
}

test "copiar con un cambio" {
    let ana = Cliente { nombre: "Ana", saldo: 10 }
    let despues = abonar(ana, 5)
    assert(despues.saldo == 15, "el nuevo")
    assert(ana.saldo == 10, "el original no cambia")
}
```

Los campos no se reasignan. `Cliente { ..c, saldo: 15 }` es una copia de `c` con otro saldo.

## Elegir entre casos: `enum` y `match`

Un `enum` es un valor que puede ser de varias formas, y cada una puede llevar datos.

```rust
module casos

enum Pago { Efectivo, Tarjeta(str), Plazos(int) }

fn describir(p: Pago) -> str {
    match p {
        Pago::Efectivo => "en efectivo",
        Pago::Tarjeta(final) => "con tarjeta ${final}",
        Pago::Plazos(n) if n > 12 => "a largo plazo",
        Pago::Plazos(n) => "en ${n} plazos",
    }
}

test "match" {
    assert(describir(Pago::Tarjeta("4242")) == "con tarjeta 4242", "saca el dato")
    assert(describir(Pago::Plazos(24)) == "a largo plazo", "con condición")
}
```

`match` te obliga a cubrir todos los casos. `_` vale para el resto. Hay más ejemplos en [Elegir con `match`](03-estado-y-render.md#elegir-con-match).

## Cuando algo puede faltar o fallar

No existe `null`. Lo que puede faltar es un `Option`, y lo que puede fallar, un `Result`. Los dos se abren con `match`:

```rust
module faltas

fn mitad(texto: str) -> Result<int, str> {
    match str_to_int(texto) {
        Some(n) if n % 2 == 0 => Ok(n / 2),
        Some(_) => Err("es impar"),
        None => Err("no es un número"),
    }
}

test "Option y Result" {
    assert(mitad("10") == Ok(5), "va bien")
    assert(mitad("diez") == Err("no es un número"), "explica el motivo")

    let texto = match mitad("7") {
        Ok(n) => "${n}",
        Err(motivo) => motivo,
    }
    assert(texto == "es impar", "usa el error")
}
```

## Listas y funciones anónimas

```rust
module listas

import "std/list"

test "listas" {
    let xs = list_add([5, 2, 8], 1)
    assert(len(xs) == 4 and xs[0] == 5, "se cuenta desde 0")

    let dobles = list_map(xs, |n: int| n * 2)
    let grandes = list_filter(dobles, |n: int| n > 5)
    let suma = list_fold(grandes, 0, |total: int, n: int| total + n)
    assert(suma == 26, "10 + 16")

    let ordenada = list_sort(xs, |a: int, b: int| a < b)
    assert(ordenada[0] == 1 and xs[0] == 5, "la original no cambia")

    let otra_suma = xs
        |> list_filter(_, |n: int| n > 1)
        |> list_fold(_, 0, |total: int, n: int| total + n)
    assert(otra_suma == 15, "5 + 2 + 8")
}
```

- `|n: int| n * 2` es una función anónima. Con varias líneas, usa llaves. Sin parámetros, `|| ...`.
- `a |> f(_, b)` pone `a` en el lugar de `_`. Sirve para leer los pasos en orden.
- Las funciones `list_*` devuelven otra lista. `push` y `set_at` cambian la que reciben: úsalas solo con una lista que creaste con `let mut` en la misma función.
- Una función anónima no puede cambiar una variable de fuera. Casi siempre basta con devolver el valor nuevo o enviar un mensaje; si de verdad hace falta, están las cajas de [`std/ref`](04-referencia-std.md#stdref).
- Una lista vacía necesita saber de qué es: `let xs: [str] = []`.

## Tuplas y tipos genéricos

Un tipo o una función genérica sirve para cualquier tipo. RT+ deduce cuál por los valores que recibe.

```rust
module genericos

struct Caja<T> { valor: T, etiqueta: str }

fn abrir<T>(c: Caja<T>) -> T {
    c.valor
}

fn extremos(xs: [int]) -> (int, int) {
    (xs[0], xs[len(xs) - 1])
}

test "tuplas y genéricos" {
    let (a, b) = extremos([4, 7, 9])
    assert(a == 4 and b == 9, "separa la tupla")
    assert(extremos([1, 2]).1 == 2, "o por posición")

    assert(abrir(Caja { valor: 5, etiqueta: "n" }) == 5, "con int")
    assert(abrir(Caja { valor: "x", etiqueta: "t" }) == "x", "con str")
}
```

Si no hay ningún valor del que deducirlo, escribe el tipo: `Session<Usuario>::Guest`.

## Varios archivos

`import "./datos.rt"` trae lo que hay en otro archivo. Lo explica [Varias partes en un archivo grande](03-estado-y-render.md#varias-partes-en-un-archivo-grande).

Siguiente: [Tutorial: una lista de tareas](02-tutorial-lista-de-tareas.md)
