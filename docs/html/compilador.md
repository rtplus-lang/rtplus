# Cómo se hace en el compilador

```text
estandar.rs (tabla) ─┬─► funciones.rs   código RT+ de std/tag y std/html ─► loader
                     ├─► comprobar.rs   AST, antes de sema ─► errores y avisos
                     ├─► fundir.rs      AST con tipos, antes de opt ─► un solo VNode
                     ├─► arbol.rs       la página dibujada, en test y prerender
                     └─► lsp.rs, guide.rs, docs/html/*.md
```

Todo vive en `src/html/`. Sin dependencias nuevas.

## La tabla

`estandar.rs` lo escribe [`generar.py`](generar.py). `mod.rs` define sus tipos y las búsquedas.

```rust
pub struct Elemento {
    pub nombre: &'static str,
    pub categorias: u16,
    /// Atributo que lo vuelve interactivo, `!hidden` en `input`, o vacío.
    pub interactivo_si: &'static str,
    pub vacio: bool,
    pub contenido: Contenido,
    /// Si no está vacío, solo puede ir dentro de estos.
    pub padres: &'static [&'static str],
    /// Tiene que estar dentro de este, a cualquier profundidad.
    pub ancestro: &'static str,
    pub prohibe: u16,
    pub prohibe_etiquetas: &'static [&'static str],
    pub orden: Orden,
    /// De cada grupo hace falta al menos uno.
    pub exige: &'static [&'static [&'static str]],
    pub conviene: &'static [&'static [&'static str]],
    pub atributos: &'static [Atributo],
}

pub struct Contenido { pub categorias: u16, pub etiquetas: &'static [&'static str], pub texto: bool, pub transparente: bool }
pub struct Atributo { pub nombre: &'static str, pub tipo: Tipo, pub solo_con: &'static [&'static str], pub tipos_input: &'static [&'static str] }
pub enum Orden { Libre, Primero(&'static str, bool), Extremo(&'static str), Pasos(&'static [(&'static [&'static str], u8, u8)]) }
pub enum Tipo {
    Texto, Url(bool), Id, Ids, Idioma, Destino, TextoEntero, TextoDecimal,
    Bool, VerdaderoFalso, SiNo, Encendido, Entero(i32, i32), Decimal,
    Uno(&'static [&'static str]), Varios(&'static [&'static str]), UnoOPropio(&'static [&'static str]),
}
```

- `Url(true)` no puede estar vacía. `Orden::Primero(etiqueta, obligatoria)`. En `Orden::Pasos`, un máximo de 0 es «los que sean» y `"*"` es cualquier otra cosa.
- `template` se admite en cualquier paso de `Orden`.
- `interactivo` en `categorias` solo cuenta si se cumple `interactivo_si`.
- `source` acepta `src` o `srcset` porque depende de su padre: con `picture` hace falta `srcset`; con `audio` y `video`, `src`. Lo distingue `comprobar.rs`.

## Las funciones

`funciones.rs` escribe el código RT+ de los dos módulos a partir de la tabla.

```rust
pub fn a() -> VNode { ui_el("a", "", []) }

pub fn href(n: VNode, v: str) -> VNode { poner(n, "href", v) }
pub fn disabled(n: VNode, v: bool) -> VNode { poner_si(n, "disabled", v) }
pub fn colspan(n: VNode, v: int) -> VNode { poner(n, "colspan", "${v}") }
```

- **Solo se generan las que el programa nombra.** El cargador ya tiene los tokens: basta con los nombres que van detrás de un punto. Así, 400 funciones no cuestan tiempo a quien usa 20.
- `value` en `input`, `textarea` y `select` va al campo `value` del `VNode`, no a un atributo. Se decide por `n.tag`.
- `class` va a `cls`; `key`, a `key`; los eventos, a los mismos campos que usa `std/ui`.
- `text` de un valor se llama por dentro `text_node`. `comprobar.rs` cambia el nombre antes de `sema`.
- Los dos módulos **no están en `STD_MODULES`**. Con ellos ahí, un `i` sin declarar daría «está en `std/tag`». La ayuda y el editor los leen de la tabla.
- El alias obligatorio lo comprueba el cargador, con arreglo automático.

