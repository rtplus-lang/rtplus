use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

use crate::ast::{
    Block, Expr, ExprKind, Pattern, Program, Stmt, TopLevel, TypeName,
};
use crate::css;
use crate::diagnostic::{Diagnostic, Diagnostics};
use crate::hints;
use crate::lexer;
use crate::lint;
use crate::parser;
use crate::project::{find_project_root, project_root_from, ProjectConfig};
use crate::sema::Intrinsic;
use crate::span::{SourceFile, Span};

const STD_DOM_SRC: &str = r#"
pub import rt.dom_query(selector: str) -> int
pub import rt.dom_create(tag: str) -> int
pub import rt.dom_create_in(parent: int, tag: str) -> int
pub import rt.dom_append(parent: int, child: int)
pub import rt.dom_insert_before(parent: int, child: int, ref_child: int)
pub import rt.dom_remove(handle: int)
pub import rt.dom_set_text(id: str, text: str)
pub import rt.dom_set_int(id: str, val: int)
pub import rt.dom_set_float(id: str, val: float)
pub import rt.dom_set_html(id: str, html: str)
pub import rt.dom_add_class(id: str, cls: str)
pub import rt.dom_remove_class(id: str, cls: str)
pub import rt.dom_on_click(id: str, handler: str)
pub import rt.dom_on_click_fn(handle: int, cb: fn())
pub import rt.dom_set_click_fn(handle: int, cb: fn())
pub import rt.dom_set_input_fn(handle: int, cb: fn(str))
pub import rt.dom_set_keydown_fn(handle: int, cb: fn(str))
pub import rt.dom_set_submit_fn(handle: int, cb: fn())
pub import rt.dom_clear_fn(handle: int, kind: int)
pub import rt.dom_set_event_fn(handle: int, slot: int, spec: str, flags: int, cb: fn(str))
pub import rt.dom_clear_events(handle: int, from: int)
pub import rt.dom_get_value(handle: int) -> str
pub import rt.dom_focus(id: str)
pub import rt.page_title(title: str)
pub import rt.dom_set_value(handle: int, val: str)
pub import rt.dom_on_input(id: str, handler: str)
import rt.dom_flush(ptr: int, len: int)
"#;

const STD_HTTP_SRC: &str = r#"
pub import rt.http_get(url: str, on_ok: fn(str), on_err: fn(int))
pub import rt.http_request(method: str, url: str, headers_json: str, body: str, on_ok: fn(str), on_err: fn(int))
import rt.http_exchange(method: str, url: str, headers_json: str, body: str, on_done: fn(str))
// Las tres están también en su módulo: `std/storage` y `std/time`.
pub import rt.storage_get(key: str) -> str
pub import rt.storage_set(key: str, val: str)
pub import rt.raf_request(cb: fn())
pub import rt.timer_timeout(ms: int, cb: fn())

pub fn http_post_json(url: str, body: str, on_ok: fn(str), on_err: fn(int)) {
    http_request("POST", url, "{\"Content-Type\":\"application/json\"}", body, on_ok, on_err)
}

pub fn http_post_auth(url: str, token: str, body: str, on_ok: fn(str), on_err: fn(int)) {
    let hdr = "{\"Content-Type\":\"application/json\",\"Authorization\":\"Bearer " + token + "\"}"
    http_request("POST", url, hdr, body, on_ok, on_err)
}

// `status` es 0 si no hubo respuesta. `headers` lleva una cabecera por línea, `nombre: valor`,
// con el nombre en minúsculas.
pub struct HttpResponse {
    status: int,
    headers: str,
    body: str,
}

// Llama siempre a `on_done`, también con un código de error.
pub fn http_send(method: str, url: str, headers_json: str, body: str, on_done: fn(HttpResponse)) {
    http_exchange(method, url, headers_json, body, |raw: str| on_done(http_parse_response(raw)))
}

// El puente entrega `código\ncabeceras\n\ncuerpo`.
fn http_parse_response(raw: str) -> HttpResponse {
    let line = str_index_of(raw, "\n")
    let rest = str_slice(raw, line + 1, str_len(raw))
    let gap = str_index_of(rest, "\n\n")
    let status = match str_to_int(str_slice(raw, 0, line)) {
        Some(n) => n,
        None => 0,
    }
    HttpResponse {
        status: status,
        headers: str_slice(rest, 0, gap + 1),
        body: str_slice(rest, gap + 2, str_len(rest)),
    }
}

pub fn http_ok(r: HttpResponse) -> bool {
    r.status >= 200 and r.status < 300
}

// `name` va en minúsculas, como `content-type`.
pub fn http_header(r: HttpResponse, name: str) -> Option<str> {
    let all = "\n" + r.headers
    let needle = "\n" + name + ": "
    let at = str_index_of(all, needle)
    if at < 0 {
        return None
    }
    let rest = str_slice(all, at + str_len(needle), str_len(all))
    Some(str_slice(rest, 0, str_index_of(rest, "\n")))
}
"#;

const STD_STORAGE_SRC: &str = r#"
pub import rt.storage_get(key: str) -> str
pub import rt.storage_set(key: str, val: str)
"#;

const STD_CANVAS_SRC: &str = r#"
pub import rt.canvas_get(selector: str) -> int
pub import rt.canvas_clear(ctx: int, w: int, h: int)
pub import rt.canvas_fill_style(ctx: int, color: str)
pub import rt.canvas_fill_rect(ctx: int, x: int, y: int, w: int, h: int)
pub import rt.canvas_fill_circle(ctx: int, x: int, y: int, r: int)
pub import rt.canvas_stroke_line(ctx: int, x1: int, y1: int, x2: int, y2: int, w: int)
pub import rt.canvas_fill_text(ctx: int, text: str, x: int, y: int)
"#;

const STD_ROUTER_SRC: &str = include_str!("std/router.rt");

const STD_MAP_SRC: &str = r#"
pub struct MapEntry {
    key: str,
    val: str,
}

pub struct StrMap {
    entries: [MapEntry],
}

pub fn map_new() -> StrMap {
    let empty: [MapEntry] = []
    StrMap { entries: empty }
}

pub fn map_set(m: StrMap, key: str, val: str) {
    let mut i = 0
    while i < len(m.entries) {
        if m.entries[i].key == key {
            set_at(m.entries, i, MapEntry { key: key, val: val })
            return
        }
        i = i + 1
    }
    push(m.entries, MapEntry { key: key, val: val })
}

pub fn map_get(m: StrMap, key: str) -> Option<str> {
    for e in m.entries {
        if e.key == key {
            return Some(e.val)
        }
    }
    None
}

pub fn map_has(m: StrMap, key: str) -> bool {
    for e in m.entries {
        if e.key == key {
            return true
        }
    }
    false
}

pub fn map_remove(m: StrMap, key: str) {
    let mut i = 0
    while i < len(m.entries) {
        if m.entries[i].key == key {
            remove_at(m.entries, i)
            return
        }
        i = i + 1
    }
}

pub fn map_with(m: StrMap, key: str, val: str) -> StrMap {
    let mut entries: [MapEntry] = []
    let mut found = false
    for e in m.entries {
        if e.key == key {
            push(entries, MapEntry { key: key, val: val })
            found = true
        } else {
            push(entries, e)
        }
    }
    if not found {
        push(entries, MapEntry { key: key, val: val })
    }
    StrMap { entries: entries }
}

pub fn map_without(m: StrMap, key: str) -> StrMap {
    let mut entries: [MapEntry] = []
    for e in m.entries {
        if e.key != key {
            push(entries, e)
        }
    }
    StrMap { entries: entries }
}

pub fn map_len(m: StrMap) -> int {
    len(m.entries)
}
"#;

const STD_UI_SRC: &str = r#"
import "std/dom"

pub struct Attr {
    name: str,
    val: str,
}

// `spec` es el nombre del evento y, si solo interesan unas teclas, cada una detrás de un
// salto de línea. `flags` suma 1 (cancela la acción del navegador), 2 (no sigue hacia los
// elementos de fuera), 4 (navegación de `ui_link`), 8 (casilla de `ui_checkbox`), 16 (abre el diálogo modal) y 32 (filas visibles de `table_view`).
pub struct UiEvent {
    spec: str,
    flags: int,
    cb: fn(str),
}

pub struct VNode {
    tag: str,
    key: str,
    cls: str,
    text: str,
    value: str,
    attrs: [Attr],
    children: [VNode],
    on_click: Option<fn()>,
    on_input: Option<fn(str)>,
    on_keydown: Option<fn(str)>,
    on_submit: Option<fn()>,
    events: Option<[UiEvent]>,
}

pub struct MountedNode {
    handle: int,
    tag: str,
    key: str,
    cls: str,
    text: str,
    value: str,
    attrs: [Attr],
    children: [MountedNode],
    has_click: bool,
    has_input: bool,
    has_keydown: bool,
    has_submit: bool,
    events: int,
}

pub fn ui_attr(name: str, val: str) -> Attr {
    Attr { name: name, val: val }
}

// Entrega un valor al CSS en una variable: `ui_var(nodo, "--gastos-avance", "40%")`.
pub fn ui_var(node: VNode, name: str, val: str) -> VNode {
    if not str_starts_with(name, "--") {
        panic("el nombre de ui_var debe empezar por --")
    }
    let attrs: [Attr] = []
    for a in node.attrs {
        if a.name != name {
            push(attrs, a)
        }
    }
    push(attrs, ui_attr(name, val))
    VNode { ..node, attrs: attrs }
}

pub fn ui_el(tag: str, cls: str, children: [VNode]) -> VNode {
    let ea: [Attr] = []
    VNode {
        tag: tag, key: "", cls: cls, text: "", value: "",
        attrs: ea, children: children,
        on_click: None, on_input: None, on_keydown: None, on_submit: None, events: None,
    }
}

pub fn ui_el_attrs(tag: str, cls: str, attrs: [Attr], children: [VNode]) -> VNode {
    VNode {
        tag: tag, key: "", cls: cls, text: "", value: "",
        attrs: attrs, children: children,
        on_click: None, on_input: None, on_keydown: None, on_submit: None, events: None,
    }
}

pub fn ui_leaf(tag: str, cls: str, text: str) -> VNode {
    let ea: [Attr] = []
    let ec: [VNode] = []
    VNode {
        tag: tag, key: "", cls: cls, text: text, value: "",
        attrs: ea, children: ec,
        on_click: None, on_input: None, on_keydown: None, on_submit: None, events: None,
    }
}

pub fn ui_btn(cls: str, text: str, cb: fn()) -> VNode {
    let ea: [Attr] = []
    let ec: [VNode] = []
    VNode {
        tag: "button", key: "", cls: cls, text: text, value: "",
        attrs: ea, children: ec,
        on_click: Some(cb), on_input: None, on_keydown: None, on_submit: None, events: None,
    }
}

pub fn ui_input(cls: str, placeholder: str, value: str, on_input: fn(str), on_keydown: fn(str)) -> VNode {
    let attrs = [
        Attr { name: "type", val: "text" },
        Attr { name: "placeholder", val: placeholder },
    ]
    let ec: [VNode] = []
    VNode {
        tag: "input", key: "", cls: cls, text: "", value: value,
        attrs: attrs, children: ec,
        on_click: None, on_input: Some(on_input), on_keydown: Some(on_keydown), on_submit: None, events: None,
    }
}

pub fn ui_form(cls: str, on_submit: fn(), children: [VNode]) -> VNode {
    let ea: [Attr] = []
    VNode {
        tag: "form", key: "", cls: cls, text: "", value: "",
        attrs: ea, children: children,
        on_click: None, on_input: None, on_keydown: None, on_submit: Some(on_submit), events: None,
    }
}

