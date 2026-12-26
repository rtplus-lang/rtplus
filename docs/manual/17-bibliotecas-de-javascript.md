# 17. Usar bibliotecas de JavaScript

> **En pocas palabras.** En internet hay mapas, gráficos y otras piezas ya hechas en JavaScript. Aquí se explica cómo usarlas desde RT+. Necesitarás escribir un poco de JavaScript, o pedírselo a una IA.

Cuando RT+ no tiene algo, como un mapa, un gráfico o un editor de texto, puedes usar una biblioteca de JavaScript. Hacen falta tres cosas: declarar las funciones en tu programa, escribirlas en un archivo `.js` y decir en `rt.toml` cuál es ese archivo.

El ejemplo completo está en [`examples/grafico`](../../examples/grafico/). Ábrelo con `rtplus dev examples/grafico/grafico.rt`.

## Un ejemplo corto

El programa declara lo que necesita con `import`, el nombre del módulo y los tipos:

```rust
module saludos

import avisos.mostrar(texto: str)
import avisos.preguntar(texto: str, al_responder: fn(bool))

export fn init() {
    preguntar("¿Continuar?", |si| mostrar(if si { "Seguimos" } else { "Hasta luego" }))
}
```

`js/avisos.js` tiene una función con `export` por cada una:

```js
export function mostrar(texto) {
  alert(texto);
}

export function preguntar(texto, alResponder) {
  alResponder(confirm(texto));
}
```

Y `rt.toml` une el nombre con el archivo:

```toml
[js]
avisos = "js/avisos.js"
```

No cambies nada en `index.html`: el arranque `.start.js` carga también esos archivos. Si `rtplus dev` ya estaba en marcha, reinícialo después de cambiar `rt.toml`.

