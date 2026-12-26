# 1. Instalación y primer hola mundo

> **En pocas palabras.** Instalas `rtplus`, creas dos archivos y ves tu primera página en el navegador. Si nunca has usado una terminal, haz mejor [Empezar desde cero](21-empezar-desde-cero.md), que explica cada paso.

## Qué necesitas

- **Rust y Cargo**, versión 1.97 o posterior (edición 2024), para compilar `rtplus`. Se instalan juntos desde [rustup.rs](https://rustup.rs).
- **Node.js 22 o posterior**, para `rtplus test` y `rtplus prerender`. Los demás comandos no lo usan. Se descarga de [nodejs.org](https://nodejs.org).
- Un navegador actual.

## Instalar `rtplus`

Desde la carpeta del repositorio:

```bash
cargo install --path .
```

Cargo deja el ejecutable en `~/.cargo/bin`. Abre una terminal nueva y comprueba que lo encuentra:

```bash
rtplus --version
```

Si prefieres no instalarlo, ejecuta `cargo run -- <comando>` dentro del repositorio en lugar de `rtplus <comando>`.

## Hola mundo

Una aplicación necesita dos archivos: el código (`app.rt`) y la página que lo carga (`index.html`). Crea una carpeta `hola` con los dos.

**`hola/app.rt`**

```rust
module hola

import "std/app"

enum Msg { Sumar }

fn update(clics: int, msg: Msg) -> int {
    match msg {
        Msg::Sumar => clics + 1,
    }
}

fn view(clics: int, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        ui_leaf("h1", "", "¡Hola desde RT+!"),
        ui_leaf("p", "", "Clics: ${clics}"),
        ui_btn("", "Sumar", || send(Msg::Sumar)),
    ])
}

export fn init() {
    app_run("#app", 0, update, view)
}
```

**`hola/index.html`**

```html
<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8" />
  <title>Hola RT+</title>
</head>
<body>
  <div id="app"></div>
  <script type="module" src="./dist/app.start.js"></script>
</body>
</html>
```

Arranca el servidor de desarrollo:

```bash
rtplus dev hola/app.rt
```

Abre <http://127.0.0.1:8080>. Verás el saludo y un contador que sube con cada clic. Cambia el texto de `app.rt` y guarda: la página se recarga sola.

## Qué acaba de pasar

- `import "std/app"` trae las funciones para hacer una aplicación y dibujar la página.
- El **modelo** es el estado de la aplicación. Aquí es un número, que empieza en `0`.
- `enum Msg` enumera lo que puede pasar. `send(Msg::Sumar)` avisa de que ha pasado.
- `update` recibe el modelo y el mensaje, y devuelve el modelo nuevo. `view` lo dibuja.
- `|| send(Msg::Sumar)` es una función anónima. Aquí se ejecuta en cada clic.
- `export fn init()` es la función que arranca la aplicación. Lleva `export` porque se llama desde la página; las funciones sin `export` solo existen dentro de RT+.
- `rtplus dev` compiló `app.rt` y dejó tres archivos en `hola/dist/`: `app.wasm`, el programa; `app.mjs`, el puente que lo conecta con el navegador, y `app.start.js`, que carga los dos y llama a `init()`. Toman el nombre del archivo `.rt`.

Por eso la página solo necesita una línea, la de `app.start.js`, y no tienes que escribir JavaScript.

## Crear un proyecto con `rtplus new`

`rtplus new` genera una carpeta con configuración, código, página y un test:

```bash
rtplus new mi_app
```

```text
mi_app/
├── index.html
├── public/
│   ├── favicon.ico
│   ├── llms.txt
│   └── robots.txt
├── rt.toml
└── src/
    └── main.rt
```

Entra en la carpeta y arráncalo. Como hay un `rt.toml`, no hace falta indicar el archivo:

```bash
cd mi_app
```

```bash
rtplus dev
```

Abre <http://127.0.0.1:8080>. Verás un contador con dos botones: es tu punto de partida. Usa los estilos de [`std/kit`](07-aplicaciones-de-gestion.md#stdkit). [Qué es cada archivo](05-comandos.md#rtplus-new).

> Si el puerto `8080` ya está ocupado en tu equipo, arranca con otro: `rtplus dev --port 8081`.

## Tu primera prueba con `rtplus test`

El proyecto creado por `rtplus new` ya incluye un bloque `test`. Ejecútalo sin abrir el navegador:

```bash
rtplus test
```

Verás que compila, simula la página en Node.js y comprueba las aserciones al instante.

**Reto rápido.** Antes de pasar al siguiente capítulo, añade al hola mundo un botón `Reiniciar` que devuelva la cuenta a `0`. Necesitas un mensaje más en `enum Msg`, su caso en `update` y el botón en `view`. Si te atascas, consulta la [chuleta rápida](19-chuleta.md).

Siguiente: [El lenguaje](08-el-lenguaje.md) si es tu primer contacto con RT+, o [Tutorial: una lista de tareas](02-tutorial-lista-de-tareas.md)