// En un clic normal a otra página del mismo sitio llama a `on_click` en vez de recargar.
pub fn ui_link(cls: str, href: str, text: str, on_click: fn()) -> VNode {
    ui_event(VNode { ..ui_leaf("a", cls, text), attrs: [ui_attr("href", href)] }, "click", 4, |_v: str| on_click())
}

// La casilla muestra siempre `checked`, aunque el modelo no acepte el clic.
pub fn ui_checkbox(cls: str, checked: bool, on_check: fn(bool)) -> VNode {
    let attrs = [ui_attr("type", "checkbox")]
    if checked {
        push(attrs, ui_attr("checked", ""))
    }
    ui_event(ui_el_attrs("input", cls, attrs, []), "change", 8, |v: str| on_check(v == "true"))
}

fn ui_event(node: VNode, spec: str, flags: int, cb: fn(str)) -> VNode {
    let events: [UiEvent] = []
    match node.events {
        Some(before) => {
            for e in before {
                push(events, e)
            }
        },
        None => {},
    }
    push(events, UiEvent { spec: spec, flags: flags, cb: cb })
    VNode { ..node, events: Some(events) }
}

pub fn ui_on(node: VNode, event: str, cb: fn(str)) -> VNode {
    ui_event(node, event, 0, cb)
}

pub fn ui_on_change(node: VNode, cb: fn(str)) -> VNode {
    ui_event(node, "change", 0, cb)
}

pub fn ui_on_check(node: VNode, cb: fn(bool)) -> VNode {
    ui_event(node, "change", 0, |v: str| cb(v == "true"))
}

pub fn ui_on_focus(node: VNode, cb: fn()) -> VNode {
    ui_event(node, "focus", 0, |_v: str| cb())
}

pub fn ui_on_blur(node: VNode, cb: fn()) -> VNode {
    ui_event(node, "blur", 0, |_v: str| cb())
}

pub fn ui_on_scroll(node: VNode, cb: fn(int)) -> VNode {
    ui_event(node, "scroll", 0, |v: str| {
        match str_to_int(v) {
            Some(top) => cb(top),
            None => {},
        }
    })
}

// Atiende solo esas teclas y evita lo que haría con ellas el navegador.
pub fn ui_on_keys(node: VNode, keys: [str], cb: fn(str)) -> VNode {
    let mut spec = "keydown"
    for k in keys {
        spec = spec + "\n" + k
    }
    ui_event(node, spec, 1, cb)
}

// Los clics de `node` no llegan a los elementos que lo contienen.
pub fn ui_stop(node: VNode) -> VNode {
    ui_event(node, "click", 2, |_v: str| {})
}

// Al pulsar `node` con el ratón, el foco se queda donde estaba. El clic funciona igual. Es para lo
// que acompaña a un campo mientras se escribe, como una lista de sugerencias.
pub fn ui_keep_focus(node: VNode) -> VNode {
    ui_event(node, "mousedown", 1, |_v: str| {})
}

// Diálogo modal nativo: el navegador retiene el foco dentro y, al cerrarlo, lo devuelve a
// donde estaba. Está abierto mientras forme parte de la vista. `on_close` se llama con Escape.
pub fn ui_dialog(id: str, title: str, children: [VNode], on_close: fn()) -> VNode {
    let head = VNode { ..ui_leaf("h2", "rt-dialog-title", title), attrs: [ui_attr("id", id + "-title")] }
    let body = [head]
    for c in children {
        push(body, c)
    }
    let attrs = [ui_attr("id", id), ui_attr("aria-labelledby", id + "-title")]
    let node = ui_event(ui_el_attrs("dialog", "rt-dialog", attrs, body), "cancel", 17, |_v: str| on_close())
    // El navegador puede cerrarlo sin preguntar si se pulsa Escape dos veces.
    ui_keyed(id, ui_event(node, "close", 0, |_v: str| on_close()))
}

pub fn ui_keyed(key: str, node: VNode) -> VNode {
    VNode { ..node, key: key }
}

fn ui_find_attr(attrs: [Attr], name: str) -> Option<str> {
    for a in attrs {
        if a.name == name {
            return Some(a.val)
        }
    }
    None
}

// Conecta los eventos de `node`, quita los que ya no tiene y anota cuáles quedan.
fn ui_mounted(h: int, node: VNode, children: [MountedNode], old: Option<MountedNode>) -> MountedNode {
    let (had_click, had_input, had_keydown, had_submit, had_events) = match old {
        Some(o) => (o.has_click, o.has_input, o.has_keydown, o.has_submit, o.events),
        None => (false, false, false, false, 0),
    }
    let has_click = match node.on_click {
        Some(cb) => {
            dom_set_click_fn(h, cb)
            true
        },
        None => false,
    }
    if had_click and not has_click {
        dom_clear_fn(h, 0)
    }
    let has_input = match node.on_input {
        Some(cb) => {
            dom_set_input_fn(h, cb)
            true
        },
        None => false,
    }
    if had_input and not has_input {
        dom_clear_fn(h, 1)
    }
    let has_keydown = match node.on_keydown {
        Some(cb) => {
            dom_set_keydown_fn(h, cb)
            true
        },
        None => false,
    }
    if had_keydown and not has_keydown {
        dom_clear_fn(h, 2)
    }
    let has_submit = match node.on_submit {
        Some(cb) => {
            dom_set_submit_fn(h, cb)
            true
        },
        None => false,
    }
    if had_submit and not has_submit {
        dom_clear_fn(h, 3)
    }
    let mut events = 0
    match node.events {
        Some(list) => {
            for e in list {
                dom_set_event_fn(h, events, e.spec, e.flags, e.cb)
                events = events + 1
            }
        },
        None => {},
    }
    if had_events > events {
        dom_clear_events(h, events)
    }
    MountedNode {
        handle: h,
        tag: node.tag,
        key: node.key,
        cls: node.cls,
        text: node.text,
        value: node.value,
        attrs: node.attrs,
        children: children,
        has_click: has_click,
        has_input: has_input,
        has_keydown: has_keydown,
        has_submit: has_submit,
        events: events,
    }
}

// Si las opciones de un `select` cambian, hay que volver a aplicarle su valor.
fn ui_same_options(old: [MountedNode], next: [VNode]) -> bool {
    if len(old) != len(next) {
        return false
    }
    let mut i = 0
    while i < len(old) {
        let o = old[i]
        let n = next[i]
        if o.key != n.key or o.text != n.text or o.attrs != n.attrs {
            return false
        }
        if not ui_same_options(o.children, n.children) {
            return false
        }
        i = i + 1
    }
    true
}

fn ui_mount_before(parent: int, node: VNode, ref_handle: int) -> MountedNode {
    let h = dom_create_in(parent, node.tag)
    if ref_handle != 0 {
        dom_insert_before(parent, h, ref_handle)
    } else {
        dom_append(parent, h)
    }
    if node.cls != "" {
        cmd_set_attr(h, "class", node.cls)
    }
    for a in node.attrs {
        cmd_set_attr(h, a.name, a.val)
    }
    if len(node.children) == 0 and node.text != "" {
        cmd_set_text(h, node.text)
    }
    let mounted_children: [MountedNode] = []
    for child in node.children {
        push(mounted_children, ui_mount_before(h, child, 0))
    }
    // Después de los hijos: un `select` necesita tener ya sus opciones.
    if node.value != "" {
        cmd_set_prop_value(h, node.value)
    }
    ui_mounted(h, node, mounted_children, None)
}

pub fn ui_mount(parent: int, node: VNode) -> MountedNode {
    ui_mount_before(parent, node, 0)
}

fn ui_unmount(node: MountedNode) {
    for child in node.children {
        ui_unmount(child)
    }
    dom_remove(node.handle)
}

fn ui_same_key(old: MountedNode, next: VNode) -> bool {
    old.key == next.key and old.tag == next.tag
}

fn ui_key_hash(key: str) -> int {
    let mut h = 7
    let mut i = 0
    while i < str_len(key) {
        h = (h * 31 + str_byte(key, i)) % 1000003
        i = i + 1
    }
    h
}

// Tabla de claves: devuelve el primer hijo de cada casilla y deja en `chain` el
// siguiente de cada hijo, en el orden de la lista. `-1` es el final.
fn ui_index_keys(nodes: [MountedNode], chain: [int]) -> [int] {
    let heads: [int] = []
    let size = len(nodes) * 2 + 1
    let mut i = 0
    while i < size {
        push(heads, -1)
        i = i + 1
    }
    for _n in nodes {
        push(chain, -1)
    }
    i = len(nodes)
    while i > 0 {
        i = i - 1
        let b = ui_key_hash(nodes[i].key) % size
        set_at(chain, i, heads[b])
        set_at(heads, b, i)
    }
    heads
}

fn ui_patch_same(old: MountedNode, next: VNode) -> MountedNode {
    let h = old.handle
    if old.cls != next.cls {
        if next.cls == "" {
            cmd_remove_attr(h, "class")
        } else {
            cmd_set_attr(h, "class", next.cls)
        }
    }
    for old_a in old.attrs {
        match ui_find_attr(next.attrs, old_a.name) {
            Some(_) => {},
            None => cmd_remove_attr(h, old_a.name),
        }
    }
    for next_a in next.attrs {
        let changed = match ui_find_attr(old.attrs, next_a.name) {
            Some(ov) => ov != next_a.val,
            None => true,
        }
        if changed {
            cmd_set_attr(h, next_a.name, next_a.val)
        }
    }
    // El texto de un elemento con hijos no se muestra.
    let old_text = if len(old.children) == 0 { old.text } else { "" }
    let next_text = if len(next.children) == 0 { next.text } else { "" }
    if old_text != next_text {
        cmd_set_text(h, next_text)
        if len(next.children) > 0 {
            // El borrado tiene que llegar antes que los hijos nuevos.
            cmd_flush()
        }
    }

    let mut has_keys = false
    for oc in old.children {
        if oc.key != "" {
            has_keys = true
            break
        }
    }
    if not has_keys {
        for nc in next.children {
            if nc.key != "" {
                has_keys = true
                break
            }
        }
    }

    let old_len = len(old.children)
    let next_len = len(next.children)
    let patched: [MountedNode] = []

    if not has_keys {
        let min_len = if old_len < next_len { old_len } else { next_len }
        let mut i = 0
        while i < min_len {
            push(patched, ui_patch(h, old.children[i], next.children[i]))
            i = i + 1
        }
        while i < next_len {
            push(patched, ui_mount_before(h, next.children[i], 0))
            i = i + 1
        }
        let mut j = next_len
        while j < old_len {
            ui_unmount(old.children[j])
            j = j + 1
        }
    } else {
        let used: [bool] = []
        let mut u = 0
        while u < old_len {
            push(used, false)
            u = u + 1
        }
        let match_idx: [int] = []
        // Lo normal es que casi todo siga en orden: se prueba el primer hijo libre y,
        // si no es, se busca por clave en un índice que solo se crea si hace falta.
        let mut low = 0
        let mut heads: [int] = []
        let chain: [int] = []
        let mut ni = 0
        while ni < next_len {
            let nc = next.children[ni]
            while low < old_len and used[low] {
                low = low + 1
            }
            let mut found = -1
            if low < old_len {
                if ui_same_key(old.children[low], nc) {
                    found = low
                } else {
                    if len(heads) == 0 {
                        heads = ui_index_keys(old.children, chain)
                    }
                    let mut oi = heads[ui_key_hash(nc.key) % len(heads)]
                    while oi >= 0 {
                        if not used[oi] and ui_same_key(old.children[oi], nc) {
                            found = oi
                            break
                        }
                        oi = chain[oi]
                    }
                }
            }
            if found >= 0 {
                set_at(used, found, true)
            }
            push(match_idx, found)
            ni = ni + 1
        }
        let mut oi = 0
        while oi < old_len {
            if not used[oi] {
                ui_unmount(old.children[oi])
            }
            oi = oi + 1
        }
        let rev_patched: [MountedNode] = []
        let mut next_ref = 0
        // Los hijos que ya están en orden no se tocan: mover un nodo le quita el foco.
        let mut last_kept = old_len
        let mut rk = next_len
        while rk > 0 {
            rk = rk - 1
            let mi = match_idx[rk]
            let m = if mi >= 0 {
                let p = ui_patch_same(old.children[mi], next.children[rk])
                if mi < last_kept {
                    last_kept = mi
                } else {
                    dom_insert_before(h, p.handle, next_ref)
                }
                p
            } else {
                ui_mount_before(h, next.children[rk], next_ref)
            }
            push(rev_patched, m)
            next_ref = m.handle
        }
        let mut fk = len(rev_patched)
        while fk > 0 {
            fk = fk - 1
            push(patched, rev_patched[fk])
        }
    }

    let reset_select = next.tag == "select" and next.value != "" and not ui_same_options(old.children, next.children)
    if old.value != next.value or reset_select {
        cmd_set_prop_value(h, next.value)
    }
    ui_mounted(h, next, patched, Some(old))
}

