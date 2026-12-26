# 22. Programar con ayuda de una IA

> **En pocas palabras.** Dale a la IA lo que muestra `rtplus guide`, pide una cosa cada vez, ejecuta `rtplus test` y pruébalo tú antes de seguir.

Una IA como Claude, ChatGPT o Gemini puede escribir RT+ por ti. Este capítulo explica cómo pedírselo, cómo saber si lo que te da funciona y qué hay que revisar siempre, aunque no leas código.

Antes, haz [Empezar desde cero](21-empezar-desde-cero.md): necesitas `rtplus` instalado y saber abrir la terminal.

## Lo primero: la IA no conoce RT+

RT+ es un lenguaje joven. La IA ha leído millones de páginas de JavaScript o Rust y muy pocas de RT+, o ninguna. Si le pides RT+ sin más, **se lo inventa**: escribe algo que parece correcto y no funciona.

Se arregla dándole la guía. RT+ trae una, hecha para esto:

```bash
rtplus guide
```

Muestra el lenguaje resumido y una aplicación completa. Ocupa pocas páginas, así que cabe en cualquier conversación. Para guardarla en un archivo que puedas adjuntar:

```bash
rtplus guide > guia-rtplus.txt
```

Para algo concreto, como tablas o formularios, dale también la guía de ese módulo:

```bash
rtplus guide form
```

| Si tu app necesita | Dale además |
|---|---|
| Formularios con comprobaciones | `rtplus guide form` |
| Tablas que se ordenan y buscan | `rtplus guide table` |
| Botones, menús y avisos ya diseñados | `rtplus guide kit` |
| Guardar datos en el navegador | `rtplus guide storage` |
| Hablar con un servidor | `rtplus guide api` |
| Fechas | `rtplus guide date` |

## Dos formas de trabajar

| | En un chat | En tu carpeta |
|---|---|---|
| Qué es | Copias y pegas entre la web de la IA y tu editor | Un asistente que lee y cambia tus archivos |
| Ejemplos | La web de Claude, ChatGPT o Gemini | Claude Code, Cursor, Copilot |
| Quién compila | Tú | El asistente, si se lo permites |
| Para empezar | Lo más sencillo | Más cómodo si vas a hacer varias cosas |

**En un chat**, adjunta `guia-rtplus.txt` al empezar cada conversación.

**En tu carpeta**, escribe las reglas una vez en un archivo que el asistente lee solo. Muchos usan `AGENTS.md`; Claude Code usa `CLAUDE.md`. Créalo junto a `rt.toml` con este texto:

```text
Este proyecto está escrito en RT+, un lenguaje que probablemente no conoces.

Antes de escribir código:
- Ejecuta `rtplus guide` y léelo entero.
- Para cada módulo de std que uses, ejecuta `rtplus guide <módulo>`.
- No inventes funciones. Si no sale en la guía, no existe.

Después de cada cambio:
- Ejecuta `rtplus check` y `rtplus test`, y arregla lo que falle.
- No des nada por terminado si alguno falla.
- No borres ni cambies una prueba para que pase, sin preguntarme antes.

Reglas del proyecto:
- El estado va en el modelo de std/app. Nada de variables globales `mut`.
- La red y el almacenamiento van en `effect`.
- No escribas claves ni contraseñas en el código.
- Haz cambios pequeños y explícame cada uno en una frase, sin tecnicismos.
```

## El método: pasos pequeños

1. **Describe** lo que quieres con tus palabras.
2. **Pide una sola cosa.** Primero que se vea; luego que haga algo; luego que guarde.
3. **Comprueba** con `rtplus check` y `rtplus test`.
4. **Pruébalo tú** en el navegador, también haciendo cosas raras: dejar vacío un campo, escribir letras donde va un número, pulsar dos veces.
5. **Guarda una copia** cuando funcione. Después, el siguiente paso.

El error más caro es pedir diez cosas a la vez. Si falla, no sabrás cuál fue.

> **Guardar copias.** Lo más sencillo es copiar la carpeta entera con otro nombre, como `mi_app_funciona`. Lo habitual entre programadores es `git`, que guarda cada versión y permite volver atrás. Puedes pedirle a la IA que te lo prepare y te enseñe las dos órdenes que usarás.

## Cómo pedir bien

Una IA rellena lo que no le dices. Cuanto menos digas, más inventa.

| En lugar de | Escribe |
|---|---|
| «Hazme una app de gastos» | «Una página con un campo de concepto, uno de importe y un botón Añadir. Debajo, la lista de gastos y el total» |
| «No funciona» | El error completo, copiado, y qué hiciste antes de que saliera |
| «Hazlo bonito» | «Más espacio entre botones, el total en grande y el botón Borrar en rojo» |
| «Arregla todo» | «Arregla solo el primer error. No cambies nada más» |

Una buena petición dice cuatro cosas: **qué se ve, qué se puede hacer, qué pasa en los casos raros y qué no quieres**.

## Peticiones para copiar

Cambia lo que va entre corchetes.

