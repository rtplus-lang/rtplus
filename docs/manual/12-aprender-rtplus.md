# 12. Aprender RT+: por dónde empezar

> **En pocas palabras.** RT+ sirve para hacer páginas web que responden, y ocupa el lugar de JavaScript. Aquí ves qué lo hace distinto y en qué orden aprenderlo.

Una ruta para quien ya programa en otro lenguaje, pero no conoce RT+ ni WebAssembly. No hace falta saber Rust.

| Si tú | Empieza por |
|---|---|
| Nunca has programado, o lo haces todo con una IA | [Empezar desde cero](21-empezar-desde-cero.md) |
| Quieres que una IA te escriba el código | [Programar con ayuda de una IA](22-programar-con-ia.md) |
| Programas en JavaScript, PHP, Python u otro | Este capítulo |

## Qué es RT+, en un minuto

RT+ es un lenguaje para hacer páginas y aplicaciones web. Escribes archivos `.rt`, el compilador los comprueba y los convierte en **WebAssembly**, un formato que el navegador ejecuta igual que ejecuta JavaScript. Tú no escribes ni lees WebAssembly.

Ocupa el lugar de JavaScript y de una biblioteca como React o Vue. **No sustituye a tu servidor**: la base de datos, los usuarios y los permisos siguen en PHP, Python, Node o lo que uses, y RT+ les pide datos por HTTP.