pub fn ui_patch(parent: int, old: MountedNode, next: VNode) -> MountedNode {
    if old.tag != next.tag or old.key != next.key {
        // El nuevo ocupa el sitio del anterior.
        let m = ui_mount_before(parent, next, old.handle)
        ui_unmount(old)
        return m
    }
    ui_patch_same(old, next)
}

pub fn ui_render(root_handle: int, prev: Option<MountedNode>, next: VNode) -> MountedNode {
    cmd_begin()
    let mounted = match prev {
        Some(old) => ui_patch(root_handle, old, next),
        None => ui_mount(root_handle, next),
    }
    cmd_flush()
    mounted
}
"#;

const STD_APP_SRC: &str = r#"
import "std/ui"
import rt.app_try(draw: fn(), undo: fn(), again: fn())

// Estado del runtime: listas de un elemento usadas como celdas mutables.
// Es la única mutación; `update` y `view` del usuario pueden ser puras.
struct AppRt<M, G> {
    root: int,
    model: [M],
    mounted: [Option<MountedNode>],
    update: fn(M, G) -> M,
    view: fn(M, fn(G)) -> VNode,
    effect: fn(M, G, fn(G)),
}

// Si la vista falla, la pantalla no se ha tocado. Si falla el dibujo, `app_restore` la rehace.
fn app_draw<M, G>(rt_app: AppRt<M, G>, model: M, send: fn(G)) {
    let view = rt_app.view
    let tree = view(model, send)
    app_try(
        || { set_at(rt_app.mounted, 0, Some(ui_render(rt_app.root, rt_app.mounted[0], tree))) },
        || { app_restore<M, G>(rt_app, send) },
        || { app_redraw<M, G>(rt_app, send) },
    )
}

fn app_clear(root: int) {
    cmd_begin()
    cmd_clear(root)
    cmd_flush()
}

// Dibuja desde cero el último modelo bueno. Se usa si faltó memoria hasta para `app_restore`.
fn app_redraw<M, G>(rt_app: AppRt<M, G>, send: fn(G)) {
    let none: Option<MountedNode> = None
    app_clear(rt_app.root)
    let view = rt_app.view
    set_at(rt_app.mounted, 0, Some(ui_render(rt_app.root, none, view(rt_app.model[0], send))))
}

// Un dibujo a medias mezcla datos nuevos y viejos: se quita y se vuelve a dibujar el último
// modelo que se mostró bien.
fn app_restore<M, G>(rt_app: AppRt<M, G>, send: fn(G)) {
    let prev = rt_app.mounted[0]
    let none: Option<MountedNode> = None
    set_at(rt_app.mounted, 0, none)
    app_clear(rt_app.root)
    match prev {
        Some(old) => {
            ui_unmount(old)
            let view = rt_app.view
            set_at(rt_app.mounted, 0, Some(ui_render(rt_app.root, none, view(rt_app.model[0], send))))
        },
        None => {},
    }
}

fn app_step<M, G>(rt_app: AppRt<M, G>, msg: G) {
    let update = rt_app.update
    let effect = rt_app.effect
    let send = |m: G| app_step<M, G>(rt_app, m)
    let next = update(rt_app.model[0], msg)
    // Tampoco se pudo rehacer la pantalla la vez anterior: puede quedar algo a medias.
    match rt_app.mounted[0] {
        None => app_clear(rt_app.root),
        Some(_) => {},
    }
    app_draw<M, G>(rt_app, next, send)
    // El modelo nuevo solo se guarda si se ha podido mostrar.
    set_at(rt_app.model, 0, next)
    effect(rt_app.model[0], msg, send)
}

// Monta la app y devuelve `send`, para conectar router, timers o sockets.
// `effect` se ejecuta después de dibujar, con el modelo nuevo y el mensaje.
pub fn app_run_fx<M, G>(
    selector: str,
    init: M,
    update: fn(M, G) -> M,
    view: fn(M, fn(G)) -> VNode,
    effect: fn(M, G, fn(G)),
) -> fn(G) {
    let none: Option<MountedNode> = None
    let rt_app = AppRt<M, G> {
        root: dom_query(selector),
        model: [init],
        mounted: [none],
        update: update,
        view: view,
        effect: effect,
    }
    let send = |m: G| app_step<M, G>(rt_app, m)
    app_draw<M, G>(rt_app, init, send)
    send
}

pub fn app_run<M, G>(
    selector: str,
    init: M,
    update: fn(M, G) -> M,
    view: fn(M, fn(G)) -> VNode,
) -> fn(G) {
    app_run_fx<M, G>(selector, init, update, view, |_m: M, _g: G, _s: fn(G)| {})
}
"#;

const STD_JSON_SRC: &str = r#"
import rt.text_float(x: float) -> str
import rt.text_to_float(s: str) -> float

pub struct JsonEntry {
    key: str,
    val: Json,
}

pub enum Json {
    Null,
    Bool(bool),
    Num(int),
    Big(i64),
    Float(float),
    Str(str),
    Arr([Json]),
    Obj([JsonEntry]),
}

struct JsonRes {
    ok: bool,
    val: Json,
    pos: int,
    err: str,
}

fn json_hex_digit(n: int) -> str {
    char_to_str(if n < 10 { 48 + n } else { 87 + n })
}

// Valor de las 4 cifras hexadecimales que empiezan en `pos`, o -1.
fn json_hex4(s: str, pos: int) -> int {
    if pos + 4 > str_len(s) {
        return -1
    }
    let mut v = 0
    let mut i = pos
    while i < pos + 4 {
        let b = str_byte(s, i)
        let mut d = -1
        if b >= 48 and b <= 57 {
            d = b - 48
        } else if b >= 97 and b <= 102 {
            d = b - 87
        } else if b >= 65 and b <= 70 {
            d = b - 55
        }
        if d < 0 {
            return -1
        }
        v = v * 16 + d
        i = i + 1
    }
    v
}

fn json_write_str(s: str, out: [str]) {
    let n = str_len(s)
    push(out, "\"")
    // Lo que no necesita escape se copia por tramos: `from` es donde empieza el actual.
    let mut from = 0
    let mut i = 0
    while i < n {
        let b = str_byte(s, i)
        if b < 32 or b == 34 or b == 92 {
            push(out, str_slice(s, from, i))
            push(out, if b == 34 { "\\\"" }
                else if b == 92 { "\\\\" }
                else if b == 10 { "\\n" }
                else if b == 9 { "\\t" }
                else if b == 13 { "\\r" }
                else { "\\u00" + json_hex_digit(b / 16) + json_hex_digit(b % 16) })
            from = i + 1
        }
        i = i + 1
    }
    push(out, if from == 0 { s } else { str_slice(s, from, n) })
    push(out, "\"")
}

pub fn json_stringify(j: Json) -> str {
    let out: [str] = []
    json_write(j, out)
    str_concat(out)
}

// Añade a `out` los trozos del texto. Unirlos al final evita copiar lo ya escrito en cada paso.
fn json_write(j: Json, out: [str]) {
    match j {
        Json::Null => push(out, "null"),
        Json::Bool(b) => push(out, if b { "true" } else { "false" }),
        Json::Num(n) => push(out, int_to_str(n)),
        Json::Big(n) => push(out, "${n}"),
        // JSON no tiene NaN ni infinitos: se escriben como `null`, igual que en JavaScript.
        Json::Float(x) => push(out, if x - x == 0.0 { text_float(x) } else { "null" }),
        Json::Str(s) => json_write_str(s, out),
        Json::Arr(xs) => {
            push(out, "[")
            let mut i = 0
            while i < len(xs) {
                if i > 0 { push(out, ",") }
                json_write(xs[i], out)
                i = i + 1
            }
            push(out, "]")
        },
        Json::Obj(entries) => {
            push(out, "{")
            let mut i = 0
            while i < len(entries) {
                if i > 0 { push(out, ",") }
                let e = entries[i]
                json_write_str(e.key, out)
                push(out, ":")
                json_write(e.val, out)
                i = i + 1
            }
            push(out, "}")
        },
    }
}

fn json_skip_ws(s: str, start_pos: int) -> int {
    let mut pos = start_pos
    let n = str_len(s)
    while pos < n {
        let b = str_byte(s, pos)
        if b == 32 or b == 9 or b == 10 or b == 13 {
            pos = pos + 1
        } else {
            break
        }
    }
    pos
}

fn json_err(pos: int, msg: str) -> JsonRes {
    JsonRes { ok: false, val: Json::Null, pos: pos, err: msg }
}

fn json_ok(val: Json, pos: int) -> JsonRes {
    JsonRes { ok: true, val: val, pos: pos, err: "" }
}

fn json_parse_str_raw(s: str, start_pos: int) -> JsonRes {
    let n = str_len(s)
    let mut i = start_pos + 1
    let out: [str] = []
    // Lo que no lleva escape se copia por tramos: `from` es donde empieza el actual.
    let mut from = i
    while i < n {
        let b = str_byte(s, i)
        if b == 34 {
            let last = str_slice(s, from, i)
            if len(out) == 0 { return json_ok(Json::Str(last), i + 1) }
            push(out, last)
            return json_ok(Json::Str(str_concat(out)), i + 1)
        }
        if b == 92 {
            let at = i
            i = i + 1
            if i >= n { return json_err(i, "escape sin terminar") }
            let esc = str_byte(s, i)
            let mut c = 0
            if esc == 110 { c = 10 }
            else if esc == 116 { c = 9 }
            else if esc == 114 { c = 13 }
            else if esc == 98 { c = 8 }
            else if esc == 102 { c = 12 }
            else if esc == 34 or esc == 92 or esc == 47 { c = esc }
            else if esc == 117 {
                c = json_hex4(s, i + 1)
                if c < 0 { return json_err(i, "escape \\u inválido en cadena JSON") }
                i = i + 4
                if c >= 55296 and c <= 57343 {
                    // Los caracteres fuera del plano básico llegan como dos mitades. Una mitad
                    // suelta no es un carácter: `char_to_str` la cambia por U+FFFD.
                    let paired = c < 56320 and i + 2 < n and str_byte(s, i + 1) == 92 and str_byte(s, i + 2) == 117
                    let low = if paired { json_hex4(s, i + 3) } else { -1 }
                    if low >= 56320 and low <= 57343 {
                        c = 65536 + (c - 55296) * 1024 + (low - 56320)
                        i = i + 6
                    }
                }
            }
            else { return json_err(i, "escape desconocido en cadena JSON") }
            push(out, str_slice(s, from, at))
            push(out, char_to_str(c))
            from = i + 1
        }
        i = i + 1
    }
    json_err(start_pos, "cadena JSON sin cerrar")
}

