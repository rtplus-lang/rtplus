# 7. Aplicaciones de gestión

Este capítulo reúne lo que necesita una herramienta interna: acceso, rutas, llamadas a tu API, formularios, tablas y diálogos. Todo se combina con [`std/app`](04-referencia-std.md#stdapp).

El ejemplo completo está en [`examples/envios`](../../examples/envios/): lista de envíos, ficha editable, clientes, dos permisos y pruebas de pantalla. Para verlo, arranca su servidor de demostración:

```bash
node examples/envios/server.mjs
```

En otra terminal:

```bash
rtplus dev examples/envios/envios.rt
```

Abre `http://localhost:8080` y entra con `ana@ejemplo.com` (puede editar) o `luis@ejemplo.com` (solo consulta). La contraseña de ambos es `demo`.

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
            let _c = api_send(api_new("/api"), "POST", "/clientes", cuerpo, |r: Result<Json, ApiError>| send(Msg::Respuesta(r)))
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

Cliente para una API que habla JSON. Incluye `std/http`, `std/json` y `std/time`.

| Función | Efecto |
|---|---|
| `api_new(base: str) -> Api` | Cliente con 15 s de límite y 2 reintentos |
| `api_get(api: Api, path: str, on_done: fn(Result<Json, ApiError>)) -> ApiCall` | Lee. Si falla la red o el servidor da 502, 503 o 504, lo intenta otra vez |
| `api_send(api: Api, method: str, path: str, body: Json, on_done: ...) -> ApiCall` | Escribe. No se repite sola, para no hacer lo mismo dos veces. `Json::Null` es sin cuerpo |
| `api_cancel(call: ApiCall)` | Cancela. No se llama a `on_done` |
| `api_latest() -> ApiLatest` y `api_replace(latest, call)` | Al empezar una petición cancela la anterior. Úsalo en búsquedas |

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

Ocultar un botón a quien no tiene permiso es una ayuda, no una protección. El servidor debe comprobarlo siempre, igual que los datos de cada formulario.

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
| `form_saved(f) -> Form` | Se guardó: ya no hay cambios pendientes |
| `form_failed(f, errors: [FieldError]) -> Form` | Falló: reparte los errores del servidor |
| `form_other_errors(f, errors) -> [str]` | Errores que no son de ningún campo |
| `form_value(f, name) -> str`, `form_set(f, name, value) -> Form` | Lee y cambia un valor |
| `form_dirty(f) -> bool` | ¿Hay cambios sin guardar? |
| `form_warn_unsaved(on: bool)` | El navegador pregunta antes de cerrar o recargar |
| `form_first_error(f) -> Option<str>` | `id` del primer campo con error, para `dom_focus` |

El error de un campo aparece al salir de él o al enviar, no mientras se escribe por primera vez.

**Reglas**: `rule_required`, `rule_length(campo, min, max, msg)`, `rule_int(campo, min, max, msg)`, `rule_email`, `rule(campo, msg, |v: str| ...)` y `rule_with_form(campo, msg, |v: str, f: Form| ...)`, que puede mirar otros campos. Todas menos `rule_required` y las tuyas aceptan un campo vacío.

**Vista**: `form_view`, `form_input`, `form_area`, `form_select`, `form_checkbox`. Cada control lleva su etiqueta y su error, unidos para los lectores de pantalla. `form_view` ignora un segundo envío mientras `sending` es `true`.

**Filas que se añaden y quitan**: nombra los campos `contactos.0.correo`, `contactos.1.correo`...

| Función | Efecto |
|---|---|
| `form_add_row(f, "contactos", ["nombre", "correo"]) -> Form` | Añade una fila vacía |
| `form_remove_row(f, "contactos", 0) -> Form` | La quita y renumera las siguientes |
| `form_rows(f, "contactos") -> int` | Cuántas hay |

Una regla para `contactos.*.correo` vale para todas las filas.

## std/table

| Función | Efecto |
|---|---|
| `table_state(sort: str, desc: bool, size: int) -> TableState` | Orden inicial y filas por página |
| `table_update(s, msg: TableMsg) -> TableState` | Aplica un clic. Buscar y ordenar vuelven a la página 1 |
| `table_local<T>(t, s, rows, matches) -> TablePage<T>` | Filtra, ordena y pagina datos que ya tienes |
| `table_view<T>(t, s, page, send) -> VNode` | La dibuja |
| `table_to_query(s) -> str`, `table_from_query(path, base) -> TableState` | Estado en la dirección, para compartir y volver atrás |

`Table<T>` describe la tabla: `id`, `caption`, `columns`, `row_key` (clave única), `row_name` (nombre para lectores de pantalla), `selectable` y `labels` (`table_labels_es()`). Las columnas se crean con `table_col` (ordena en el navegador), `table_col_remote` (ordena el servidor) o `table_col_plain` (sin orden).

- **Pocos datos**: pide la lista entera y usa `table_local`.
- **Muchos datos**: envía `table_to_query(s)` a tu servidor y construye `TablePage` con `rows`, `total` y `page`.

Las claves de las filas marcadas están en `selected` y se conservan al cambiar de página. `table_view` no trae estilos; `examples/envios/style.css` sirve de punto de partida, también para el móvil.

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
| `format_money(minor: i64, currency: str, locale: str) -> str` | `format_money(125050 as i64, "MXN", "es-MX")` da `$1,250.50` |
| `format_date(ms: float, style: str, locale: str, zone: str) -> str` | `style` es `short`, `medium`, `long` o `full` |
| `format_date_time(...)` | Igual, con la hora |
| `parse_date(s: str) -> Option<float>`, `date_input(ms: float) -> str` | Entre `2026-12-23`, el valor de un campo `date`, y milisegundos |
| `parse_money(text: str, decimals: int) -> Option<i64>`, `money_input(minor: i64, decimals: int) -> str` | Entre lo que escribe una persona y centavos |

- Guarda el dinero en centavos con `i64`. Con `float` se pierden centavos.
- `parse_money` acepta `1.250,50` y `1,250.50`. Con un solo separador y tres cifras detrás, como `1.250`, entiende mil doscientos cincuenta.
- Para una fecha sin hora usa la zona `"UTC"`; con otra puede salir el día anterior. Con `""` se usa la zona del navegador.

Volver al [índice](README.md)
