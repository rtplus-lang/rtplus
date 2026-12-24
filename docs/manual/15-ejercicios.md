# 15. Ejercicios

Nueve ejercicios, de menos a más. Cada uno trae sus pruebas: copia el archivo, escribe lo que falta y ejecuta `rtplus test archivo.rt` hasta que todas pasen. La solución está debajo, plegada. Si la tuya es distinta y las pruebas pasan, también está bien.

Los seis primeros practican [el lenguaje](08-el-lenguaje.md). Los tres últimos, las [aplicaciones](03-estado-y-render.md).

## 1. Un descuento

*Practica: funciones, enteros, `if` como valor.*

Escribe `fn precio_final(precio: int, cantidad: int) -> int`. Multiplica el precio por la cantidad y, a partir de 10 unidades, quita un 5 %.

```text
test "descuento desde 10" {
    assert(precio_final(100, 2) == 200, "sin descuento")
    assert(precio_final(100, 10) == 950, "con descuento")
}
```

<details>
<summary>Solución</summary>

```rust
module descuento

fn precio_final(precio: int, cantidad: int) -> int {
    let total = precio * cantidad
    if cantidad >= 10 { total - total * 5 / 100 } else { total }
}

test "descuento desde 10" {
    assert(precio_final(100, 2) == 200, "sin descuento")
    assert(precio_final(100, 10) == 950, "con descuento")
}
```

Se multiplica antes de dividir. `5 / 100` entre enteros es `0`.

</details>

## 2. Una nota en palabras

*Practica: `match` con condiciones.*

Escribe `fn en_palabras(nota: int) -> str`: menos de 5, «suspenso»; 5 o 6, «aprobado»; 7 u 8, «notable»; 9 o 10, «sobresaliente». Cualquier otra, «no válida».

```text
test "todas las notas" {
    assert(en_palabras(4) == "suspenso" and en_palabras(6) == "aprobado", "bajas")
    assert(en_palabras(8) == "notable" and en_palabras(10) == "sobresaliente", "altas")
    assert(en_palabras(11) == "no válida" and en_palabras(-1) == "no válida", "fuera")
}
```

<details>
<summary>Solución</summary>

```rust
module notas

fn en_palabras(nota: int) -> str {
    match nota {
        5 | 6 => "aprobado",
        7 | 8 => "notable",
        9 | 10 => "sobresaliente",
        n if n >= 0 and n < 5 => "suspenso",
        _ => "no válida",
    }
}

test "todas las notas" {
    assert(en_palabras(4) == "suspenso" and en_palabras(6) == "aprobado", "bajas")
    assert(en_palabras(8) == "notable" and en_palabras(10) == "sobresaliente", "altas")
    assert(en_palabras(11) == "no válida" and en_palabras(-1) == "no válida", "fuera")
}
```

</details>

## 3. Una media que puede faltar

*Practica: listas, `Option`, conversión de números.*

Escribe `fn media(xs: [int]) -> Option<float>`. La media de una lista vacía no existe: devuelve `None`.

```text
test "media" {
    assert(media([1, 2]) == Some(1.5), "con decimales")
    assert(media([]) == None, "sin datos")
}
```

<details>
<summary>Solución</summary>

```rust
module media

import "std/list"

fn media(xs: [int]) -> Option<float> {
    if len(xs) == 0 {
        return None
    }
    let suma = list_fold(xs, 0, |total: int, x: int| total + x)
    Some(suma as float / len(xs) as float)
}

test "media" {
    assert(media([1, 2]) == Some(1.5), "con decimales")
    assert(media([]) == None, "sin datos")
}
```

</details>

## 4. Un almacén

*Practica: `struct`, copiar con un cambio, `list_map`.*

Con `struct Articulo { codigo: str, unidades: int }`, escribe `fn sacar(almacen: [Articulo], codigo: str, cantidad: int) -> [Articulo]`. Devuelve el almacén con esas unidades menos en ese artículo, sin bajar de 0. El almacén que recibe no debe cambiar.