// Posición tras las cifras que empiezan en `pos`.
fn json_skip_digits(s: str, pos: int) -> int {
    let mut i = pos
    while i < str_len(s) and str_byte(s, i) >= 48 and str_byte(s, i) <= 57 {
        i = i + 1
    }
    i
}

// Entero que no cabe en `int`. Se acumula en negativo porque el mínimo de `i64` no tiene
// positivo.
fn json_big(raw: str) -> Option<i64> {
    let neg = str_byte(raw, 0) == 45
    let min: i64 = -9223372036854775807 - 1
    let mut v: i64 = 0
    let mut i = if neg { 1 } else { 0 }
    while i < str_len(raw) {
        let d = (str_byte(raw, i) - 48) as i64
        if v < (min + d) / 10 {
            return None
        }
        v = v * 10 - d
        i = i + 1
    }
    if neg {
        return Some(v)
    }
    if v == min { None } else { Some(0 - v) }
}

fn json_parse_num(s: str, start_pos: int) -> JsonRes {
    let n = str_len(s)
    let first = if str_byte(s, start_pos) == 45 { start_pos + 1 } else { start_pos }
    let mut i = json_skip_digits(s, first)
    if i == first {
        return json_err(start_pos, "número JSON inválido")
    }
    if str_byte(s, first) == 48 and i > first + 1 {
        return json_err(start_pos, "un número JSON no puede empezar por 0")
    }
    let mut is_float = false
    if i < n and str_byte(s, i) == 46 {
        let end = json_skip_digits(s, i + 1)
        if end == i + 1 {
            return json_err(end, "faltan decimales en un número JSON")
        }
        i = end
        is_float = true
    }
    if i < n and (str_byte(s, i) == 101 or str_byte(s, i) == 69) {
        let mut from = i + 1
        if from < n and (str_byte(s, from) == 43 or str_byte(s, from) == 45) {
            from = from + 1
        }
        let end = json_skip_digits(s, from)
        if end == from {
            return json_err(end, "falta el exponente en un número JSON")
        }
        i = end
        is_float = true
    }
    let raw = str_slice(s, start_pos, i)
    if is_float {
        json_ok(Json::Float(text_to_float(raw)), i)
    } else {
        match str_to_int(raw) {
            Some(num) => json_ok(Json::Num(num), i),
            None => match json_big(raw) {
                Some(num) => json_ok(Json::Big(num), i),
                None => json_err(start_pos, "entero fuera de rango"),
            },
        }
    }
}

fn json_parse_val(s: str, pos0: int) -> JsonRes {
    let pos = json_skip_ws(s, pos0)
    let n = str_len(s)
    if pos >= n {
        return json_err(pos, "fin inesperado de JSON")
    }
    let b = str_byte(s, pos)
    if b == 34 {
        return json_parse_str_raw(s, pos)
    }
    if b == 123 {
        return json_parse_obj(s, pos)
    }
    if b == 91 {
        return json_parse_arr(s, pos)
    }
    if b == 116 and pos + 4 <= n and str_slice(s, pos, pos + 4) == "true" {
        return json_ok(Json::Bool(true), pos + 4)
    }
    if b == 102 and pos + 5 <= n and str_slice(s, pos, pos + 5) == "false" {
        return json_ok(Json::Bool(false), pos + 5)
    }
    if b == 110 and pos + 4 <= n and str_slice(s, pos, pos + 4) == "null" {
        return json_ok(Json::Null, pos + 4)
    }
    if b == 45 or (b >= 48 and b <= 57) {
        return json_parse_num(s, pos)
    }
    json_err(pos, "token JSON inesperado")
}

fn json_parse_arr(s: str, pos0: int) -> JsonRes {
    let n = str_len(s)
    let mut pos = json_skip_ws(s, pos0 + 1)
    let items: [Json] = []
    if pos < n and str_byte(s, pos) == 93 {
        return json_ok(Json::Arr(items), pos + 1)
    }
    while pos < n {
        let r = json_parse_val(s, pos)
        if not r.ok { return r }
        push(items, r.val)
        pos = json_skip_ws(s, r.pos)
        if pos < n and str_byte(s, pos) == 44 {
            pos = pos + 1
        } else if pos < n and str_byte(s, pos) == 93 {
            return json_ok(Json::Arr(items), pos + 1)
        } else {
            return json_err(pos, "se esperaba ',' o ']' en array JSON")
        }
    }
    json_err(pos0, "array JSON sin cerrar")
}

fn json_parse_obj(s: str, pos0: int) -> JsonRes {
    let n = str_len(s)
    let mut pos = json_skip_ws(s, pos0 + 1)
    let entries: [JsonEntry] = []
    if pos < n and str_byte(s, pos) == 125 {
        return json_ok(Json::Obj(entries), pos + 1)
    }
    while pos < n {
        pos = json_skip_ws(s, pos)
        if pos >= n or str_byte(s, pos) != 34 {
            return json_err(pos, "se esperaba clave string en objeto JSON")
        }
        let kr = json_parse_str_raw(s, pos)
        if not kr.ok { return kr }
        let key_str = match kr.val {
            Json::Str(k) => k,
            _ => "",
        }
        pos = json_skip_ws(s, kr.pos)
        if pos >= n or str_byte(s, pos) != 58 {
            return json_err(pos, "se esperaba ':' tras clave JSON")
        }
        let vr = json_parse_val(s, pos + 1)
        if not vr.ok { return vr }
        push(entries, JsonEntry { key: key_str, val: vr.val })
        pos = json_skip_ws(s, vr.pos)
        if pos < n and str_byte(s, pos) == 44 {
            pos = pos + 1
        } else if pos < n and str_byte(s, pos) == 125 {
            return json_ok(Json::Obj(entries), pos + 1)
        } else {
            return json_err(pos, "se esperaba ',' o '}' en objeto JSON")
        }
    }
    json_err(pos0, "objeto JSON sin cerrar")
}

pub fn json_parse(src: str) -> Result<Json, str> {
    let r = json_parse_val(src, 0)
    if not r.ok {
        return Err(r.err)
    }
    let tail = json_skip_ws(src, r.pos)
    if tail != str_len(src) {
        return Err("contenido extra tras JSON")
    }
    Ok(r.val)
}

pub fn json_get(obj: Json, key: str) -> Option<Json> {
    match obj {
        Json::Obj(entries) => {
            for e in entries {
                if e.key == key {
                    return Some(e.val)
                }
            }
            None
        },
        _ => None,
    }
}

// --- Usadas por los tipos `json struct` y `json enum`. Un error es `ruta: motivo`; el de un
// valor suelto empieza por `:`. ---

fn json_at(key: str, e: str) -> str {
    if str_starts_with(e, ":") or str_starts_with(e, "[") { key + e } else { key + "." + e }
}

// Un campo que falta se lee como `null`.
fn json_field<T>(j: Json, key: str, read: fn(Json) -> Result<T, str>) -> Result<T, str> {
    match j {
        Json::Obj(_) => {},
        _ => {
            return Err(": se esperaba un objeto")
        },
    }
    let (val, missing) = match json_get(j, key) {
        Some(v) => (v, false),
        None => (Json::Null, true),
    }
    match read(val) {
        Ok(v) => Ok(v),
        Err(e) => Err(if missing { key + ": falta" } else { json_at(key, e) }),
    }
}

fn json_read_int(j: Json) -> Result<int, str> {
    match j { Json::Num(n) => Ok(n), _ => Err(": se esperaba un entero") }
}

fn json_read_i64(j: Json) -> Result<i64, str> {
    match json_as_i64(j) { Some(n) => Ok(n), None => Err(": se esperaba un entero") }
}

fn json_read_float(j: Json) -> Result<float, str> {
    match json_as_float(j) { Some(n) => Ok(n), None => Err(": se esperaba un número") }
}

fn json_read_bool(j: Json) -> Result<bool, str> {
    match j { Json::Bool(b) => Ok(b), _ => Err(": se esperaba true o false") }
}

fn json_read_str(j: Json) -> Result<str, str> {
    match j { Json::Str(s) => Ok(s), _ => Err(": se esperaba un texto") }
}

fn json_read_json(j: Json) -> Result<Json, str> { Ok(j) }

fn json_read_list<T>(j: Json, read: fn(Json) -> Result<T, str>) -> Result<[T], str> {
    let out: [T] = []
    match j {
        Json::Arr(xs) => {
            for x in xs {
                match read(x) {
                    Ok(v) => push(out, v),
                    Err(e) => {
                        return Err(json_at("[${len(out)}]", e))
                    },
                }
            }
            Ok(out)
        },
        _ => Err(": se esperaba una lista"),
    }
}

fn json_read_option<T>(j: Json, read: fn(Json) -> Result<T, str>) -> Result<Option<T>, str> {
    match j {
        Json::Null => Ok(None),
        _ => match read(j) { Ok(v) => Ok(Some(v)), Err(e) => Err(e) },
    }
}

fn json_write_list<T>(xs: [T], write: fn(T) -> Json) -> Json {
    let out: [Json] = []
    for x in xs {
        push(out, write(x))
    }
    Json::Arr(out)
}

fn json_write_option<T>(x: Option<T>, write: fn(T) -> Json) -> Json {
    match x { Some(v) => write(v), None => Json::Null }
}

// Lectura corta de un campo, con un valor vacío si falta o es de otro tipo.
pub fn json_str(obj: Json, key: str) -> str {
    match json_get(obj, key) {
        Some(Json::Str(s)) => s,
        _ => "",
    }
}

pub fn json_int(obj: Json, key: str) -> int {
    match json_get(obj, key) {
        Some(Json::Num(n)) => n,
        _ => 0,
    }
}

pub fn json_float(obj: Json, key: str) -> float {
    match json_get(obj, key) {
        Some(v) => match json_as_float(v) {
            Some(x) => x,
            None => 0.0,
        },
        None => 0.0,
    }
}

pub fn json_bool(obj: Json, key: str) -> bool {
    match json_get(obj, key) {
        Some(Json::Bool(b)) => b,
        _ => false,
    }
}

pub fn json_list(obj: Json, key: str) -> [Json] {
    match json_get(obj, key) {
        Some(Json::Arr(xs)) => xs,
        _ => [],
    }
}

pub fn json_entry(key: str, val: Json) -> JsonEntry {
    JsonEntry { key: key, val: val }
}

pub fn json_as_str(j: Json) -> Option<str> {
    match j {
        Json::Str(s) => Some(s),
        _ => None,
    }
}

pub fn json_as_int(j: Json) -> Option<int> {
    match j {
        Json::Num(n) => Some(n),
        _ => None,
    }
}

// Acepta cualquier entero, también los que caben en `int`.
pub fn json_as_i64(j: Json) -> Option<i64> {
    match j {
        Json::Num(n) => Some(n as i64),
        Json::Big(n) => Some(n),
        _ => None,
    }
}

pub fn json_as_float(j: Json) -> Option<float> {
    match j {
        Json::Float(x) => Some(x),
        Json::Num(n) => Some(n as float),
        Json::Big(n) => Some(n as float),
        _ => None,
    }
}

pub fn json_as_bool(j: Json) -> Option<bool> {
    match j {
        Json::Bool(b) => Some(b),
        _ => None,
    }
}
"#;

const STD_MATH_SRC: &str = r#"
pub const PI: float = 3.141592653589793
pub const TAU: float = 6.283185307179586
pub const E: float = 2.718281828459045

pub import rt.math_sin(x: float) -> float
pub import rt.math_cos(x: float) -> float
pub import rt.math_tan(x: float) -> float
pub import rt.math_atan2(y: float, x: float) -> float
pub import rt.math_pow(a: float, b: float) -> float
pub import rt.math_log(x: float) -> float
pub import rt.math_exp(x: float) -> float
pub import rt.math_random() -> float