**Crear una aplicación**

```text
Te adjunto la guía de RT+. Úsala como única referencia: si una función no
está ahí, no la uses.

Quiero una aplicación que [para qué sirve].
Se ve: [título, campos, botones, listas].
Se puede: [cada cosa que hace una persona].
Casos raros: [campo vacío, número negativo, lista sin nada].

Usa std/app. Dame el archivo src/main.rt completo, con bloques `test` que
comprueben cada cosa que se puede hacer y los casos raros.
Antes de escribir, dime en una lista corta qué has entendido.
```

**Añadir algo**

```text
Este es mi src/main.rt, que funciona: [pega el archivo].

Añade solo esto: [una cosa].
No cambies lo demás ni las pruebas que ya hay. Añade una prueba para lo nuevo.
Dime qué partes has tocado: modelo, mensajes, update o view.
```

**Arreglar un error**

```text
Al ejecutar `rtplus check` sale esto: [pega el mensaje completo].
Este es el archivo: [pega el archivo].

Arregla el primer error. Haz caso a la línea «nota:», si la hay.
Explícame en una frase cuál era la causa.
```

**Entender lo que tengo**

```text
Explícame este programa como a alguien que no programa: [pega el archivo].
Empieza por qué guarda el modelo y qué mensajes hay. Después, di qué pasa,
paso a paso, cuando pulso [un botón].
```

**Revisar antes de publicar**

```text
Revisa este programa antes de publicarlo: [pega el archivo].
Busca claves o datos personales escritos en el código, permisos que solo se
comprueban en la página, y errores que el usuario no llegaría a ver.
Para cada problema di la línea, qué puede pasar y cómo arreglarlo.
No cambies nada todavía.
```

## Un ejemplo completo

La petición:

```text
Te adjunto la guía de RT+. Quiero una página para repartir la cuenta de un
restaurante.
Se ve: un campo para el total, botones de propina (0, 10, 15 y 20 %), el número
de personas y lo que paga cada una.
Se puede: escribir el total, elegir la propina, añadir y quitar personas.
Casos raros: si el total está vacío o no es un número, pide que lo escriban.
Nunca menos de una persona. Redondea hacia arriba, para que no falte dinero.
Usa std/app e incluye pruebas.
```

Un resultado correcto:

```rust
module propina

import "std/app"
import "std/list"
import "std/test"

struct Modelo {
    cuenta: str,
    porcentaje: int,
    personas: int,
}

enum Msg {
    EscribirCuenta(str),
    ElegirPorcentaje(int),
    MasPersonas,
    MenosPersonas,
}

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::EscribirCuenta(texto) => Modelo { ..m, cuenta: texto },
        Msg::ElegirPorcentaje(p) => Modelo { ..m, porcentaje: p },
        Msg::MasPersonas => Modelo { ..m, personas: m.personas + 1 },
        Msg::MenosPersonas => if m.personas > 1 { Modelo { ..m, personas: m.personas - 1 } } else { m },
    }
}

// Lo que paga cada persona, sin decimales y redondeado hacia arriba.
fn por_persona(cuenta: int, porcentaje: int, personas: int) -> int {
    let total = cuenta + cuenta * porcentaje / 100
    (total + personas - 1) / personas
}

fn resultado(m: Modelo) -> str {
    match str_to_int(str_trim(m.cuenta)) {
        Some(n) if n > 0 and n <= 1000000 => "Cada persona paga ${por_persona(n, m.porcentaje, m.personas)}",
        _ => "Escribe el total de la cuenta, sin decimales.",
    }
}

fn boton_porcentaje(m: Modelo, p: int, send: fn(Msg)) -> VNode {
    ui_btn(if m.porcentaje == p { "elegido" } else { "" }, "${p} %", || send(Msg::ElegirPorcentaje(p)))
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        ui_leaf("h1", "", "Repartir la cuenta"),
        ui_input("", "Total de la cuenta", m.cuenta, |t| send(Msg::EscribirCuenta(t)), |_tecla| {}),
        ui_leaf("h2", "", "Propina"),
        ui_el("div", "opciones", list_map([0, 10, 15, 20], |p| boton_porcentaje(m, p, send))),
        ui_leaf("h2", "", "Personas: ${m.personas}"),
        ui_btn("", "Quitar una", || send(Msg::MenosPersonas)),
        ui_btn("", "Añadir una", || send(Msg::MasPersonas)),
        ui_leaf("p", "resultado", resultado(m)),
    ])
}

export fn init() {
    app_run("#app", Modelo { cuenta: "", porcentaje: 10, personas: 2 }, update, view)
}

test "la cuenta" {
    assert(por_persona(1000, 10, 2) == 550, "1000 más 10 %, entre dos")
    assert(por_persona(100, 0, 3) == 34, "redondea hacia arriba")
}

test "la pantalla" {
    init()
    assert(test_text(".resultado") == "Escribe el total de la cuenta, sin decimales.", "aún no hay total")
    test_type("Total de la cuenta", "1000")
    assert(test_text(".resultado") == "Cada persona paga 550", "con 10 % y dos personas")
    test_click("20 %")
    test_click("Añadir una")
    assert(test_text(".resultado") == "Cada persona paga 400", "con 20 % y tres personas")
    test_type("Total de la cuenta", "abc")
    assert(test_text(".resultado") == "Escribe el total de la cuenta, sin decimales.", "un texto no es un total")
}
```

