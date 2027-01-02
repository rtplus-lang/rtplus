# 21. Empezar desde cero

> **En pocas palabras.** Instalas lo necesario, creas una página con botones y la cambias cuatro veces. No se da nada por sabido.

Este capítulo es para quien nunca ha programado, o ha creado cosas pidiéndoselas a una IA y quiere entender lo que tiene delante. Al terminar tendrás una página hecha por ti, con botones que funcionan, y sabrás cambiarla.

Si ya programas, pasa a [Aprender RT+](12-aprender-rtplus.md).

## Qué es programar en RT+

Un **programa** es un texto con instrucciones. Lo escribes en un archivo, como quien escribe una carta, y el ordenador lo sigue.

**RT+** es el idioma de ese texto. Sirve para hacer páginas web que responden: una lista de tareas, una calculadora, un formulario de pedidos.

El navegador no entiende RT+ directamente. Por eso hay un traductor, el **compilador**, que se llama `rtplus`. Hace dos cosas:

1. Lee tu texto y te dice si algo no cuadra, con la línea exacta.
2. Lo convierte en archivos que el navegador sí entiende.

Tú escribes y el compilador traduce. Los archivos traducidos no se tocan.

## Lo que vas a usar

| Herramienta | Qué es | Cuál usar |
|---|---|---|
| **Editor** | Donde escribes el programa. Word no sirve, porque añade formato | [VS Code](https://code.visualstudio.com), que es gratis |
| **Terminal** | Una ventana donde das órdenes escribiendo en lugar de pulsar botones | Ya la tienes instalada |
| **Navegador** | Donde ves tu página | Chrome, Edge, Firefox o Safari, actualizado |
| **`rtplus`** | El traductor de RT+ | Lo instalas más abajo |

## La terminal, sin miedo

**Cómo abrirla**

| Sistema | Qué hacer |
|---|---|
| Windows | Pulsa la tecla Windows, escribe `powershell` y pulsa Enter |
| macOS | Pulsa Cmd + espacio, escribe `terminal` y pulsa Enter |
| Linux | Busca «Terminal» en tus aplicaciones. En muchos sistemas, Ctrl + Alt + T |

Escribes una orden, pulsas Enter y lees la respuesta. Con estas cuatro cosas te basta:

| Escribe | Qué hace |
|---|---|
| `cd mi_app` | Entra en la carpeta `mi_app` |
| `cd ..` | Vuelve a la carpeta de fuera |
| `ls` | Muestra lo que hay en la carpeta donde estás |
| Ctrl + C | Detiene lo que esté funcionando |

La terminal siempre está **dentro de una carpeta**. Casi todos los «no se encuentra el archivo» se deben a que estás en otra. Si dudas, escribe `ls` y mira si ves tus archivos.

> En este manual, los recuadros con una sola orden son para la terminal. Cópiala, pégala y pulsa Enter. De una en una.

## Instalar lo necesario

Se hace una sola vez. Son tres pasos, y cada uno termina con una comprobación. No pases al siguiente si la comprobación falla.

### Paso 1. Rust

`rtplus` está escrito en otro lenguaje, Rust, y hace falta para instalarlo. No tienes que aprenderlo.

Abre [rustup.rs](https://rustup.rs) y sigue las instrucciones para tu sistema. Si pregunta algo, acepta la opción normal. En Windows también te pedirá las herramientas de C++ de Microsoft: acepta. **Cierra la terminal, ábrela de nuevo** y comprueba:

```bash
cargo --version
```

Debe salir `cargo` y un número, 1.97 o mayor.

### Paso 2. Node.js

Sirve para ejecutar las pruebas de tus programas. Descarga la versión LTS de [nodejs.org](https://nodejs.org) e instálala como cualquier otra aplicación. Abre otra terminal y comprueba:

```bash
node --version
```

Debe salir `v22` o mayor.

### Paso 3. RT+

Necesitas la carpeta de RT+, que te da quien te invita al proyecto. Entra en ella con `cd` y escribe esta orden. El punto del final también se escribe:

```bash
cargo install --path .
```

Tarda unos minutos y muestra muchas líneas. Es normal. Comprueba:

```bash
rtplus --version
```

Si sale `rtplus 0.2.0`, ya está.

> **¿Dice «command not found» o «no se reconoce»?** Cierra la terminal, ábrela y prueba otra vez. Es la causa más frecuente.

## Tu primera página

Colócate en la carpeta donde guardas tus cosas y crea un proyecto:

```bash
rtplus new mi_app
```

Entra en él:

```bash
cd mi_app
```

Y ponlo en marcha:

```bash
rtplus dev
```

Abre en el navegador <http://127.0.0.1:8080>. Esa dirección es tu propio ordenador: nadie más puede verla.

![La página que crea rtplus new, después de pulsar Sumar dos veces](img/cero-1.png)

Pulsa los botones. **Ya tienes un programa funcionando.**

Deja esa terminal abierta mientras trabajas. Cada vez que guardes un cambio, la página se actualiza sola. Para parar, Ctrl + C.

## Qué hay en la carpeta

En VS Code, usa Archivo > Abrir carpeta y elige `mi_app`.

| Archivo | Qué es | ¿Lo tocas? |
|---|---|---|
| `src/main.rt` | Tu programa | Sí, casi siempre este |
| `index.html` | La página vacía donde aparece tu programa | Pocas veces |
| `rt.toml` | Los ajustes del proyecto | Pocas veces |
| `public` | Lo que se publica tal cual: el icono, las imágenes y los estilos. `robots.txt` y `llms.txt` describen tu página a los buscadores y a las IA | A veces |
| `dist` y `logs` | Lo que genera el traductor. `logs` aparece al publicar | Nunca |

## Leer el programa

Abre `src/main.rt`. No intentes entenderlo todo: busca estas cuatro partes. **Todas las aplicaciones de RT+ las tienen**, también las grandes. Las líneas que empiezan por `//` son notas para ti: el programa no las lee.

**1. Qué puede pasar.** La lista de cosas que alguien puede hacer en la página. Cada una se llama **mensaje**.

```text
enum Msg {
    Sumar,
    Reiniciar,
}
```

**2. Qué cambia cuando pasa.** `cuenta` es el número que hay ahora. Si llega `Sumar`, el nuevo es `cuenta + 1`. Si llega `Reiniciar`, es `0`.

```text
fn update(cuenta: int, msg: Msg) -> int {
    match msg {
        Msg::Sumar => cuenta + 1,
        Msg::Reiniciar => 0,
    }
}
```

**3. Cómo se ve.** Un título, un párrafo y dos botones. Cada botón dice qué mensaje envía.

```text
fn view(cuenta: int, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        ui_leaf("h1", "rt-title", "Mi app"),
        ui_leaf("p", "cuenta", "Cuenta: ${cuenta}"),
        kit_button(Kind::Primary, "Sumar", || send(Msg::Sumar)),
        kit_button(Kind::Plain, "Reiniciar", || send(Msg::Reiniciar)),
    ])
}
```

`kit_button` es un botón ya decorado. `Kind::Primary` lo pinta de color, para la acción principal, y `Kind::Plain` lo deja en blanco.

**4. Con qué empieza.** Aquí, con un `0`. Antes, `kit_start` pone los colores y el tipo de letra.

```text
export fn init() {
    kit_start()
    app_run("#app", 0, update, view)
}
```

Es una rueda que no para de girar:

```text
pulsas un botón  →  llega un mensaje  →  update calcula el dato nuevo  →  view dibuja la página
```

Lo que queda al final, `test`, es una **prueba**: el programa se pulsa a sí mismo y comprueba que el resultado es el esperado.

### Los signos raros

| Signo | Cómo leerlo |
|---|---|
| `fn` | «Esto es una función»: un trozo de programa con nombre |
| `{ }` | Donde empieza y termina algo |
| `( )` | Los datos que se le dan a una función |
| `[ ]` | Una lista de cosas, separadas por comas |
| `"..."` | Un texto, tal cual |
| `${cuenta}` | Dentro de un texto: «pon aquí el valor de `cuenta`» |
| `=>` | «Entonces» |
| `\|\| send(...)` | «Cuando ocurra, envía...». Las dos barras indican que se guarda para después |
| `int` | Un número entero, sin decimales |

## Cambio 1. Un texto

En `src/main.rt`, cambia `"Mi app"` por `"Mi contador"` y guarda con Ctrl + S (Cmd + S en macOS). Mira el navegador: el título ha cambiado.

## Cambio 2. Romperlo a propósito

Equivocarse es parte del trabajo, así que mejor practicarlo. Borra la comilla que hay después de `Mi contador` y guarda. La página no cambia, y en la terminal sale algo así:

```text
src/main.rt:26:35: error: literal de cadena sin cerrar antes del fin de línea
 26 |         ui_leaf("h1", "rt-title", "Mi contador),
    |                                   ^~~~~~~~~~~~~~
```

Un error no es una bronca: es una dirección.

- `src/main.rt` es el archivo, `26` es la línea y `35`, la posición.
- «Literal de cadena sin cerrar» quiere decir que falta la comilla final.
- Las marcas `^~~~` señalan el sitio.

Debajo aparecen más errores. **Mira solo el primero.** Los demás suelen ser consecuencia suya. Pon la comilla, guarda, y desaparecen todos.

## Cambio 3. Un botón nuevo

Vas a añadir un botón que suma 10. Toca tres de las cuatro partes.

**Qué puede pasar.** Añade `SumarDiez` a la lista:

```text
enum Msg {
    Sumar,
    Reiniciar,
    SumarDiez,
}
```

Guarda ahora, sin seguir. El compilador te dice qué falta:

```text
src/main.rt:18:5: error: 'match' sobre 'Msg' no es exhaustivo: falta 'Msg::SumarDiez'; añade ese caso o un brazo '_ => ...'
```

Traducido: «has dicho que puede pasar `SumarDiez`, pero no qué hacer cuando pase». RT+ no te deja olvidarlo.

**Qué cambia.** Añade la línea que falta en `update`, debajo de `Msg::Reiniciar`:

```text
        Msg::SumarDiez => cuenta + 10,
```

**Cómo se ve.** Añade el botón en `view`, debajo del botón «Sumar»:

```text
        kit_button(Kind::Plain, "Sumar 10", || send(Msg::SumarDiez)),
```

Guarda y pruébalo. **Este es el método para añadir cualquier cosa**: el mensaje, lo que cambia y cómo se ve.

## Cambio 4. El aspecto

Los botones ya vienen decorados. Para lo demás, los colores y tamaños no van en el programa, sino en un archivo **CSS**. Crea `estilos.css` dentro de la carpeta `public`:

```css
main {
  max-width: 30rem;
  margin: 3rem auto;
  text-align: center;
}

.cuenta {
  font-size: 2rem;
}

button {
  margin: 0.3rem;
}
```

Y dile a la página que lo use. En `index.html`, añade esta línea debajo de `<title>`:

```html
<link rel="stylesheet" href="/estilos.css" />
```

![El contador con el botón nuevo y su aspecto](img/cero-2.png)

`.cuenta`, con un punto, se refiere al segundo dato de `ui_leaf("p", "cuenta", ...)`: es el nombre que le das a un elemento para poder decorarlo. Más en [CSS y RT+](11-css-y-rtplus.md).

## Comprobar que todo sigue bien

Abre **otra** terminal, entra en `mi_app` y escribe:

```bash
rtplus test
```

```text
Tests en ./src/main.rt:
  PASS sumar y reiniciar
Resumen: 1 pasaron, 0 fallaron
```

`PASS` es que va bien. `FAIL`, que algo dejó de hacer lo que hacía. Ejecútalo después de cada cambio importante, sobre todo si el cambio lo escribió una IA.

Este es el programa completo, con una prueba para el botón nuevo. Si te has perdido, cópialo entero en `src/main.rt`:

```rust
module contador

import "std/app"
import "std/kit"
import "std/test"

enum Msg {
    Sumar,
    Reiniciar,
    SumarDiez,
}

fn update(cuenta: int, msg: Msg) -> int {
    match msg {
        Msg::Sumar => cuenta + 1,
        Msg::Reiniciar => 0,
        Msg::SumarDiez => cuenta + 10,
    }
}

fn view(cuenta: int, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        ui_leaf("h1", "rt-title", "Mi contador"),
        ui_leaf("p", "cuenta", "Cuenta: ${cuenta}"),
        kit_button(Kind::Primary, "Sumar", || send(Msg::Sumar)),
        kit_button(Kind::Plain, "Sumar 10", || send(Msg::SumarDiez)),
        kit_button(Kind::Plain, "Reiniciar", || send(Msg::Reiniciar)),
    ])
}

export fn init() {
    kit_start()
    app_run("#app", 0, update, view)
}

test "sumar y reiniciar" {
    init()
    test_click("Sumar")
    test_click("Sumar")
    assert(test_text(".cuenta") == "Cuenta: 2", "dos clics")
    test_click("Reiniciar")
    assert(test_text(".cuenta") == "Cuenta: 0", "vuelve a cero")
}

test "sumar diez" {
    init()
    test_click("Sumar 10")
    test_click("Sumar")
    assert(test_text(".cuenta") == "Cuenta: 11", "diez más uno")
}
```

## Las seis piezas de cualquier programa

Todo lo demás, en este manual y en casi cualquier lenguaje, se construye con seis piezas:

| Pieza | Qué es | En RT+ |
|---|---|---|
| **Valor** | Un dato: un número, un texto, un sí o no | `100`, `"Taza"`, `true` |
| **Nombre** | Una etiqueta para un valor, para usarlo después | `let precio = 100` |
| **Función** | Una receta: le das datos y te devuelve un resultado | `fn con_descuento(precio: int) -> int` |
| **Decisión** | Hacer una cosa u otra | `if` y `else` |
| **Ficha** | Varios datos que van juntos, como nombre y precio | `struct` |
| **Lista** | Muchas cosas del mismo tipo | `[ ]` |

Aquí están las seis juntas. Guárdalo como `piezas.rt` y ejecuta `rtplus test piezas.rt`:

```rust
module piezas

import "std/list"

// Una ficha: los datos de un producto.
struct Producto {
    nombre: str,
    precio: int,
    disponible: bool,
}

// Una función: recibe un precio y devuelve otro, con un 10 % menos.
fn con_descuento(precio: int) -> int {
    precio - precio * 10 / 100
}

// Una decisión: el texto depende de si queda alguno.
fn etiqueta(p: Producto) -> str {
    if p.disponible {
        "${p.nombre}: ${con_descuento(p.precio)}"
    } else {
        "${p.nombre}: agotado"
    }
}

test "las seis piezas juntas" {
    // Una lista con dos fichas, guardada con un nombre.
    let productos = [
        Producto { nombre: "Taza", precio: 100, disponible: true },
        Producto { nombre: "Plato", precio: 80, disponible: false },
    ]
    // La misma función para cada producto de la lista.
    let etiquetas = list_map(productos, etiqueta)
    assert(etiquetas[0] == "Taza: 90", "100 menos el 10 %")
    assert(etiquetas[1] == "Plato: agotado", "no se puede comprar")
}
```

Las notas con `//` se llaman **comentarios**. Las posiciones de una lista se cuentan desde cero, así que `etiquetas[0]` es la primera.

Prueba a cambiar `90` por `95` y ejecútalo otra vez. Ver fallar una prueba es la mejor forma de entender para qué sirve.

## Si algo no va

| Qué ves | Qué hacer |
|---|---|
| «command not found» o «no se reconoce» | Cierra la terminal, ábrela y repite la orden. Si sigue, repite el paso de instalación de esa herramienta |
| «Address already in use», o que el puerto está en uso | Ya tienes `rtplus dev` abierto en otra terminal. Usa esa, o escribe `rtplus dev --port 8081` y abre <http://127.0.0.1:8081> |
| La página sale en blanco | Mira la terminal de `rtplus dev`: seguramente hay un error |
| Guardo y no cambia nada | Lo mismo: con un error, el navegador sigue con la última versión buena. Comprueba también que has guardado |
| La página no abre | `rtplus dev` no está funcionando, o cerraste su terminal |
| Abro `index.html` con doble clic y no se ve nada | Es normal. Ábrela siempre con la dirección que da `rtplus dev` |

## Y ahora

- Si vas a pedirle código a una IA: [Programar con ayuda de una IA](22-programar-con-ia.md).
- Para hacer algo útil paso a paso: [una lista de tareas](02-tutorial-lista-de-tareas.md).
- Para conocer el lenguaje con calma: [El lenguaje](08-el-lenguaje.md).
- ¿Una palabra que no conoces? Está en el [glosario](16-glosario.md).