pub fn math_abs(x: float) -> float { abs_f64(x) }
pub fn math_sqrt(x: float) -> float { sqrt_f64(x) }
pub fn math_floor(x: float) -> float { floor_f64(x) }
pub fn math_ceil(x: float) -> float { ceil_f64(x) }
pub fn math_round(x: float) -> float { round_f64(x) }
pub fn math_trunc(x: float) -> float { trunc_f64(x) }
pub fn math_min(a: float, b: float) -> float { min_f64(a, b) }
pub fn math_max(a: float, b: float) -> float { max_f64(a, b) }
pub fn math_clamp(x: float, lo: float, hi: float) -> float {
    min_f64(max_f64(x, lo), hi)
}
"#;

const STD_TIME_SRC: &str = r#"
pub import rt.time_now_ms() -> float
pub import rt.perf_now() -> float
pub import rt.time_format_iso(ms: float) -> str
pub import rt.time_set_timeout(ms: int, cb: fn()) -> int
pub import rt.time_set_interval(ms: int, cb: fn()) -> int
pub import rt.time_clear_timer(id: int)
pub import rt.raf_request(cb: fn())

// `perf_now` es su nombre anterior.
pub fn time_perf_ms() -> float { perf_now() }
"#;

const STD_WS_SRC: &str = r#"
pub import rt.ws_connect(url: str, on_open: fn(), on_msg: fn(str), on_close: fn(int)) -> int
pub import rt.ws_send(handle: int, msg: str) -> bool
pub import rt.ws_close(handle: int)
pub import rt.ws_ready_state(handle: int) -> int
"#;

const STD_LIST_SRC: &str = r#"
pub fn list_map<A, B>(xs: [A], f: fn(A) -> B) -> [B] {
    let out: [B] = []
    for x in xs {
        push(out, f(x))
    }
    out
}

pub fn list_filter<T>(xs: [T], pred: fn(T) -> bool) -> [T] {
    let out: [T] = []
    for x in xs {
        if pred(x) {
            push(out, x)
        }
    }
    out
}

pub fn list_fold<T, Acc>(xs: [T], init: Acc, f: fn(Acc, T) -> Acc) -> Acc {
    let mut acc = init
    for x in xs {
        acc = f(acc, x)
    }
    acc
}

pub fn list_any<T>(xs: [T], pred: fn(T) -> bool) -> bool {
    for x in xs {
        if pred(x) {
            return true
        }
    }
    false
}

pub fn list_find<T>(xs: [T], pred: fn(T) -> bool) -> Option<T> {
    for x in xs {
        if pred(x) {
            return Some(x)
        }
    }
    None
}

pub fn list_reverse<T>(xs: [T]) -> [T] {
    let out: [T] = []
    let mut i = len(xs) - 1
    while i >= 0 {
        push(out, xs[i])
        i = i - 1
    }
    out
}

// Copia con `v` al final.
pub fn list_add<T>(xs: [T], v: T) -> [T] {
    let out = list_slice<T>(xs, 0, len(xs))
    push(out, v)
    out
}

pub fn list_concat<T>(a: [T], b: [T]) -> [T] {
    let out = list_slice<T>(a, 0, len(a))
    for x in b {
        push(out, x)
    }
    out
}

// Copia con `v` en la posición `i`. Si `i` no existe, falla como `xs[i]`.
pub fn list_set<T>(xs: [T], i: int, v: T) -> [T] {
    let out = list_slice<T>(xs, 0, len(xs))
    set_at(out, i, v)
    out
}

// Copia sin la posición `i`. Si `i` no existe, la copia es igual.
pub fn list_remove<T>(xs: [T], i: int) -> [T] {
    let out = list_slice<T>(xs, 0, len(xs))
    remove_at(out, i)
    out
}

// Las posiciones de `from` a `to`, sin incluir `to`. Las que no existen se ignoran.
pub fn list_slice<T>(xs: [T], from: int, to: int) -> [T] {
    let out: [T] = []
    let end = if to < len(xs) { to } else { len(xs) }
    let mut i = if from > 0 { from } else { 0 }
    while i < end {
        push(out, xs[i])
        i = i + 1
    }
    out
}

// Copia ordenada. `less(a, b)` dice si `a` va antes que `b`. Los empates conservan su orden.
pub fn list_sort<T>(xs: [T], less: fn(T, T) -> bool) -> [T] {
    let n = len(xs)
    let mut from = list_filter<T>(xs, |_x: T| true)
    let mut width = 1
    while width < n {
        let to: [T] = []
        let mut lo = 0
        while lo < n {
            let mid = if n - lo < width { n } else { lo + width }
            let hi = if n - mid < width { n } else { mid + width }
            let mut a = lo
            let mut b = mid
            while a < mid or b < hi {
                if a >= mid or (b < hi and less(from[b], from[a])) {
                    push(to, from[b])
                    b = b + 1
                } else {
                    push(to, from[a])
                    a = a + 1
                }
            }
            lo = hi
        }
        from = to
        if width > n / 2 {
            break
        }
        width = width * 2
    }
    from
}
"#;

const STD_TEXT_SRC: &str = r#"
import rt.text_lower(s: str) -> str
import rt.text_upper(s: str) -> str

pub fn str_lower(s: str) -> str { text_lower(s) }
pub fn str_upper(s: str) -> str { text_upper(s) }

pub fn str_ends_with(s: str, end: str) -> bool {
    let from = str_len(s) - str_len(end)
    from >= 0 and str_slice(s, from, str_len(s)) == end
}

// Con `sep` vacío devuelve el texto entero. Avanza por posición y solo copia cada parte: cortar
// el resto en cada vuelta gastaría memoria con el cuadrado del número de partes.
pub fn str_split(s: str, sep: str) -> [str] {
    let size = str_len(sep)
    let last = str_len(s) - size
    let out: [str] = []
    let mut from = 0
    let mut at = 0
    while size > 0 and at <= last {
        let mut k = 0
        while k < size and str_byte(s, at + k) == str_byte(sep, k) {
            k = k + 1
        }
        if k == size {
            push(out, str_slice(s, from, at))
            at = at + size
            from = at
        } else {
            at = at + 1
        }
    }
    push(out, if from == 0 { s } else { str_slice(s, from, str_len(s)) })
    out
}

// Une por mitades: con muchas partes, ir añadiendo al final copiaría todo cada vez.
pub fn str_join(parts: [str], sep: str) -> str {
    let out: [str] = []
    for p in parts {
        if len(out) > 0 { push(out, sep) }
        push(out, p)
    }
    str_concat(out)
}

// Cambia todas las apariciones.
pub fn str_replace(s: str, old: str, new: str) -> str {
    str_join(str_split(s, old), new)
}
"#;

const STD_TEST_SRC: &str = include_str!("std/test.rt");
const STD_FORMAT_SRC: &str = include_str!("std/format.rt");
const STD_DATE_SRC: &str = include_str!("std/date.rt");
const STD_API_SRC: &str = include_str!("std/api.rt");
const STD_AUTH_SRC: &str = include_str!("std/auth.rt");
const STD_FORM_SRC: &str = include_str!("std/form.rt");
const STD_TABLE_SRC: &str = include_str!("std/table.rt");
const STD_DECIMAL_SRC: &str = include_str!("std/decimal.rt");
const STD_I18N_SRC: &str = include_str!("std/i18n.rt");
const STD_CSV_SRC: &str = include_str!("std/csv.rt");
const STD_FILE_SRC: &str = include_str!("std/file.rt");
const STD_TASK_SRC: &str = include_str!("std/task.rt");
const STD_REPORT_SRC: &str = include_str!("std/report.rt");
const STD_REF_SRC: &str = include_str!("std/ref.rt");
const STD_PART_SRC: &str = include_str!("std/part.rt");
const STD_COMBO_SRC: &str = include_str!("std/combo.rt");
const STD_KIT_SRC: &str = include_str!("std/kit.rt");
const STD_KIT_CSS: &str = include_str!("std/kit.css");

/// Componentes con estado propio. No está en `STD_MODULES`: es interno, y un programa que lo
/// importa recibe un aviso.
const PART_MODULE: &str = "std/part";

/// Módulos de `std`, con los más usados primero.
pub const STD_MODULES: &[&str] = &[
    "std/app",
    "std/ui",
    "std/list",
    "std/text",
    "std/json",
    "std/api",
    "std/storage",
    "std/router",
    "std/form",
    "std/table",
    "std/combo",
    "std/kit",
    "std/format",
    "std/date",
    "std/math",
    "std/time",
    "std/ref",
    "std/map",
    "std/auth",
    "std/decimal",
    "std/i18n",
    "std/csv",
    "std/file",
    "std/task",
    "std/ws",
    "std/canvas",
    "std/http",
    "std/dom",
    "std/report",
    "std/test",
];

/// Código fuente de un módulo de `std`.
pub fn std_source(path: &str) -> Option<&'static str> {
    static KIT: OnceLock<String> = OnceLock::new();
    Some(match path {
        "std/dom" => STD_DOM_SRC,
        "std/http" => STD_HTTP_SRC,
        "std/storage" => STD_STORAGE_SRC,
        "std/canvas" => STD_CANVAS_SRC,
        "std/router" => STD_ROUTER_SRC,
        "std/map" => STD_MAP_SRC,
        "std/list" => STD_LIST_SRC,
        "std/text" => STD_TEXT_SRC,
        "std/test" => STD_TEST_SRC,
        "std/format" => STD_FORMAT_SRC,
        "std/date" => STD_DATE_SRC,
        "std/api" => STD_API_SRC,
        "std/auth" => STD_AUTH_SRC,
        "std/form" => STD_FORM_SRC,
        "std/table" => STD_TABLE_SRC,
        "std/combo" => STD_COMBO_SRC,
        "std/decimal" => STD_DECIMAL_SRC,
        "std/i18n" => STD_I18N_SRC,
        "std/csv" => STD_CSV_SRC,
        "std/file" => STD_FILE_SRC,
        "std/task" => STD_TASK_SRC,
        "std/report" => STD_REPORT_SRC,
        "std/ref" => STD_REF_SRC,
        PART_MODULE => STD_PART_SRC,
        "std/kit" => KIT.get_or_init(|| kit_source("")),
        "std/math" => STD_MATH_SRC,
        "std/time" => STD_TIME_SRC,
        "std/ws" => STD_WS_SRC,
        "std/ui" => STD_UI_SRC,
        "std/app" => STD_APP_SRC,
        "std/json" => STD_JSON_SRC,
        _ => return None,
    })
}

/// `std/kit` con su hoja de estilos dentro, como un texto, y detrás la del tema elegido.
fn kit_source(theme: &str) -> String {
    STD_KIT_SRC.replace("KIT_CSS", &format!("{:?}", STD_KIT_CSS.replace('\n', " ") + theme))
}

/// Clases que `std/kit` tenía sin el prefijo `rt-`.
const OLD_KIT_CLASSES: &[&str] = &[
    "bad", "badge", "btn", "buttons", "card", "card-title", "danger", "dialog", "dialog-title", "empty",
    "empty-title", "failed", "field", "field-check", "field-error", "field-input", "field-label",
    "file-drop", "file-input", "good", "info", "loading", "no-print", "notice", "number", "primary",
    "progress", "selected", "tab", "tab-panel", "table", "table-check", "table-empty", "table-pages",
    "table-range", "table-scroll", "table-sort", "table-step", "tabs", "title", "warn",
];

