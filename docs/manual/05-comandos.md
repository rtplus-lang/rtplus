# 5. Comandos

> **En pocas palabras.** Son las órdenes que escribes en la terminal. Para empezar bastan cuatro: `rtplus new` crea un proyecto, `rtplus dev` lo muestra en el navegador, `rtplus test` comprueba que funciona y `rtplus build` prepara lo que se publica (y `rtplus preview` sirve localmente `dist/` en modo producción). El resto es de consulta.

`rtplus --help` muestra la lista completa. Aquí están los que usarás a diario.

## El archivo `rt.toml`

Un proyecto creado con `rtplus new` incluye este archivo:

```toml
[package]
name = "mi_app"
version = "0.1.0"
template = "app"

[build]
entry = "src/main.rt"
out_dir = "dist"
js = true

[check]
strict = true

[dev]
port = 8080

[security]
csp = "strict"
```

El archivo real trae además las otras opciones, escritas como comentarios. Para usar una, quita la `#` del principio.

Con él, los comandos que se ejecutan desde la carpeta del proyecto no necesitan que indiques el archivo `.rt`. Es opcional: sin `rt.toml`, pasa la ruta en cada comando.

Si compilas un archivo del proyecto desde otra carpeta, `build` también usa su `rt.toml`, y `out_dir` cuenta desde la carpeta del proyecto.

Un `rt.toml` con errores detiene el comando y dice la línea. También lo muestra el editor al abrir un `.rt` del proyecto:

```text
error: rt.toml:7: clave desconocida 'simdd' en [build]: ¿querías decir 'simd'?
```