```text
test "saca unidades" {
    let antes = [Articulo { codigo: "A1", unidades: 5 }, Articulo { codigo: "B2", unidades: 3 }]
    let despues = sacar(antes, "B2", 2)
    assert(despues[1].unidades == 1 and despues[0].unidades == 5, "solo cambia B2")
    assert(sacar(antes, "A1", 99)[0].unidades == 0, "no baja de cero")
    assert(antes[1].unidades == 3, "el original no cambia")
}
```

<details>
<summary>Solución</summary>

```rust
module almacen

import "std/list"

struct Articulo { codigo: str, unidades: int }

fn restar(a: Articulo, cantidad: int) -> Articulo {
    let quedan = a.unidades - cantidad
    Articulo { ..a, unidades: if quedan < 0 { 0 } else { quedan } }
}

fn sacar(almacen: [Articulo], codigo: str, cantidad: int) -> [Articulo] {
    list_map(almacen, |a: Articulo| if a.codigo == codigo { restar(a, cantidad) } else { a })
}

test "saca unidades" {
    let antes = [Articulo { codigo: "A1", unidades: 5 }, Articulo { codigo: "B2", unidades: 3 }]
    let despues = sacar(antes, "B2", 2)
    assert(despues[1].unidades == 1 and despues[0].unidades == 5, "solo cambia B2")
    assert(sacar(antes, "A1", 99)[0].unidades == 0, "no baja de cero")
    assert(antes[1].unidades == 3, "el original no cambia")
}
```

</details>

## 5. Los pasos de un pedido

*Practica: `enum` con datos, `match` y `Result`.*

Un pedido está `Pendiente`, `Enviado` con un número de seguimiento, o `Entregado`. Escribe `fn entregar(e: Estado) -> Result<Estado, str>`: solo se puede entregar lo enviado. En los demás casos explica por qué no.

```text
test "solo se entrega lo enviado" {
    assert(entregar(Estado::Enviado("MX-1")) == Ok(Estado::Entregado), "va bien")
    assert(entregar(Estado::Pendiente) == Err("aún no se ha enviado"), "pendiente")
    assert(entregar(Estado::Entregado) == Err("ya se entregó"), "repetido")
}
```

<details>
<summary>Solución</summary>

```rust
module pedido

enum Estado { Pendiente, Enviado(str), Entregado }

fn entregar(e: Estado) -> Result<Estado, str> {
    match e {
        Estado::Enviado(_) => Ok(Estado::Entregado),
        Estado::Pendiente => Err("aún no se ha enviado"),
        Estado::Entregado => Err("ya se entregó"),
    }
}

test "solo se entrega lo enviado" {
    assert(entregar(Estado::Enviado("MX-1")) == Ok(Estado::Entregado), "va bien")
    assert(entregar(Estado::Pendiente) == Err("aún no se ha enviado"), "pendiente")
    assert(entregar(Estado::Entregado) == Err("ya se entregó"), "repetido")
}
```

Al enumerar los tres casos en lugar de usar `_`, si mañana añades `Cancelado`, el compilador te dirá que falta aquí.

</details>

## 6. Totales por categoría

*Practica: texto, `Result`, `list_fold` con un `struct`.*

Recibes líneas como `comida;120`. Escribe `fn totales(texto: str) -> Result<[Total], str>`, que suma los importes de cada categoría, en el orden en que aparecen. Si una línea está mal, devuelve `Err` con su número.

```text
test "agrupa y avisa" {
    let bien = totales("comida;120\ncasa;300\ncomida;30")
    assert(bien == Ok([Total { categoria: "comida", suma: 150 }, Total { categoria: "casa", suma: 300 }]), "suma")
    assert(totales("comida;120\ncasa") == Err("línea 2: se esperaba categoría;importe"), "avisa")
}
```

