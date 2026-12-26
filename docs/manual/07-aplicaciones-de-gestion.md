# 7. Aplicaciones de gestión

> **En pocas palabras.** Las piezas para una aplicación de trabajo: entrar con usuario, formularios que comprueban lo que se escribe, tablas, permisos y conexión con un servidor. Haz antes los dos tutoriales, y luego lee solo la pieza que necesites.

Este capítulo reúne lo que necesita una herramienta interna: acceso, permisos, rutas, llamadas a tu API, formularios, tablas, diálogos, idiomas, archivos y componentes. Todo se combina con [`std/app`](04-referencia-std.md#stdapp). Para verlo paso a paso, haz antes el [tutorial de la app de gastos](09-tutorial-gastos.md).

El ejemplo completo está en [`examples/envios`](../../examples/envios/): envíos, clientes, facturas con adjuntos, usuarios y ajustes, en dos idiomas y con pruebas de pantalla. Para verlo, arranca su servidor de demostración:

```bash
node examples/envios/server.mjs
```

En otra terminal:

```bash
rtplus dev examples/envios/envios.rt
```

Abre `http://localhost:8080` y entra con `eva@ejemplo.com` (administración), `ana@ejemplo.com` (operación) o `luis@ejemplo.com` (solo consulta). La contraseña de los tres es `demo`.

## Un formulario completo

```rust
module alta

import "std/api"
import "std/app"
import "std/form"
import "std/test"

struct Modelo { form: Form, aviso: str }

enum Msg {
    Campo(FormMsg),
    Enviar,
    Respuesta(Result<Json, ApiError>),
}

fn reglas() -> [FormRule] {
    [
        rule_required("nombre", "Escribe el nombre"),
        rule_email("correo", "Escribe un correo como ana@empresa.com"),
    ]
}

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Campo(x) => Modelo { ..m, form: form_update(m.form, reglas(), x) },
        Msg::Enviar => Modelo { form: form_submit(m.form, reglas()), aviso: "" },
        Msg::Respuesta(Ok(_)) => Modelo { form: form_saved(m.form), aviso: "Guardado" },
        Msg::Respuesta(Err(ApiError::Invalid(campos))) => Modelo { ..m, form: form_failed(m.form, campos) },
        Msg::Respuesta(Err(_)) => Modelo { form: form_failed(m.form, []), aviso: "No se pudo guardar" },
    }
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    let campo = |x: FormMsg| send(Msg::Campo(x))
    ui_el("main", "", [
        form_view(m.form, "alta", || send(Msg::Enviar), [
            form_input(m.form, "nombre", "Nombre", [], campo),
            form_input(m.form, "correo", "Correo", [ui_attr("type", "email")], campo),
            ui_btn("", "Guardar", || {}),
        ]),
        VNode { ..ui_leaf("p", "aviso", m.aviso), attrs: [ui_attr("role", "status")] },
    ])
}

fn effect(m: Modelo, msg: Msg, send: fn(Msg)) {
    match msg {
        Msg::Enviar => if m.form.sending {
            let cuerpo = Json::Obj([json_entry("nombre", Json::Str(form_value(m.form, "nombre")))])
            let _c = api_send(api_new("/api"), "POST", "/clientes", cuerpo, |r| send(Msg::Respuesta(r)))
        } else {
            match form_first_error(m.form) {
                Some(id) => dom_focus(id),
                None => {},
            }
        },
        _ => {},
    }
}

export fn init() {
    let vacio = form_new("alta", [form_field("nombre", ""), form_field("correo", "")])
    let _send = app_run_fx("#app", Modelo { form: vacio, aviso: "" }, update, view, effect)
}

test "exige el nombre y muestra el error del servidor" {
    init()
    test_click("Guardar")
    assert(test_text("#alta-nombre-error") == "Escribe el nombre", "error")
    assert(test_focused() == "#alta-nombre", "foco en el primer error")

    test_http("POST", "/api/clientes", 422, "{\"errors\":{\"nombre\":\"Ya existe\"}}")
    test_type("Nombre", "Ana")
    test_key("Nombre", "Enter")
    test_wait(0)
    assert(test_text("#alta-nombre-error") == "Ya existe", "error del servidor")
}
```

## std/api

Cliente para una API que habla JSON. Incluye `std/json` y `std/time`.

| Función | Efecto |
|---|---|
| `api_new(base: str) -> Api` | Cliente con 15 s de límite y 2 reintentos |
| `api_get(api: Api, path: str, on_done: fn(Result<Json, ApiError>)) -> ApiCall` | Lee. Si falla la red o el servidor da 502, 503 o 504, lo intenta otra vez |
| `api_send(api: Api, method: str, path: str, body: Json, on_done: ...) -> ApiCall` | Escribe. No se repite sola, para no hacer lo mismo dos veces. `Json::Null` es sin cuerpo |
| `api_cancel(call: ApiCall)` | Cancela. No se llama a `on_done` |
| `api_latest() -> ApiLatest` y `api_replace(latest, call)` | Al empezar una petición cancela la anterior. Úsalo en búsquedas |
| `api_stop(latest: ApiLatest)` | Cancela la que esté en marcha, por ejemplo al cambiar de página |

Cambia los campos con `Api { ..api_new("/api"), timeout_ms: 5000 }`:

| Campo | Contenido |
|---|---|
| `headers: [JsonEntry]` | Cabeceras de todas las peticiones: `[json_entry("X-Oficina", Json::Str("norte"))]` |
| `timeout_ms: int` | Límite de cada intento; `0` es sin límite |
| `retries: int` | Intentos extra de `api_get`. Espera 300 ms, 600 ms... |
| `on_expired: fn()` | Se llama con cada 401 |

`ApiError` dice qué pasó: `Offline`, `Timeout`, `Expired` (401), `Forbidden` (403), `Invalid([FieldError])`, `Status(código, cuerpo)` o `BadJson(motivo)`.

`Invalid` sale de una respuesta 400 o 422 con esta forma. También vale `errores`, y una lista de textos en cada campo:

```json
{ "errors": { "correo": "Ya está en uso" } }
```

## std/auth

Guarda la sesión en una cookie `HttpOnly` que ponga tu servidor. JavaScript no puede leerla, así que un fallo de seguridad en la página no la revela. No guardes tokens en `localStorage`.

`Session<U>` es `Checking` (aún no se sabe), `Guest` o `Active(usuario)`, con tu propio tipo de usuario. `decode` lo lee del JSON.

| Función | Efecto |
|---|---|
| `session_load<U>(api, path, decode, on_done: fn(Result<Session<U>, ApiError>))` | Pregunta con GET si hay sesión. Un 401 da `Guest` |
| `session_open<U>(api, path, body, decode, on_done: fn(Result<U, ApiError>))` | Entra con POST. `Expired` significa datos incorrectos |
| `session_close(api, path, on_done: fn(Result<Json, ApiError>))` | Sale con DELETE |
| `session_user<U>(s: Session<U>) -> Option<U>` | El usuario, si lo hay |
| `auth_can(grants: [str], wanted: str) -> bool` | ¿Está el permiso en la lista? `envios.*` vale por todos los de envíos, y `*` por todos |

Ocultar un botón a quien no tiene permiso es una ayuda, no una protección. El servidor debe comprobarlo siempre, igual que los datos de cada formulario.

### Ejemplo de inicio de sesión

```rust
module acceso

import "std/app"
import "std/auth"
import "std/form"
import "std/test"

json struct Usuario { nombre: str, permisos: [str] }

struct Modelo { sesion: Session<Usuario>, form: Form, aviso: str }

enum Msg {
    Cargada(Result<Session<Usuario>, ApiError>),
    Campo(FormMsg),
    Entrar,
    Entro(Result<Usuario, ApiError>),
    Salir,
    Salio(Result<Json, ApiError>),
}

fn leer_usuario(j: Json) -> Option<Usuario> {
    match usuario_from_json(j) {
        Ok(u) => Some(u),
        Err(_) => None,
    }
}

fn reglas() -> [FormRule] {
    [rule_required("correo", "Escribe tu correo"), rule_required("clave", "Escribe tu contraseña")]
}

fn form_vacio() -> Form {
    form_new("acceso", [form_field("correo", ""), form_field("clave", "")])
}

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Cargada(Ok(s)) => Modelo { ..m, sesion: s },
        Msg::Cargada(Err(_)) => Modelo { ..m, sesion: Session<Usuario>::Guest, aviso: "No hay conexión" },
        Msg::Campo(x) => Modelo { ..m, form: form_update(m.form, reglas(), x) },
        Msg::Entrar => Modelo { ..m, form: form_submit(m.form, reglas()), aviso: "" },
        Msg::Entro(Ok(u)) => Modelo { sesion: Session<Usuario>::Active(u), form: form_vacio(), aviso: "" },
        Msg::Entro(Err(ApiError::Expired)) => Modelo { ..m, form: form_failed(m.form, []), aviso: "Correo o contraseña incorrectos" },
        Msg::Entro(Err(_)) => Modelo { ..m, form: form_failed(m.form, []), aviso: "No se pudo entrar" },
        Msg::Salir => m,
        Msg::Salio(Ok(_)) => Modelo { ..m, sesion: Session<Usuario>::Guest },
        Msg::Salio(Err(_)) => Modelo { ..m, aviso: "No se pudo cerrar la sesión" },
    }
}

fn entrada(m: Modelo, send: fn(Msg)) -> VNode {
    let campo = |x: FormMsg| send(Msg::Campo(x))
    form_view(m.form, "", || send(Msg::Entrar), [
        form_input(m.form, "correo", "Correo", [ui_attr("type", "email"), ui_attr("autocomplete", "username")], campo),
        form_input(m.form, "clave", "Contraseña", [ui_attr("type", "password"), ui_attr("autocomplete", "current-password")], campo),
        ui_btn("", "Entrar", || {}),
    ])
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    let pagina = match m.sesion {
        Session::Checking => ui_keyed("cargando", ui_leaf("p", "", "Cargando...")),
        Session::Guest => ui_keyed("entrada", entrada(m, send)),
        Session::Active(u) => ui_keyed("inicio", ui_el("section", "", [
            ui_leaf("h1", "", "Hola, ${u.nombre}"),
            ui_btn("", "Salir", || send(Msg::Salir)),
        ])),
    }
    let aviso = VNode { ..ui_leaf("p", "aviso", m.aviso), attrs: [ui_attr("role", "alert")] }
    ui_el("main", "", [aviso, pagina])
}

fn effect(m: Modelo, msg: Msg, send: fn(Msg)) {
    let api = api_new("/api")
    match msg {
        Msg::Entrar => if m.form.sending {
            let datos = Json::Obj([
                json_entry("correo", Json::Str(form_value(m.form, "correo"))),
                json_entry("clave", Json::Str(form_value(m.form, "clave"))),
            ])
            session_open(api, "/sesion", datos, leer_usuario, |r| send(Msg::Entro(r)))
        },
        Msg::Salir => session_close(api, "/sesion", |r| send(Msg::Salio(r))),
        _ => {},
    }
}

export fn init() {
    let inicio = Modelo { sesion: Session<Usuario>::Checking, form: form_vacio(), aviso: "" }
    let send = app_run_fx("#app", inicio, update, view, effect)
    session_load(api_new("/api"), "/sesion", leer_usuario, |r| send(Msg::Cargada(r)))
}

test "entra y sale" {
    test_http("GET", "/api/sesion", 401, "")
    init()
    test_wait(0)
    test_type("Correo", "ana@ejemplo.com")
    test_type("Contraseña", "mala")
    // Dos respuestas para la misma dirección: se usan en orden.
    test_http("POST", "/api/sesion", 401, "")
    test_http("POST", "/api/sesion", 200, "{\"nombre\":\"Ana\",\"permisos\":[]}")
    test_click("Entrar")
    test_wait(0)
    assert(test_text(".aviso") == "Correo o contraseña incorrectos", "avisa")

    test_click("Entrar")
    test_wait(0)
    assert(test_text("h1") == "Hola, Ana", "entra")

    test_http("DELETE", "/api/sesion", 200, "{}")
    test_click("Salir")
    test_wait(0)
    assert(test_count("form") == 1, "vuelve al acceso")
}
```

Tu servidor necesita tres respuestas en `/api/sesion`: GET devuelve el usuario o 401, POST comprueba los datos y pone la cookie, y DELETE la borra.

## Rutas con parámetros y acceso

En `std/router`:

| Función | Resultado |
|---|---|
| `route_match(pattern: str, path: str) -> Option<[RouteParam]>` | `/envios/:id` acepta `/envios/7`. `*` al final acepta el resto |
| `route_param(params: [RouteParam], name: str) -> str` | Valor de un parámetro, ya descodificado |
| `route_is(pattern: str, path: str) -> bool` | ¿Coincide? |
| `route_guard(path: str, signed_in: bool, open: [str], login: str) -> str` | La misma ruta, o la de acceso si falta la sesión. `open` son las rutas públicas |
| `route_back(path: str, home: str) -> str` | Tras entrar, la ruta que se pidió. Solo acepta rutas de tu sitio |
| `router_query(path: str, key: str) -> Option<str>` | Parámetro de la dirección, descodificado |
| `router_replace(path: str)` | Cambia la ruta sin añadir una entrada al historial |
| `url_encode(s: str) -> str`, `url_decode(s: str) -> str` | Texto para poner en una dirección, y al revés |

El orden importa: comprueba `/envios/nuevo` antes que `/envios/:id`.

## std/form

El `Form` va en tu modelo y tiene un campo de texto por dato. Incluye `std/ui`, `std/api` y `std/text`.

| Función | Efecto |
|---|---|
| `form_new(id: str, fields: [FormField]) -> Form`, `form_field(name, value)` | Lo crea |
| `form_update(f, rules, msg: FormMsg) -> Form` | Aplica lo que escribe la persona |
| `form_submit(f, rules) -> Form` | Muestra todos los errores. Si no hay, `sending` pasa a `true`: envía entonces |
| `form_busy(f) -> bool` | ¿Se está enviando, o [espera al servidor](#comprobar-un-campo-con-el-servidor) para hacerlo? Para `kit_submit` |
| `form_saved(f) -> Form` | Se guardó: ya no hay cambios pendientes |
| `form_failed(f, errors: [FieldError]) -> Form` | Falló: reparte los errores del servidor |
| `form_other_errors(f, errors) -> [str]` | Errores que no son de ningún campo |
| `form_value(f, name) -> str`, `form_set(f, name, value) -> Form` | Lee y cambia un valor |
| `form_dirty(f) -> bool` | ¿Hay cambios sin guardar? |
| `form_warn_unsaved(on: bool)` | El navegador pregunta antes de cerrar o recargar |
| `form_first_error(f) -> Option<str>` | `id` del primer campo con error, para `dom_focus` |
| `form_id(f, "correo") -> str` | `id` de un campo, para `dom_focus` |
| `form_valid(f) -> bool`, `form_error(f, "correo") -> str` | ¿Ningún campo tiene error? El error de un campo, o `""` |
| `form_check(f, rules) -> Form` | Vuelve a comprobar las reglas. Úsala si cambias el formulario sin pasar por `form_update` |

El error de un campo aparece al salir de él o al enviar, no mientras se escribe por primera vez.

**Reglas**: `rule_required`, `rule_length(campo, min, max, msg)`, `rule_int(campo, min, max, msg)`, `rule_email`, `rule(campo, msg, |v| ...)` y `rule_with_form(campo, msg, |v, f| ...)`, que puede mirar otros campos. Todas menos `rule_required` y las tuyas aceptan un campo vacío.

### Comprobar un campo con el servidor

Algunas cosas solo las sabe el servidor, como si un correo ya está en uso. `rule_api` lo pregunta al salir del campo. Va en la misma lista que las demás reglas:

```rust
fn reglas() -> [FormRule] {
    [
        rule_required("correo", "Escribe el correo"),
        rule_email("correo", "Escribe un correo como ana@empresa.com"),
        rule_api("correo", "Ese correo ya está en uso", "/correos/libre?correo=", |j| json_bool(j, "libre")),
    ]
}
```

La dirección se completa con el valor del campo, ya codificado. La función recibe la respuesta y dice si el valor se puede usar.

Las peticiones las hace `form_effect`. Llámala al final de `effect`, después de cualquier mensaje y con las mismas reglas que en `update`. **Si falta, el campo se queda en «Comprobando…» y el formulario no se envía**:

```rust
fn effect(m: Modelo, msg: Msg, send: fn(Msg)) {
    match msg {
        // ... lo de siempre: con `Msg::Enviar`, envía si `m.form.sending`
        _ => {},
    }
    form_effect(m.form, reglas(), api_new("/api"), |x| send(Msg::Campo(x)), || send(Msg::Enviar))
}
```

| Función | Efecto |
|---|---|
| `rule_api(field: str, msg: str, path: str, ok: fn(Json) -> bool) -> FormRule` | Regla que pregunta al servidor en `path`. `ok` lee la respuesta y dice si vale |
| `form_effect(f, rules, api: Api, send: fn(FormMsg), submit: fn())` | Pide lo que falta y cancela lo que ya no sirve. `submit` repite el mensaje de enviar |
| `form_checking(f, name: str) -> bool` | ¿Espera ese campo una respuesta? |

- **Cuándo pregunta**: al salir del campo, y al enviar si aún no se hizo. No pregunta si está vacío, si otra regla ya falla, si tiene el valor guardado o si ese valor ya se comprobó.
- **Al enviar**: si faltan respuestas, el formulario espera y se envía solo cuando llegan todas. Si una es negativa, o si se cambia algún campo mientras tanto, no se envía.
- **Si no se puede comprobar**, por la red o por un error del servidor, el valor se acepta. Cada pregunta espera 5 segundos como mucho y no se repite.
- **Otro motivo**: con una respuesta 422 se muestra el texto que dé el servidor para ese campo.
- **Mientras comprueba**, el campo lleva `aria-busy` y debajo dice «Comprobando…». Los lectores de pantalla anuncian ese texto y el resultado. Para cambiarlo: `Form { ..form_new("alta", campos), checking_label: "Checking…" }`.

La comprobación es una ayuda: el servidor debe repetirla al guardar, porque otra persona puede usar ese correo entre tanto. En [`examples/envios`](../../examples/envios/) la usa el nombre de un cliente nuevo.

### Controles y filas

| Función | Qué crea |
|---|---|
| `form_view(f: Form, cls: str, on_submit: fn(), children: [VNode]) -> VNode` | El formulario |
| `form_input(f, name: str, label: str, attrs: [Attr], send: fn(FormMsg)) -> VNode` | Campo de una línea. `attrs` añade `type`, `inputmode`... |
| `form_area(f, name, label, attrs, send) -> VNode` | Campo de varias líneas |
| `form_select(f, name, label, options: [FormOption], send) -> VNode` | Lista desplegable |
| `form_checkbox(f, name, label, send) -> VNode` | Casilla. Su valor es `"true"` o `""` |

Las opciones de una lista llevan el valor que se guarda y el texto que se ve:

```rust
form_select(m.form, "estado", "Estado", [
    FormOption { value: "", label: "Elige uno" },
    FormOption { value: "ruta", label: "En ruta" },
], campo)
```

Cada control lleva su etiqueta y su error, unidos para los lectores de pantalla. El kit reserva siempre una línea para el error, para que los botones de debajo no se muevan al aparecer. Escribe errores cortos: uno de dos líneas sí los mueve. `form_view` ignora un segundo envío mientras `form_busy` es `true`.

**Filas que se añaden y quitan**: nombra los campos `contactos.0.correo`, `contactos.1.correo`...

| Función | Efecto |
|---|---|
| `form_add_row(f, "contactos", ["nombre", "correo"]) -> Form` | Añade una fila vacía |
| `form_remove_row(f, "contactos", 0) -> Form` | La quita y renumera las siguientes |
| `form_rows(f, "contactos") -> int` | Cuántas hay |

Una regla para `contactos.*.correo` vale para todas las filas.

## std/combo

Un campo que busca mientras se escribe y deja elegir de una lista. Úsalo en lugar de `form_select` cuando hay muchas opciones o están en un servidor.

| Función | Resultado |
|---|---|
| `combo_view(c: Combo) -> VNode` | El campo, con su etiqueta, su lista y su error |
| `combo_field(f: Form, name, label, text, source: ComboSource, send: fn(FormMsg)) -> Combo` | Un campo de `std/form`, que guarda el valor de la opción. `text` es el texto del valor que ya tenía, o `""` |
| `combo_new(id, label, value, source, on_select: fn(Option<FormOption>)) -> Combo` | Un campo suelto. `on_select` recibe lo elegido, o `None` si se borró el texto |
| `combo_labels_es() -> ComboLabels`, `combo_labels_en()` | Los avisos de la lista |

`ComboSource::Options(lista)` busca en opciones que ya tienes, sin distinguir mayúsculas ni acentos. `ComboSource::Remote` las pide a tu API:

```rust
module elegir_cliente

import "std/api"
import "std/app"
import "std/combo"
import "std/form"
import "std/kit"
import "std/list"
import "std/router"
import "std/test"

json struct Cliente { id: int, nombre: str }

json struct Clientes { filas: [Cliente] }

enum Msg { Campo(FormMsg) }

fn reglas() -> [FormRule] {
    [rule_required("cliente", "Elige un cliente")]
}

fn update(f: Form, msg: Msg) -> Form {
    match msg { Msg::Campo(x) => form_update(f, reglas(), x) }
}

// De la respuesta a las opciones: el valor que se guarda y el texto que se ve.
fn opciones(j: Json) -> Result<[FormOption], str> {
    match clientes_from_json(j) {
        Ok(c) => Ok(list_map(c.filas, |x| FormOption { value: "${x.id}", label: x.nombre })),
        Err(e) => Err(e),
    }
}

fn view(f: Form, send: fn(Msg)) -> VNode {
    let clientes = ComboSource::Remote(ComboRemote {
        api: api_new("/api"),
        path: |texto| "/clientes?q=" + url_encode(texto),
        read: opciones,
    })
    ui_el("main", "", [
        kit_title("Pedido"),
        combo_view(combo_field(f, "cliente", "Cliente", "", clientes, |x| send(Msg::Campo(x)))),
    ])
}

export fn init() {
    kit_start()
    app_run("#app", form_new("pedido", [form_field("cliente", "")]), update, view)
}

test "elegir un cliente" {
    test_http("GET", "/api/clientes?q=ana", 200, "{\"filas\":[{\"id\":7,\"nombre\":\"Ana Ruiz\"}]}")
    init()
    test_type("Cliente", "ana")
    test_wait(300)
    test_wait(0)
    assert(test_text("li") == "Ana Ruiz", "resultado")
    test_key("Cliente", "Enter")
    assert(test_value("Cliente") == "Ana Ruiz" and test_count("li") == 0, "elegido")
}
```

- **Lo elegido es tuyo**: está en tu formulario o en tu modelo, y el campo lo muestra. El texto a medias y la lista abierta los guarda el propio componente, así que no necesitas mensajes para ellos. Se reconoce por su `id`, que debe ser único en la página.
- **Con valores que ya estaban guardados**, pasa su texto en `text`. Con `ComboSource::Remote` no hay otra forma de saberlo, y sin él se vería el valor. Lo mismo si el campo puede desaparecer y volver, por ejemplo en unas pestañas: guarda también el texto de lo elegido, que llega en `on_select`.
- **Teclado**: las flechas abren la lista y la recorren, Enter elige y Escape la cierra. Con la lista cerrada, Enter envía el formulario y Escape cierra el diálogo.
- **Al salir sin elegir** se descarta el texto a medias, salvo que sea igual que una opción. Si se borró, `on_select` recibe `None`.
- **Con un servidor** espera 250 ms desde la última tecla y cancela la búsqueda anterior. Se pide con `""` al abrir la lista sin escribir: devuelve las primeras.
- Se ven 50 opciones como mucho, y un aviso dice que hay más.
- Cambia `placeholder`, `labels`, `hint` u `on_leave` con `..`: `combo_view(Combo { ..combo_field(...), labels: combo_labels_en() })`.

## std/table

| Función | Efecto |
|---|---|
| `table_state(sort: str, desc: bool, size: int) -> TableState` | Orden inicial y filas por página. Con `size` 0, todas en una |
| `table_state_scroll(sort: str, desc: bool) -> TableState` | Todas las filas en una página, [dibujando solo las visibles](#tablas-largas-sin-páginas) |
| `table_update(s, msg: TableMsg) -> TableState` | Aplica un clic. Buscar y ordenar vuelven a la página 1 |
| `table_local<T>(t, s, rows, matches) -> TablePage<T>` | Filtra, ordena y pagina datos que ya tienes |
| `table_view<T>(t, s, page, send) -> VNode` | La dibuja |
| `table_to_query(s) -> str`, `table_from_query(path, base) -> TableState` | Estado en la dirección, para compartir y volver atrás |

`Table<T>` describe la tabla: `id`, `caption`, `columns`, `row_key` (clave única), `row_name` (nombre para lectores de pantalla), `selectable` y `labels` (`table_labels_es()`). `labels` tiene también `table_labels_en()`.

| Columna | Cuándo |
|---|---|
| `table_col<T>(key: str, title: str, cell: fn(T) -> VNode, less: fn(T, T) -> bool)` | Se ordena en el navegador. `less(a, b)` dice si `a` va antes |
| `table_col_remote<T>(key, title, cell)` | La ordena el servidor |
| `table_col_plain<T>(key, title, cell)` | Sin orden, por ejemplo para botones |

```rust
module inventario

import "std/app"
import "std/table"
import "std/test"

struct Producto { id: int, nombre: str, piezas: int }

struct Modelo { productos: [Producto], tabla: TableState }

enum Msg { Tabla(TableMsg) }

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Tabla(x) => Modelo { ..m, tabla: table_update(m.tabla, x) },
    }
}

fn tabla() -> Table<Producto> {
    Table {
        id: "productos",
        caption: "Productos",
        columns: [
            table_col("nombre", "Nombre", |p| ui_leaf("span", "", p.nombre), |a, b| a.nombre < b.nombre),
            table_col("piezas", "Piezas", |p| ui_leaf("span", "", "${p.piezas}"), |a, b| a.piezas < b.piezas),
        ],
        row_key: |p| "${p.id}",
        row_name: |p| p.nombre,
        selectable: true,
        labels: table_labels_es(),
    }
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    let t = tabla()
    let pagina = table_local(t, m.tabla, m.productos, |p, texto| str_contains(p.nombre, texto))
    ui_el("main", "", [
        table_view(t, m.tabla, pagina, |x| send(Msg::Tabla(x))),
        ui_leaf("p", "marcados", "Marcados: ${len(m.tabla.selected)}"),
    ])
}

export fn init() {
    let productos = [
        Producto { id: 1, nombre: "Taza", piezas: 3 },
        Producto { id: 2, nombre: "Plato", piezas: 40 },
    ]
    app_run("#app", Modelo { productos: productos, tabla: table_state("nombre", false, 20) }, update, view)
}

test "ordena y marca" {
    init()
    assert(test_text("tbody span") == "Plato", "por nombre")
    test_click("Piezas")
    assert(test_text("tbody span") == "Taza", "por piezas")
    test_click("Seleccionar Taza")
    assert(test_text(".marcados") == "Marcados: 1", "una marcada")
}
```


- **Pocos datos**: pide la lista entera y usa `table_local`.
- **Muchos datos**: envía `table_to_query(s)` a tu servidor y construye `TablePage` con `rows`, `total` y `page`.

Las claves de las filas marcadas están en `selected` y se conservan al cambiar de página. `kit_start()`, de [`std/kit`](#stdkit), pone los estilos de la tabla, también para el móvil.

### Tablas largas sin páginas

Con miles de filas, empieza con `table_state_scroll` en lugar de `table_state`. No cambia nada más:

```rust
    let tabla = table_state_scroll("nombre", false)
```

La tabla se desplaza dentro de su recuadro, con la cabecera siempre a la vista, y RT+ solo dibuja las filas visibles y unas pocas más. Con 10 000 filas, marcar una pasó de unos 200 ms a unos 12, y ordenar, de 2,2 segundos a unos 26 ms.

- **Buscar, ordenar y marcar todas** trabajan con todas las filas, también las que no están dibujadas. Al buscar u ordenar, la tabla vuelve arriba.
- **La búsqueda del navegador (Ctrl+F), copiar la página e imprimir** solo ven las filas dibujadas. Ofrece tu propio buscador, y [`csv_save`](#stdcsv) para llevarse los datos.
- **Lectores de pantalla:** la tabla anuncia el total de filas y el número de cada una. Se puede recorrer con el teclado.
- **Un campo dentro de una fila** desaparece si la fila sale de la vista. Guarda lo escrito en tu modelo, con `ui_input`.
- **En `rtplus test`** no hay altura que medir: se dibujan las 60 primeras filas.
- **El alto** es el 70 % de la ventana. Cámbialo en tu CSS: `:root { --rt-table-height: 30rem; }`.
- **El ancho de las columnas** depende de las filas dibujadas y puede moverse un poco al desplazarte. Para evitarlo, da un ancho a cada columna con su `cls`.

Necesita `kit_start()`. Con CSS propio, añade al menos esto:

```css
.rt-table-window { max-height: 70vh; overflow: auto; overflow-anchor: none; }
.rt-table-gap td { height: var(--rt-table-gap); padding: 0; border: 0; }
```

`table_local` filtra y ordena todas las filas en cada dibujo, también al desplazarte. Con más de unas 20 000, ordena y filtra en tu servidor y pide los datos por páginas.

Si pides los datos al servidor con cada `TableMsg`, no lo hagas con `TableMsg::Scroll`: solo indica qué filas dibujar.

## Diálogos y foco

| Función | Efecto |
|---|---|
| `ui_dialog(id: str, title: str, children: [VNode], on_close: fn()) -> VNode` | Diálogo modal. Está abierto mientras lo incluyas en la vista |
| `dom_focus(id: str)` | Lleva el foco a un elemento, después de dibujar |
| `page_title(title: str)` | Cambia el título de la pestaña |

El navegador mantiene el foco dentro del diálogo y lo devuelve al botón que lo abrió. `on_close` se llama al pulsar Escape: quita ahí el diálogo de tu modelo. Para elegir dónde empieza el foco, pon `ui_attr("autofocus", "")`.

Al cambiar de página, lleva el foco al título (`h1` con `tabindex="-1"`). Así quien usa un lector de pantalla sabe que cambió.

## std/format

| Función | Ejemplo |
|---|---|
| `format_number(x: float, decimals: int, locale: str) -> str` | `format_number(1234.5, 2, "es-MX")` da `1,234.50` |
| `format_money(minor: i64, currency: str, locale: str) -> str` | `format_money(125050 as i64, "MXN", "es-MX")` da `$1,250.50`. Es exacto con cualquier `i64` |
| `format_date(ms: float, style: str, locale: str, zone: str) -> str` | `style` es `short`, `medium`, `long` o `full` |
| `format_date_time(...)` | Igual, con la hora |
| `parse_date(s: str) -> Option<float>`, `date_input(ms: float) -> str` | Entre `2026-12-23`, el valor de un campo `date`, y milisegundos |
| `parse_money(text: str, decimals: int) -> Option<i64>`, `money_input(minor: i64, decimals: int) -> str` | Entre lo que escribe una persona y centavos |

- Guarda el dinero en centavos con `i64`. Con `float` se pierden centavos.
- `parse_money` acepta `1.250,50` y `1,250.50`. Con un solo separador y tres cifras detrás, como `1.250`, entiende mil doscientos cincuenta.
- Para sumar días o meses y comparar fechas, usa [`std/date`](#stddate).
- Para una fecha sin hora usa la zona `"UTC"`; con otra puede salir el día anterior. Con `""` se usa la zona del navegador.
- `format_relative(ms, now, locale)` da textos como `hace 2 horas`, y `format_size(bytes, locale)`, como `1.5 MB`.

## std/date

Días del calendario: vencimientos, periodos, plazos y edades. Un `Date` es un día sin hora ni zona, así que el cambio de hora no lo mueve.

| Función | Qué hace |
|---|---|
| `date_parse(text: str) -> Option<Date>`, `date_text(d: Date) -> str` | Entre `2026-12-23`, el valor de un campo `date`, y un `Date` |
| `date_new(year: int, month: int, day: int) -> Option<Date>` | `None` si ese día no existe |
| `date_today(zone: str) -> Date` | Hoy. `zone` es una zona como `"America/Guayaquil"`; con `""`, la del navegador |
| `date_of(ms: float, zone: str) -> Date` | El día de un instante en esa zona |
| `date_add_days(d: Date, n: int) -> Date` | Suma días; con `n` negativo, resta |
| `date_add_months(d: Date, n: int) -> Date` | Suma meses. El 31 de enero más un mes es el último día de febrero |
| `date_days_between(from: Date, to: Date) -> int` | Días de una fecha a otra; negativo si `to` es anterior |
| `date_months_between(from: Date, to: Date) -> int` | Meses completos. Entre 12, los años cumplidos |
| `date_cmp(a: Date, b: Date) -> int` | -1 si `a` es anterior, 0 si es el mismo día y 1 si es posterior |
| `date_weekday(d: Date) -> int` | De 1, lunes, a 7, domingo |
| `date_month_start(d: Date) -> Date`, `date_month_end(d: Date) -> Date` | El primer y el último día de su mes |
| `date_format(d: Date, style: str, locale: str) -> str` | `date_format(d, "long", "es-MX")` da `23 de diciembre de 2026` |
| `date_ms(d: Date) -> float` | El mismo instante que da `parse_date`, para `std/format` |

```rust
module vencimientos

import "std/date"
import "std/list"

struct Factura { folio: str, emitida: Date, plazo: int }

fn vence(f: Factura) -> Date { date_add_days(f.emitida, f.plazo) }

fn aviso(f: Factura, hoy: Date) -> str {
    let faltan = date_days_between(hoy, vence(f))
    if faltan < 0 { "Vencida hace ${-faltan} días" } else if faltan == 0 { "Vence hoy" } else { "Faltan ${faltan} días" }
}

// Un pago al mes. Se cuenta siempre desde el primero, para que el 31 no se pierda en febrero.
fn cuotas(primera: Date, cuantas: int) -> [Date] {
    let mut out: [Date] = []
    for i in 0..cuantas { push(out, date_add_months(primera, i)) }
    out
}

test "avisa de los vencimientos" {
    let f = Factura { folio: "F-1", emitida: Date { year: 2026, month: 12, day: 20 }, plazo: 30 }
    assert(date_text(vence(f)) == "2027-01-19", "30 días después")
    assert(aviso(f, Date { year: 2027, month: 1, day: 16 }) == "Faltan 3 días", "antes")
    assert(aviso(f, Date { year: 2027, month: 1, day: 24 }) == "Vencida hace 5 días", "después")
}

test "el día 31 vuelve en marzo" {
    let dias = list_map(cuotas(Date { year: 2026, month: 1, day: 31 }, 3), date_text)
    assert(dias == ["2026-01-31", "2026-02-28", "2026-03-31"], "cuotas")
}
```

- Los años van del 1 al 9999. Si una suma se sale, el programa se detiene.
- `date_new` y `date_parse` comprueban que el día existe. `Date { ... }` escrito a mano, no: úsalo solo con fechas fijas.
- `==` compara dos fechas. Para ordenar una lista, `list_sort(xs, |a, b| date_cmp(a, b) < 0)`.
- En JSON, envía el texto: un campo `str` con `date_text`, y `date_parse` al leer.
- El inicio de la semana es `date_add_days(d, 1 - date_weekday(d))`.
- No conoce los días festivos.

## JSON desde un tipo

Escribe `json` delante de un `struct` o un `enum` y el compilador crea las dos conversiones:

```rust
module pedidos

import "std/json"
import "std/test"

json enum Estado { Pendiente as "pendiente", EnRuta as "ruta" }

json struct Linea { concepto: str, cantidad: int }

json struct Pedido {
    id: int,
    cliente: str as "customerName",
    estado: Estado,
    nota: Option<str>,
    lineas: [Linea],
}

fn leer(texto: str) -> Result<Pedido, str> {
    match json_parse(texto) {
        Ok(j) => pedido_from_json(j),
        Err(_) => Err("no es JSON"),
    }
}

test "explica qué falta" {
    let r = leer("{\"id\":1,\"customerName\":\"Café\",\"estado\":\"ruta\",\"lineas\":[{\"concepto\":\"Caja\"}]}")
    assert(r == Err("lineas[0].cantidad: falta"), "ruta del error")
}
```

- `as "..."` fija el nombre en JSON cuando no es el del código.
- Un `Option` puede faltar o ser `null`. Cualquier otro campo que falte, o que tenga otro tipo, es un error. Lo que sobra se ignora.
- Con `std/api`, `api_decode<Pedido>(r, pedido_from_json)` convierte la respuesta. Si no encaja, da `ApiError::BadJson` con ese texto.
- No admite genéricos, tuplas ni variantes con datos.

## std/decimal

Importes, impuestos y cantidades sin errores de redondeo. Un `Decimal` guarda un entero y cuántas cifras lleva tras el punto.

| Función | Qué hace |
|---|---|
| `dec(units: i64, scale: int)`, `dec_int(n: int)` | `dec(1250 as i64, 2)` es 12.50 |
| `dec_parse(text: str) -> Option<Decimal>`, `dec_text(d) -> str` | Con punto y sin separador de miles |
| `dec_add`, `dec_sub`, `dec_mul`, `dec_neg`, `dec_sum` | Exactas |
| `dec_div(a, b, scale) -> Option<Decimal>` | Redondea a `scale` cifras; `None` si `b` es cero |
| `dec_round(d, scale)` | Las mitades se alejan del cero: 2.345 da 2.35 |
| `dec_cmp(a, b) -> int` | -1, 0 o 1 |
| `dec_format(d, locale) -> str` | Con los separadores del idioma |

- Si un resultado no cabe en `i64`, unas 18 cifras en total, el programa se detiene. Nunca da un número falso.
- `==` distingue 1.0 de 1.00. Para comparar valores usa `dec_cmp`.
- En JSON envíalos como texto. Un número pasa por coma flotante en muchos servidores.

## Permisos

El servidor envía con el usuario una lista como `["envios.editar", "clientes.*"]`.

```rust
auth_can(user.grants, "envios.editar")

route_allowed([route_need("/usuarios", "usuarios.ver")], user.grants, path)

form_lock(f, ["costo", "contactos.*.correo"])
```

- `envios.*` da todos los de envíos y `*` los da todos.
- `route_allowed` usa la primera regla que coincide. Una ruta sin regla está permitida.
- `form_lock` deja campos solo para leer, y `form_locked(f, "costo")` dice si uno lo está. `form_set` sí los cambia. Una `form_checkbox` o un `form_select` bloqueados quedan desactivados.
- Esto solo decide qué se muestra. El servidor tiene que comprobar cada petición, porque cualquiera puede llamarlo sin pasar por la página.

## std/i18n

Pon los textos en un `struct`, con una función por idioma. Si a un idioma le falta un texto, el programa no compila.

```rust
module idiomas

import "std/i18n"
import "std/test"

struct Textos { hola: str, uno: str, varios: str }

fn textos(idioma: str) -> Textos {
    if idioma == "en" {
        Textos { hola: "Hello, {nombre}", uno: "{n} shipment", varios: "{n} shipments" }
    } else {
        Textos { hola: "Hola, {nombre}", uno: "{n} envío", varios: "{n} envíos" }
    }
}

test "plurales y huecos" {
    let t = textos(lang_pick(["es", "en"]))
    assert(text_fill(t.hola, [("nombre", "Ana")]) == "Hola, Ana", "hueco")
    assert(plural(3, "es", t.uno, t.varios) == "3 envíos", "plural")
}
```

- `lang_pick` elige el primero que prefiere la persona según su navegador, y si no hay ninguno, el primero de la lista.
- `lang_use(lang)` cambia el idioma de la página para los lectores de pantalla, y la dirección del texto en árabe, hebreo, persa y urdu.
- `plural_forms(n, lang, [("one", ...), ("few", ...), ("other", ...)])` sirve para idiomas con más formas, como el polaco.
- La zona horaria es el último argumento de `format_date` y `format_date_time`. Guárdala con las preferencias.

## std/kit

Componentes accesibles con estilos propios. Llama a `kit_start()` una vez, antes de `app_run`.

| Función | Qué crea |
|---|---|
| `kit_button(Kind::Primary, text, on_click)` | Botón. También `Kind::Plain` y `Kind::Danger` |
| `kit_submit(text, sending)` | Botón de enviar, que conserva el foco mientras se envía |
| `kit_title(text)` | Título de la página, con `id` `titulo` para `dom_focus` |
| `kit_card(title, children)`, `kit_badge(tone, text)` | Tarjeta y etiqueta. `Tone` es `Info`, `Good`, `Warn` o `Bad` |
| `kit_notice(tone, text)` | Aviso que se anuncia al cambiar. Déjalo siempre en la vista, con `""` si no hay nada |
| `kit_loading(text)`, `kit_empty(title, text, actions)`, `kit_failed(text, retry, on_retry)` | Los tres estados de una lista |
| `kit_tabs(id, label, tabs, current, on_select, panel)` | Pestañas con flechas, Inicio y Fin |
| `kit_confirm(id, title, text, yes, on_yes, no, on_no)` | Pregunta con el foco en la opción que no pierde nada |
| `kit_progress(label, percent)` | Barra de 0 a 100 |
| `kit_header`, `kit_nav`, `kit_main`, `kit_aside`, `kit_footer`, `kit_article` | Partes de la página con su etiqueta HTML: cabecera, navegación, contenido, lateral, pie y artículo |
| `kit_details(summary, open, children)` | Texto que se abre y se cierra. Con `ui_on(..., "toggle", ...)` sabes si está abierto |
| `kit_figure(src, alt, caption)` | Imagen con pie. `alt` la describe para quien no la ve. Con `caption` en `""`, sin pie |
| `kit_meter(label, val, min, max)` | Medidor de una cantidad entre un mínimo y un máximo, con decimales |
| `kit_video(src, controls, poster)`, `kit_audio(src, controls)` | Reproductores. `controls` muestra los botones |
| `kit_code(text)`, `kit_pre(text)`, `kit_kbd(text)`, `kit_blockquote(text, cite)` | Código en línea, bloque de código, tecla y cita |
| `kit_html(tag, cls, attrs, children)`, `kit_html_leaf(tag, cls, attrs, text)` | Cualquier otra etiqueta de HTML, SVG o MathML, con hijos o con texto. No admite lo que ejecuta código, como `script` u `onclick` |
| `kit_attr`, `kit_bool_attr`, `kit_data`, `kit_aria` | Atributos para `kit_html`: normales, de sí o no, `data-` y `aria-` |
| `kit_theme(theme)` | `light`, `dark` o `auto`, que sigue al sistema |
| `kit_print()` | Imprime, sin botones ni navegación. La clase `rt-no-print` oculta lo que tú digas |

Cada pestaña es un `Tab`, y `panel` es el contenido de la que está abierta:

```rust
module pestanas

import "std/app"
import "std/kit"
import "std/test"

fn view(actual: str, send: fn(str)) -> VNode {
    let texto = if actual == "datos" { "Nombre y correo" } else { "Últimos pedidos" }
    let pestanas = [Tab { key: "datos", label: "Datos" }, Tab { key: "pedidos", label: "Pedidos" }]
    ui_el("main", "", [
        kit_title("Cliente"),
        kit_tabs("cliente", "Secciones", pestanas, actual, send, ui_leaf("p", "texto", texto)),
    ])
}

export fn init() {
    kit_start()
    app_run("#app", "datos", |_actual, nueva| nueva, view)
}

test "cambia de pestaña" {
    init()
    test_click("Pedidos")
    assert(test_text(".texto") == "Últimos pedidos", "panel")
}
```

Las piezas con etiqueta propia ayudan a los lectores de pantalla y a los buscadores, porque dicen qué es cada parte:

```rust
module semantica

import "std/app"
import "std/kit"
import "std/test"

enum Msg { Abrir(bool) }

fn update(_abierto: bool, msg: Msg) -> bool {
    match msg {
        Msg::Abrir(si) => si,
    }
}

fn view(abierto: bool, send: fn(Msg)) -> VNode {
    kit_main([
        kit_header("", [kit_title("Envío 7")]),
        kit_article([
            kit_figure("/fotos/paquete.jpg", "Caja de cartón", "Paquete al recogerlo"),
            kit_meter("Ocupación del camión", 0.7, 0.0, 1.0),
            ui_on(kit_details("Ver medidas", abierto, [
                ui_leaf("p", "medidas", "30 × 20 × 10 cm"),
            ]), "toggle", |estado| send(Msg::Abrir(estado == "true"))),
        ]),
        kit_footer([kit_html_leaf("small", "", [], "Actualizado hoy")]),
    ])
}

export fn init() {
    kit_start()
    app_run("#app", false, update, view)
}

test "usa etiquetas con significado" {
    init()
    assert(test_count("main") == 1 and test_count("footer") == 1, "regiones")
    assert(test_attr("img", "alt") == "Caja de cartón", "texto para quien no ve la foto")
    assert(test_text("summary") == "Ver medidas", "desplegable")
}
```

- Los estilos cubren también `std/form`, `std/table` y `std/file`, y dan formato a `body`, `main` y los enlaces.
- Tu CSS normal gana al del kit, salvo lo que se oculta al imprimir. Las clases del kit empiezan por `rt-`; [CSS y RT+](11-css-y-rtplus.md) explica cuáles puedes usar y cómo nombrar las tuyas.
- `theme`, en la sección `[css]` de `rt.toml`, elige [un tema hecho](11-css-y-rtplus.md#temas).
- Para cambiar colores usa sus variables, como `--rt-accent`, `--rt-bg` o `--rt-panel`. Si cambias un color, cambia también el del tema oscuro, en `:root[data-theme="dark"]`.

## std/file

```rust
file_input("adjunto", "Añadir un PDF", ".pdf", false, |fs| send(Msg::Elegido(fs[0])))
```

El campo admite elegir un archivo o soltarlo encima. Cada `FileRef` tiene `name`, `size` en bytes y `mime`; el contenido se queda en el navegador.

| Función | Qué hace |
|---|---|
| `file_check(f, accept, max_bytes) -> Option<FileIssue>` | `WrongType`, `TooBig` o nada |
| `file_send(api, path, f, field, extra, on_progress, on_done) -> ApiCall` | Lo sube con POST como `multipart/form-data`. Se cancela con `api_cancel` |
| `file_read(f, on_done)` | Lee un archivo de texto |
| `file_preview(f) -> str` | Dirección para el `src` de una imagen |
| `file_forget(f)` | Lo suelta. Puedes llamarla justo después de `file_send` |

- Comprueba siempre con `file_check`: al soltar un archivo, el navegador no mira `accept`.
- El servidor debe comprobar tamaño y contenido. El tipo lo dice el navegador y se puede falsear.
- Una subida no tiene límite de tiempo ni se reintenta.

## std/csv

`csv_save("envios.csv", filas, ",")` descarga una lista de filas, y `csv_parse(texto, ",")` hace lo contrario. `csv_text(filas, ",")` da el texto sin descargarlo, por ejemplo para enviarlo.

- Excel en español suele esperar `;` como separador.
- Un texto que empieza por `=`, `+`, `-` o `@` recibe un apóstrofo delante, para que la hoja no lo ejecute como fórmula. Los números no cambian.
- Escribe los importes sin símbolo ni miles, con `dec_text` o `money_input`, para que la hoja pueda sumarlos.

## std/task

Un cálculo largo congela la página: mientras dura, no responde a clics ni se redibuja. `std/task` lo ejecuta en segundo plano, en un Web Worker. Este ejemplo importa un archivo CSV, muestra el avance y se puede cancelar:

```rust
module importar

import "std/app"
import "std/csv"
import "std/task"
import "std/test"

struct Modelo { estado: str, avance: int }

enum Msg {
    Elegido(FileRef),
    Avance(int),
    Listo(Result<str, TaskError>),
    Cancelar,
}

// Se ejecuta en segundo plano: solo ve el texto que recibe.
fn sumar(texto: str) -> str {
    let filas = csv_parse(texto, ";")
    let mut total = 0.0
    for i in 1..len(filas) {
        match str_to_float(filas[i][1]) {
            Some(x) => { total = total + x },
            None => {},
        }
        task_progress(i * 100 / len(filas))
    }
    "${len(filas) - 1} filas, total ${total}"
}

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Elegido(_) => Modelo { estado: "Importando", avance: 0 },
        Msg::Avance(p) => Modelo { ..m, avance: p },
        Msg::Listo(Ok(texto)) => Modelo { estado: texto, avance: 100 },
        Msg::Listo(Err(e)) => Modelo { ..m, estado: "No se pudo importar: " + task_error_text(e) },
        Msg::Cancelar => Modelo { ..m, estado: "Cancelado" },
    }
}

fn efecto(_m: Modelo, msg: Msg, send: fn(Msg)) {
    match msg {
        Msg::Elegido(f) => task_run_file("importar", sumar, f,
            |p| send(Msg::Avance(p)),
            |r| send(Msg::Listo(r))),
        Msg::Cancelar => task_cancel("importar"),
        _ => {},
    }
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        file_input("csv", "Archivo CSV", ".csv", false, |fs| send(Msg::Elegido(fs[0]))),
        ui_btn("", "Cancelar", || send(Msg::Cancelar)),
        ui_leaf("p", "estado", "${m.estado} (${m.avance} %)"),
    ])
}

export fn init() {
    let _send = app_run_fx("#app", Modelo { estado: "Elige un archivo", avance: 0 }, update, view, efecto)
}

test "importa un archivo" {
    init()
    test_file("Archivo CSV", "a.csv", "text/csv", "ciudad;importe\nLima;10.5\nQuito;4.5")
    test_wait(1)
    assert(test_text(".estado") == "2 filas, total 15 (100 %)", "debe mostrar el total")
}
```

Con un CSV de 7,6 MB y 300 000 filas, la página estuvo congelada unos 460 ms sin `std/task`. Con él, ninguna pausa pasó de 40 ms, y el resultado tardó unos 80 ms más en llegar.

| Función | Qué hace |
|---|---|
| `task_run(key, work, input, on_done)` | Ejecuta `work(input)` y entrega un `Result<str, TaskError>` |
| `task_run_progress(key, work, input, on_progress, on_done)` | Lo mismo, con avisos de avance |
| `task_run_file(key, work, f, on_progress, on_done)` | Lo mismo, con el texto de un `FileRef`. El archivo se lee en la tarea |
| `task_all(prefix, work, inputs, on_done)` | Reparte `inputs` entre varias tareas a la vez. Cuando acaban todas, entrega una lista de `Result<str, TaskError>` en el mismo orden |
| `task_progress(percent)` | Dentro de `work`, anuncia el avance, de 0 a 100. Repetir el mismo número no cuesta casi nada |
| `task_cancel(key)` | La corta en el acto, aunque esté en un bucle. `on_done` ya no se llama |
| `task_error_text(e) -> str` | Texto del error, en español |

`key` es un nombre que eliges tú. Empezar otra tarea con la misma `key` cancela la anterior: así, al buscar mientras se escribe, solo llega el último resultado.

**Qué puede hacer una tarea.** Tiene su propia memoria y no comparte nada con la página:

- `work` es una función con nombre o una lambda que no use variables de fuera. Si las usa, el compilador da un error.
- **Las variables globales tienen su valor inicial**, no el que tengan en la página. Los cambios que haga la tarea se pierden. Pásale en `input` todo lo que necesite.
- Entra y sale un texto, que se copia. Para enviar datos con estructura, usa [`json struct`](#json-desde-un-tipo) y conviértelos a cada lado.
- No puede tocar la pantalla, la red, los temporizadores, el almacenamiento ni tus funciones de JavaScript. Si lo intenta, falla con el nombre de la función. Sí funcionan los cálculos, el texto, los formatos, el reloj y `console_log`.

**Errores.** `TaskError` tiene tres casos, y en ninguno se detiene la página:

- `Failed(causa, línea, columna)`: falló la función. En la versión publicada, la causa es un [código](05-comandos.md#rtplus-error) y la línea es `0`.
- `OutOfMemory`: la tarea llegó a su tope, o el resultado no cabe en la página.
- `Unavailable(motivo)`: el navegador no pudo crear la tarea.

**Límites:**

- **Memoria:** cada tarea tiene su propio tope, el mismo [`max_memory`](05-comandos.md#memoria-máxima) que la página, y la devuelve entera al terminar. No se limpia mientras calcula: con 512 MB, `csv_parse` pudo con 23 MB de CSV y no con 30.
- **A la vez** corren como mucho 4, o menos si el equipo tiene pocos núcleos. Las demás esperan su turno.
- **Arrancar** una tarea cuesta unos 20 ms. No compensa para cálculos más cortos.
- **Navegadores:** Chrome 80, Firefox 114 o Safari 15. El modo por defecto ya pide versiones más nuevas.
- **Seguridad:** funciona con la política estricta si la cabecera de tu servidor dice `trusted-types rt-task`. Mira [Política de seguridad](11-css-y-rtplus.md#política-de-seguridad-csp). No necesita COOP ni COEP.
- **Archivos:** el Worker carga el mismo `.mjs` de tu aplicación. Sírvelo como un archivo aparte, sin unirlo a otros con un empaquetador, y carga el programa con `loadRtModule` o `.start.js`.

En `rtplus test`, la tarea se ejecuta cuando avanza el reloj con `test_wait`.

## std/report

```rust
report_start("/api/fallos", "1.4.0", |_texto| send(Msg::Fallo))
```

Envía con POST los fallos que nadie atendió: `message`, `path` sin parámetros, `version`, `agent` y `time`. Como mucho 10 por carga de la página, y sin repetir. En la versión publicada, `message` lleva el código del fallo: tradúcelo con [`rtplus error`](05-comandos.md#rtplus-error). La función del final sirve para avisar a la persona: con `std/app` puede llamar a `send`, porque la aplicación [sigue funcionando después de un fallo](04-referencia-std.md#si-algo-falla). `report_note(texto)` envía un aviso propio; no pongas datos personales.

## Repartir el estado

Cuando la app crece, da a cada parte su archivo con su modelo, sus mensajes, `update`, vista y efectos. La principal guarda el modelo en un campo y envuelve los mensajes:

```rust
enum Msg { Ajustes(PrefsMsg), Factura(str, InvoiceMsg) }

Msg::Ajustes(x) => Model { ..m, prefs: prefs_update(m.prefs, x) },

prefs_view(m.prefs, t, |x| send(Msg::Ajustes(x)))
```

- Mira [`ajustes.rt`](../../examples/envios/ajustes.rt), la más corta, y [`facturas.rt`](../../examples/envios/facturas.rt).
- Lleva en el mensaje la ruta en la que se pidió, y descártalo si ya se ve otra. Así una respuesta lenta no aparece en la página equivocada.
- Guarda en el modelo lo que la persona elige en un campo, aunque el servidor pueda rechazarlo. La página solo cambia el campo cuando cambia el modelo, así que solo de ese modo puedes devolverlo a su valor anterior.

## std/part

Un componente con estado propio guarda por su cuenta lo que solo le importa a él, como un texto a medias o si un menú está abierto. Quien lo usa no necesita campos ni mensajes para eso.

**Qué va dentro y qué va en tu modelo**: si al quitar el componente de la página alguien echaría de menos el dato, va en el modelo de quien lo usa. Ahí van lo elegido, lo que se guarda o se envía y lo que otra parte de la página necesita leer. Dentro va lo demás. Ante la duda, usa el modelo: es más fácil de probar y de ver.

| Función | Resultado |
|---|---|
| `part_new(name: str, init: fn(P) -> S, update: fn(P, S, G) -> S, view: fn(P, S, fn(G)) -> VNode) -> Part<P, S, G>` | Describe un componente: `P` son los datos que recibe, `S` su estado y `G` sus mensajes |
| `app_part(part: Part<P, S, G>, key: str, props: P) -> VNode` | Lo pone en la vista |

`Part` tiene además `effect: fn(P, S, G, fn(G))`, que se llama después de dibujar, y `stop: fn(S)`, que se llama cuando desaparece. Se escriben con `..`:

```rust
module nota_editable

import "std/app"
import "std/list"
import "std/part"
import "std/test"

// --- El componente: un texto que se edita al pulsarlo ---

struct Nota { texto: str, al_guardar: fn(str) }

enum NotaMsg { Editar, Escribir(str), Guardar(str) }

// El estado es el texto a medias, o `None` si no se está editando.
fn nota_update(n: Nota, borrador: Option<str>, msg: NotaMsg) -> Option<str> {
    match msg {
        NotaMsg::Editar => Some(n.texto),
        NotaMsg::Escribir(t) => match borrador { Some(_) => Some(t), None => None },
        NotaMsg::Guardar(_) => None,
    }
}

fn nota_view(n: Nota, borrador: Option<str>, send: fn(NotaMsg)) -> VNode {
    match borrador {
        None => ui_btn("nota", n.texto, || send(NotaMsg::Editar)),
        Some(t) => ui_el("div", "", [
            ui_input("campo", "Nota", t, |v| send(NotaMsg::Escribir(v)), |_tecla| {}),
            ui_btn("", "Guardar", || send(NotaMsg::Guardar(t))),
        ]),
    }
}

fn nota(clave: str, n: Nota) -> VNode {
    let avisar = |n: Nota, _borrador: Option<str>, msg: NotaMsg, _send: fn(NotaMsg)| match msg {
        NotaMsg::Guardar(t) => {
            let guardar = n.al_guardar
            guardar(t)
        },
        _ => {},
    }
    app_part(Part { ..part_new("nota", |_n: Nota| None, nota_update, nota_view), effect: avisar }, clave, n)
}

// --- La app: solo guarda las notas terminadas ---

enum Msg { Cambiar(int, str) }

fn update(notas: [str], msg: Msg) -> [str] {
    match msg { Msg::Cambiar(i, t) => list_set(notas, i, t) }
}

fn view(notas: [str], send: fn(Msg)) -> VNode {
    let mut filas: [VNode] = []
    for i in 0..len(notas) {
        push(filas, ui_el("li", "", [nota("${i}", Nota { texto: notas[i], al_guardar: |t| send(Msg::Cambiar(i, t)) })]))
    }
    ui_el("ul", "", filas)
}

export fn init() {
    app_run("#app", ["Comprar pan", "Llamar a Ana"], update, view)
}

test "cada nota tiene su borrador" {
    init()
    test_click("Comprar pan")
    test_type("Nota", "Comprar leche")
    assert(test_text(".nota") == "Llamar a Ana" and test_count(".campo") == 1, "la otra sigue igual")
    test_click("Guardar")
    assert(test_text(".nota") == "Comprar leche" and test_count(".campo") == 0, "la app guarda el resultado")
}
```

- **Clave**: un componente conserva su estado mientras siga en la vista con el mismo `name` y la misma `key` dentro del mismo sitio. En una lista que se ordena o de la que se quitan filas, usa el `id` de cada fila y no su posición. Dos iguales detienen el programa, y la consola dice cuáles.
- **`props`**: siempre recibe los últimos. No los copies en el estado: dejarían de actualizarse.
- **Avisar a quien lo usa**: con una función en los `props`, llamada desde `effect`. En `update` y en `view` no.
- **`stop`**: cancela ahí las peticiones, los temporizadores y las conexiones. Si llega un mensaje cuando ya no está, se ignora.
- **Atributos y eventos**: `app_part` no los admite. Ponlo dentro de otro elemento, o usa `ui_keyed`.
- **Fallos**: si algo falla al dibujar, se conservan el modelo y el estado de todos los componentes.
- **Estado con una caja `Ref`**: el compilador avisa, porque un fallo no podría deshacer sus cambios.
- **Pruebas**: con `rtplus test` se prueba igual que el resto de la página. Su `update` es una función normal y se puede probar sola.
- Cada mensaje vuelve a calcular la vista de toda la app, como cualquier otro. No sirve para acelerar una página.

Volver al [índice](README.md)