![La página para repartir la cuenta](img/propina.png)

El aspecto sale de un archivo `estilos.css`, como en [Empezar desde cero](21-empezar-desde-cero.md#cambio-4-el-aspecto).

### Cómo revisarlo sin ser programador

No hace falta entender cada línea. Busca las cuatro partes y compáralas con lo que pediste:

| Mira | Pregúntate | En el ejemplo |
|---|---|---|
| `struct Modelo` | ¿Guarda todo lo que puede cambiar? | El total, la propina y las personas |
| `enum Msg` | ¿Está cada cosa que se puede hacer? ¿Sobra alguna? | Escribir, elegir, más y menos |
| `update` | ¿Están los casos raros? | `if m.personas > 1` impide bajar de una |
| Los `test` | ¿Comprueban lo que pediste, con números que puedes calcular tú? | 1000 más 10 %, entre dos, son 550 |

**Las pruebas son lo más útil para ti.** Se leen casi como frases, y `rtplus test` dice si se cumplen. Haz tú la cuenta de alguna: una IA puede equivocarse en el programa y en la prueba a la vez.

Un resultado puede funcionar y tener límites que no pediste. Este no admite decimales ni más de un millón. Pregunta siempre: «¿qué casos no cubre?».

## Señales de que se lo está inventando

| Si ves en el código | Viene de | En RT+ es |
|---|---|---|
| `&&`, `\|\|` entre condiciones, `!listo` | JavaScript, Rust | `and`, `or`, `not listo` |
| `null`, `undefined` | JavaScript | `None`, dentro de un `Option` |
| `lista.map(...)`, `lista.push(...)` | JavaScript | `list_map(lista, ...)`, `list_add(lista, ...)` |
| `useState`, `<div>` dentro del programa | React | El modelo de `std/app` y `ui_el` |
| `print(...)`, `console.log(...)` | Python, JavaScript | `console_log`, que hay que [importar](08-el-lenguaje.md#probar-lo-que-escribes) |
| `let mut` fuera de una función | Rust | Un campo del modelo |

Si aparece alguna, no la arregles a mano: la IA no está usando la guía. Dásela otra vez y pide que reescriba el archivo.

No todo lo raro es un error. `|| send(Msg::Sumar)`, con las barras al principio, sí es RT+.

## Cuando la IA se atasca

A veces arregla un error y crea otro, una y otra vez. No insistas:

1. **Vuelve a la última copia que funcionaba.** Seguir encima de algo roto lo empeora.
2. **Empieza una conversación nueva**, con la guía y el archivo bueno. Las largas acumulan ideas equivocadas.
3. **Pide menos.** Divide el cambio en dos.
4. **Dale un ejemplo que funcione**, como una [receta](20-recetas.md) o el [programa completo de tareas](02-tutorial-lista-de-tareas.md#programa-completo).
5. **Busca el mensaje** en [Errores comunes](14-errores-comunes.md).

Si propone apagar una comprobación, desconfía. Son señales de que tapa el problema:

- Quitar `strict = true` de `rt.toml`, o usar `--no-strict`.
- Borrar una prueba, o cambiar el resultado que espera.
- Añadir `allow = ["html"]` o `allow = ["memory"]`, o poner `csp = "off"`.

## Lo que revisas siempre tú

El compilador encuentra errores de escritura y de tipos. **No sabe si tu aplicación es segura ni si hace lo que querías.** Antes de publicar:

- **Sin claves en el programa.** Todo lo que está en la página se puede descargar y leer. Una contraseña o la clave de un servicio de pago van en un servidor, nunca en RT+.
- **Los permisos, en el servidor.** Ocultar un botón no protege nada: quien sepa hacerlo puede enviar la petición igualmente.
- **Cuidado con lo que pegas en un chat.** No compartas claves ni datos reales de clientes. Inventa unos de ejemplo.
- **Lo guardado en el navegador no es una copia de seguridad.** Está solo en ese equipo, y se pierde al borrar los datos del navegador.
- **Con dinero, salud o datos personales, pide a una persona que sepa que lo revise.** Una IA puede equivocarse con total seguridad en el tono.

## Lista rápida

- [ ] Le di `rtplus guide` a la IA
- [ ] Pedí una sola cosa
- [ ] `rtplus check` dice OK
- [ ] `rtplus test` no tiene ningún fallo
- [ ] Probé los casos raros en el navegador
- [ ] Guardé una copia
- [ ] No hay claves ni datos reales en el código

Para publicar, sigue [Publicar](02-tutorial-lista-de-tareas.md#publicar) y [Qué se publica](05-comandos.md#qué-se-publica).