- Son errores una sección o una clave que no existe, una clave repetida y un texto sin comillas.
- Los textos van entre comillas dobles o simples. En las dobles, una barra `\` se escribe `\\`.
- `entry` debe ser un archivo de la carpeta del proyecto.

### Todas las claves

| Clave | Por defecto | Efecto | Para cambiarla una vez |
|---|---|---|---|
| `[build] entry` | `"src/main.rt"` | Archivo principal | Escribe el archivo en el comando |
| `[build] out_dir` | `"dist"` | Carpeta de salida | `--out-dir` |
| `[build] js` | `false`, pero `rtplus new` pone `true` en las apps | Generar `.mjs` y `.start.js`, que la web necesita | `--js`, `--no-js` |
| `[build] optimize` | `"standard"` | [Nivel de optimización](#nivel-de-optimización) | |
| `[build] gzip` | `false` | Guardar también una [copia comprimida](#comprimir-los-archivos) de cada archivo | `--gzip`, `--no-gzip` |
| `[build] dts` | `false` | Generar los tipos de TypeScript | `--dts`, `--no-dts` |
| `[build] wit` | `false` | Describir las funciones exportadas en un [`.wit`](18-uso-avanzado.md#usar-un-módulo-fuera-del-navegador). Pide `wasm_gc = false` | `--wit`, `--no-wit` |
| `[build] component` | `false` | Generar un `.component.wasm`: mira [sus límites](18-uso-avanzado.md#usar-un-módulo-fuera-del-navegador). Pide `wasm_gc = false` | `--component`, `--no-component` |
| `[build] producer` | `true` | Anotar en el `.wasm` que se hizo con `rtplus` y su versión | `--producer`, `--no-producer` |
| `[build] obfuscate` | `false` | [Acortar los nombres del `.mjs`](#ofuscar-el-puente) para que cueste más leerlo | `--obfuscate`, `--no-obfuscate` |
| `[build] public_dir` | `"public"`, o `"static"` si no existe | [Archivos fijos de tu sitio](#la-carpeta-public), como el icono o el CSS | |
| `[build] source_map` | `false` | Guardar el mapa de cada versión en `logs` | `--source-map`, `--no-source-map` |
| `[build] deploy` | `[]` | Plantillas de servidor (`"nginx"`, `"caddy"`, `"apache"`, `"netlify"`, `"all"`) | `--deploy` |
| `[build] tail_calls` | `true` | Con `false`, y `wasm_gc = false`, sirve en [navegadores más antiguos](10-webassembly.md) | `--tail-calls`, `--no-tail-calls` |
| `[build] simd`, `bulk_memory`, `wasm_gc` | `false`, `true`, `true` | [Instrucciones de WebAssembly](#instrucciones-de-webassembly) | `--simd`, `--no-simd`... |
| `[build] max_memory` | `512` | [Memoria máxima](#memoria-máxima), en MB | |
| `[check] strict` | `false`, pero `rtplus new` pone `true` | [Los avisos son errores](#modo-estricto) | `--strict`, `--no-strict` |
| `[dev] port` | `8080` | Puerto de `rtplus dev` | `--port` |
| `[dev] proxy` | Ninguno | [Conectar con tu API](#conectar-con-tu-api) | |
| `[security] allow`, `csp`, `csp_add`, `headers` | Sin permisos, `"report"`, nada, `true` si `csp = "strict"` | [Seguridad](#seguridad) | |
| `[js] nombre` | Ninguno | [Archivo de JavaScript](17-bibliotecas-de-javascript.md) con las funciones de `import nombre...` | |
| `[css] ignore` | `[]` | [Clases sin CSS](#clases-sin-css) de las que no se avisa | |
| `[css] theme` | Ninguno | [Tema del kit](11-css-y-rtplus.md#temas): `"light"`, `"dark"`, `"corporate"` o `"bootstrap"` | |
| `[css] libs` | `[]` | [Librerías de CSS](11-css-y-rtplus.md#tailwind-otras-librerías-y-sass) de otro sitio | |
| `[shell] entry`, `events`, `wit` | Ninguno | [Aplicación dividida en módulos](18-uso-avanzado.md#dividir-una-aplicación-en-módulos): el programa principal | |
| `[[modules]] name`, `entry`, `route`, `component` | Ninguno | Un bloque por cada módulo de esa aplicación | |
| `[package] lang` | `"es"` | [Idioma](#idioma) de `rtplus`: `"es"` o `"en"` | `--lang` |
| `[package] name`, `version`, `template` | | Solo informan | |

Manda la línea de comandos, después `rt.toml` y después el valor por defecto. Si repites una opción en el comando, vale la última. `js`, `gzip`, `dts`, `wit`, `component`, `producer`, `obfuscate` y `source_map` solo cambian `build`; `rtplus dev` genera siempre lo que necesita la página.

`port` también se admite en `[build]`, donde estaba antes, pero no en las dos secciones a la vez.

### Modo estricto

Un aviso no impide compilar, así que es fácil pasarlo por alto. Con el modo estricto es un error:

```toml
[check]
strict = true
```

- Vale para `check`, `build`, `dev`, `test`, `stats`, `emit-wat`, `prerender` y el editor, y para todos los archivos del proyecto que se importan.
- `rtplus new` lo activa. Sin la clave, o en un archivo suelto sin `rt.toml`, los avisos no detienen nada.
- `--strict` y `--no-strict` lo cambian una vez, por ejemplo para probar algo a medias: `rtplus dev --no-strict`.
- No se puede apagar en una sola línea. Cada aviso dice cómo escribirla: están en el [capítulo 6](06-problemas-y-limites.md#errores-al-compilar).
- El `.wasm` es el mismo con y sin él.

Lo que no da un aviso sigue permitido: una variable sin usar, dos variables con el mismo nombre, `_` en un `match`, dividir enteros o leer `xs[0]`.

Para activarlo en un proyecto que ya tienes, ejecuta [`rtplus migrate`](#rtplus-migrate) hasta que no quede ninguno.

### Memoria máxima

El programa puede ocupar hasta 512 MB. Para cambiarlo, pon un número de MB entre 16 y 4095:

```toml
[build]
max_memory = 256
```

Mira [qué ocurre al llegar al tope](06-problemas-y-limites.md#memoria).

### Instrucciones de WebAssembly

Estas claves son opcionales. Se muestran con su valor por defecto:

```toml
[build]
simd = false
bulk_memory = true
wasm_gc = true
```

Mira [qué hace cada una y qué navegadores pide](10-webassembly.md#elegir-las-instrucciones).

### Idioma

`rtplus` habla español. Para verlo en inglés:

```bash
rtplus new my_app --lang en
```

La opción vale en todos los comandos. Para no repetirla, usa la variable de entorno `RTPLUS_LANG=en`.

En inglés salen la ayuda, `rtplus guide`, la plantilla de `rtplus new`, los errores y avisos al compilar y al probar, y lo que tu programa escribe en la consola si se detiene.

- Esto último, y lo que explica [`rtplus error`](#rtplus-error), depende del idioma con el que compilaste.
- En un proyecto, `check`, `build` y `dev` usan también `lang = "en"` de `[package]`, que `rtplus new --lang en` ya escribe.
- **Siguen en español** `rtplus guide <módulo>`, este manual y los textos que da `std`, como `task_error_text`.

### Nivel de optimización

```toml
[build]
optimize = "size"
```

| Valor | Qué busca |
|---|---|
| `"standard"` | Un equilibrio. Es el normal y el que compila antes |
| `"size"` | El archivo más pequeño. Suele ahorrar menos del 1 % |
| `"speed"` | Menos llamadas entre funciones, a cambio de un archivo mayor |
| `"extreme"` | Lo mismo, llevado al límite |

El tamaño crece un poco: la [app de gastos](09-tutorial-gastos.md) pasa de 69 KB a 71 KB con `"speed"` o `"extreme"`. Una página normal pasa casi todo el tiempo esperando a la persona o a la red, así que no lo notarás. Cámbialo solo si has medido que gana. El resultado del programa es el mismo.

### Clases sin CSS

`ignore`, en la sección `[css]`, es la lista de clases de las que no quieres [avisos por no tener CSS](11-css-y-rtplus.md#clases-sin-css):

```toml
[css]
ignore = ["mapa", "js-*"]
```

### Seguridad

| Clave de `[security]` | Efecto |
|---|---|
| `allow = ["html"]` | Permite `dom_set_html` y `cmd_set_html`, que insertan HTML sin filtrar |
| `allow = ["memory"]` | Permite `mem_load_*` y `mem_store_*`, que no comprueban dónde leen y escriben |
| `csp = "strict"` | El navegador bloquea lo que no cumple la [política de seguridad](11-css-y-rtplus.md#política-de-seguridad-csp). Es lo que pone `rtplus new` |
| `csp = "report"` | El navegador solo avisa en su consola. Es lo que ocurre si no escribes `csp` |
| `csp = "off"` | Sin política |
| `csp_add = "connect-src https://api.ejemplo.com"` | Añade sitios permitidos. Separa varias reglas con `;` |
| `headers = true` | `build` escribe las cabeceras en `dist/_headers`. Con `csp = "strict"` ya lo hace; `false` lo evita |

Para dar los dos permisos, escribe `allow = ["html", "memory"]`. Sin permiso, usar esas funciones es un error de compilación en todos los comandos y en el editor. Un archivo suelto, sin `rt.toml`, no tiene ninguno.

`csp` y `csp_add` cambian las cabeceras de `rtplus dev` y las del archivo `dist/_headers`, que leen servicios como Netlify y Cloudflare Pages. Además, con `csp = "strict"`, `rtplus build` inyecta `<meta http-equiv="Content-Security-Policy">` en `dist/index.html` para servidores estáticos sin `_headers`, y avisa si una aplicación compila sin `csp = "strict"`. Para generar configuraciones completas de servidor propio (`nginx.conf`, `Caddyfile`, `.htaccess`, `_redirects`), usa `--deploy nginx,caddy,apache` o `[build] deploy = [...]`. Reinicia `rtplus dev` después de cambiarlas.

### Seguridad de los `import`

`import "./datos.rt"` no es como el `include` de PHP. La ruta es un texto fijo que se lee al compilar: no puede venir de una variable ni de lo que escriba un usuario, y la app publicada no carga archivos `.rt`. También puedes usar `import "@/datos.rt"` para referenciar archivos desde la carpeta de entrada de `[build] entry` (por defecto `src/`).

Para que un proyecto que has descargado tampoco pueda leer otros archivos de tu equipo al compilarlo o abrirlo en el editor, el compilador rechaza:

- Lo que está fuera de la carpeta de `rt.toml`, también si se llega por `..` o por un enlace simbólico. Un archivo suelto, sin `rt.toml`, sí puede importar de otras carpetas con `..`.
- Las rutas absolutas, como `/home/ana/datos.rt`, y las direcciones de internet.
- Los archivos que no son `.rt`.
- Los nombres que empiezan por `std/` y no son de la biblioteca estándar. Si tienes una carpeta `std`, escribe `"./std/datos.rt"`.

Para compartir código entre dos proyectos, pon un solo `rt.toml` en la carpeta que los contiene a los dos.

## `rtplus new`

Crea un proyecto en una carpeta nueva.

```bash
rtplus new mi_app
```

```bash
rtplus new mi_lib --template lib
```

| Archivo | Qué es |
|---|---|
| `src/main.rt` | El programa, con comentarios y una prueba |
| `index.html` | La página que lo carga |
| `rt.toml` | [La configuración](#el-archivo-rttoml) |
| `public/favicon.ico` | El icono de la pestaña. Cámbialo por el tuyo |
| `public/robots.txt` | Dice a los buscadores que pueden leer el sitio |
| `public/llms.txt` | Un resumen del sitio para las IA que lo visiten. Escribe el tuyo o bórralo |

`app` (por defecto) crea una página web. `lib` crea funciones para usar desde otros archivos RT+. Falla si la carpeta ya existe.

## `rtplus dev`

Compila, sirve la aplicación y recarga el navegador cuando cambias un `.rt`, `rt.toml` o un archivo de la página, como `.html`, `.css`, `.js` o una imagen. De `rt.toml`, el puerto, `proxy` y `[security]` piden reiniciar el comando. También vigila los `.rt` que importas desde otras carpetas.

```bash
rtplus dev tareas/app.rt --port 3000
```

| Opción | Por defecto |
|---|---|
| `--port <número>` | El de `rt.toml`, o 8080 |
| `--out-dir <carpeta>` | La de `rt.toml`, o `dist` junto al archivo |

No sirve archivos ni carpetas cuyo nombre empieza por punto, como `.env` o `.git` (salvo `.well-known`), ni enlaces simbólicos que lleven fuera del proyecto. Lo demás de la carpeta sí se puede abrir desde el navegador, también los `.rt`: no guardes ahí claves con otro nombre.

Si hay un error de compilación, aparece en la terminal y el navegador sigue con la última versión correcta. Las rutas sin extensión, como `/productos`, devuelven `index.html`. Solo acepta conexiones de tu propio equipo: es para desarrollo, no para publicar.

### Conectar con tu API

`rtplus dev` puede enviar a tu servidor las peticiones que empiecen por una ruta. Así la página y la API comparten dirección y no hace falta configurar CORS. Añade esto a `rt.toml` y reinicia el comando:

```toml
[dev]
proxy = { "/api" = "http://127.0.0.1:3000" }
```

Con ese ejemplo, una petición a `/api/usuarios` llega a `http://127.0.0.1:3000/api/usuarios`. La ruta completa se conserva.

