# 8. El lenguaje

> **En pocas palabras.** Es la gramática de RT+: cómo se guarda un dato, se toma una decisión o se recorre una lista. Si nunca has programado, lee antes [las seis piezas de cualquier programa](21-empezar-desde-cero.md#las-seis-piezas-de-cualquier-programa) y vuelve aquí. No hace falta memorizar nada: ejecuta los ejemplos y cambia algo en cada uno.

Lo que necesitas para leer y escribir RT+, de lo más simple a lo más completo. Cada ejemplo es un archivo completo: guárdalo y ejecútalo con `rtplus test archivo.rt`. Los detalles están en la [especificación](../spec.md).

| Si buscas | Ve a |
|---|---|
| La forma de un programa | [Un archivo](#un-archivo), [Variables](#variables), [Varios archivos](#varios-archivos) |
| Datos | [Tipos](#tipos), [Texto](#texto-y-operaciones), [`struct`](#agrupar-datos-struct), [`enum`](#elegir-entre-casos-enum-y-match), [listas](#listas-y-funciones-anónimas) |
| Lógica | [`if`, `for` y `while`](#decidir-y-repetir), [`match`](#qué-se-puede-poner-en-un-match), [errores](#cuando-algo-puede-faltar-o-fallar) |
| Por qué los datos no cambian | [Datos que no cambian](#datos-que-no-cambian) |

Si vienes de JavaScript, PHP o Python, ten a mano las [equivalencias](13-desde-otros-lenguajes.md).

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

Empieza con `module` y un nombre. Después van los `import` y el resto. `//` escribe un comentario de una línea y `/* ... */`, uno de varias.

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
- Fuera de las funciones se usa `const`, con su tipo. También existe `mut`, que puede cambiar, pero el compilador avisa, y con el [modo estricto](05-comandos.md#modo-estricto) es un error: el estado va en el [modelo](03-estado-y-render.md).
- Una función devuelve su última expresión. `return valor` sale antes. Sin `->`, no devuelve nada.
- Los parámetros siempre llevan tipo. En un `let` casi nunca hace falta.

Fuera de las funciones solo puede haber declaraciones: `import`, `const`, `struct`, `enum`, `fn` y `test`. No hay código suelto que se ejecute al cargar el archivo. En una página, el programa empieza en `export fn init()`.

### Dónde acaba cada línea

No escribas `;` al final. En la última línea de una función cambia el resultado: `suma;` calcula el valor y lo descarta, y el compilador dice que la función devuelve `void`.

Una expresión larga puede seguir en la línea siguiente. **Deja el `-` al final de la línea, nunca al principio**: un `-` al principio empieza otra expresión, y la cuenta se queda a medias. El compilador avisa cuando lo detecta.

```rust
module lineas

fn neto(bruto: int, descuento: int, cuota: int) -> int {
    let resultado = bruto -
        descuento -
        cuota
    resultado
}

test "resta en varias líneas" {
    assert(neto(100, 20, 5) == 75, "100 - 20 - 5")
}
```

Con un paréntesis pasa lo mismo: el `(` de una llamada va en la misma línea que el nombre de la función.

## Variables

```rust
module variables

test "un nombre, un valor" {
    let texto = "  42 "
    let limpio = str_trim(texto)
    let numero = match str_to_int(limpio) {
        Some(n) => n,
        None => 0,
    }
    assert(numero == 42, "tres pasos, tres nombres")

    let doble = {
        let mitad = numero / 2
        mitad * 4
    }
    assert(doble == 84, "un bloque también da un valor")
}
```

- Una variable existe desde su `let` hasta el final de su bloque `{ }`. Fuera de él, `mitad` no existe.
- Puedes repetir un `let` con el mismo nombre. No cambia la variable anterior: crea otra que la tapa.
- Un nombre que empieza por `_`, como `_tecla`, dice a quien lee que ese valor no se usa.
- Para fijar el tipo: `let grande: i64 = 3000000000`.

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

Cada valor tiene un tipo, y el compilador lo comprueba antes de ejecutar nada. RT+ no mezcla tipos por su cuenta: `1 + 2.0` es un error. Convierte con `as`, como en `n as float`.

No hay «valores que cuentan como falso»: la condición de un `if` debe ser un `bool`. En vez de `if n`, escribe `if n != 0`; en vez de `if texto`, `if texto != ""`.

### Qué número usar

```rust
module numeros

test "enteros y decimales" {
    assert(-7 / 2 == -3 and -7 % 2 == -1, "la división quita los decimales")
    assert(3.9 as int == 3, "de decimal a entero, también")
    assert(0.1 + 0.2 != 0.3, "un decimal no es exacto")

    let centavos: i64 = 3000000000
    assert("${centavos + 50}" == "3000000050", "no cabría en un int")
}
```

| Para | Usa |
|---|---|
| Contar, posiciones, identificadores | `int` |
| Dinero | `i64` en centavos, o [`std/decimal`](07-aplicaciones-de-gestion.md#stddecimal) |
| Medidas, porcentajes, gráficos | `float` |

Si una cuenta entre enteros no cabe en su tipo, el programa se detiene y lo dice. Nunca sigue con un número equivocado.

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

- Los textos van entre comillas dobles. `\"` escribe una comilla, `\n` un salto de línea y `\${` evita que `${` inserte un valor.
- `==` compara el contenido, también en listas, `struct` y `enum`.
- `and` y `or` no miran el segundo lado si el primero ya decide. Así, `i < len(xs) and xs[i] > 0` es seguro.
- `str_len`, `str_slice` y `str_index_of` cuentan bytes, no letras: `str_len("año")` es 4.
- No hay `s[0]`: usa `str_slice(s, 0, 1)`, que da un trozo del texto.
- Para unir muchos trozos, júntalos en una lista y usa `str_join`, de [`std/text`](04-referencia-std.md#stdtext).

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

    let mut suma = 0
    for i in 1..6 {
        if i == 3 {
            continue
        }
        suma = suma + i
    }
    assert(suma == 12, "1 + 2 + 4 + 5")

    let mut n = 100
    while n > 10 {
        n = n / 2
    }
    assert(n == 6, "100, 50, 25, 12, 6")
}
```

`break` termina el bucle y `continue` pasa a la vuelta siguiente.

`for` recorre una lista o cuenta: `for i in a..b` va de `a` a `b - 1`. Si `b` no es mayor que `a`, no da ninguna vuelta. Los dos extremos son `int` y se calculan una sola vez, antes de empezar. `a..b` solo se puede escribir ahí. Para lo demás está `while`.

`suma` y `n` cambian, pero solo dentro de su función: es el uso normal de `let mut`. Con números hay una forma corta: `suma += i` es `suma = suma + i`, y también están `-=`, `*=`, `/=` y `%=`. Ocupa su propia línea, porque no da un valor. Para transformar, filtrar o sumar una lista, prefiere las [funciones de lista](#listas-y-funciones-anónimas).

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

Los campos no se reasignan. `Cliente { ..c, saldo: 15 }` es una copia de `c` con otro saldo. Al crear uno desde cero hay que dar todos los campos: no hay valores por defecto. Si los necesitas, escribe una función que devuelva el valor inicial.

Con un `struct` dentro de otro, copia de dentro afuera:

```rust
module anidados

struct Direccion { calle: str, ciudad: str }

struct Persona { nombre: str, direccion: Direccion }

fn mudar(p: Persona, ciudad: str) -> Persona {
    Persona { ..p, direccion: Direccion { ..p.direccion, ciudad: ciudad } }
}

test "cambia solo la ciudad" {
    let ana = Persona { nombre: "Ana", direccion: Direccion { calle: "Sol 3", ciudad: "León" } }
    let despues = mudar(ana, "Lugo")
    assert(despues.direccion == Direccion { calle: "Sol 3", ciudad: "Lugo" }, "la calle se conserva")
}
```

No hay métodos. Lo que en otro lenguaje sería `cliente.abonar(5)`, aquí es `abonar(cliente, 5)`: una función que recibe el dato.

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

`match` te obliga a cubrir todos los casos. `_` vale para el resto, pero no lo uses si puedes enumerarlos: sin `_`, cuando añadas un caso al `enum` el compilador te dirá todos los sitios donde falta.

### Cuándo usar un `enum`

Cuando un dato puede estar en varias situaciones y cada una tiene datos distintos. Compara estas dos formas de guardar una carga desde el servidor:

```rust
module carga

// Con esto se puede escribir algo sin sentido: cargando, con error y con datos a la vez.
struct CargaConfusa { cargando: bool, error: str, datos: [str] }

// Con esto, no: siempre es una de las tres cosas.
enum Carga { Cargando, Fallo(str), Lista([str]) }

fn resumen(c: Carga) -> str {
    match c {
        Carga::Cargando => "Cargando...",
        Carga::Fallo(motivo) => "Error: ${motivo}",
        Carga::Lista(datos) if len(datos) == 0 => "No hay nada",
        Carga::Lista(datos) => "${len(datos)} resultados",
    }
}

test "cada situación tiene su texto" {
    assert(resumen(Carga::Lista([])) == "No hay nada", "vacía")
    assert(resumen(Carga::Lista(["a", "b"])) == "2 resultados", "con datos")
    assert(resumen(Carga::Fallo("sin red")) == "Error: sin red", "fallo")
}
```

Usa también un `enum` en lugar de un texto con valores fijos, como `"pendiente"` o `"enviado"`: una errata en un texto no se nota; en un `enum`, no compila.

### Qué se puede poner en un `match`

| Patrón | Acepta |
|---|---|
| `3`, `"hola"`, `true` | Ese valor |
| `Pago::Efectivo` | Esa variante |
| `Pago::Plazos(n)` | Esa variante, y guarda su dato en `n` |
| `Some(Pago::Plazos(n))` | Una variante dentro de otra |
| `1 \| 2 \| 3` | Cualquiera de ellos |
| `n if n > 12` | Lo que cumpla la condición |
| `otro` | Cualquier valor, y lo guarda |
| `_` | Cualquier valor, sin guardarlo |

Los brazos se prueban de arriba abajo y gana el primero que encaja. No hay patrones para tuplas, `struct`, listas ni rangos: separa antes la tupla con `let (a, b) = ...`, lee los campos con `.` y usa una condición para los rangos. Hay más ejemplos en [Elegir con `match`](03-estado-y-render.md#elegir-con-match).

Un `enum` puede contenerse a sí mismo, como un menú con submenús. Para recorrerlo, la función se llama a sí misma:

```rust
module arbol

import "std/list"

enum Menu { Pagina(str), Grupo(str, [Menu]) }

fn contar(m: Menu) -> int {
    match m {
        Menu::Pagina(_) => 1,
        Menu::Grupo(_, hijos) => list_fold(hijos, 0, |total, h| total + contar(h)),
    }
}

test "cuenta las páginas" {
    let menu = Menu::Grupo("Inicio", [
        Menu::Pagina("Clientes"),
        Menu::Grupo("Ventas", [Menu::Pagina("Pedidos"), Menu::Pagina("Facturas")]),
    ])
    assert(contar(menu) == 3, "tres páginas")
}
```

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

No puedes usar un `Option<int>` como si fuera un `int`: el compilador te hace decidir qué pasa si falta. Es la diferencia con `null`, que se olvida hasta que falla.

### Varios pasos que pueden fallar

Si cada paso depende del anterior, sal con `return` en cuanto uno falle. Así no se anidan los `match`:

```rust
module pasos

import "std/text"

struct Linea { producto: str, cantidad: int }

fn leer_linea(texto: str) -> Result<Linea, str> {
    let partes = str_split(texto, ":")
    if len(partes) != 2 {
        return Err("falta el separador «:»")
    }
    let cantidad = match str_to_int(str_trim(partes[1])) {
        Some(n) if n > 0 => n,
        Some(_) => return Err("la cantidad debe ser mayor que 0"),
        None => return Err("la cantidad no es un número"),
    }
    Ok(Linea { producto: str_trim(partes[0]), cantidad: cantidad })
}

test "lee o explica" {
    assert(leer_linea("Pan: 3") == Ok(Linea { producto: "Pan", cantidad: 3 }), "bien")
    assert(leer_linea("Pan") == Err("falta el separador «:»"), "sin separador")
    assert(leer_linea("Pan: cero") == Err("la cantidad no es un número"), "no es número")
}
```

### Qué usar en cada caso

| Situación | Usa |
|---|---|
| Puede no haber valor, y es normal | `Option<T>` |
| Puede fallar, y quien llama necesita el motivo | `Result<T, E>` |
| No debería ocurrir nunca: es un fallo del programa | `assert(condición, "mensaje")` o `panic("mensaje")` |

No hay excepciones ni `try`/`catch`. `assert` y `panic` detienen lo que se está haciendo: no los uses con lo que escribe una persona ni con lo que responde un servidor.

## Listas y funciones anónimas

```rust
module listas

import "std/list"

test "listas" {
    let xs = list_add([5, 2, 8], 1)
    assert(len(xs) == 4 and xs[0] == 5, "se cuenta desde 0")

    let dobles = list_map(xs, |n| n * 2)
    let grandes = list_filter(dobles, |n| n > 5)
    let suma = list_fold(grandes, 0, |total, n| total + n)
    assert(suma == 26, "10 + 16")

    let ordenada = list_sort(xs, |a, b| a < b)
    assert(ordenada[0] == 1 and xs[0] == 5, "la original no cambia")

    let otra_suma = xs
        |> list_filter(_, |n| n > 1)
        |> list_fold(_, 0, |total, n| total + n)
    assert(otra_suma == 15, "5 + 2 + 8")
}
```

- `|n| n * 2` es una función anónima. Con varias líneas, usa llaves. Sin parámetros, `|| ...`.
- El tipo de `n` sale de donde se usa: `list_map` de una lista de `int` le pasa un `int`. Si no hay de dónde sacarlo, como en `let doble = |n: int| n * 2`, se escribe. También puedes escribirlo siempre que ayude a leer.
- `a |> f(_, b)` pone `a` en el lugar de `_`. Sirve para leer los pasos en orden.
- Las funciones `list_*` devuelven otra lista. `push` y `set_at` cambian la que reciben: úsalas solo con una lista que creaste con `let mut` en la misma función.
- Una función anónima no puede cambiar una variable de fuera. Casi siempre basta con devolver el valor nuevo o enviar un mensaje; si de verdad hace falta, están las cajas de [`std/ref`](04-referencia-std.md#stdref).
- Una lista vacía necesita saber de qué es: `let xs: [str] = []`.
- Todos los elementos son del mismo tipo. Para mezclar, haz un `enum`.
- `xs[i]` detiene el programa si `i` no existe. Si no estás seguro, comprueba antes `i < len(xs)`, o busca con `list_find`, que da un `Option`.

### Qué función de lista usar

| Quieres | Usa |
|---|---|
| Otra lista igual de larga, con cada elemento cambiado | `list_map` |
| Quedarte con algunos | `list_filter` |
| Un solo valor: suma, máximo, texto | `list_fold` |
| El primero que cumple algo | `list_find` |
| Saber si alguno cumple | `list_any` |
| Ordenar | `list_sort` |
| Añadir, cambiar o quitar uno | `list_add`, `list_set`, `list_remove` |

`list_fold` es la que más cuesta al principio. Recorre la lista con un resultado parcial: empieza en el segundo argumento y, por cada elemento, la función devuelve el resultado parcial nuevo. Es lo que harías con una variable `total` y un bucle.

### Funciones que reciben funciones

Una función es un valor: se guarda, se pasa y se devuelve. Una función anónima recuerda las variables que usa de fuera.

```rust
module funciones

import "std/list"
import "std/text"

fn con_descuento(porcentaje: int) -> fn(int) -> int {
    |precio| precio - precio * porcentaje / 100
}

fn aplicar(precios: [int], regla: fn(int) -> int) -> [int] {
    list_map(precios, regla)
}

test "funciones como valores" {
    assert(aplicar([100, 50], con_descuento(10)) == [90, 45], "recuerda el 10")
    assert(list_map(["a", "b"], str_upper) == ["A", "B"], "con nombre, sin paréntesis")
}
```

`send` en las aplicaciones es eso: una función que la vista recibe y llama cuando pasa algo.

## Datos que no cambian

Es lo que más sorprende al empezar. En RT+ no modificas un dato: creas otro a partir de él. La razón se ve con una lista, porque dos variables pueden tener la misma:

```rust
module error_compartir

test "push cambia la lista de los dos" {
    let mut original = [1, 2]
    let mut copia = original
    push(copia, 3)
    assert(len(original) == 3, "también cambió: era la misma lista")
}
```

El compilador avisa: `'push' cambia la lista 'copia', que está en dos sitios`. Con `list_add` cada una es distinta:

```rust
module compartir

import "std/list"

test "list_add no cambia nada" {
    let original = [1, 2]
    let otra = list_add(original, 3)
    assert(len(original) == 2 and len(otra) == 3, "cada una la suya")
}
```

Si nada cambia, puedes pasar un dato a cualquier función sin temer que lo altere, comparar el antes y el después, y probar cada función por separado. `std/app` cuenta con ello: si algo falla, vuelve al modelo anterior.

Crear otro dato no copia todo lo de dentro. `Modelo { ..m, aviso: "" }` crea un `Modelo`, pero sus listas son las mismas. `list_add` sí copia la lista: para llenar una con miles de elementos, usa `push` sobre una que acabas de crear con `let mut`, y devuélvela al terminar.

| Quieres | Escribe |
|---|---|
| Cambiar un campo | `Modelo { ..m, campo: valor }` |
| Añadir a una lista | `list_add(xs, valor)` |
| Cambiar un elemento por su `id` | `list_map(xs, \|x\| if x.id == id { T { ..x, campo: valor } } else { x })` |
| Quitar un elemento por su `id` | `list_filter(xs, \|x\| x.id != id)` |

La memoria de los datos que ya no usas se libera sola. Los casos en que no, en [Memoria](06-problemas-y-limites.md#memoria).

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

Dentro de una función genérica no sabes nada de `T`, así que no puedes sumarlo ni leer sus campos. Pide como parámetro la función que lo hace, como `list_sort`, que recibe cómo comparar:

```rust
module mayor

import "std/list"

struct Pedido { cliente: str, total: int }

fn mayor<T>(xs: [T], medida: fn(T) -> int) -> Option<T> {
    if len(xs) == 0 {
        return None
    }
    Some(list_fold(xs, xs[0], |mejor, x| if medida(x) > medida(mejor) { x } else { mejor }))
}

test "el pedido más caro" {
    let pedidos = [Pedido { cliente: "Ana", total: 30 }, Pedido { cliente: "Luis", total: 80 }]
    match mayor(pedidos, |p| p.total) {
        Some(p) => assert(p.cliente == "Luis", "80 es más que 30"),
        None => panic("la lista no estaba vacía"),
    }
}
```

Usa una tupla para dos o tres valores que solo viajan de una función a otra. Si la guardas o la usas en varios sitios, crea un `struct`: `p.total` se entiende y `p.1`, no.

## Varios archivos

Divide el programa cuando un archivo se haga incómodo. En el que se comparte, marca con `pub` lo que otros pueden usar. **`precios.rt`**:

```rust
module precios

const IVA: int = 16

pub struct Precio { base: int, iva: int }

pub fn calcular(base: int) -> Precio {
    Precio { base: base, iva: impuesto(base) }
}

pub fn total(p: Precio) -> int {
    p.base + p.iva
}

fn impuesto(base: int) -> int {
    base * IVA / 100
}
```

Y en otro archivo de la misma carpeta, **`caja.rt`**:

```rust
module caja

import "./precios.rt" as precios
import "std/list"

fn cobrar(bases: [int]) -> int {
    list_fold(bases, 0, |suma, b| suma + precios.total(precios.calcular(b)))
}

test "cobra con impuestos" {
    assert(cobrar([100, 50]) == 174, "116 + 58")
}
```

- Con `as precios` escribes `precios.total`, y solo ves lo que lleva `pub`. `precios.impuesto` da un error.
- Sin `as` traes todos los nombres directamente. Es cómodo en programas pequeños.
- `import "std/list"` trae una parte de la biblioteca. Va sin `./` y sin `.rt`, y normalmente sin `as`.
- Detrás de un punto, una palabra reservada es un nombre: `html.for` y `html.as`.
- `pub` abre algo a otros archivos RT+. `export` lo abre a la página, a JavaScript.
- Dos archivos no pueden importarse el uno al otro. Lleva lo común a un tercero.

`rtplus dev`, `build` y `test` reciben el archivo principal y encuentran los demás. Todos acaban en un solo `.wasm`. Las reglas para nombres repetidos están en [Varias partes en un archivo grande](03-estado-y-render.md#varias-partes-en-un-archivo-grande).

## Probar lo que escribes

Un bloque `test` puede ir en cualquier archivo. No se publica: `rtplus build` lo deja fuera. El segundo dato de `assert` es el texto que verás si falla, y debe ser un texto fijo, sin `${}`.

Escribe la prueba junto a la función, mientras aprendes: es la forma más rápida de comprobar si has entendido algo. Para ver un valor sin prueba, escríbelo en la consola:

```rust
module consola

import rt.console_log(texto: str)

fn doble(n: int) -> int {
    console_log("doble recibió ${n}")
    n * 2
}

test "muestra lo que recibe" {
    assert(doble(4) == 8, "4 * 2")
}
```

## Qué no tiene RT+

`null`, clases, herencia, métodos, excepciones, parámetros por defecto, `++`, `? :`, `async`/`await` y conversiones automáticas. Para cada uno hay otra forma: está en [Si vienes de otro lenguaje](13-desde-otros-lenguajes.md).

Siguiente: [Tutorial: una lista de tareas](02-tutorial-lista-de-tareas.md), o practica antes con los [ejercicios](15-ejercicios.md)