En el analizador, detrás de `.` y de `fn` se admite una palabra reservada como nombre. La gramática de `editors/tree-sitter-rtplus` no cambia: en esos sitios solo espera un nombre.

## La comprobación

`comprobar.rs` recorre el AST al empezar `sema::check`, que es el paso común de `check`, `build`, `test` y el editor. Resuelve los alias con `Program.module_aliases`; un nombre local tapa al alias.

Calcula la **forma** de cada expresión:

```rust
enum Forma {
    Elemento(Rc<Nodo>),
    Texto,
    /// Las ramas de un `if` o un `match`.
    Una(Vec<Forma>),
    /// `true` si se conocen todos, en orden.
    Lista(Vec<Forma>, bool),
    Desconocida,
}
```

- `tag.x()` crea un `Nodo`; cada `html.y(n, …)` da otro con lo nuevo, y ahí se comprueban E1 a E5, E10, E11, E13, E14, A5 y A7 a A9.
- `html.children(n, …)` comprueba E6 a E9, E12, A1 a A4 y A6 en sus hijos.
- La forma de una función del programa se calcula una vez, con sus parámetros como `Desconocida`, y se guarda. Una función que se llama a sí misma da `Desconocida`.
- Cada problema sale una vez, en el sitio donde está escrito: la función del atributo, o el hijo.
- Con `Orden` y listas que no se conocen enteras solo se comprueba lo seguro: dos `caption` escritos son un error aunque haya más hijos.

No recorre los módulos de `std`, y no hace nada si el programa no importa `std/tag` ni `std/html`.

## La fusión

Cada función devuelve un `VNode` nuevo. Una cadena de seis copiaría seis veces un dato de doce campos.

`fundir.rs` trabaja sobre el árbol con tipos, entre `sema` y `opt`. Una cadena que empieza en `tag.x()` y sigue con funciones conocidas pasa a ser una sola llamada, con todo ya preparado:

```rust
tag.a() |> html.class(_, c) |> html.href(_, url) |> html.text(_, t)
// queda como
hoja_attrs("a", c, t, [Attr { name: "href", val: url }])
```

- Usa el constructor de `std/ui` con menos parámetros vacíos (`ui_text`, `ui_leaf`, `ui_el`, `ui_el_attrs`), o uno de los tres de `funciones.rs` (`hoja_attrs`, `control`, `con_mandos`). Escribir los doce campos en cada sitio pesaba un 20 % más.
- Los valores se calculan en el orden escrito, también los que otro sustituye. Si hay efectos, se guardan antes en variables, junto con los que leen una variable que podría cambiar.
- Un `bool` escrito en el código decide al compilar. Uno que no lo está se resuelve al construir la lista de atributos.
- Una cadena que empieza en otra cosa, como un parámetro, no se funde: llama a las funciones.
- Trabaja con tipos, después de `sema`, para que los errores hablen de `html.href` y no de lo generado.

Los módulos se reconocen por sus funciones internas `std_tag_crear` y `std_html_poner`: un programa puede tener las suyas llamadas `crear` o `href`.

## Al ejecutar

`prerender` y `test` simulan la página con Node. Al acabar, escriben el árbol dibujado y `arbol.rs` lo pasa a la misma `Forma` que usa `comprobar.rs`: las reglas están en un solo sitio. No entra en lo que se publica.

## Pruebas

- Una prueba de unidad por fila de [comprobaciones.md](comprobaciones.md), con un caso que falla y otro parecido que no.
- La tabla: cada elemento y cada atributo genera una función que compila.
- Una página con un elemento de cada, en los dos `--target`.
- Tamaño: una cadena no pesa más que lo mismo escrito con `std/ui`.
- Los programas de `examples/` compilan sin avisos nuevos.
