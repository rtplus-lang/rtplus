# 6. Solución de problemas y límites conocidos

> **En pocas palabras.** Aquí vienes cuando algo falla. Busca tu mensaje de error, lee la causa y copia el arreglo. La segunda parte dice lo que RT+ todavía no puede hacer. Si acabas de empezar, mira antes [Errores comunes](14-errores-comunes.md).

La primera parte ayuda con errores habituales. La segunda reúne límites de la versión 0.1.0 que conviene conocer antes de empezar un proyecto.

## Errores al compilar

Cada error indica el archivo, la línea y la columna.

### «no se puede reasignar la variable inmutable»

```rust
module error_inmutable

export fn sumar() -> int {
    let total = 0
    total = total + 1
    total
}
```

Guarda el resultado con otro nombre, como `let nuevo = total + 1`. Si es un contador o un acumulador de un bucle, declárala con `let mut total = 0`.

Si el error aparece dentro de una función anónima, la variable es de fuera y ahí solo hay una copia. Para sumar o buscar en una lista, usa `list_fold` o `list_find`. En una aplicación, envía un mensaje. Si nada de eso sirve, guarda el valor en una caja de [`std/ref`](04-referencia-std.md#stdref).

### «operandos de tipos distintos»

```rust
module error_tipos

export fn texto(n: int) -> str {
    "Total: " + n
}
```

RT+ no convierte tipos por su cuenta. Escribe `"Total: ${n}"`. Entre números, usa `n as float` o `x as int`.

### «no es exhaustivo»

```rust
module error_match

export fn nombre(n: int) -> str {
    match n {
        1 => "uno",
        2 => "dos",
    }
}
```

`match` debe cubrir todos los casos. Añade `_ => "otro",`. Un brazo con condición, como `n if n > 2`, no cuenta como cubierto.

### «inicializador global inválido»

```rust
module error_global

const NUMEROS: [int] = [1, 2, 3]
```

Fuera de las funciones solo valen un valor simple, una operación con valores y otras constantes, como `60 * MINUTO`, `None` o `[]`. Para una lista con contenido, escribe una función que la devuelva: `fn numeros() -> [int] { [1, 2, 3] }`.

### «se esperaba una expresión» al cambiar un campo

```rust
module error_campo

struct Punto {
    x: int,
    y: int,
}

export fn mover() -> int {
    let mut p = Punto { x: 1, y: 1 }
    p.x = 2
    p.x
}
```

Los campos no se reasignan. Crea una copia con el cambio: `let movido = Punto { ..p, x: 2 }`.

### Aviso «cambia una lista que no se creó en esta función»

`push`, `set_at`, `pop`, `remove_at` y `clear_list` cambian la lista para todos los que la tienen. Si llegó como parámetro o está en un campo del modelo, el cambio se ve fuera. Usa la función de `std/list` que indica la nota, que devuelve otra lista. Con los diccionarios pasa lo mismo: en vez de `map_set` y `map_remove`, usa `map_with` y `map_without`. Si de verdad quieres compartir algo que cambia, ponlo en una caja de [`std/ref`](04-referencia-std.md#stdref).

### Aviso «cambia la lista 'x', que está en dos sitios»

La creaste en esa función, pero después le diste otro nombre o la guardaste en un `struct`, en otra lista o en un `Some`. No se copia: el cambio se ve en los dos sitios. Termina de llenarla antes de guardarla, o crea otra con la función que indica la nota.

También sale si se la pasaste a una función que la guarda, como `ui_el`, y después la cambias y usas lo que te devolvió. Si dice «que usa la función anónima de la línea N», esa función la leerá ya cambiada.

### Aviso «cambia la lista 'x', que puede haber guardado la función llamada en la línea N»

Le pasaste la lista a una función que te llegó en una variable, como `send`, y después la cambiaste. El compilador no sabe qué hace esa función: si la guardó, verá el cambio. Pásale la lista cuando ya esté llena, o cambia una copia:

```rust
let mut nuevos = list_add(pedidos, otro)
```

No avisa si la función devuelve un número, un texto o un `bool`, ni si su tipo no está escrito, como en `|enviar| enviar(xs)`. Tampoco si cambias la lista que ella te devolvió, que puede ser la misma que le diste.

### Aviso «el modelo de la app lleva una caja `Ref`»

`update` tiene que devolver un modelo nuevo, y `ref_set` cambia el que ya había. Guarda el valor en el modelo, sin caja: `veces: int` en vez de `veces: Ref<int>`. Si no se ve en pantalla, crea la caja en `init()` y úsala en `effect`.

«El estado del componente lleva una caja `Ref`» es lo mismo en un componente de [`std/part`](07-aplicaciones-de-gestion.md#stdpart). Si no se ve en pantalla, crea la caja fuera y pásala en los `props`.

### Aviso «se pierde el resultado»

- **«si falla, no se sabrá»**: la función devuelve un `Result` y nadie lo lee. Léelo con `match`. Si de verdad no importa, escribe `let _guardado = guardar()`.
- **«que no hace nada más»**: la función solo calcula, como `list_add` o `str_trim`. Guarda lo que devuelve o borra la línea.
- **«esta línea no hace nada»**: es un valor suelto. Suele ser una cuenta partida en dos líneas.

### Aviso «no se ejecuta nunca» o «no se usa nunca»

Hay líneas detrás de un `return`, un `break` o un `continue`, o un caso de `match` detrás de otro que acepta cualquier valor, como `_`. Pon `_` el último.

Los avisos no impiden compilar, salvo con el [modo estricto](05-comandos.md#modo-estricto), que `rtplus new` activa. `rtplus migrate` los reúne todos: mira [cómo pasar un programa antiguo](03-estado-y-render.md#pasar-un-programa-antiguo).

### Aviso «se declaró con 'mut', pero nunca cambia»

Sobra el `mut`. Escribe `let n = 3` en lugar de `let mut n = 3`, o deja que lo haga `rtplus migrate --write`. Si querías cambiarla, revisa por qué no ocurre.

### Aviso «'ui_keyed' usa una clave fija dentro de un bucle»

Todas las filas tendrían la misma clave y se confundirían al ordenar o borrar. Usa algo propio de cada una: `ui_keyed("${p.id}", ...)`.

### Avisos sobre `index.html` y `rt.toml`

En un proyecto con `rt.toml`, `build` y `dev` miran también si las piezas encajan. No detienen la compilación, ni siquiera con el modo estricto, y `check` no los muestra:

| Aviso | Qué hacer |
|---|---|
| `la aplicación busca '#app', pero no existe id="app"` | Pon en `index.html` el mismo `id` que recibe `app_run` |
| `no tiene 'export fn init()' ni 'main()'` | Añade la función de arranque: sin ella la página carga y no pasa nada |
| `importa 'std/kit', pero no llama a 'kit_start()'` | Llama a `kit_start()` al principio de `init`, o las piezas saldrán sin estilo |
| `el tema '...' está configurado en [css], pero el programa no llama a kit_start()` | Lo mismo: el tema lo aplica `kit_start()` |
| `usa './dist/' relativo junto con 'std/router'` | Escribe `/dist/` en `index.html`. Con `./`, al recargar en `/nuevo` no encuentra el programa |
| `declara '...' en [css] libs, pero no está enlazada` | Añade el `<link>` que dice la nota |

### «el símbolo ... es privado» o «el módulo ... no contiene»

```rust
module error_alias

import "std/json" as js

export fn nulo() -> str {
    js.json_stringify(js.Json::Null)
}
```

De la biblioteca estándar, solo `std/list`, `std/text`, `std/ref` y las funciones de `std/math` que no dependen de JavaScript admiten `as`. Importa los demás módulos sin alias.

### «el import ... sale de la carpeta del proyecto»

Con `rt.toml`, solo se importa lo que está en su carpeta. Copia el archivo dentro, o pon `rt.toml` en una carpeta que contenga los dos. También sale este error si la ruta pasa por un enlace simbólico que lleva fuera. Las demás reglas están en [Seguridad de los `import`](05-comandos.md#seguridad-de-los-import).

### «inserta HTML sin filtrar y necesita permiso»

`dom_set_html` y `cmd_set_html` pueden ejecutar código que venga en el texto. Usa `dom_set_text`, `cmd_set_text` o `std/ui`. Para vaciar un elemento, `dom_set_text("app", "")`. Si necesitas insertar HTML en el que confías, [da el permiso en `rt.toml`](05-comandos.md#seguridad).

`mem_load_*` y `mem_store_*` dan un error parecido: «accede a la memoria sin comprobaciones».

### «ya hay una exportación llamada»

Dos funciones con `export` no pueden tener el mismo nombre, tampoco si están en archivos distintos. Los nombres `memory` y los que empiezan por `__rt_` están reservados.

### «la función tiene 50001 variables»

Los navegadores admiten 50 000 por función, contando los parámetros y las que añade el compilador para sus cuentas. Suele pasar con código generado. Divide la función o guarda los datos en una lista. `rtplus check` no lo detecta; `build` y `test`, sí.

## Problemas al ejecutar

**La página se queda en blanco.** Abre la consola del navegador. Comprueba que:

- abres la página por `http://` y no con doble clic;
- los nombres de `index.html` coinciden con los de `dist/`: `main.rt` produce `main.wasm`, `main.mjs` y `main.start.js`;
- compilaste con `--js` o con `js = true` en `rt.toml`, si usaste `build`;
- tu función de arranque es `export fn init()`, sin parámetros;
- el selector que recibe `app_run`, como `"#app"`, existe en la página. Si no, no se pinta nada. En un proyecto, `build` y `dev` avisan: «la aplicación busca '#app', pero no existe».

**«la página no tiene ningún elemento con id 'total'».** Es un aviso, no un error: el programa sigue. Una función de [`std/dom`](18-uso-avanzado.md#stddom) que recibe el `id`, como `dom_set_text`, quiso cambiar un elemento que no existe. Revisa el `id` en la línea que indica y en `index.html`. Sale una vez por `id`, y no sale si tu programa crea el elemento antes de terminar lo que está haciendo. En la versión publicada solo dice un código, como `rt+: código 4F2-A91C3F:E`: [`rtplus error`](05-comandos.md#rtplus-error) te da la línea, pero no el `id`.

**La pantalla no cambia.** El dato no está en el modelo, o `update` cambia una lista en vez de devolver otra. Si usas `ui_render` sin `std/app`, falta llamarlo después de cambiar el estado.

**El campo de texto no se vacía.** Falta un mensaje que guarde en el modelo lo que se escribe. RT+ compara con la vista anterior, no con lo que hay en el campo.

**«hay más de un componente 'nota' con la clave '7' en el mismo sitio».** Dos componentes de [`std/part`](07-aplicaciones-de-gestion.md#stdpart) con el mismo nombre tienen la misma clave, y el programa se detiene. En una lista, usa el `id` de cada fila. Con [`std/combo`](07-aplicaciones-de-gestion.md#stdcombo), la clave es su `id`.

**«un componente no admite atributos ni eventos».** Se los pusiste a lo que devuelve `app_part`. Mételo dentro de otro elemento y pónselos a ese.

**Una prueba dejó de pasar al pulsar algo que no es un botón.** `test_click` mueve el foco como un navegador: el campo que lo tenía lo pierde antes del clic. Si al salir quitas lo que se iba a pulsar, el clic se pierde, y en el navegador también. Usa [`ui_keep_focus`](04-referencia-std.md#otros-eventos).

**La página muestra todo dos veces.** Usas `prerender` sin vaciar el contenedor. Mira [`rtplus prerender`](05-comandos.md#rtplus-prerender).

**«rt+ se detuvo en pedidos.rt:12:5: ...».** El programa hizo algo que no está permitido y RT+ lo paró antes de dar un dato falso. El mensaje dice el archivo, la línea, la columna y la causa. La versión publicada también se detiene, pero solo dice un código, como `rt+ se detuvo: código 4F2-A91C3F`: tradúcelo con [`rtplus error`](05-comandos.md#rtplus-error). Con `std/app`, la aplicación [sigue respondiendo](04-referencia-std.md#si-algo-falla).

| Causa | Qué pasó |
|---|---|
| El texto de tu `assert` o `panic` | No se cumplió el `assert` o se llegó al `panic` |
| `índice fuera de la lista` | Leíste o escribiste una posición que no existe. La primera es la 0. Con `wasm_gc = false` dice además cuál y cuántos elementos hay |
| `división entre cero` | `/` o `%` entre enteros con un 0 a la derecha. Si escribes el 0 tal cual, como `x / 0`, el error sale al compilar |
| `el resultado no cabe en 'int'` o `en 'i64'` | Un [entero se salió de su rango](#json-y-números) |
| `el decimal no cabe en 'int' o no es un número (NaN)` | Falló `x as int` o `x as i64` con un decimal |

Si el archivo empieza por `std/`, el fallo saltó dentro de la biblioteca: revisa los datos que le pasaste. Las versiones anteriores escribían `rt+ trap at 12:5`; si buscas ese texto en tus avisos, cámbialo.

**«rt+ se detuvo en pedidos.rt:12: demasiadas llamadas anidadas; la última, a 'total'».** Una función se llama a sí misma sin parar, o demasiadas veces. El mensaje dice cuál y la línea desde la que se llamó; en la versión publicada, un código. En Safari, la línea es la de la función. Mira [Recursión](#recursión).

**«rt+ se detuvo en pedidos.rt:12: sin memoria».** El programa ocupó todo lo que permite `max_memory`. La línea es donde se agotó; el gasto puede estar en otra parte. La versión publicada dice un código en lugar de la línea. Lo normal es que una lista crezca sin parar o que un bucle cree millones de textos en una sola llamada. Si de verdad necesita más, [sube el tope](05-comandos.md#memoria-máxima).

**«unreachable» o «divide by zero», sin archivo ni línea.** En un módulo que solo hace cuentas, sin listas, `assert`, `panic` ni nada del navegador, el error es el de WebAssembly. Así el `.wasm` sigue cargándose sin el puente.

**«la clase 'card' ya no es del kit».** Es un aviso, no un error. Las clases de `std/kit` empiezan ahora por `rt-`. Mira [cómo actualizar una app](11-css-y-rtplus.md#pasar-una-app-a-las-clases-con-prefijo).

**«la clase 'gastos-totla' no está en ningún .css del proyecto».** Es un aviso, no un error. Corrige el nombre, dale estilo o quita la clase. Si no necesita estilo, [ponla en `ignore`](11-css-y-rtplus.md#clases-sin-css).

**Un elemento del kit, un formulario o una tabla perdió su estilo.** Tu CSS usa una clase antigua, como `.btn` o `.table`. Añádele `rt-`.

**«atributo href no permitido».** Un enlace `javascript:`, `vbscript:` o `data:text/html`, un atributo que empieza por `on` o un `srcdoc` ejecutarían código, así que RT+ no los pone. Usa `ui_btn` o las funciones `ui_on_*`.

**«etiqueta script no permitida».** RT+ no crea elementos `script` ni `base`. Carga los scripts desde tu `index.html`.

**«Content Security Policy» en la consola.** La página usa algo que la política de seguridad no permite, como otro sitio, un `<style>` o un script escrito en la página. Con «Report Only» es solo un aviso. Mira [Política de seguridad](11-css-y-rtplus.md#política-de-seguridad-csp).

**Una petición a `/api/...` da 404 o 502 con `rtplus dev`.** Con 404, falta indicar tu servidor en `rt.toml`. Con 502, tu servidor no responde. Mira [Conectar con tu API](05-comandos.md#conectar-con-tu-api).

**«no se pudo crear la tarea: la política de seguridad no lo permite».** Tu servidor envía `trusted-types 'none'`. Cámbialo por `trusted-types rt-task`. Mira [Política de seguridad](11-css-y-rtplus.md#política-de-seguridad-csp).

**La página se congela durante un cálculo.** Hazlo en segundo plano con [`std/task`](07-aplicaciones-de-gestion.md#stdtask).

**«no se pudo ejecutar node».** `test` y `prerender` necesitan Node.js en el `PATH`.

**«no se pudo iniciar servidor».** El puerto está ocupado. Usa `--port` con otro número.

**No sé qué está pasando.** Pasa `debug` al cargar el programa y la consola mostrará cada llamada al navegador. Solo funciona con `rtplus dev` o `build --debug`:

```js
const { exports: app } = await loadRtModule("./dist/app.wasm", { debug: true });
```

Para mostrar tus propios mensajes, declara `import rt.console_log(texto: str)` y llama a `console_log("valor: ${n}")`.

## Límites conocidos

### Memoria

RT+ libera la memoria que ya no se usa. En el modo por defecto lo hace el navegador, menos con los textos: mira [WasmGC](#wasmgc). El resto de este apartado trata del modo [`wasm`](10-webassembly.md#cuándo-elegir-el-modo-wasm), con `wasm_gc = false`, que también libera los textos.

La limpieza ocurre entre un evento y el siguiente. Si el programa no tiene eventos, como una biblioteca que llamas desde JavaScript, la libera al acabar cada llamada. No tienes que hacer nada, pero hay casos en los que no ocurre:

- **Durante una llamada larga.** La limpieza espera a que tu función termine. Un bucle que crea millones de textos los conserva todos hasta el final.
- **Si el programa usa `arena_*`, `mem_load_*` o `mem_store_*`.** Entonces la memoria la gestionas tú y RT+ no limpia nada.
- **Si cargas el `.wasm` sin `loadRtModule`**, o si sustituyes las funciones de `rt` con `extraImports.rt`.
- **Si el programa no tiene eventos y exporta una variable global con un texto o una lista**, o si usas `m.instance`. JavaScript podría guardar esos datos sin que RT+ lo sepa. Exporta una función que los devuelva y llámala con `m.exports`.
- **Con lo que guarda JavaScript.** Mira [Llamar a tus funciones desde JavaScript](05-comandos.md#llamar-a-tus-funciones-desde-javascript).

El programa tiene un tope, 512 MB si no [indicas otro](05-comandos.md#memoria-máxima). Al llegar a él, la acción en curso se detiene con «sin memoria». Con `std/app`, la pantalla y el modelo vuelven a como estaban, la memoria se limpia y la aplicación sigue respondiendo.

- Tus datos pueden ocupar unas tres cuartas partes del tope; el resto lo reserva la limpieza.
- Cada cambio construye la pantalla nueva sin soltar la anterior. Si la pantalla por sí sola casi llena la memoria, ese cambio tampoco cabe: muestra menos filas o sube el tope.
- Si gestionas tú la memoria con `arena_*` y no la liberas, también te detendrás ahí.

La memoria reservada no baja, porque el navegador no permite devolverla, pero se vuelve a usar.

La limpieza ocurre de vez en cuando y tarda más cuantos más datos tengas. Con 10 000 filas dibujadas, el clic más lento llegó a 62 ms; si solo [dibujas las visibles](07-aplicaciones-de-gestion.md#tablas-largas-sin-páginas), no pasó de 20 ms salvo la primera vez. Para animar en cada fotograma, usa `std/canvas` o las funciones `cmd_*` en lugar de la vista.

### Pasar una app a la versión con permisos y tope de memoria

1. Ejecuta `rtplus check`. Si usas HTML sin filtrar o memoria directa, un error señala cada línea. Cámbiala o [da el permiso](05-comandos.md#seguridad).
2. Si tu aplicación maneja más de unos 380 MB de datos, sube `max_memory`.
3. Abre la aplicación con `rtplus dev` y mira la consola del navegador. Cada aviso de «Content Security Policy» es algo que la política bloquearía. No cambia nada hasta que lo decidas.
4. Cuando no quede ninguno, pon `csp = "strict"` en `rt.toml` y las mismas cabeceras en tu servidor.

### Recursión

Una función puede llamarse a sí misma millones de veces si la llamada es lo último que hace:

```rust
module recursion

fn contar(n: int, total: int) -> int {
    if n == 0 { total } else { contar(n - 1, total + 1) }
}

test "cuenta un millón sin desbordar" {
    assert(contar(1000000, 0) == 1000000, "un millón")
}
```

Si queda algo por hacer después, como en `1 + contar(n - 1)`, cada llamada ocupa pila y falla con unas 15 000. Lo mismo ocurre dentro de `json_stringify` y `json_parse` con datos anidados a miles de niveles.

Funciona en todos los [navegadores que admite RT+](10-webassembly.md) por defecto. Si necesitas otros más antiguos, pon `tail_calls = false` y `wasm_gc = false` en `[build]` de `rt.toml`: entonces esta función también falla con unas 15 000 llamadas.

### WasmGC

Es el modo por defecto. El navegador libera las listas, los `struct`, los `enum` y las funciones. **Los textos no**: los que crea el programa mientras funciona ocupan memoria hasta que se recarga la página, también los que solo se usan para dibujar.

En una aplicación pequeña no se nota. Importa si dibujas listas largas y la página pasa horas abierta. Medido en Chrome 159:

| Aplicación | Cada acción ocupa | Acciones hasta los 512 MB |
|---|---|---|
| Contador con 5 filas | 0,05 KB | Millones |
| Contador con 1000 filas | 8 KB | Unas 64 000 |
| Cambiar a la vez el texto de 1000 filas | 130 KB | Unas 4 000 |

En la segunda, cada clic solo suma uno, pero vuelve a crear las 1000 claves de `ui_keyed("${f.id}", ...)`.

Al llegar a [`max_memory`](05-comandos.md#memoria-máxima) sale «sin memoria». La pantalla se conserva, pero **la aplicación deja de responder hasta que se recarga**. En el modo `wasm`, en la misma prueba y con el mismo tope, siguió respondiendo.

Para evitarlo:

- Dibuja menos filas: páginas, o [solo las visibles](07-aplicaciones-de-gestion.md#tablas-largas-sin-páginas).
- Si la aplicación va a estar abierta todo el día con muchos datos, usa el otro modo:

```toml
[build]
wasm_gc = false
```

Los dos admiten toda la biblioteca y hacen las mismas comprobaciones. Mira [qué navegadores pide cada uno](10-webassembly.md).

### JSON y números

- `int` va de -2 147 483 648 a 2 147 483 647. Fuera de ese rango, `str_to_int` devuelve `None`. `json_parse` lee esos enteros como `Json::Big`, con `json_as_i64`; `json_as_int` devuelve `None`. Más allá de unos 9,2 × 10¹⁸, da `Err` para todo el documento: envía esos números como texto.
- Si `+`, `-`, `*` o el cambio de signo se salen del rango de `int` o de `i64`, el programa se detiene. Lo mismo ocurre con `n as int` si `n` es un `i64` que no cabe. Para sumas grandes usa `i64`; para mezclar bits, calcula en `i64` y recorta con `%` o `&`. En una constante, es un error de compilación.
- Al convertir un decimal en texto con `"${x}"` se conservan cuatro decimales. A partir de unos 9,2 × 10¹⁸ se escribe con exponente, como `1.5e+20`.
- Un decimal que no es un número se escribe `NaN`, y uno infinito, `Infinity`. En JSON los dos se escriben `null`.
- `json_stringify` escribe todas las cifras del decimal y `json_parse` las recupera iguales. Un decimal sin parte fraccionaria, como `3.0`, se escribe `3` y se lee como entero; `json_as_float` acepta los dos.
- `json_parse` lee `1e5` como decimal. Los números que JSON no admite, como `007` o `1.`, dan `Err`.
- Con `str_to_float`, leer un decimal de más de 15 cifras o con un exponente muy grande puede variar en la última cifra.
- `json_parse` devuelve `Err` si un texto lleva un escape que JSON no admite, como `\x`.

### Texto

`str_len`, `str_slice` y `str_index_of` cuentan bytes. Una letra con tilde ocupa dos y un emoji cuatro. No cortes un texto en una posición fija si puede llevar tildes.

### Comparar valores

`==` y `!=` comparan el contenido, también en `struct`, `enum`, `Option`, `Result`, tuplas y listas:

```rust
module comparar

enum Filtro { Todas, Hechas, Etiqueta(str) }

test "se compara el contenido" {
    assert(Filtro::Etiqueta("casa") == Filtro::Etiqueta("casa"), "misma etiqueta")
    assert([1, 2] != [1, 2, 3], "listas distintas")
}
```

Una lista larga se recorre entera, así que comparar cuesta más cuantos más datos haya. No se pueden comparar funciones ni valores que las contengan, como un `VNode`: es un error de compilación.

Las cajas de `std/ref` son la excepción: `==` pregunta si son la misma caja, sin mirar lo que guardan.

### Diferencias con `--debug`

`rtplus dev` y `build --debug` añaden lo que falta en los archivos que publicas:

- Los nombres de las funciones y variables, que hacen los archivos más grandes.
- La opción `debug` del puente.
- Cargar el programa en Node.js con la ruta de un archivo. Sin `--debug`, pasa los bytes: `loadRtModule(fs.readFileSync("app.wasm"))`.

Los `assert`, los índices de las listas y los enteros se comprueban siempre (tanto en `wasm` como en `wasm-gc`). Lo que cambia es el mensaje: `--debug` dice el archivo, la línea y la causa, y la versión publicada, un [código](05-comandos.md#rtplus-error).

### Otros

- `ui_input` solo crea campos de texto. Para otros elementos usa `ui_el_attrs` y las funciones `ui_on_*`.
- Una casilla hecha con `ui_el_attrs` cambia cuando cambia su atributo `checked`. `ui_checkbox` además deshace un clic que tu programa no acepte.
- `http_get`, `http_request` y `http_post_*` solo dan el código de un error. Para leer el cuerpo o las cabeceras usa `http_send`.
- `std/http` no permite cancelar una petición ni poner un tiempo límite. Usa [`std/api`](07-aplicaciones-de-gestion.md#stdapi).
- `table_view` dibuja todas las filas de la página. Usa páginas de unas 100 filas como mucho, o [`table_state_scroll`](07-aplicaciones-de-gestion.md#tablas-largas-sin-páginas) para dibujar solo las que se ven.
- `std/form` no incluye subida de archivos.

Volver al [índice](README.md)
