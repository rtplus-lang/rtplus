# 20. Recetas prácticas

> **En pocas palabras.** Programas completos para copiar y adaptar. Cada uno lleva sus pruebas: cámbialo poco a poco y ejecútalas para saber si lo has roto. También sirven de ejemplo para [darle a una IA](22-programar-con-ia.md).

Soluciones completas y probadas para tareas habituales en aplicaciones RT+. Cada bloque `module` se puede copiar en un archivo `.rt` y ejecutar directamente con `rtplus test`.

---

## 1. Formulario validado y envío a API con `json struct`

Combina `std/form`, `std/api` y `json struct` para validar en local antes de enviar, decodificar la respuesta tipada y probar todo sin servidor real usando `test_http`.

```rust
module receta_formulario_api

import "std/api"
import "std/app"
import "std/form"
import "std/test"

json struct AltaCliente {
    nombre: str,
    correo: str,
}

json struct RespuestaAlta {
    id: int,
}

struct Modelo {
    form: Form,
    guardado_id: Option<int>,
    error_red: Option<str>,
}

enum Msg {
    Form(FormMsg),
    Enviar,
    Respuesta(Result<RespuestaAlta, ApiError>),
}

fn reglas() -> [FormRule] {
    [
        rule_required("nombre", "Escribe el nombre"),
        rule_email("correo", "Correo no válido"),
    ]
}

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Form(fm) => Modelo { ..m, form: form_update(m.form, reglas(), fm) },
        Msg::Enviar => {
            let f = form_submit(m.form, reglas())
            Modelo { ..m, form: f, error_red: None }
        },
        Msg::Respuesta(Ok(r)) => Modelo {
            ..m,
            form: form_saved(m.form),
            guardado_id: Some(r.id),
        },
        Msg::Respuesta(Err(ApiError::Invalid(campos))) => Modelo {
            ..m,
            form: form_failed(m.form, campos),
            error_red: Some("Revisa los campos marcados"),
        },
        Msg::Respuesta(Err(ApiError::Offline)) => Modelo { ..m, error_red: Some("Sin conexión") },
        Msg::Respuesta(Err(ApiError::Timeout)) => Modelo { ..m, error_red: Some("Tiempo agotado") },
        Msg::Respuesta(Err(ApiError::Expired | ApiError::Forbidden)) => Modelo { ..m, error_red: Some("Sesión no válida") },
        Msg::Respuesta(Err(ApiError::Status(code, _))) => Modelo { ..m, error_red: Some("Error HTTP ${code}") },
        Msg::Respuesta(Err(ApiError::BadJson(_))) => Modelo { ..m, error_red: Some("Respuesta no válida") },
    }
}

fn effect(m: Modelo, fx: Msg, send: fn(Msg)) {
    let api = api_new("/api")
    match fx {
        Msg::Enviar => {
            if form_valid(m.form) {
                let payload = AltaCliente {
                    nombre: form_value(m.form, "nombre"),
                    correo: form_value(m.form, "correo"),
                }
                let _call = api_send(api, "POST", "/clientes", alta_cliente_to_json(payload), |r| {
                    send(Msg::Respuesta(api_decode(r, respuesta_alta_from_json)))
                })
            }
        },
        _ => {},
    }
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    let f = m.form
    let send_f = |fm: FormMsg| send(Msg::Form(fm))
    ui_el("main", "", [
        form_view(f, "stack", || send(Msg::Enviar), [
            form_input(f, "nombre", "Nombre", [], send_f),
            form_input(f, "correo", "Correo", [], send_f),
            ui_btn("primary", "Guardar", || send(Msg::Enviar)),
        ]),
        match m.guardado_id {
            Some(id) => ui_leaf("p", "ok", "Guardado #${id}"),
            None => ui_leaf("span", "", ""),
        },
        match m.error_red {
            Some(err) => ui_leaf("p", "err", err),
            None => ui_leaf("span", "", ""),
        },
    ])
}

export fn init() {
    let f = form_new("alta", [
        form_field("nombre", ""),
        form_field("correo", ""),
    ])
    let inicial = Modelo { form: f, guardado_id: None, error_red: None }
    let _send = app_run_fx("#app", inicial, update, view, effect)
}

test "valida en local y envía JSON al servidor" {
    init()
    test_click("Guardar")
    assert(test_sent_count() == 0, "no envía si faltan campos")

    test_http("POST", "/api/clientes", 201, "{\"id\": 42}")
    test_type("Nombre", "Ana")
    test_type("Correo", "ana@ejemplo.com")
    test_click("Guardar")
    test_wait(0)

    assert(test_sent_count() == 1, "hizo un POST")
    assert(test_text("p.ok") == "Guardado #42", "muestra el id devuelto")
}
```

---

## 2. Tabla ordenable y exportación a CSV

Usa `std/table` para filtrar y ordenar filas en local y `std/csv` para generar el archivo CSV descargable con `csv_text` o `csv_save`.