<details>
<summary>Solución</summary>

```rust
module totales

import "std/list"
import "std/text"

struct Total { categoria: str, suma: int }

fn sumar(totales: [Total], categoria: str, importe: int) -> [Total] {
    if not list_any(totales, |t: Total| t.categoria == categoria) {
        return list_add(totales, Total { categoria: categoria, suma: importe })
    }
    list_map(totales, |t: Total| if t.categoria == categoria { Total { ..t, suma: t.suma + importe } } else { t })
}

fn totales(texto: str) -> Result<[Total], str> {
    let mut resultado: [Total] = []
    let mut numero = 0
    for linea in str_split(texto, "\n") {
        numero = numero + 1
        let partes = str_split(linea, ";")
        if len(partes) != 2 {
            return Err("línea ${numero}: se esperaba categoría;importe")
        }
        match str_to_int(partes[1]) {
            Some(importe) => {
                resultado = sumar(resultado, partes[0], importe)
            },
            None => return Err("línea ${numero}: el importe no es un número"),
        }
    }
    Ok(resultado)
}

test "agrupa y avisa" {
    let bien = totales("comida;120\ncasa;300\ncomida;30")
    assert(bien == Ok([Total { categoria: "comida", suma: 150 }, Total { categoria: "casa", suma: 300 }]), "suma")
    assert(totales("comida;120\ncasa") == Err("línea 2: se esperaba categoría;importe"), "avisa")
}
```

Aquí un bucle se lee mejor que `list_fold`, porque hay que salir en cuanto una línea falla. `resultado` y `numero` cambian, pero solo dentro de la función. Una asignación en un brazo de `match` va entre `{ }`.

</details>

## 7. Un contador con límite

*Practica: modelo, mensajes y vista.*

Una página con un número y los botones «Más» y «Menos». Va de 0 a 3. Al llegar a un extremo muestra «Límite», y si no, nada.

```text
test "no pasa de 3" {
    init()
    test_click("Menos")
    assert(test_text(".cuenta") == "0", "no baja de 0")
    test_click("Más")
    assert(test_text(".aviso") == "", "a mitad")
    test_click("Más")
    test_click("Más")
    test_click("Más")
    assert(test_text(".cuenta") == "3" and test_text(".aviso") == "Límite", "se queda en 3")
}
```

<details>
<summary>Solución</summary>

```rust
module limite

import "std/app"
import "std/test"

const TOPE: int = 3

enum Msg { Mas, Menos }

fn update(cuenta: int, msg: Msg) -> int {
    match msg {
        Msg::Mas => if cuenta < TOPE { cuenta + 1 } else { cuenta },
        Msg::Menos => if cuenta > 0 { cuenta - 1 } else { cuenta },
    }
}

fn view(cuenta: int, send: fn(Msg)) -> VNode {
    let en_limite = cuenta == 0 or cuenta == TOPE
    ui_el("main", "", [
        ui_leaf("p", "cuenta", "${cuenta}"),
        ui_leaf("p", "aviso", if en_limite { "Límite" } else { "" }),
        ui_btn("", "Menos", || send(Msg::Menos)),
        ui_btn("", "Más", || send(Msg::Mas)),
    ])
}

export fn init() {
    app_run("#app", 0, update, view)
}

test "no pasa de 3" {
    init()
    test_click("Menos")
    assert(test_text(".cuenta") == "0", "no baja de 0")
    test_click("Más")
    assert(test_text(".aviso") == "", "a mitad")
    test_click("Más")
    test_click("Más")
    test_click("Más")
    assert(test_text(".cuenta") == "3" and test_text(".aviso") == "Límite", "se queda en 3")
}
```

El aviso no está en el modelo: se calcula a partir de la cuenta. Guarda solo lo que no se puede calcular.

</details>

## 8. La lista de la compra

*Practica: un modelo con varios campos, un formulario, filas con clave.*