- Al publicar, `build` copia ese archivo en `dist/js`, pero no los que él importa: [dónde ponerlos](05-comandos.md#qué-subir).
- La ruta cuenta desde la carpeta del proyecto. El archivo debe terminar en `.js` o `.mjs` y estar dentro de la carpeta de `index.html`, para que la página pueda pedirlo.
- El nombre del módulo puede ser cualquiera menos `rt`, que es el de RT+.

## Qué se puede pasar

| En RT+ | En JavaScript |
|---|---|
| `int`, `float` | `number` |
| `i64` | `bigint` |
| `bool` | `boolean` |
| `str` | `string` |
| `fn()`, `fn(int)`, `fn(bool)`, `fn(str)` | Una función. Solo como parámetro, y sin resultado |

- Lo demás se envía como texto JSON: usa [`json struct`](07-aplicaciones-de-gestion.md#json-desde-un-tipo) y `json_stringify` en RT+, y `JSON.parse` en JavaScript. Con otro tipo, el programa no compila.
- Lo que devuelve JavaScript se comprueba. Si dices `int` y llega `2.5` o `undefined`, se detiene con `rt+: avisos.contar debe devolver un int, no 2.5`.
- No puedes devolver una promesa. Recibe una función y llámala cuando termine, como hace `preguntar`.
- Puedes guardar en JavaScript las funciones que recibes. RT+ conserva su memoria mientras las tengas.

## Con std/app

`view` dibuja una caja vacía y la biblioteca la llena. Hazlo desde `effect`, que se ejecuta cuando la caja ya está en la página:

```rust
module ventas

import "std/app"
import "std/test"

import grafico.pintar(id: str, total: int, al_elegir: fn(str))
import grafico.quitar()

struct Modelo { total: int, elegida: str, visible: bool }

enum Msg { Empezar, Vender, Elegir(str), Ocultar }

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Empezar => m,
        Msg::Vender => Modelo { ..m, total: m.total + 10 },
        Msg::Elegir(nombre) => Modelo { ..m, elegida: nombre },
        Msg::Ocultar => Modelo { ..m, visible: false },
    }
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    let caja = if m.visible {
        ui_keyed("grafico", ui_el_attrs("div", "", [ui_attr("id", "ventas-grafico")], []))
    } else {
        ui_keyed("oculto", ui_leaf("p", "", "Oculto"))
    }
    ui_el("main", "", [
        caja,
        ui_leaf("output", "", m.elegida),
        ui_btn("", "Vender", || send(Msg::Vender)),
        ui_btn("", "Ocultar", || send(Msg::Ocultar)),
    ])
}

fn effect(m: Modelo, _msg: Msg, send: fn(Msg)) {
    if m.visible {
        pintar("ventas-grafico", m.total, |nombre| send(Msg::Elegir(nombre)))
    } else {
        quitar()
    }
}

export fn init() {
    let send = app_run_fx("#app", Modelo { total: 0, elegida: "", visible: true }, update, view, effect)
    send(Msg::Empezar)
}

test "la caja solo está si se muestra" {
    init()
    assert(test_count("#ventas-grafico") == 1, "al abrir")
    test_click("Ocultar")
    assert(test_count("#ventas-grafico") == 0, "oculta")
}
```

En JavaScript, crea el objeto la primera vez y después cambia solo sus datos. Compara la caja: si RT+ la quitó y la volvió a crear, el objeto anterior ya no sirve.

```js
import { Grafico } from "./biblioteca.js";

let grafico = null, caja = null;

export function pintar(id, total, alElegir) {
  const actual = document.getElementById(id);
  if (actual !== caja) {
    quitar();
    caja = actual;
    grafico = new Grafico(caja, { alElegir });
  }
  grafico.actualizar(total);
}

export function quitar() {
  grafico?.destruir();
  grafico = caja = null;
}
```

- **La caja va siempre vacía en `view`.** RT+ no toca lo que la biblioteca pone dentro. Si añades hijos, los dos cambiarían lo mismo.
- **Ponle `ui_keyed`**, con una clave propia. Sin ella, otro elemento podría reutilizar la caja con el gráfico dentro.
- **Envía un mensaje al empezar.** `effect` solo se ejecuta después de un mensaje, así que sin `Msg::Empezar` el gráfico no saldría hasta el primer clic.
- **Avisa al quitar la caja.** Muchas bibliotecas siguen gastando memoria o escuchando eventos si no llamas a su `destroy` o `remove`.
- **No llames a `alElegir` dentro de `pintar`.** Envía un mensaje, que vuelve a llamar a `effect`, que vuelve a llamar a `pintar`. Hazlo solo cuando la persona haga algo.

## De dónde sacar la biblioteca

Lo más sencillo es copiar en tu proyecto el archivo que publica la biblioteca, en `js/vendor`, y guardarlo en Git. Desde `js/avisos.js` se importa como `./vendor/...`, y `build` lo copia a `dist`. Si lo cargas con una etiqueta `<script>`, guárdalo en `public/js/vendor`. Así sabes qué versión usas y no dependes de otro sitio.

Hay dos formatos:

- **Módulo de JavaScript** (`.esm.js`, `.mjs`): `import { Grafico } from "./vendor/biblioteca.esm.js"`. Si dentro importa otros paquetes por su nombre, como `from "otra-cosa"`, el navegador no los encuentra: usa el otro formato o únelos antes con un empaquetador, como esbuild.
- **Archivo para `<script>`** (`.umd.js`, `.min.js`): `import "./vendor/biblioteca.umd.js"` y después `globalThis.Biblioteca`. Funciona con las que guardan su nombre en `globalThis` o `window`.

### Incluirla en index.html

También puedes poner la biblioteca en `index.html`, con una etiqueta `<script>` **antes** de la de `.start.js`. Usa su archivo para `<script>`:

```html
<script src="/js/vendor/chart.umd.js"></script>
<script type="module" src="/dist/app.start.js"></script>
```

La etiqueta solo carga la biblioteca. Tu programa la usa igual que antes: con `import`, la sección `[js]` y tu archivo, que ahora no necesita importarla.

```js
let grafico = null;

export function pintar(id, json) {
  grafico?.destroy();
  grafico = new Chart(document.getElementById(id), {
    type: "bar",
    data: JSON.parse(json),
  });
}
```

- No le pongas `async`: podría cargarse después que tu programa.
- Chart.js dibuja en un `<canvas>`: en `view`, crea la caja con `ui_el_attrs("canvas", ...)`.
- Si la etiqueta apunta a una CDN, como `https://cdn.jsdelivr.net/npm/chart.js@4.4.9/dist/chart.umd.js`, escribe siempre la versión. Con `csp = "strict"` el navegador la bloquea hasta que permitas ese sitio con `csp_add`.

El CSS de la biblioteca se enlaza en `index.html`, como [cualquier otro](11-css-y-rtplus.md#librerías-de-css).

### Con la política de seguridad

Con `csp = "strict"`, la página solo carga archivos de tu sitio. Según la biblioteca, tendrás que permitir algo más en [`[security]`](11-css-y-rtplus.md#política-de-seguridad-csp):

| La biblioteca | Qué hacer |
|---|---|
| Pide imágenes a otro sitio, como las de un mapa | `csp_add = "img-src https://sitio"` |
| Pide datos a otro sitio | `csp_add = "connect-src https://sitio"` |
| Se carga desde otro sitio | `csp_add = "script-src https://sitio"`, y también `style-src` si su CSS viene de allí. Es mejor copiarla |
| Escribe HTML con `innerHTML`, como Leaflet | `allow = ["html"]` quita la protección que lo impide. Permite también `dom_set_html` en tu código: úsalo solo si confías en la biblioteca |
| Usa `eval`, o bloques `<style>` | Busca otra versión o biblioteca |

Escribe todo lo de `csp_add` en un solo texto, separado por `;`. La consola del navegador dice qué regla ha bloqueado cada cosa.

Con la política estricta, en Chrome: Chart.js 4.4.9 funciona sin permisos si está en tu proyecto, y Leaflet 1.9.4 necesita `allow = ["html"]`.

## Pruebas

En `rtplus test` no hay bibliotecas de JavaScript: sus funciones no hacen nada y devuelven `0`, `false` o `""`. Puedes probar lo que decide tu programa, como en el ejemplo de arriba. Para probar lo que haría la biblioteca, llama a `update` con el mensaje que enviaría: `update(m, Msg::Elegir("Norte"))`.

`rtplus prerender` tampoco las usa.

## Si algo falla

| Mensaje | Causa |
|---|---|
| `di cuál es su archivo en la sección [js]` | Falta el módulo en `rt.toml` |
| `el archivo '...' de [js] en rt.toml no existe` | La ruta no cuenta desde la carpeta del proyecto, o tiene un error |
| `falta 'export function pintar' en el archivo de JavaScript` | La función no está, se llama de otra forma o no lleva `export` |
| `Failed to fetch dynamically imported module` | El archivo no se publicó, está fuera de la carpeta de `index.html`, o no se encuentra algo que importa |

- Dentro de una tarea de [`std/task`](07-aplicaciones-de-gestion.md#stdtask) no se puede llamar a estas funciones.
- Si cargas la página con tu propio código, pasa los módulos a `loadRtModule` con la opción `js`: `loadRtModule("./dist/app.wasm", { js: { avisos } })`. Los nombres deben estar también en `[js]`. Con la opción anterior, `extraImports`, tus funciones reciben los textos como números y tienes que leerlos con `readStr`.

Volver al [índice](README.md)
