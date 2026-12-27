# CSS y RT+

> **En pocas palabras.** RT+ decide qué aparece en la página; CSS decide colores, tamaños y posición. Si solo quieres un aspecto cuidado sin escribir CSS, usa [un tema del kit](#temas).

RT+ dice **qué es** cada cosa y **en qué estado está**. CSS dice **cómo se ve**. Se tocan solo en tres puntos: nombres de clase, atributos de estado y variables.

## Quién se encarga de qué

| Asunto | RT+ | CSS |
|---|---|---|
| Estructura, textos y eventos | Sí | No |
| Estado: seleccionado, con error, vencido | Lo declara con un atributo | Lo pinta |
| Colores, espacios, letra y animaciones | No | Sí |
| Móvil e impresión | No | Sí, con `@media` |
| Tema claro u oscuro | Elige cuál, con `kit_theme` | Define los colores de cada uno |
| Un valor calculado, como un 73 % | Lo entrega con `ui_var` | Decide para qué se usa |

Prueba rápida: si cambiar el aspecto obliga a tocar un `.rt`, o cambiar la lógica obliga a tocar un `.css`, algo está en el lado equivocado.

## Un ejemplo completo

`gastos.rt` declara el estado y entrega el porcentaje. No menciona colores ni medidas:

```rust
module gastos

import "std/app"
import "std/kit"
import "std/test"

const LIMITE: int = 1000

fn ver_gasto(total: int) -> VNode {
    let estado = if total > LIMITE { "pasado" } else { "normal" }
    let avance = if total > LIMITE { 100 } else { total * 100 / LIMITE }
    ui_el("section", "rt-card", [
        ui_el_attrs("p", "gastos-total", [ui_attr("data-estado", estado)], [ui_leaf("span", "", "Total: ${total}")]),
        ui_var(ui_el("div", "gastos-barra", []), "--gastos-avance", "${avance}%"),
    ])
}

fn view(total: int, send: fn(int)) -> VNode {
    ui_el("main", "", [
        kit_title("Mis gastos"),
        ver_gasto(total),
        kit_button(Kind::Primary, "Añadir 400", || send(total + 400)),
    ])
}

export fn init() {
    kit_start()
    app_run("#app", 400, |_antes, total| total, view)
}

test "avisa al pasar el límite" {
    init()
    assert(test_attr(".gastos-barra", "--gastos-avance") == "40%", "avance")
    test_click("Añadir 400")
    test_click("Añadir 400")
    assert(test_attr(".gastos-total", "data-estado") == "pasado", "estado")
}
```

`gastos.css` decide cómo se ve. Enlázalo en `index.html` con `<link rel="stylesheet" href="/gastos.css" />`:

```css
.gastos-total { font-size: 1.25rem; }
.gastos-total[data-estado="pasado"] { color: var(--rt-bad); }
.gastos-barra { height: .5rem; width: var(--gastos-avance, 0%); background: var(--rt-accent); }
```

Si mañana la barra pasa a ser vertical, solo cambia el CSS.

## Cómo se llaman las cosas

| Cosa | Forma | Ejemplo |
|---|---|---|
| Clase del kit | `rt-` y el nombre | `rt-btn`, `rt-card` |
| Clase de tu app | nombre del archivo y la parte | `gastos-total`, `envios-tools` |
| Estado | `aria-*` si hay uno adecuado; si no, `data-*` | `aria-selected="true"`, `data-estado="pasado"` |
| Variable del kit | `--rt-` y el nombre | `--rt-accent` |
| Variable de tu app | `--`, el nombre del archivo y la parte | `--gastos-avance` |

- No empieces tus clases ni tus variables por `rt-`: son del kit.
- El prefijo evita que un archivo afecte a otro. RT+ no cambia los nombres, así que en el navegador y en `test_text(".gastos-total")` ves lo que escribiste.
- Pon el CSS de cada pantalla en un archivo con su nombre, al lado del `.rt`. En una app pequeña basta uno para todo, como [`envios.css`](../../examples/envios/envios.css).

### Clases sin CSS

Si el proyecto tiene `rt.toml` y algún `.css`, `rtplus` avisa de cada clase que no encuentra en ellos. Suele ser una errata:

```text
gastos.rt:12:30: aviso: la clase 'gastos-totla' no está en ningún .css del proyecto
nota: ¿querías decir 'gastos-total'?
```

- Es un aviso: el programa compila igual.
- Mira todos los `.css` de la carpeta del proyecto y los `<style>` de sus `.html`. No ve los de otro sitio.
- Solo comprueba las clases escritas entre comillas en la llamada, como `ui_el("div", "gastos-total", ...)`, también en las ramas de un `if` o un `match`. No ve las que formas uniendo textos o guardas en una variable.
- No avisa de las clases que buscan tus pruebas, como la de `test_text(".gastos-total")`.

Si una clase no necesita estilo, ponla en `rt.toml`. Un `*` al final vale por cualquier final, y `["*"]` quita todos los avisos:

```toml
[css]
ignore = ["mapa", "js-*"]
```

## Usar las clases del kit

Usa primero las funciones `kit_*`. Cuando necesites el aspecto en un elemento tuyo, estas clases son públicas:

| Clase | Qué da |
|---|---|
| `rt-btn`, con `rt-primary` o `rt-danger` | Aspecto de botón, por ejemplo en un `ui_link` |
| `rt-buttons` | Fila de botones |
| `rt-card` | Tarjeta |
| `rt-field`, `rt-field-label`, `rt-field-input`, `rt-field-error` | Partes de un campo hecho a mano |
| `rt-number` | Cifras alineadas a la derecha en una tabla. Va en `cls` de `TableColumn` |
| `rt-no-print` | No sale al imprimir |

Tu CSS normal gana a las reglas del kit y de los temas, que van en `@layer rt`. La excepción es la impresión: el kit oculta los botones, la navegación y `rt-no-print` con `!important`, y dentro de una capa eso gana incluso a tu `!important`.

## Temas

Un tema cambia el aspecto de todo el kit sin tocar los `.rt`. Hay cuatro hechos:

| Tema | Aspecto |
|---|---|
| `light` | El normal del kit |
| `dark` | Oscuro desde el principio |
| `corporate` | Sobrio y compacto, para pantallas con muchos datos |
| `bootstrap` | Imita a Bootstrap 5: colores, botones, tablas, pestañas y formularios |

Elige uno en `rt.toml` (`rtplus dev` recarga automáticamente al guardarlo):

```toml
[css]
theme = "bootstrap"
```

- `kit_start()` lo aplica junto con los estilos del kit. Sin `theme`, el programa no lleva ninguno. Con él, crece menos de 5 KB.
- Todos tienen colores claros y oscuros. `kit_theme("dark")`, `"light"` y `"auto"` funcionan igual que sin tema.
- Tu CSS sigue ganando al tema. Al imprimir se usan los colores claros del kit.
- `bootstrap` no contiene Bootstrap: sus clases, como `col-md-6`, no existen. Los enlaces son algo más oscuros que los suyos, y el borde de los campos y el foco se ven más, para que se lean bien.

[`examples/temas`](../../examples/temas/temas.rt) enseña todos los componentes en una página. Cambia el tema en su `rt.toml` para compararlos.

### Hacer tu tema

Si solo quieres otros colores, basta con dos reglas en tu CSS, una para claro y otra para oscuro. Usa `var(--rt-…)` en el resto en vez de colores sueltos:

```css
:root { --rt-accent: #7a1f5c; --rt-on-accent: #fff; }
:root[data-theme="dark"] { --rt-accent: #f0a6d6; --rt-on-accent: #2b0a20; }
```

Para cambiar más cosas, parte de un tema completo. `rtplus theme` muestra su CSS, y `light` trae todas las variables con su valor normal:

```bash
rtplus theme light > tema.css
```

Edita `tema.css` y enlázalo en `index.html`, sin `theme` en `rt.toml`:

```html
<link rel="stylesheet" href="/tema.css" />
```

| Variables | Qué cambian |
|---|---|
| `--rt-ink`, `--rt-soft` | Texto normal y secundario |
| `--rt-bg`, `--rt-panel` | Fondo de la página y de tarjetas, tablas y campos |
| `--rt-line`, `--rt-edge` | Líneas de separación y bordes de botones y campos |
| `--rt-accent`, `--rt-on-accent` | Color principal y el texto que va encima |
| `--rt-pick`, `--rt-focus` | Fila marcada y borde del foco |
| `--rt-bad`, `--rt-good`, `--rt-warn`, `--rt-info` | Texto de cada tono. Con `-bg` al final, su fondo |
| `--rt-font`, `--rt-font-size` | Letra y su tamaño |
| `--rt-radius`, `--rt-control-radius`, `--rt-dialog-radius` | Esquinas de tarjetas y tablas, de botones y campos, y de diálogos |
| `--rt-control-pad`, `--rt-input-pad`, `--rt-cell-pad`, `--rt-card-pad` | Espacio interior de botones, campos, celdas y tarjetas |

- Conserva las líneas `@layer` del archivo. Ponen el tema por encima del kit y por debajo de tu CSS, sin importar qué se carga antes.
- Si cambias un color en claro, cámbialo también en oscuro.
- Comprueba que el texto se lee: 4,5 de contraste con su fondo, y 3 en los bordes de los campos y el foco. Las herramientas del navegador lo miden al elegir un color.

## Valores calculados

`ui_var(nodo, "--nombre", valor)` devuelve el mismo elemento con esa variable puesta.

- El nombre debe empezar por `--`. Con otro, el programa se detiene.
- Cambia con la vista, como un atributo, y se quita si la vista deja de ponerla.
- En las pruebas se lee con `test_attr(".gastos-barra", "--gastos-avance")`.
- Un valor con `;` no es válido y el navegador lo descarta.

No uses `ui_attr("style", ...)`. Mete el aspecto en el `.rt`, borra las variables de `ui_var` al cambiar y no funciona con una política de seguridad estricta.

## Política de seguridad (CSP)

La CSP es una cabecera que limita qué puede ejecutar o pintar la página y a qué sitios se conecta. `rtplus dev` la envía, junto a otras seis. Con `csp = "strict"`, `rtplus build` las deja escritas en `dist/_headers` (para Cloudflare Pages / Netlify), inyecta el respaldo `<meta http-equiv="Content-Security-Policy">` en `dist/index.html` (sin `frame-ancestors`, que los navegadores ignoran en `<meta>`), y con `--deploy nginx,caddy,apache` genera las plantillas equivalentes para servidores propios:

```text
Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data: blob:; font-src 'self'; media-src 'self' blob:; connect-src 'self'; manifest-src 'self'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'; require-trusted-types-for 'script'; trusted-types rt-task
X-Content-Type-Options: nosniff
Referrer-Policy: strict-origin-when-cross-origin
Cross-Origin-Opener-Policy: same-origin-allow-popups
Cross-Origin-Resource-Policy: same-origin
Permissions-Policy: camera=(), microphone=(), geolocation=()
X-Frame-Options: DENY
```

- `'wasm-unsafe-eval'` permite cargar WebAssembly, no ejecutar textos como código.
- Funcionan tus archivos `.css`, `kit_start` y `ui_var`. Se bloquean el atributo `style`, los bloques `<style>` y los scripts escritos en la página: pásalos a un archivo.
- `Permissions-Policy` apaga la cámara, el micrófono y la ubicación. Si tu aplicación usa alguno desde JavaScript, quítalo de la lista en tu servidor. `rtplus dev` los apaga siempre.
- `Cross-Origin-Resource-Policy` impide que otra web cargue tus archivos, como las imágenes.
- `frame-ancestors 'none'`, y `X-Frame-Options` en navegadores antiguos, impide que otra web muestre la tuya dentro de un marco.
- `trusted-types rt-task` deja crear las tareas de [`std/task`](07-aplicaciones-de-gestion.md#stdtask), y nada más. Si tu servidor aún envía `trusted-types 'none'`, todo lo demás sigue funcionando.
- `require-trusted-types-for` impide insertar HTML sin filtrar, también desde otras bibliotecas. Con `allow = ["html"]`, `rtplus dev` quita las dos reglas de Trusted Types; quítalas también en tu servidor.

`csp` elige en `rt.toml` [si la política bloquea o solo avisa](05-comandos.md#seguridad). Con `csp_add` permites otros sitios:

```toml
[security]
csp = "strict"
csp_add = "connect-src https://api.ejemplo.com wss://api.ejemplo.com; img-src https://fotos.ejemplo.com"
```

Añade lo mismo a la cabecera de tu servidor. Si aún no puedes aplicarla, envíala con el nombre `Content-Security-Policy-Report-Only` y sin `frame-ancestors`: el navegador solo avisará.

`rtplus prerender` escribe las variables en un atributo `style`. Con esta política, esos valores no se ven hasta que la aplicación arranca.

## Tailwind, otras librerías y Sass

Lo normal en RT+ es usar el kit y CSS propio, sin instalar nada. Antes de añadir una herramienta, mira si te basta con eso.

### Anidar reglas sin Sass

CSS ya permite escribir unas reglas dentro de otras. Junto con las variables, cubre lo que más se usa de Sass:

```css
.gastos-lista {
    border: 1px solid var(--rt-line);

    & li { padding: .5rem; }
    & li:hover { background: var(--rt-pick); }
    @media (max-width: 40rem) { border: 0; }
}
```

Si ya tienes archivos `.scss`, compílalos con Sass a un `.css` y enlaza el resultado. RT+ no lee `.scss`.

### Tailwind

Tailwind crea el CSS a partir de las clases que encuentra en tu código. Lee los `.rt` como texto, así que funciona sin cambiar RT+. Pide Chrome 111, Safari 16.4 o Firefox 128, o versiones más nuevas.

1. Descarga el [ejecutable de Tailwind](https://github.com/tailwindlabs/tailwindcss/releases/latest) para tu sistema. No necesita Node.js.
2. Crea `entrada.css` junto a `rt.toml`:

```css
@layer theme, base, rt, utilities;
@import "tailwindcss/theme.css" layer(theme);
@import "tailwindcss/utilities.css" layer(utilities) source(none);
@source "./src/**/*.rt";
```

3. Enlaza en `index.html` el archivo que va a generar: `<link rel="stylesheet" href="/app.css" />`.
4. Déjalo funcionando en una terminal y `rtplus dev` en otra. La página se recarga con cada cambio:

```bash
tailwindcss -i entrada.css -o app.css --watch
```

5. Para publicar, genera el archivo reducido y súbelo junto a `index.html`:

```bash
tailwindcss -i entrada.css -o app.css --minify
```

La primera línea de `entrada.css` pone las clases de Tailwind por encima del kit, que está en la capa `rt`. **Sin ella gana el kit**, y clases como `max-w-sm` no hacen nada en un `main`. La receta tampoco carga los estilos base de Tailwind, porque quitan la negrita a los títulos y el subrayado a los enlaces.

Escribe cada clase completa. Las que se forman uniendo textos no se generan, y nadie avisa:

```rust
// Mal: Tailwind no ve ninguna clase completa.
ui_leaf("p", "text-${color}-700", texto)

// Bien: las dos están escritas.
ui_leaf("p", if grave { "text-red-700" } else { "text-green-700" }, texto)
```

Para usar los colores del kit, escribe la variable entre paréntesis: `text-(--rt-soft)`, `border-(--rt-line)`. Así siguen el tema claro y oscuro.

### Librerías de CSS

Una librería de CSS pura (Bootstrap, Bulma, PicoCSS o librerías con estética Material como BeerCSS) se puede usar en RT+ de dos formas:

1. **En local** (recomendado): descarga su `.css` al proyecto y cárgalo en `index.html`, o en una capa anterior si convive con `std/kit`:

```css
@layer lib, rt;
@import url("/bootstrap.min.css") layer(lib);
```

2. **Por CDN externo**: declárala en `[css] libs` de `rt.toml` y enlázala en `index.html`. `rtplus dev` permite ese sitio en la [política de seguridad](#política-de-seguridad-csp) y deja de avisar de las clases sin CSS, porque no puede leer las de fuera. Reinícialo al cambiar `libs`, y permite el mismo sitio en `style-src` y `font-src` de tu servidor:

```toml
[css]
libs = ["https://cdn.jsdelivr.net/npm/bootstrap@5.3.3/dist/css/bootstrap.min.css"]
```

Las librerías acopladas a React (como **Material-UI / MUI**, Ant Design o Chakra UI) no funcionan directamente porque dependen de componentes React y CSS-in-JS; en su lugar usa una librería CSS pura o Web Components conectados con `[js]`.

Aun así, una librería de componentes puede cambiar tamaños y márgenes si convive con `std/kit`. Usa la librería o el kit, mejor que los dos.

Las que solo definen variables, como Open Props, no chocan con el kit.

## Pasar una app a las clases con prefijo

Las clases del kit no llevaban prefijo. Para actualizar una app:

1. Compila. Si usas `std/kit`, `rtplus` avisa de cada clase antigua que encuentre: `la clase 'card' ya no es del kit: ahora se llama 'rt-card'`.
2. Busca en tu CSS y en tus pruebas las clases antiguas. Ahí no hay aviso. Afecta también a quien usa `std/form`, `std/table`, `std/file` o `ui_dialog` sin el kit, con CSS propio.
3. Añade `rt-` delante. Los nombres no cambian en nada más: `btn primary` pasa a `rt-btn rt-primary`, y `tr.selected` a `tr.rt-selected`.

El aviso solo mira las clases escritas entre comillas en la llamada, como `ui_el("div", "card", ...)`. No ve las que formas uniendo textos o guardas en una variable.

Volver al [índice](README.md)