/// Clases escritas entre comillas en las llamadas a `std/ui` y `std/form`, con el texto que las
/// contiene. Las que se forman uniendo textos no se pueden conocer.
fn written_classes(tokens: &[lexer::Token]) -> Vec<(String, Span)> {
    use lexer::TokenKind as T;
    let mut out = Vec::new();
    for (i, tok) in tokens.iter().enumerate() {
        let T::Ident(name) = &tok.kind else { continue };
        let next = |n: usize| tokens.get(i + n).map(|t| &t.kind);
        // Posición del argumento con la clase, contando desde el nombre.
        let at = match (name.as_str(), next(1)) {
            ("cls", Some(T::Colon)) => 2,
            ("ui_btn" | "ui_link" | "ui_input" | "ui_form" | "ui_checkbox", Some(T::LParen)) => 2,
            ("ui_el" | "ui_el_attrs" | "ui_leaf", Some(T::LParen)) if next(3) == Some(&T::Comma) => 4,
            ("form_view", Some(T::LParen)) => {
                match tokens[i..].iter().take(12).position(|t| t.kind == T::Comma) {
                    Some(comma) => comma + 1,
                    None => continue,
                }
            }
            _ => continue,
        };
        let start = i + at;
        // El argumento acaba en su coma o en el cierre de la llamada.
        let mut depth = 0;
        let end = tokens[start.min(tokens.len())..].iter().position(|t| {
            match t.kind {
                T::LParen | T::LBrace | T::LBracket => depth += 1,
                T::RParen | T::RBrace | T::RBracket => depth -= 1,
                T::Comma => return depth == 0,
                _ => {}
            }
            depth < 0
        });
        for j in start..start + end.unwrap_or(0) {
            // El argumento es el texto, o lo es una rama de su `if` o de su `match`.
            let branch = j > start && matches!(tokens[j - 1].kind, T::LBrace | T::FatArrow);
            let T::Str(classes) = &tokens[j].kind else { continue };
            if j != start && !branch {
                continue;
            }
            let mut names: Vec<&str> = classes.split_whitespace().collect();
            // En `"fila-" + tipo`, la última puede ser solo el principio de una clase.
            if tokens.get(j + 1).is_some_and(|t| t.kind == T::Plus) && !classes.ends_with(char::is_whitespace) {
                names.pop();
            }
            out.extend(names.into_iter().map(|c| (c.to_string(), tokens[j].span)));
        }
    }
    out
}

fn old_class_warning(class: &str, span: Span) -> Diagnostic {
    Diagnostic::warning(format!("la clase '{}' ya no es del kit: ahora se llama 'rt-{}'", class, class), span)
        .with_hint("si es una clase tuya, dale un nombre propio, como el del archivo y la parte: 'gastos-total'")
}

/// La clase más parecida. Si comparten el inicio, como en `envios-app` y `envios-top`, solo cuenta
/// el resto: con el nombre entero se parecerían casi todas las de un archivo.
fn closest_class<'a>(class: &str, options: &[&'a str]) -> Option<&'a str> {
    let Some((start, rest)) = class.split_once('-') else {
        return hints::closest(class, options.iter().copied());
    };
    let start = &class[..start.len() + 1];
    let (same, other): (Vec<&str>, Vec<&str>) = options.iter().copied().partition(|o| o.starts_with(start));
    let near = hints::closest(rest, same.iter().map(|o| &o[start.len()..]));
    near.and_then(|n| same.into_iter().find(|o| &o[start.len()..] == n)).or_else(|| hints::closest(class, other))
}

/// Un aviso por cada clase de `written` que no tiene CSS en el proyecto, donde aparece primero.
fn unstyled_warnings(written: &[(String, Span)], styles: &css::ProjectStyles) -> Vec<Diagnostic> {
    let mut known = HashSet::new();
    css::class_selectors(STD_KIT_CSS, &mut known);
    known.extend(OLD_KIT_CLASSES.iter().map(|c| format!("rt-{}", c)));
    let mut out = Vec::new();
    for (class, span) in written {
        if styles.has(class) || !known.insert(class.clone()) {
            continue;
        }
        let kit = OLD_KIT_CLASSES.iter().map(|c| format!("rt-{}", c)).collect::<Vec<_>>();
        let mut options: Vec<&str> = styles.names().chain(kit.iter().map(String::as_str)).collect();
        // El orden de un `HashSet` cambia en cada ejecución.
        options.sort_unstable();
        let hint = match closest_class(class, &options) {
            Some(near) => format!("¿querías decir '{}'?", near),
            None => "dale estilo en un .css, quítala o ponla en `ignore`, en la sección [css] de rt.toml".to_string(),
        };
        out.push(Diagnostic::warning(format!("la clase '{}' no está en ningún .css del proyecto", class), *span).with_hint(hint));
    }
    out
}

pub fn load_program_from_file(
    entry_path: &Path,
    diags: &mut Diagnostics,
) -> (Program, Vec<SourceFile>) {
    let mut loader = Loader::new(diags);
    let canonical = crate::paths::canonical(entry_path).unwrap_or_else(|_| entry_path.to_path_buf());
    loader.root = find_project_root(&canonical);
    loader.load_file(&canonical, Span::dummy());
    loader.finish()
}

pub fn load_program_from_str(
    name: &str,
    src: &str,
    base_dir: Option<&Path>,
    diags: &mut Diagnostics,
) -> (Program, Vec<SourceFile>) {
    let mut loader = Loader::new(diags);
    // El archivo puede no estar guardado todavía: cuenta la carpeta.
    loader.root = base_dir.and_then(|dir| project_root_from(dir));
    loader.load_source(name, src, base_dir);
    loader.finish()
}

/// Un archivo cargado. Su posición en `Loader::modules` es su `file_id`.
struct Module {
    /// Cómo nombrar el archivo en un mensaje.
    label: String,
    prog: Program,
    /// Un elemento por cada `ModImport` del archivo, en orden.
    imports: Vec<ModuleImport>,
}

impl Module {
    fn is_std(&self) -> bool {
        self.label.starts_with("std/")
    }
}

struct ModuleImport {
    alias: Option<String>,
    /// `None` si el archivo no se pudo cargar.
    target: Option<usize>,
}

/// Carga en dos pasos. Primero lee cada archivo una sola vez y anota quién importa a
/// quién; después decide los nombres finales y une todos los símbolos en un programa.
struct Loader<'a> {
    /// Carpeta del proyecto. Los `import` no salen de ella; sin `rt.toml` no hay ninguna.
    root: Option<PathBuf>,
    loaded: HashMap<String, usize>,
    visiting: HashSet<String>,
    sources: Vec<SourceFile>,
    modules: Vec<Option<Module>>,
    /// Clases escritas en los archivos del proyecto.
    written_classes: Vec<(String, Span)>,
    diags: &'a mut Diagnostics,
}

impl<'a> Loader<'a> {
    fn new(diags: &'a mut Diagnostics) -> Self {
        Self {
            root: None,
            loaded: HashMap::new(),
            visiting: HashSet::new(),
            sources: Vec::new(),
            modules: Vec::new(),
            written_classes: Vec::new(),
            diags,
        }
    }

    fn load_file(&mut self, path: &Path, import_span: Span) -> Option<usize> {
        let key = path.to_string_lossy().to_string();
        if let Some(&id) = self.loaded.get(&key) {
            return Some(id);
        }
        if self.visiting.contains(&key) {
            self.diags.error(
                format!("ciclo de importación detectado en '{}'", path.display()),
                import_span,
            );
            return None;
        }
        let src = match fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                self.diags.error(
                    format!("no se pudo leer el módulo '{}': {}", path.display(), e),
                    import_span,
                );
                return None;
            }
        };
        self.visiting.insert(key.clone());
        let id = self.load_source(&key, &src, path.parent());
        self.visiting.remove(&key);
        self.loaded.insert(key, id);
        Some(id)
    }

    fn load_virtual(&mut self, name: &str, src: &str) -> usize {
        if let Some(&id) = self.loaded.get(name) {
            return id;
        }
        let id = self.load_source(name, src, None);
        self.loaded.insert(name.to_string(), id);
        id
    }

    fn load_source(&mut self, name: &str, src: &str, base_dir: Option<&Path>) -> usize {
        let id = self.sources.len();
        self.sources.push(SourceFile::new(name, src));
        self.modules.push(None);
        let tokens = lexer::tokenize_with_file(src, id as u32, self.diags);
        let prog = parser::parse(&tokens, self.diags);
        if !name.starts_with("std/") {
            self.written_classes.extend(written_classes(&tokens));
        }
        let mut imports: Vec<ModuleImport> = Vec::new();
        for item in &prog.items {
            let TopLevel::ModImport { path, alias, span } = item else {
                continue;
            };
            let target = self.load_import(path, base_dir, *span);
            if path == PART_MODULE && !name.starts_with("std/") {
                let text = format!("{} es interno y puede cambiar sin avisar", PART_MODULE);
                self.diags.push(Diagnostic::warning(text, *span).with_hint("guarda el estado en el modelo de la app"));
            }
            if let (Some(name), Some(target)) = (alias, target) {
                let clash = imports.iter().any(|i| {
                    i.alias.as_ref() == Some(name) && i.target.is_some_and(|t| t != target)
                });
                if clash {
                    self.diags.error(
                        format!("el alias '{}' ya se usa para otro módulo en este archivo", name),
                        *span,
                    );
                }
            }
            imports.push(ModuleImport {
                alias: alias.clone(),
                target,
            });
        }
        self.modules[id] = Some(Module {
            label: match Path::new(name).file_name() {
                Some(file) if !name.starts_with("std/") => file.to_string_lossy().to_string(),
                _ => name.to_string(),
            },
            prog,
            imports,
        });
        id
    }

    fn load_import(&mut self, path: &str, base_dir: Option<&Path>, span: Span) -> Option<usize> {
        if path == "std/kit" {
            if let Some(theme) = self.theme() {
                return Some(self.load_virtual(path, &kit_source(&theme)));
            }
        }
        if let Some(std_src) = std_source(path) {
            return Some(self.load_virtual(path, std_src));
        }
        match self.resolve_import(path, base_dir) {
            Ok(file) => self.load_file(&file, span),
            Err((message, hint)) => {
                self.diags.error_with_hint(message, span, hint);
                None
            }
        }
    }

    /// CSS del tema que elige `rt.toml`. Si el archivo tiene errores, ya los explican los comandos.
    fn theme(&self) -> Option<String> {
        let (config, _) = ProjectConfig::load(self.root.as_ref()?).ok()??;
        crate::themes::embedded(&config.css_theme?).ok()
    }

    /// Archivo real de un `import`, sin enlaces simbólicos, o el error y cómo arreglarlo. Un
    /// proyecto ajeno no debe poder leer con un `import` otros archivos del equipo.
    fn resolve_import(&self, path: &str, base_dir: Option<&Path>) -> Result<PathBuf, (String, String)> {
        // Se comprueba antes de tocar el disco: en Windows, mirar `//servidor/x` ya se conecta a él.
        let absolute = |c| matches!(c, Component::Prefix(_) | Component::RootDir);
        if path.is_empty() || path.contains(char::is_control) {
            return Err((
                "la ruta del import está vacía o tiene caracteres que no se ven".to_string(),
                "escribe la ruta desde este archivo, como \"./datos.rt\"".to_string(),
            ));
        }
        if Path::new(path).components().any(absolute) {
            return Err((
                format!("el import '{}' usa una ruta absoluta", path),
                "escribe la ruta desde este archivo, como \"./datos.rt\" o \"../comun/datos.rt\"".to_string(),
            ));
        }
        if path.contains("://") {
            return Err((
                format!("el import '{}' es una URL", path),
                "RT+ no descarga código: guarda el archivo en tu proyecto e impórtalo con su ruta".to_string(),
            ));
        }
        if path.starts_with("std/") {
            return Err((
                format!("la biblioteca estándar no tiene el módulo '{}'", path),
                format!("`rtplus guide` los lista; si es un archivo tuyo, escribe \"./{}\"", path),
            ));
        }
        let mut target = base_dir.unwrap_or(Path::new("")).join(path);
        if target.extension().is_none() {
            target.set_extension("rt");
        }
        // Si no existe, `load_file` lo explica.
        let Ok(file) = crate::paths::canonical(&target) else {
            return Ok(target);
        };
        if self.root.as_ref().is_some_and(|root| !file.starts_with(root)) {
            return Err((
                format!("el import '{}' sale de la carpeta del proyecto", path),
                "solo se importa lo que está en la carpeta de rt.toml, también a través de enlaces simbólicos: copia el archivo dentro, o pon rt.toml en una carpeta que contenga los dos".to_string(),
            ));
        }
        // Los errores muestran líneas del archivo: uno de claves no debe llegar a leerse. Y leer
        // una tubería o un dispositivo no acabaría nunca.
        if file.extension().is_none_or(|e| e != "rt") || !file.is_file() {
            return Err((
                format!("el import '{}' no es un archivo .rt", path),
                "solo se importan archivos de código RT+".to_string(),
            ));
        }
        Ok(file)
    }

    fn finish(self) -> (Program, Vec<SourceFile>) {
        let mut written = self.written_classes;
        if self.loaded.contains_key("std/kit") {
            // El aviso de clase antigua ya dice cómo se llama ahora: basta con ese.
            let (old, rest) = written.into_iter().partition(|(c, _)| OLD_KIT_CLASSES.contains(&c.as_str()));
            written = rest;
            for (class, span) in old {
                self.diags.push(old_class_warning(&class, span));
            }
        }
        let dir = self.sources.first().map(|s| Path::new(&s.name)).filter(|p| p.is_absolute()).and_then(Path::parent);
        if let Some(styles) = dir.filter(|_| !written.is_empty()).and_then(css::ProjectStyles::find) {
            for warning in unstyled_warnings(&written, &styles) {
                self.diags.push(warning);
            }
        }
        let mut modules: Vec<Module> = self.modules.into_iter().flatten().collect();
        // Con errores de sintaxis falta código: los avisos esperan a que se arreglen.
        if !self.diags.has_errors() {
            let sources: Vec<lint::Source> = (0..modules.len()).map(|id| lint_source(&modules, id)).collect();
            for warning in lint::check(&sources) {
                self.diags.push(warning);
            }
        }
        let module_name = modules.first().and_then(|m| m.prog.module_name.clone());

        // Un `import` sin alias trae los nombres tal cual, así que basta con uno para que
        // el módulo los conserve. Si solo se importa con alias, se renombran.
        let mut plain: HashSet<usize> = HashSet::from([0]);
        for m in &modules {
            plain.extend(m.imports.iter().filter(|i| i.alias.is_none()).filter_map(|i| i.target));
        }
        let names = final_names(&modules, &plain);
        let symbols: Vec<HashMap<String, (bool, String)>> = modules
            .iter()
            .zip(&names)
            .map(|(m, names)| {
                module_defs(m)
                    .into_iter()
                    .filter(|d| d.host.is_none())
                    .map(|d| (d.name.to_string(), (d.is_pub, names[&(d.kind, d.name.to_string())].clone())))
                    .collect()
            })
            .collect();
        let mut renames: Vec<HashMap<String, String>> =
            (0..modules.len()).map(|id| module_renames(&modules, &names, id)).collect();
        // Una función llamada como una del lenguaje (`len`) solo la tapa donde se ve.
        for (_, name) in names.iter().flat_map(|n| n.iter()).filter(|((k, n), f)| {
            *k == DefKind::Func && n == *f && Intrinsic::from_name(n).is_some()
        }) {
            for (id, renames) in renames.iter_mut().enumerate() {
                if !sees(&modules, id, name) {
                    renames.entry(name.clone()).or_insert_with(|| format!("{}{}", INTRINSIC_PREFIX, name));
                }
            }
        }

        let mut module_aliases: HashMap<u32, HashMap<String, HashMap<String, (bool, String)>>> =
            HashMap::new();
        for (id, m) in modules.iter().enumerate() {
            for imp in &m.imports {
                if let (Some(alias), Some(target)) = (&imp.alias, imp.target) {
                    module_aliases
                        .entry(id as u32)
                        .or_default()
                        .insert(alias.clone(), symbols[target].clone());
                }
            }
        }

        let std_files = (0..modules.len()).filter(|&id| modules[id].is_std()).map(|id| id as u32).collect();

        let mut merge = Merge {
            renames,
            emitted: HashSet::new(),
            seen_host_imports: HashSet::new(),
            items: Vec::new(),
        };
        if !modules.is_empty() {
            merge.emit(&mut modules, 0);
        }
        (
            Program {
                module_name,
                items: merge.items,
                module_aliases,
                std_files,
            },
            self.sources,
        )
    }
}