Si tienes varios servidores, escribe uno por línea. Gana la ruta más larga:

```toml
[dev.proxy]
"/api" = "http://127.0.0.1:3000"
"/api/pagos" = "http://127.0.0.1:4000"
```

- El destino debe empezar por `http://`. No admite `https://`.
- También pasan los WebSocket y las respuestas que llegan poco a poco.
- Si tu servidor está apagado, la petición recibe un error 502 y la terminal lo explica.
- Solo funciona en `rtplus dev`. Al publicar, configura lo mismo en tu servidor web.
- Las rutas `/api` sin proxy responden 404.

## `rtplus build`

Genera los archivos para publicar.

```bash
rtplus build tareas/app.rt --out-dir tareas/dist --js
```

| Opción | Efecto |
|---|---|
| `--js` | Genera el puente `.mjs` y el arranque `.start.js`. **Lo necesitas para la web**: con `js = true` en `rt.toml` no hace falta escribirlo |
| `--gzip` | Guarda junto a cada archivo una [copia comprimida](#comprimir-los-archivos) |
| `--out-dir <carpeta>` | Dónde dejar los archivos. Sin ella ni `rt.toml`, junto al `.rt` |
| `--debug` | Añade los nombres de tus funciones y variables, para depurar. **No publiques el resultado** |
| `--release` | Sin datos de depuración. Es lo normal en `build` |
| `--dts` | Tipos de TypeScript, en `<nombre>.d.mts` |
| `--wit` | Descripción de tus funciones para otros lenguajes, en `<nombre>.wit`. Mira [Usar un módulo fuera del navegador](18-uso-avanzado.md#usar-un-módulo-fuera-del-navegador) |
| `--component` | El programa como componente, en `<nombre>.component.wasm`. Mira [sus límites](18-uso-avanzado.md#usar-un-módulo-fuera-del-navegador) |
| `--obfuscate` | Acorta los nombres internos del `.mjs`. Mira [Ofuscar el puente](#ofuscar-el-puente) |
| `--no-producer` | No anota en el `.wasm` que se hizo con `rtplus` |
| `--source-map` | Mapa con tu código fuente, para depurar. Mira [Qué se publica](#qué-se-publica) |
| `--wat` | El mismo programa como texto WebAssembly, para leerlo |
| `--no-tail-calls` | Para navegadores antiguos, junto con `--no-wasm-gc`. Mira [los mínimos](10-webassembly.md) |
| `--simd` | Compara y busca textos más rápido. Mira [Elegir las instrucciones](10-webassembly.md#elegir-las-instrucciones) |
| `--no-bulk-memory` | Sin `memory.copy` ni `memory.fill`, para motores muy antiguos |
| `--no-wasm-gc` o `--target wasm` | El otro modo de guardar la memoria. Mira [cuándo elegirlo](10-webassembly.md#cuándo-elegir-el-modo-wasm) |

`--simd`, `--no-bulk-memory`, `--no-tail-calls` y `--no-wasm-gc` también sirven en `check`, `dev`, `test`, `emit-wat`, `stats` y `prerender`. Las contrarias son `--no-simd`, `--bulk-memory`, `--tail-calls` y `--wasm-gc`.

Sin `--js` ni `js = true`, `build` solo renueva el `.wasm`. Si en la carpeta queda un `.mjs` anterior, avisa: la página seguiría usando la versión vieja.

Las comprobaciones de `assert`, de los índices de listas y de los enteros siguen activas en los archivos que publicas. Consulta [Diferencias con `--debug`](06-problemas-y-limites.md#diferencias-con---debug).

### Qué se publica

`build` deja en la carpeta de salida solo lo que necesita el navegador, sin nombres de funciones ni código fuente.

- Lo que revela tu código va a una carpeta aparte, `logs`, junto a la de salida. No la subas al servidor ni a un sitio público. Contiene el mapa de `--source-map` y los [códigos de error](#rtplus-error).
- `rtplus dev` y `build --debug` escriben en `dist` archivos con datos de depuración. Ejecuta `rtplus build --js` antes de publicar: los sustituye y borra el mapa.
- `release = false` en `rt.toml` ya no cambia nada. Puedes borrar esa línea.

Cualquiera puede descargar el `.wasm` y leer sus textos y direcciones. No escribas claves ni contraseñas en el programa, y comprueba los permisos en tu servidor.

En un proyecto con `rt.toml`, `build` añade a `dist`:

| Archivo | Qué es |
|---|---|
| `index.html` | Una copia de tu página, sin comentarios ni espacios de más y con las direcciones vistas desde `dist`: `/dist/main.start.js` pasa a `/main.start.js`, y `./dist/main.start.js`, a `./main.start.js` |
| `_headers` | [Las cabeceras de seguridad](#seguridad), para servicios como Netlify y Cloudflare Pages |
| `.htaccess`, `_redirects` | Si usas `--deploy apache` o `netlify`, reglas de cabeceras, MIME y rutas SPA |
| `deploy/nginx.conf`, `deploy/Caddyfile` | Junto a `dist`, si usas `--deploy nginx` o `caddy`: cabeceras OWASP, `application/wasm`, `.gz` y fallback SPA |
| Lo que haya en `public` | [Tus archivos fijos](#la-carpeta-public) |
| `styles.css` y los archivos locales de `[css] libs` | Copias, si existen en tu proyecto. Si hay uno igual en `public`, gana ese |
| `js/` | Una copia de cada archivo de la sección [`[js]`](17-bibliotecas-de-javascript.md) y de los que importa con una dirección como `./vendor/mapa.js` |

### La carpeta `public`

Guarda ahí lo que se publica tal cual: el icono, imágenes, tu CSS. `rtplus dev` lo sirve desde `/` y `build` lo copia a `dist`. Así, `public/estilos.css` se enlaza con `/estilos.css`:

```html
<link rel="stylesheet" href="/estilos.css" />
```

- No copia lo que empieza por punto, salvo `.well-known`.
- Lo que borras de `public` sigue en `dist` hasta que lo borres también ahí.
- Para usar otra carpeta, pon su nombre en `public_dir`, dentro de `[build]`.

### Qué subir

Sube **el contenido de `dist`**. Cada `build` pone al día lo que hay en la tabla de arriba.

- Lo que no esté en la tabla de arriba, como otro CSS o tus imágenes, va en `public`. Si no, falta al publicar.
- `build` avisa si un archivo de `[js]` importa otro que no está en tu proyecto.
- `build` no borra de `dist` lo que ya no usas. Si quieres empezar de cero, borra la carpeta antes de compilar.

**Si tienes direcciones con más de un nivel**, como `/envios/7`, empieza por `/` las direcciones de tu `index.html`: `/dist/main.start.js` y no `./dist/main.start.js`. Con `./`, la página no encuentra el programa al recargar ahí.

### Configurar tu servidor

Con esto la página carga antes, sobre todo a partir de la segunda visita:

- **Tipos**: envía los `.wasm` como `application/wasm` y los `.mjs` como `text/javascript`. Sin el primero, el navegador no puede compilar el programa mientras lo descarga. Sin el segundo, la página no carga.
- **Compresión**: actívala también para `application/wasm`. Un `.wasm` comprimido ocupa menos de la tercera parte. Brotli comprime algo más que gzip, si tu servidor lo tiene.
- **Caché**: `.start.js` pide los otros dos archivos con una huella de su contenido, como `app.wasm?v=16ea34cd79`. Lo que lleva `?v=` se puede guardar un año, porque al publicar un cambio la dirección es otra. `index.html`, `.start.js` y tus `.css` se deben comprobar en cada visita (`no-cache`).

Ejemplo para nginx, con el contenido de `dist` en `/var/www/app`:

```nginx
map $arg_v $cache_rt {
    ""      "no-cache";
    default "public, max-age=31536000, immutable";
}

server {
    listen 80;
    root /var/www/app;

    gzip on;
    gzip_comp_level 6;
    gzip_vary on;
    gzip_types application/wasm text/javascript application/javascript text/css application/json;

    add_header Cache-Control $cache_rt;

    location / { try_files $uri /index.html; }
    location ~ \.(wasm|js|css)$ { try_files $uri =404; }
    location ~ \.mjs$ { try_files $uri =404; default_type text/javascript; }
}
```

- `map` va fuera de `server`. Añade aquí también [las cabeceras de seguridad](11-css-y-rtplus.md#política-de-seguridad-csp).
- Un `add_header` dentro de un `location` anula ahí todos los de `server`. Ponlos todos en `server`.
- Si usas una CDN, comprueba que tenga en cuenta `?v=` al guardar los archivos.

### Ofuscar el puente

`--obfuscate` cambia los nombres internos del `.mjs` por otros cortos. Cuesta más leerlo y ocupa un poco menos: 12 946 bytes en lugar de 13 308 en el proyecto que crea `rtplus new`.

```bash
rtplus build --obfuscate
```

No es una medida de seguridad: el programa sigue estando en el navegador. No guardes en él claves ni reglas que nadie deba ver. Los [códigos de error](#rtplus-error) funcionan igual.

### Comprimir los archivos

Un `.wasm` comprimido ocupa menos de la mitad. Lo normal es que lo haga el servidor, como en el ejemplo de arriba. Si el tuyo no puede, o quieres evitarle ese trabajo, prepáralos al compilar:

```bash
rtplus build --gzip
```

```text
WASM: dist/main.wasm (22764 bytes)
GZ:   dist/main.wasm.gz (10037 bytes)
```

Sube también los `.gz` y dile al servidor que los use. En Nginx es `gzip_static on;`. `rtplus dev` los envía si existen. No comprime `index.html` ni tu CSS.

### Cargar el programa en la página

`rtplus dev` y `rtplus build --js` generan `<nombre>.start.js`, que carga el programa y llama a `init()`. En `index.html` basta una línea:

```html
<script type="module" src="./dist/app.start.js"></script>
```

- La función de arranque es `export fn init()`, sin parámetros. Si no existe, se usa `export fn main()`.
- Publica juntos los tres archivos: `.wasm`, `.mjs` y `.start.js`. Sube `.start.js` el último: es el que apunta a los otros dos.
- `build` no crea `.start.js` si el programa no tiene función de arranque, como en una biblioteca, ni si `-o` deja el `.wasm` en otra carpeta.
- No edites `.start.js`: se vuelve a escribir en cada compilación.
- Carga también los archivos de la sección `[js]`. Para usar una biblioteca de JavaScript no hace falta escribir el arranque: mira [Usar bibliotecas de JavaScript](17-bibliotecas-de-javascript.md).

Las páginas que cargan el programa con su propio código siguen funcionando. Te conviene esa forma si llamas a tus funciones desde JavaScript o si pasas opciones a `loadRtModule`:

```html
<script type="module">
  import { loadRtModule } from "./dist/app.mjs";
  const { exports: app } = await loadRtModule("./dist/app.wasm");
  app.init();
</script>
```

Usa solo una de las dos formas en cada página. Con ambas, la aplicación arranca dos veces.

### Llamar a tus funciones desde JavaScript

Los números se pasan tal cual. Los textos se guardan en la memoria del programa: usa `writeStr` para enviarlos y `readStr` para leerlos.

```js
const m = await loadRtModule("./dist/app.wasm");
const saludo = m.readStr(m.exports.saludar(m.writeStr("Ana")));
```

`writeStr` existe si alguna función con `export` recibe un `str`, o si el programa usa funciones de la biblioteca que reciben texto del navegador.

Llama siempre a tus funciones con `m.exports`. Lo que devuelven, y lo que crea `writeStr`, se conserva hasta recargar la página. Si haces muchas llamadas, guarda y reutiliza los textos que se repiten.

No guardes lo que devuelve `m.instance.exports` para usarlo más tarde: RT+ puede liberarlo entre un evento y el siguiente. En un programa sin eventos no lo libera, pero desde que usas `m.instance` tampoco libera nada más. Si lees una lista directamente de la memoria, vuelve a leer dónde están sus datos después de cada llamada: pueden haber cambiado de sitio. Una función de JavaScript que declares con `import` sí puede guardar los textos y funciones que recibe.

## `rtplus migrate`

Revisa un archivo, o todos los de una carpeta, y reúne sus avisos: variables globales `mut`, listas y diccionarios ajenos que cambian, nombres anteriores, resultados que se pierden y código que no se ejecuta. Son los mismos que dan `check`, `build` y `dev`.

```bash
rtplus migrate src            # solo lo muestra
rtplus migrate src --write    # y arregla lo que puede
```

Escribe `let mut` donde una lista o un diccionario cambia y no lo lleva, y pone el nombre actual a las funciones que tienen [uno anterior](18-uso-avanzado.md#nombres-anteriores), con el `import` que falte. Nada de eso altera lo que hace el programa. Lo demás sale como «a mano»: el [capítulo 3](03-estado-y-render.md#pasar-un-programa-antiguo) explica cómo pasarlo a `std/app`. Si algún archivo tiene errores, no escribe nada.

Funciona igual en un proyecto con [modo estricto](#modo-estricto): ahí también lista los avisos sin detenerse. Cuando no queda ninguno en el proyecto, te dice que ya puedes activarlo; no cambia `rt.toml`.

## `rtplus guide`

Muestra en la terminal lo que hace falta para escribir RT+: el lenguaje y una app completa en unas 100 líneas. Está pensado para darlo a una IA en vez del manual entero, que ocupa treinta veces más.

```bash
rtplus guide          # el lenguaje
rtplus guide table    # las funciones y los tipos de std/table
```

## `rtplus theme`

Lista los [temas del kit](11-css-y-rtplus.md#temas), o muestra el CSS de uno para hacer el tuyo a partir de él.

```bash
rtplus theme                      # los nombres
rtplus theme light > tema.css     # el CSS de uno
```

## `rtplus error`

En la página publicada, un fallo no dice el archivo, la línea ni la causa. Muestra un código:

```text
rt+ se detuvo: código 4F2-A91C3F
```

Para saber qué pasó, ejecuta esto en la carpeta del proyecto:

```bash
rtplus error 4F2-A91C3F
```

```text
pedidos.rt:12:5: índice fuera de la lista
```

Copia el código entero, con lo que lleve detrás de `:`. Con `wasm_gc = false`, un fallo de índice añade ahí la posición y el tamaño, como `4F2-A91C3F:9/3`, y `rtplus error` te los dice. Las seis cifras del medio identifican la compilación. `build` guarda sus errores en `logs/<nombre>.A91C3F.errores.txt`.

- **Guarda ese archivo cada vez que publiques.** Sin él, los códigos de esa versión no se pueden leer. Para recuperarlo, compila el mismo código con la misma versión de RT+.
- Si lo tienes en otra carpeta, indícala con `--dir`.
- Puedes borrar los de las versiones que ya nadie usa.

`rtplus dev`, `rtplus test` y `build --debug` siguen mostrando el archivo, la línea y la causa.

## `rtplus test`

Ejecuta los bloques `test "nombre" { ... }`. Necesita Node.js.

```bash
rtplus test
```

```bash
rtplus test tareas/app.rt
```

Un test falla cuando un `assert` no se cumple o se llega a un `panic`:

```rust
module pruebas

fn doble(n: int) -> int {
    n * 2
}

test "el doble de 21" {
    assert(doble(21) == 42, "debe dar 42")
}

test "este falla a propósito" {
    assert(2 + 2 == 5, "2 + 2 no es 5")
}
```

```text
  PASS el doble de 21
  FAIL este falla a propósito: 2 + 2 no es 5 (pruebas.rt:12:5)
Resumen: 1 pasaron, 1 fallaron
```

| Opción | Por defecto |
|---|---|
| `--timeout <segundos>` | 30. Un test que tarda más falla y se sigue con el siguiente |
| `--no-wasm-gc` o `--target wasm` | El modo de `rt.toml`, o `wasm-gc`. Prueba en el mismo que publicas |

Un archivo que no compila se muestra como error y no impide probar los demás.

Sin ruta, usa la entrada de `rt.toml` y los archivos que esta importe; si no hay `rt.toml`, busca todos los `.rt` de la carpeta. El comando termina con código 1 si algo falla, así que sirve en integración continua.

Los tests usan un navegador simulado, que empieza de cero en cada uno:

- `std/math`, `std/text` y el almacenamiento funcionan de verdad.
- El reloj empieza el 1 de enero de 2026 y solo avanza con `test_wait`.
- Las peticiones no salen a la red. Reciben lo que prepares con `test_http`, o `0` si no preparaste nada.
- La página está vacía salvo por el elemento que pida tu aplicación, como `#app`. Usa [`std/test`](04-referencia-std.md#stdtest) para pulsar, escribir y leer lo que se ve.
- La zona horaria es UTC.

La página simulada no aplica estilos ni la validación propia del navegador, y no dibuja en `canvas`. Comprueba eso en un navegador.

Las variables globales de tu programa no se reinician entre un test y el siguiente.

```rust
module prueba_red

import "std/http"
import "std/ref"
import "std/test"

fn guardar(avisar: fn(str)) {
    http_send("POST", "/api/clientes", "", "{}", |r| {
        avisar(if http_ok(r) { "Guardado" } else { r.body })
    })
}

test "muestra el error del servidor" {
    test_http("POST", "/api/clientes", 422, "Falta el nombre")
    let aviso = ref_new("")
    guardar(|texto| ref_set(aviso, texto))
    test_wait(0)
    assert(ref_get(aviso) == "Falta el nombre", "mensaje")
}
```

## `rtplus prerender`

Ejecuta la aplicación en Node.js y guarda el HTML inicial, para que la página tenga contenido antes de cargar el programa.

```bash
rtplus prerender tareas/app.rt --template tareas/index.html -o publico/index.html
```

| Opción | Por defecto |
|---|---|
| `--entry <función>` | `init` |
| `--root <selector>` | `#app`. Debe ser el mismo que pasas a `app_run` |
| `--route <ruta>` | `/` |
| `--template <archivo.html>` | Sin plantilla, solo el contenido generado |
| `-o <archivo.html>` | Sin ella, lo muestra en la terminal |

Con plantilla, el contenido se coloca en `<!--rt-ssr-->` o, si no está, dentro del contenedor. Repite el comando con otra `--route` para cada página.

**Vacía el contenedor antes de `app_run`.** RT+ no reutiliza el HTML generado, y sin este paso la página mostraría todo dos veces:

```rust
    dom_set_text("app", "")
    app_run("#app", modelo, update, view)
```

`prerender` no espera respuestas de red ni temporizadores, y `localStorage` está vacío. Con `--template`, lo que `init` ponga con `page_title`, `page_meta`, `page_canonical` o `page_json_ld` queda también en el `<head>`. Sirve para que los buscadores vean cada página con su título y su descripción: mira [std/ui](04-referencia-std.md#stdui).

## Otros comandos

| Comando | Efecto |
|---|---|
| `rtplus check [archivo.rt]` | Busca errores sin generar archivos, también en los bloques `test` |
| `rtplus stats [archivo.rt]` | Tamaños y funciones eliminadas |
| `rtplus fmt <archivo.rt>` | Muestra el código formateado |
| `rtplus lsp` | Servidor para editores: [extensión de VS Code](../../editors/vscode/README.md), [extensión de Zed](../../editors/zed/README.md) y configuración para Emacs en [`editors/`](../../editors/) |

Una opción mal escrita es un error en todos los comandos.

`rtplus fmt <archivo.rt> --write` sobrescribe el archivo. El formateador ajusta la sangría y los espacios; conserva tus comentarios, paréntesis y saltos de línea.

Siguiente: [Solución de problemas y límites conocidos](06-problemas-y-limites.md)