| Parte | Quién la hace |
|---|---|
| La página inicial, `index.html` | Tú, una vez. Apenas contiene un `<div>` y una línea que carga el programa |
| Lo que se ve y lo que pasa al pulsar | RT+ |
| El aspecto | Tu CSS, o [`std/kit`](07-aplicaciones-de-gestion.md#stdkit) |
| Guardar datos, comprobar permisos | Tu servidor |

## Las cinco ideas que cambian

Si vienes de otro lenguaje, la sintaxis se aprende en una tarde. Lo que cuesta es esto:

1. **Los datos no cambian.** No modificas un objeto: creas otro con el cambio. [Por qué](08-el-lenguaje.md#datos-que-no-cambian).
2. **El compilador comprueba antes de ejecutar.** Muchos fallos que verías al usar la página aparecen al guardar el archivo. Al principio parece que protesta mucho; te está ahorrando buscarlos después.
3. **Lo que puede faltar o fallar está en el tipo.** No hay `null` ni excepciones: hay `Option` y `Result`, y el compilador te hace tratar los dos casos. [Cómo](08-el-lenguaje.md#cuando-algo-puede-faltar-o-fallar).
4. **No tocas la página.** Escribes una función que dice cómo se ve según los datos, y RT+ cambia lo necesario.
5. **Todo lo que puede pasar tiene nombre.** Un clic no ejecuta código suelto: envía un mensaje, como `Borrar(7)`, y una sola función, `update`, decide qué cambia.

Las dos últimas forman el modelo de `std/app`:

```text
        ┌──────────────── mensaje: Borrar(7) ───────────────┐
        ▼                                                   │
     update  ───►  modelo nuevo  ───►  view  ───►  la página, con sus botones
```

Si conoces React con `useReducer`, Redux o Elm, es la misma idea.

## La ruta

Cada etapa termina con algo que debes poder hacer sin mirar. Si no te sale, repítela antes de seguir.

| Etapa | Lee | Haz | Al terminar sabes |
|---|---|---|---|
| 1. Arrancar | [Capítulo 1](01-instalacion-y-hola-mundo.md) | El hola mundo, y cambia su texto | Compilar y ver un cambio en el navegador |
| 2. El lenguaje | [Capítulo 8](08-el-lenguaje.md), con las [equivalencias](13-desde-otros-lenguajes.md) al lado | Los [ejercicios 1 a 6](15-ejercicios.md) | Escribir funciones con `struct`, `enum`, `match` y listas, y probarlas |
| 3. Una aplicación | [Capítulo 2](02-tutorial-lista-de-tareas.md) y [capítulo 3](03-estado-y-render.md) | La lista de tareas, y los [ejercicios 7 y 8](15-ejercicios.md#7-un-contador-con-límite) | Decidir qué va en el modelo, qué es un mensaje y qué es un efecto |
| 4. Una aplicación real | [Capítulo 9](09-tutorial-gastos.md) | La app de gastos, con sus pruebas | Usar formularios, tablas, rutas y datos guardados |
| 5. Con tu servidor | [`std/api`](07-aplicaciones-de-gestion.md#stdapi) y [conectar con tu API](05-comandos.md#conectar-con-tu-api) | Cambia los gastos de `localStorage` a tu API | Pedir y enviar datos, y mostrar sus errores |
| 6. Publicar | [`rtplus build`](05-comandos.md#rtplus-build) y [`rtplus error`](05-comandos.md#rtplus-error) | Publica la app en un servidor de pruebas | Generar los archivos y leer un código de error |

Estos capítulos son de consulta, no los leas seguidos: [biblioteca estándar](04-referencia-std.md), [comandos](05-comandos.md), [problemas y límites](06-problemas-y-limites.md), [aplicaciones de gestión](07-aplicaciones-de-gestion.md), [WebAssembly](10-webassembly.md) y [CSS](11-css-y-rtplus.md).

Para ver código más grande, abre [`examples/`](../../examples/) en este orden: `counter`, `tasks`, `gastos`, `shop` y `envios`.

## Cómo trabajar mientras aprendes

1. Crea un proyecto con `rtplus new practica` y deja `rtplus dev` abierto en una terminal.
2. Escribe primero los tipos: el `struct` del modelo y el `enum` de los mensajes. Con ellos, el compilador te guía en lo demás.
3. Escribe poco y guarda. Con un error en pantalla se arregla en un minuto; con doce, cuesta saber cuál es el primero.
4. Lee el error entero, sobre todo la línea `nota:`. Suele decir qué escribir. Arregla el primero y vuelve a compilar. Más en [Errores comunes](14-errores-comunes.md).
5. Si dudas de cómo funciona algo, escribe un `test` de tres líneas y ejecútalo con `rtplus test`.
6. Para ver las funciones de un módulo sin salir de la terminal: `rtplus guide list`.

Instala la extensión de tu editor, [VS Code](../../editors/vscode/README.md) o [Zed](../../editors/zed/README.md): marca los errores mientras escribes, completa nombres y ofrece arreglos.

## Del archivo `.rt` al navegador

No necesitas esto para empezar, pero ayuda cuando algo no carga.

```text
app.rt ─► comprobar tipos ─► app.wasm        el programa
                             app.mjs         el puente con el navegador
                             app.start.js    carga los dos y llama a init()
```

```mermaid
flowchart LR
    RT["archivo.rt + std/*"] --> C["rtplus (loader → sema → opt)"]
    C --> W["app.wasm (lógica + UI)"]
    C --> M["app.mjs (puente DOM/HTTP)"]
    C --> S["app.start.js (arranque)"]
    W & M & S --> B["Navegador (index.html)"]
```

1. **`rtplus check`** lee tu archivo y los que importa, y comprueba los tipos. No genera nada.
2. **`rtplus dev`** además genera los archivos, abre un servidor en tu equipo y recarga la página al guardar.
3. **`rtplus build --js`** genera los archivos para publicar: más pequeños y sin los nombres de tus funciones.
4. **El navegador** carga `index.html`, que carga `app.start.js`, que carga los otros dos y llama a `init()`.

El programa WebAssembly no puede tocar la página por sí solo. Lo hace a través del puente `.mjs`, que también genera el compilador. Por eso los tres archivos se publican juntos.

Publicar es copiar `index.html`, tu CSS y la carpeta `dist` a un servidor web. No hay que instalar RT+ en él. Mira [Configurar tu servidor](05-comandos.md#configurar-tu-servidor).

### Cuándo aparece cada error

| Momento | Ejemplo | Dónde lo ves |
|---|---|---|
| Al compilar | Un tipo que no encaja, un caso sin tratar | La terminal y tu editor, con la línea |
| Al probar | Un `assert` que no se cumple | `rtplus test`, con la línea |
| Al usar la página en desarrollo | Una posición que no existe en una lista | La consola del navegador, con la línea |
| Al usar la página publicada | Lo mismo | Un código, que lees con [`rtplus error`](05-comandos.md#rtplus-error) |

## Lo que conviene saber antes de elegirlo

- Es un lenguaje joven, en la versión 0.1.0. Encontrarás menos ejemplos en internet que de JavaScript: este manual y `rtplus guide` son la referencia.
- Necesita navegadores recientes: Chrome 112, Firefox 121 o Safari 18.2. [Detalles](10-webassembly.md).
- No hay un repositorio de paquetes. Tienes la [biblioteca estándar](04-referencia-std.md), puedes [usar bibliotecas de JavaScript](17-bibliotecas-de-javascript.md), y JavaScript puede [llamar a tus funciones](05-comandos.md#llamar-a-tus-funciones-desde-javascript).
- Lee los [límites conocidos](06-problemas-y-limites.md#límites-conocidos) antes de empezar un proyecto grande.

Siguiente: [Instalación y primer hola mundo](01-instalacion-y-hola-mundo.md). Si te encuentras una palabra que no conoces, mira el [glosario](16-glosario.md)