/// Los tipos, las variables y las funciones no chocan entre sí aunque se llamen igual.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum DefKind {
    Type,
    Global,
    Func,
}

struct Def<'a> {
    kind: DefKind,
    name: &'a str,
    is_pub: bool,
    exported: bool,
    /// Módulo y campo de un `import rt.x(...)`. Dos iguales son la misma función.
    host: Option<(&'a str, &'a str)>,
}

fn module_defs(module: &Module) -> Vec<Def<'_>> {
    let def = |kind, name, is_pub| Def { kind, name, is_pub, exported: false, host: None };
    module
        .prog
        .items
        .iter()
        .filter_map(|item| match item {
            TopLevel::Struct(s) => Some(def(DefKind::Type, &s.name, s.is_pub)),
            TopLevel::Enum(e) => Some(def(DefKind::Type, &e.name, e.is_pub)),
            TopLevel::Global(g) => Some(def(DefKind::Global, &g.name, g.is_pub)),
            TopLevel::Func(f) => Some(Def {
                exported: f.exported,
                ..def(DefKind::Func, &f.name, f.is_pub || f.exported)
            }),
            TopLevel::Import(i) => Some(Def {
                host: Some((&i.module, &i.field)),
                ..def(DefKind::Func, &i.local_name, i.is_pub || !module.is_std())
            }),
            _ => None,
        })
        .collect()
}

type Names = HashMap<(DefKind, String), String>;

/// Nombre final de cada símbolo, por módulo. Los módulos que solo se importan con alias
/// llevan el prefijo higiénico `m<file_id>__`. En los demás solo lo llevan los que chocan
/// con otro archivo: el nombre original se lo queda la función exportada, si la hay, o si
/// no el archivo de entrada, luego el que lo marca `pub` y luego el primero cargado.
fn final_names(modules: &[Module], plain: &HashSet<usize>) -> Vec<Names> {
    let defs: Vec<Vec<Def>> = modules.iter().map(|m| module_defs(m)).collect();
    let mut host_owner: HashMap<(&str, &str, &str), usize> = HashMap::new();
    // Quién define cada nombre original: (preferencia, dueño).
    let mut claims: HashMap<(DefKind, &str), Vec<(u8, usize)>> = HashMap::new();
    for (id, defs) in defs.iter().enumerate() {
        for d in defs {
            let owner = match d.host {
                Some((module, field)) => *host_owner.entry((module, field, d.name)).or_insert(id),
                None if !plain.contains(&id) => continue,
                None => id,
            };
            let rank = match d {
                _ if d.exported => 0,
                _ if owner == 0 => 1,
                _ if d.is_pub => 2,
                _ => 3,
            };
            claims.entry((d.kind, d.name)).or_default().push((rank, owner));
        }
    }
    defs.iter()
        .enumerate()
        .map(|(id, defs)| {
            defs.iter()
                .map(|d| {
                    let owner = d.host.map_or(id, |(m, f)| host_owner[&(m, f, d.name)]);
                    let keeps = (d.host.is_some() || plain.contains(&id)) && {
                        let claims = &claims[&(d.kind, d.name)];
                        let best = claims.iter().min().map(|c| c.1);
                        // Dos exports iguales no se pueden arreglar: queda el error de duplicado.
                        best == Some(owner) || claims.contains(&(0, owner))
                    };
                    let name = if keeps {
                        d.name.to_string()
                    } else {
                        format!("m{}__{}", owner, d.name)
                    };
                    ((d.kind, d.name.to_string()), name)
                })
                .collect()
        })
        .collect()
}

/// Qué nombres hay que cambiar dentro de un módulo: los suyos y los de sus imports sin
/// alias que han recibido otro nombre. Lo propio tapa a lo importado.
/// Marca de una llamada a la función del lenguaje, aunque haya otra con su nombre. El espacio
/// impide que coincida con un nombre del programa.
pub const INTRINSIC_PREFIX: &str = "rt ";

/// Marca de una pieza interna de `std` que un programa intenta usar: detrás van el módulo y el
/// nombre. `sema.rs` la convierte en un error.
const INTERNAL_PREFIX: &str = "interna ";

/// Marca de una pieza interna de `std` en el código que escribe el compilador, que sí la ve.
pub const STD_PREFIX: &str = "std ";

/// Módulo y nombre de una pieza interna de `std`, si `name` lleva su marca.
pub fn internal_item(name: &str) -> Option<(&str, &str)> {
    name.strip_prefix(INTERNAL_PREFIX)?.split_once(' ')
}

/// El módulo `id` como lo miran los avisos: qué función es cada nombre que se puede llamar.
fn lint_source(modules: &[Module], id: usize) -> lint::Source<'_> {
    let mut visible = HashMap::new();
    let mut seen = HashSet::from([id]);
    let mut level = vec![id];
    // Gana lo más cercano: lo propio y luego el import más directo.
    while !level.is_empty() {
        let mut next = Vec::new();
        for &m in &level {
            let hidden = !modules[id].is_std() && modules[m].is_std();
            for d in module_defs(&modules[m]).iter().filter(|d| d.kind == DefKind::Func && (d.is_pub || !hidden)) {
                visible.entry(d.name).or_insert(m);
            }
            let plain = modules[m].imports.iter().filter(|i| i.alias.is_none());
            next.extend(plain.filter_map(|i| i.target).filter(|t| seen.insert(*t)));
        }
        level = next;
    }
    let aliases = modules[id].imports.iter().filter_map(|i| Some((i.alias.as_deref()?, i.target?))).collect();
    lint::Source { label: &modules[id].label, prog: &modules[id].prog, visible, aliases }
}

/// Indica si `name` está definido en el módulo `id` o en los que importa sin alias.
fn sees(modules: &[Module], id: usize, name: &str) -> bool {
    let mut seen = HashSet::from([id]);
    let mut todo = vec![id];
    while let Some(m) = todo.pop() {
        if module_defs(&modules[m]).iter().any(|d| d.kind == DefKind::Func && d.name == name) {
            return true;
        }
        let plain = modules[m].imports.iter().filter(|i| i.alias.is_none());
        todo.extend(plain.filter_map(|i| i.target).filter(|t| seen.insert(*t)));
    }
    false
}