Se escribe un producto y se añade con «Añadir». Los repetidos suben la cantidad, sin distinguir mayúsculas. Cada fila tiene un botón «Quitar». Un texto vacío no se añade.

```text
test "añade, suma y quita" {
    init()
    test_type("Producto", "Pan")
    test_click("Añadir")
    assert(test_value("Producto") == "", "el campo queda vacío")
    test_type("Producto", "pan")
    test_click("Añadir")
    assert(test_count("li") == 1 and test_text("li span") == "Pan × 2", "suma la cantidad")
    test_click("Añadir")
    assert(test_count("li") == 1, "no añade vacíos")
    test_click("Quitar")
    assert(test_count("li") == 0, "la quita")
}
```

<details>
<summary>Solución</summary>

```rust
module compra

import "std/app"
import "std/list"
import "std/test"
import "std/text"

struct Producto { nombre: str, cantidad: int }

struct Modelo { borrador: str, productos: [Producto] }

enum Msg { Escribir(str), Agregar, Quitar(str) }

fn mismo(a: str, b: str) -> bool {
    str_lower(a) == str_lower(b)
}

fn agregar(productos: [Producto], nombre: str) -> [Producto] {
    if nombre == "" {
        productos
    } else if list_any(productos, |p: Producto| mismo(p.nombre, nombre)) {
        list_map(productos, |p: Producto| if mismo(p.nombre, nombre) { Producto { ..p, cantidad: p.cantidad + 1 } } else { p })
    } else {
        list_add(productos, Producto { nombre: nombre, cantidad: 1 })
    }
}

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Escribir(texto) => Modelo { ..m, borrador: texto },
        Msg::Agregar => Modelo { borrador: "", productos: agregar(m.productos, str_trim(m.borrador)) },
        Msg::Quitar(nombre) => Modelo { ..m, productos: list_filter(m.productos, |p: Producto| p.nombre != nombre) },
    }
}

fn fila(p: Producto, send: fn(Msg)) -> VNode {
    ui_keyed(p.nombre, ui_el("li", "", [
        ui_leaf("span", "", "${p.nombre} × ${p.cantidad}"),
        ui_btn("", "Quitar", || send(Msg::Quitar(p.nombre))),
    ]))
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        ui_form("", || send(Msg::Agregar), [
            ui_input("", "Producto", m.borrador, |s: str| send(Msg::Escribir(s)), |_tecla: str| {}),
            ui_btn("", "Añadir", || {}),
        ]),
        ui_el("ul", "", list_map(m.productos, |p: Producto| fila(p, send))),
    ])
}

export fn init() {
    app_run("#app", Modelo { borrador: "", productos: [] }, update, view)
}

test "añade, suma y quita" {
    init()
    test_type("Producto", "Pan")
    test_click("Añadir")
    assert(test_value("Producto") == "", "el campo queda vacío")
    test_type("Producto", "pan")
    test_click("Añadir")
    assert(test_count("li") == 1 and test_text("li span") == "Pan × 2", "suma la cantidad")
    test_click("Añadir")
    assert(test_count("li") == 1, "no añade vacíos")
    test_click("Quitar")
    assert(test_count("li") == 0, "la quita")
}
```

- El botón «Añadir» no hace nada por sí mismo: envía el formulario, igual que la tecla Intro.
- El nombre sirve de clave porque no hay dos iguales. Si pudiera repetirse, haría falta un `id`.

</details>

## 9. Pedir datos al servidor

*Practica: efectos, `enum` para una carga, respuestas simuladas.*

Al abrir la página se piden los clientes a `/api/clientes`. Mientras tanto dice «Cargando...». Si llega bien, muestra cada nombre en un `li`. Si falla, muestra «No se pudo cargar» y un botón «Reintentar». El servidor responde `{"clientes":[{"nombre":"Ana"}]}`.