```rust
module receta_tabla_csv

import "std/app"
import "std/csv"
import "std/list"
import "std/table"
import "std/test"
import "std/text"

struct Producto {
    nombre: str,
    stock: int,
}

struct Modelo {
    productos: [Producto],
    tabla: TableState,
    exportado: str,
}

enum Msg {
    Tabla(TableMsg),
    Exportar,
}

fn config_tabla() -> Table<Producto> {
    Table {
        id: "productos",
        caption: "Productos",
        columns: [
            table_col("nombre", "Producto", |p: Producto| ui_leaf("span", "", p.nombre), |a: Producto, b: Producto| a.nombre < b.nombre),
            table_col("stock", "Stock", |p: Producto| ui_leaf("span", "", "${p.stock}"), |a: Producto, b: Producto| a.stock < b.stock),
        ],
        row_key: |p: Producto| p.nombre,
        row_name: |p: Producto| p.nombre,
        selectable: false,
        labels: table_labels_es(),
    }
}

fn a_csv(filas: [Producto]) -> str {
    let mut tabla = [["Producto", "Stock"]]
    for p in filas {
        push(tabla, [p.nombre, "${p.stock}"])
    }
    csv_text(tabla, ";")
}

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Tabla(tm) => Modelo { ..m, tabla: table_update(m.tabla, tm) },
        Msg::Exportar => Modelo { ..m, exportado: a_csv(m.productos) },
    }
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    let cfg = config_tabla()
    let pagina = table_local(cfg, m.tabla, m.productos, |p: Producto, q: str| {
        str_contains(str_lower(p.nombre), str_lower(q))
    })
    ui_el("main", "", [
        ui_btn("", "Exportar CSV", || send(Msg::Exportar)),
        table_view(cfg, m.tabla, pagina, |tm: TableMsg| send(Msg::Tabla(tm))),
    ])
}

export fn init() {
    let datos = [
        Producto { nombre: "Teclado", stock: 12 },
        Producto { nombre: "Ratón", stock: 5 },
    ]
    app_run("#app", Modelo { productos: datos, tabla: table_state("nombre", false, 10), exportado: "" }, update, view)
}

test "genera CSV con separador ;" {
    let csv = a_csv([Producto { nombre: "Cable", stock: 3 }])
    assert(str_contains(csv, "Producto;Stock"), "cabecera")
    assert(str_contains(csv, "Cable;3"), "fila")
}
```

---

## 3. Cálculo en segundo plano con `std/task`

`task_run` ejecuta una función pura `fn(str) -> str` (sin capturas) en un Web Worker separado, manteniendo la interfaz fluida.

```rust
module receta_worker

import "std/app"
import "std/task"
import "std/test"
import "std/text"

struct Modelo {
    estado: str,
}

enum Msg {
    Calcular,
    Terminado(Result<str, TaskError>),
}

fn contar_palabras(texto: str) -> str {
    let partes = str_split(str_trim(texto), " ")
    "${len(partes)}"
}

fn update(m: Modelo, msg: Msg) -> Modelo {
    match msg {
        Msg::Calcular => Modelo { estado: "Calculando..." },
        Msg::Terminado(Ok(res)) => Modelo { estado: "Palabras: ${res}" },
        Msg::Terminado(Err(e)) => Modelo { estado: "Error: ${task_error_text(e)}" },
    }
}

fn effect(_m: Modelo, fx: Msg, send: fn(Msg)) {
    match fx {
        Msg::Calcular => task_run("palabras", contar_palabras, "uno dos tres cuatro", |r| send(Msg::Terminado(r))),
        _ => {},
    }
}

fn view(m: Modelo, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        ui_leaf("p", "", m.estado),
        ui_btn("", "Contar", || send(Msg::Calcular)),
    ])
}

export fn init() {
    let _send = app_run_fx("#app", Modelo { estado: "Listo" }, update, view, effect)
}

test "cuenta palabras sin bloquear" {
    assert(contar_palabras("hola mundo rt+") == "3", "tres palabras")
}
```

---

## 4. Pieza reutilizable con estado propio (`std/part`)

Cuando una pieza tiene estado local que no interesa al resto de la aplicación (por ejemplo, un panel plegable o un desplegable), `std/part` encapsula su estado y mensajes con `app_part`. La aplicación se arranca igual, con `app_run`.

```rust
module receta_pieza_part

import "std/app"
import "std/part"
import "std/test"

enum Accion { Alternar }

fn pieza_aviso() -> Part<str, bool, Accion> {
    part_new(
        "aviso",
        |_titulo: str| false,
        |_titulo: str, abierto: bool, msg: Accion| match msg {
            Accion::Alternar => not abierto,
        },
        |titulo: str, abierto: bool, send: fn(Accion)| {
            ui_el("section", "card", [
                ui_btn("", titulo, || send(Accion::Alternar)),
                if abierto {
                    ui_leaf("p", "detalle", "Contenido desplegado")
                } else {
                    ui_leaf("span", "", "")
                },
            ])
        },
    )
}

struct Modelo {
    titulo: str,
}

enum Msg { Nada }

fn update(m: Modelo, _msg: Msg) -> Modelo { m }

fn view(m: Modelo, _send: fn(Msg)) -> VNode {
    let aviso = pieza_aviso()
    ui_el("main", "", [
        app_part(aviso, "uno", m.titulo),
        app_part(aviso, "dos", "Segundo aviso"),
    ])
}

export fn init() {
    app_run("#app", Modelo { titulo: "Primer aviso" }, update, view)
}

test "cada instancia mantiene su estado por clave" {
    init()
    test_click("Primer aviso")
    assert(test_count("p.detalle") == 1, "solo se abre el primero")
    test_click("Segundo aviso")
    assert(test_count("p.detalle") == 2, "ahora ambos están abiertos")
}
```