fn module_renames(modules: &[Module], names: &[Names], id: usize) -> HashMap<String, String> {
    let own = &names[id];
    let mut found: HashMap<(DefKind, String), Vec<(usize, usize, String)>> = HashMap::new();
    // Lo interno de `std`: nombre, módulo y nombre final.
    let mut internal: Vec<(String, String, String)> = Vec::new();
    let mut seen = HashSet::from([id]);
    let mut level = vec![id];
    let mut depth = 0;
    while !level.is_empty() {
        let mut next = Vec::new();
        for target in level.iter().flat_map(|&m| &modules[m].imports).filter(|i| i.alias.is_none()) {
            if let Some(t) = target.target.filter(|t| seen.insert(*t)) {
                next.push(t);
            }
        }
        for &m in &next {
            for d in module_defs(&modules[m]) {
                let key = (d.kind, d.name.to_string());
                let from_std = modules[m].is_std();
                if from_std && !d.is_pub && !modules[id].is_std() {
                    internal.push((d.name.to_string(), modules[m].label.clone(), names[m][&key].clone()));
                } else if !own.contains_key(&key) {
                    let final_name = names[m][&key].clone();
                    // Gana lo público del programa y, a igualdad, el import más directo.
                    let rank = if d.is_pub && !from_std { depth } else { depth + modules.len() };
                    found.entry(key).or_default().push((rank, m, final_name));
                }
            }
        }
        level = next;
        depth += 1;
    }

    let mut out: HashMap<String, String> = HashMap::new();
    let visible: HashSet<&String> = found.keys().chain(own.keys()).map(|(_, name)| name).collect();
    for (name, label, final_name) in internal {
        if !visible.contains(&name) {
            out.insert(name.clone(), format!("{}{} {}", INTERNAL_PREFIX, label, name));
        }
        out.insert(format!("{}{}", STD_PREFIX, name), final_name);
    }
    for ((_, name), candidates) in found {
        let best = candidates.iter().map(|c| c.0).min();
        let mut top: Vec<&(usize, usize, String)> =
            candidates.iter().filter(|c| Some(c.0) == best).collect();
        top.sort();
        top.dedup_by(|a, b| a.2 == b.2);
        let target = if let [only] = top[..] {
            only.2.clone()
        } else {
            // No es un identificador válido, así que usarlo da un error que lo explica.
            let files: Vec<String> = top.iter().map(|c| modules[c.1].label.clone()).collect();
            format!("{} (está en {}; usa un alias para distinguirlos)", name, files.join(" y en "))
        };
        if target != name {
            out.insert(name, target);
        }
    }
    for ((_, name), final_name) in own {
        if final_name != name {
            out.insert(name.clone(), final_name.clone());
        }
    }
    out
}

struct Merge {
    /// Por módulo, los nombres que cambian: original -> final.
    renames: Vec<HashMap<String, String>>,
    emitted: HashSet<usize>,
    seen_host_imports: HashSet<(String, String, String)>,
    items: Vec<TopLevel>,
}

impl Merge {
    /// Añade los símbolos del módulo, con los de cada import en el lugar del `import`.
    fn emit(&mut self, modules: &mut [Module], id: usize) {
        if !self.emitted.insert(id) {
            return;
        }
        let rename = std::mem::take(&mut self.renames[id]);
        let items = std::mem::take(&mut modules[id].prog.items);
        let imports = std::mem::take(&mut modules[id].imports);
        let mut targets = imports.into_iter().map(|i| i.target);
        for mut item in items {
            if let TopLevel::ModImport { .. } = item {
                if let Some(target) = targets.next().flatten() {
                    self.emit(modules, target);
                }
                continue;
            }
            if !rename.is_empty() {
                mangle_toplevel(&mut item, &rename);
            }
            self.push_item(item);
        }
    }

    fn push_item(&mut self, item: TopLevel) {
        if let TopLevel::Import(imp) = &item {
            let key = (
                imp.module.clone(),
                imp.field.clone(),
                imp.local_name.clone(),
            );
            if !self.seen_host_imports.insert(key) {
                return;
            }
        }
        self.items.push(item);
    }
}

fn mangle_toplevel(item: &mut TopLevel, map: &HashMap<String, String>) {
    // Un parámetro de tipo tapa al tipo del mismo nombre.
    let type_params = match item {
        TopLevel::Struct(s) => &s.type_params,
        TopLevel::Enum(e) => &e.type_params,
        TopLevel::Func(f) => &f.type_params,
        _ => &Vec::new(),
    };
    let mut without = HashMap::new();
    let map = if type_params.iter().any(|t| map.contains_key(t)) {
        without.extend(map.iter().filter(|(k, _)| !type_params.contains(k)).map(|(k, v)| (k.clone(), v.clone())));
        &without
    } else {
        map
    };
    match item {
        TopLevel::Import(i) => {
            if let Some(m) = map.get(&i.local_name) {
                i.local_name = m.clone();
            }
            for p in &mut i.params {
                mangle_type(&mut p.ty, map);
            }
            mangle_type(&mut i.ret, map);
        }
        TopLevel::Struct(s) => {
            if let Some(m) = map.get(&s.name) {
                s.name = m.clone();
            }
            for f in &mut s.fields {
                mangle_type(&mut f.ty, map);
            }
        }
        TopLevel::Enum(e) => {
            if let Some(m) = map.get(&e.name) {
                e.name = m.clone();
            }
            for v in &mut e.variants {
                for f in &mut v.fields {
                    mangle_type(f, map);
                }
            }
        }
        TopLevel::Global(g) => {
            if let Some(m) = map.get(&g.name) {
                g.name = m.clone();
            }
            mangle_type(&mut g.ty, map);
            mangle_expr(&mut g.init, map, &HashSet::new());
        }
        TopLevel::Func(f) => {
            if let Some(m) = map.get(&f.name) {
                f.name = m.clone();
            }
            for p in &mut f.params {
                mangle_type(&mut p.ty, map);
            }
            mangle_type(&mut f.ret, map);
            let locals = f.params.iter().map(|p| p.name.clone()).collect();
            mangle_block(&mut f.body, map, &locals);
        }
        TopLevel::Export(e) => {
            if let Some(m) = map.get(&e.target) {
                e.target = m.clone();
            }
        }
        TopLevel::Test(t) => mangle_block(&mut t.body, map, &HashSet::new()),
        _ => {}
    }
}

fn mangle_type(ty: &mut TypeName, map: &HashMap<String, String>) {
    match ty {
        TypeName::Named(n) => {
            if let Some(m) = map.get(n) {
                *n = m.clone();
            }
        }
        TypeName::Generic(n, args) => {
            if let Some(m) = map.get(n) {
                *n = m.clone();
            }
            for a in args {
                mangle_type(a, map);
            }
        }
        TypeName::List(inner) | TypeName::Option(inner) => mangle_type(inner, map),
        TypeName::Result(ok, err) => {
            mangle_type(ok, map);
            mangle_type(err, map);
        }
        TypeName::Tuple(elems) => {
            for e in elems {
                mangle_type(e, map);
            }
        }
        TypeName::Fn { params, ret } => {
            for p in params {
                mangle_type(p, map);
            }
            mangle_type(ret, map);
        }
        _ => {}
    }
}

/// Renombra las referencias a símbolos del módulo. `locals` son los nombres ligados
/// en el ámbito actual: ocultan al símbolo del módulo y no se renombran.
fn mangle_block(blk: &mut Block, map: &HashMap<String, String>, locals: &HashSet<String>) {
    let mut locals = locals.clone();
    for s in &mut blk.stmts {
        match s {
            Stmt::Let { name, ty, init, .. } => {
                if let Some(t) = ty {
                    mangle_type(t, map);
                }
                mangle_expr(init, map, &locals);
                locals.insert(name.clone());
            }
            Stmt::LetTuple { names, init, .. } => {
                mangle_expr(init, map, &locals);
                locals.extend(names.iter().cloned());
            }
            Stmt::Assign { name, value, .. } => {
                if !locals.contains(name) {
                    if let Some(m) = map.get(name) {
                        *name = m.clone();
                    }
                }
                mangle_expr(value, map, &locals);
            }
            Stmt::Expr(e) => mangle_expr(e, map, &locals),
            Stmt::While { cond, body, .. } => {
                mangle_expr(cond, map, &locals);
                mangle_block(body, map, &locals);
            }
            Stmt::For { var, iter, end, body, .. } => {
                mangle_expr(iter, map, &locals);
                if let Some(end) = end {
                    mangle_expr(end, map, &locals);
                }
                let mut inner = locals.clone();
                inner.insert(var.clone());
                mangle_block(body, map, &inner);
            }
            Stmt::Return { value: Some(v), .. } => mangle_expr(v, map, &locals),
            _ => {}
        }
    }
    if let Some(t) = &mut blk.tail {
        mangle_expr(t, map, &locals);
    }
}

fn mangle_expr(expr: &mut Expr, map: &HashMap<String, String>, locals: &HashSet<String>) {
    match &mut expr.kind {
        ExprKind::Var(n) => {
            if let Some(m) = map.get(n).filter(|_| !locals.contains(n)) {
                *n = m.clone();
            }
        }
        ExprKind::StrInterp(parts) | ExprKind::TupleLit(parts) | ExprKind::ListLit(parts) => {
            for p in parts {
                mangle_expr(p, map, locals);
            }
        }
        ExprKind::Unary(_, e)
        | ExprKind::FieldAccess { target: e, .. }
        | ExprKind::TupleIndex { target: e, .. }
        | ExprKind::Panic { msg: e } => mangle_expr(e, map, locals),
        ExprKind::Cast(e, ty) => {
            mangle_expr(e, map, locals);
            mangle_type(ty, map);
        }
        ExprKind::Binary(_, l, r)
        | ExprKind::Index { target: l, index: r }
        | ExprKind::Assert { cond: l, msg: r } => {
            mangle_expr(l, map, locals);
            mangle_expr(r, map, locals);
        }
        ExprKind::Call {
            callee,
            type_args,
            args,
        } => {
            mangle_expr(callee, map, locals);
            for t in type_args {
                mangle_type(t, map);
            }
            for a in args {
                mangle_expr(a, map, locals);
            }
        }
        ExprKind::StructLit {
            name,
            type_args,
            spread,
            fields,
        } => {
            if let Some(m) = map.get(name) {
                *name = m.clone();
            }
            for t in type_args {
                mangle_type(t, map);
            }
            if let Some(s) = spread {
                mangle_expr(s, map, locals);
            }
            for (_, v) in fields {
                mangle_expr(v, map, locals);
            }
        }
        ExprKind::EnumLit {
            enum_name,
            type_args,
            args,
            ..
        } => {
            if let Some(m) = map.get(enum_name) {
                *enum_name = m.clone();
            }
            for t in type_args {
                mangle_type(t, map);
            }
            for a in args {
                mangle_expr(a, map, locals);
            }
        }
        ExprKind::Match { scrutinee, arms } => {
            mangle_expr(scrutinee, map, locals);
            for arm in arms {
                mangle_pattern(&mut arm.pattern, map);
                let mut inner = locals.clone();
                pattern_names(&arm.pattern, &mut inner);
                if let Some(g) = &mut arm.guard {
                    mangle_expr(g, map, &inner);
                }
                mangle_expr(&mut arm.body, map, &inner);
            }
        }
        ExprKind::Lambda { params, ret, body } => {
            for p in params.iter_mut() {
                mangle_type(&mut p.ty, map);
            }
            if let Some(r) = ret {
                mangle_type(r, map);
            }
            let mut inner = locals.clone();
            inner.extend(params.iter().map(|p| p.name.clone()));
            mangle_expr(body, map, &inner);
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            mangle_expr(cond, map, locals);
            mangle_block(then_branch, map, locals);
            if let Some(eb) = else_branch {
                mangle_expr(eb, map, locals);
            }
        }
        ExprKind::Block(b) => mangle_block(b, map, locals),
        _ => {}
    }
}

fn pattern_names(pat: &Pattern, out: &mut HashSet<String>) {
    out.extend(pat.as_loose_name().map(str::to_string));
    match pat {
        Pattern::Bind(name) => {
            out.insert(name.clone());
        }
        Pattern::Enum { subpats, .. } | Pattern::Or(subpats) => {
            for sp in subpats {
                pattern_names(sp, out);
            }
        }
        _ => {}
    }
}

fn mangle_pattern(pat: &mut Pattern, map: &HashMap<String, String>) {
    let subpats = match pat {
        Pattern::Enum { enum_name, subpats, .. } => {
            if let Some(m) = enum_name.as_ref().and_then(|en| map.get(en)) {
                *enum_name = Some(m.clone());
            }
            subpats
        }
        Pattern::Or(alts) => alts,
        _ => return,
    };
    for sp in subpats {
        mangle_pattern(sp, map);
    }
}