```text
test "falla y se reintenta" {
    test_http("GET", "/api/clientes", 500, "")
    test_http("GET", "/api/clientes", 200, "{\"clientes\":[{\"nombre\":\"Ana\"},{\"nombre\":\"Luis\"}]}")
    init()
    assert(test_text("p") == "Cargando...", "mientras espera")
    test_wait(0)
    assert(test_text("p") == "No se pudo cargar", "el fallo")
    test_click("Reintentar")
    test_wait(0)
    assert(test_count("li") == 2 and test_text("li") == "Ana", "los clientes")
}
```

<details>
<summary>Solución</summary>

```rust
module clientes

import "std/app"
import "std/http"
import "std/json"
import "std/list"
import "std/test"

json struct Cliente { nombre: str }

json struct Respuesta { clientes: [Cliente] }

enum Carga { Cargando, Fallo, Lista([Cliente]) }

enum Msg { Pedir, Llego(str), NoLlego }

fn leer(cuerpo: str) -> Carga {
    match json_parse(cuerpo) {
        Ok(j) => match respuesta_from_json(j) {
            Ok(r) => Carga::Lista(r.clientes),
            Err(_) => Carga::Fallo,
        },
        Err(_) => Carga::Fallo,
    }
}

fn update(_antes: Carga, msg: Msg) -> Carga {
    match msg {
        Msg::Pedir => Carga::Cargando,
        Msg::Llego(cuerpo) => leer(cuerpo),
        Msg::NoLlego => Carga::Fallo,
    }
}

fn effect(_c: Carga, msg: Msg, send: fn(Msg)) {
    match msg {
        Msg::Pedir => http_get(
            "/api/clientes",
            |cuerpo: str| send(Msg::Llego(cuerpo)),
            |_codigo: int| send(Msg::NoLlego),
        ),
        _ => {},
    }
}

fn view(c: Carga, send: fn(Msg)) -> VNode {
    match c {
        Carga::Cargando => ui_leaf("p", "", "Cargando..."),
        Carga::Fallo => ui_el("div", "", [
            ui_leaf("p", "", "No se pudo cargar"),
            ui_btn("", "Reintentar", || send(Msg::Pedir)),
        ]),
        Carga::Lista(clientes) => ui_el("ul", "", list_map(clientes, |x: Cliente| ui_leaf("li", "", x.nombre))),
    }
}

export fn init() {
    let send = app_run_fx("#app", Carga::Cargando, update, view, effect)
    send(Msg::Pedir)
}

test "falla y se reintenta" {
    test_http("GET", "/api/clientes", 500, "")
    test_http("GET", "/api/clientes", 200, "{\"clientes\":[{\"nombre\":\"Ana\"},{\"nombre\":\"Luis\"}]}")
    init()
    assert(test_text("p") == "Cargando...", "mientras espera")
    test_wait(0)
    assert(test_text("p") == "No se pudo cargar", "el fallo")
    test_click("Reintentar")
    test_wait(0)
    assert(test_count("li") == 2 and test_text("li") == "Ana", "los clientes")
}
```

El recorrido es siempre el mismo: `Pedir` cambia el modelo a `Cargando`, `effect` hace la petición y la respuesta vuelve como otro mensaje. `update` nunca espera a nada.

`json struct` crea `respuesta_from_json`, que comprueba que el JSON tiene la forma esperada. Con un servidor de verdad te conviene [`std/api`](07-aplicaciones-de-gestion.md#stdapi), que además reintenta, cancela y distingue los errores.

</details>

## Y ahora

- Añade a la lista de la compra el guardado en el navegador, como en el [paso 5 del tutorial](02-tutorial-lista-de-tareas.md#paso-5-guardar-en-el-navegador).
- Divide el ejercicio 9 en dos archivos: los datos y `leer` en uno, la aplicación en otro.
- Sigue con la [app de gastos](09-tutorial-gastos.md), que usa formularios, tablas y rutas.
