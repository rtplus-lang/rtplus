#!/usr/bin/env python3
"""Genera la tabla de HTML del compilador a partir de MDN y del estándar.

Uso: python3 docs/html/generar.py <carpeta-de-datos> [--descargar]

Escribe src/html/estandar.rs, docs/html/elementos.md y docs/html/atributos.md. No se editan a mano:
para cambiar algo, se cambia este archivo y se vuelve a ejecutar.

MDN manda. El estándar (html.spec.whatwg.org) completa lo que MDN no da como dato. Lo que solo
está en prosa se escribe aquí, en REGLAS.
"""
import html, json, os, re, subprocess, sys

MDN = "https://raw.githubusercontent.com/mdn/content/main/files/en-us/web"
API = "https://api.github.com/repos/mdn/content/contents/files/en-us/web"
WHATWG = "https://html.spec.whatwg.org/multipage/indices.html"
RAIZ = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))

# --- Descarga y lectura ---------------------------------------------------------------------

def bajar(url, destino):
    os.makedirs(os.path.dirname(destino), exist_ok=True)
    subprocess.run(["curl", "-fsSL", "--max-time", "60", "--retry", "2", url, "-o", destino], check=True)

def descargar(d):
    bajar(WHATWG, f"{d}/whatwg-indices.html")
    for ruta, sub in [("html/reference/elements", "md/elements"), ("html/reference/global_attributes", "md/global_attributes"),
                      ("accessibility/aria/reference/attributes", "aria/attributes"), ("accessibility/aria/reference/roles", "aria/roles")]:
        bajar(f"{API}/{ruta}", f"{d}/indice.json")
        for x in json.load(open(f"{d}/indice.json")):
            if x["type"] == "dir":
                bajar(f"{MDN}/{ruta}/{x['name']}/index.md", f"{d}/{sub}/{x['name']}.md")

def limpio(x):
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", "", x))).strip()

def filas(t):
    return [[limpio(c) for c in re.split(r"<t[hd][^>]*>", f)[1:]] for f in re.split(r"<tr[^>]*>", t)[1:]]

def lista(x):
    return [p.strip() for p in x.split(";") if p.strip()]

# --- Reglas que solo están en prosa ---------------------------------------------------------

ENCABEZADOS = ["h1", "h2", "h3", "h4", "h5", "h6"]
# Solo tienen sentido en la plantilla de la página, o pueden ejecutar código.
FUERA = {
    "html": ("va en la plantilla de la página", "it belongs in the page template"),
    "head": ("va en la plantilla de la página", "it belongs in the page template"),
    "body": ("va en la plantilla de la página", "it belongs in the page template"),
    "base": ("cambia las direcciones de toda la página y RT+ no lo permite", "it changes every address on the page and RT+ does not allow it"),
    "title": ("usa `page_title`, de `std/app`", "use `page_title`, from `std/app`"),
    "script": ("ejecuta código y RT+ no lo permite; las bibliotecas de JavaScript van en `[js]` de `rt.toml`", "it runs code and RT+ does not allow it; JavaScript libraries go in `[js]` in `rt.toml`"),
}
# Obsoletos: MDN los marca así. El consejo sale de sus fichas.
OBSOLETOS = {
    "acronym": "abbr", "big": "CSS `font-size`", "center": "CSS `text-align`", "dir": "ul", "font": "CSS", "frame": "iframe",
    "frameset": "iframe", "marquee": "CSS `animation`", "nobr": "CSS `white-space`", "noembed": "object", "noframes": "iframe",
    "param": "object", "plaintext": "pre", "rb": "ruby", "rtc": "ruby", "strike": "s", "tt": "code", "xmp": "pre",
}
ATRIBUTOS_OBSOLETOS = {
    "align": "CSS", "bgcolor": "CSS `background-color`", "border": "CSS `border`", "cellpadding": "CSS `padding`", "cellspacing": "CSS `border-spacing`",
    "charset": "UTF-8", "clear": "CSS `clear`", "compact": "CSS", "frameborder": "CSS `border`", "hspace": "CSS `margin`", "language": "`type`",
    "longdesc": "`aria-describedby`", "marginheight": "CSS", "marginwidth": "CSS", "noshade": "CSS", "nowrap": "CSS `white-space`", "rev": "`rel`",
    "rules": "CSS `border`", "scrolling": "CSS `overflow`", "summary": "`caption`", "valign": "CSS `vertical-align`", "vspace": "CSS `margin`",
}
# Existen, pero el puente de RT+ no los deja pasar porque ejecutan código, o ya tienen otra función.
ATRIBUTOS_FUERA = {
    "style": ("usa una clase, o `html.css_var` para un valor", "use a class, or `html.css_var` for a value"),
    "srcdoc": ("ejecuta código y RT+ no lo permite", "it runs code and RT+ does not allow it"),
    "http-equiv": ("va en la plantilla de la página", "it belongs in the page template"),
    "charset": ("va en la plantilla de la página", "it belongs in the page template"),
    "nonce": ("lo pone el servidor en la plantilla", "the server sets it in the template"),
}

CONTROL = ["button", "input", "meter", "output", "progress", "select", "textarea"]  # etiquetables
# contenido: categorías, etiquetas sueltas, texto. `sin` y `sin_tags` son descendientes prohibidos.
C = lambda cats="", tags=(), texto=False, trans=False: dict(cats=cats.split(), tags=list(tags), texto=texto, trans=trans)
NADA, FLUJO, FRASE, TEXTO = C(), C("flujo", texto=True), C("frase", texto=True), C(texto=True)
CONTENIDO = {
    "colgroup": C(tags=["col", "template"]), "datalist": C("frase", ["option"], texto=True), "details": C("flujo", ["summary"], texto=True),
    "div": C("flujo", ["dt", "dd", "option", "optgroup", "legend"], texto=True), "dl": C(tags=["dt", "dd", "div", "template"]),
    "fieldset": C("flujo", ["legend"], texto=True), "figure": C("flujo", ["figcaption"], texto=True), "hgroup": C(tags=ENCABEZADOS + ["p", "template"]),
    "legend": C("frase encabezado", texto=True), "summary": C("frase encabezado", texto=True),
    "ol": C(tags=["li", "template"]), "ul": C(tags=["li", "template"]), "menu": C(tags=["li", "template"]),
    "optgroup": C(tags=["option", "legend", "div", "noscript", "template"]), "option": C("frase", ["div"], texto=True),
    "picture": C(tags=["source", "img", "template"]), "rp": TEXTO, "ruby": C("frase", ["rt", "rp"], texto=True),
    "select": C(tags=["option", "optgroup", "hr", "button", "div", "noscript", "template"]), "style": TEXTO, "textarea": TEXTO,
    "table": C(tags=["caption", "colgroup", "thead", "tbody", "tfoot", "tr", "template"]),
    "thead": C(tags=["tr", "template"]), "tbody": C(tags=["tr", "template"]), "tfoot": C(tags=["tr", "template"]), "tr": C(tags=["td", "th", "template"]),
    "audio": C(tags=["source", "track"], texto=True, trans=True), "video": C(tags=["source", "track"], texto=True, trans=True),
    "button": C("frase", ["selectedcontent"], texto=True), "map": C(tags=["area"], texto=True, trans=True),
    "template": C("flujo metadatos frase", ["li", "tr", "td", "th", "option", "dt", "dd", "col"], texto=True),
}
for n in ["a", "canvas", "del", "ins", "object", "slot", "noscript"]:
    CONTENIDO[n] = C(texto=True, trans=True)
PROHIBE = {  # elemento: (categorías, etiquetas) que no pueden estar dentro, a ninguna profundidad
    "a": ("interactivo", ["a"]), "button": ("interactivo", []), "address": ("encabezado seccion", ["address", "header", "footer"]),
    "audio": ("", ["audio", "video"]), "video": ("", ["audio", "video"]), "dfn": ("", ["dfn"]), "form": ("", ["form"]),
    "header": ("", ["header", "footer"]), "footer": ("", ["header", "footer"]), "label": ("", ["label"]), "meter": ("", ["meter"]),
    "progress": ("", ["progress"]), "noscript": ("", ["noscript"]), "dt": ("encabezado seccion", ["header", "footer"]),
    "th": ("encabezado seccion", ["header", "footer"]), "caption": ("", ["table"]),
}
# `Primero(tag, obligatorio)`, `Extremo(tag)` o `Orden([(tags, mínimo, máximo)])`; 0 de máximo es «los que sean».
ORDEN = {
    "details": ("Primero", "summary", True), "fieldset": ("Primero", "legend", False), "figure": ("Extremo", "figcaption"),
    "table": ("Orden", [(["caption"], 0, 1), (["colgroup"], 0, 0), (["thead"], 0, 1), (["tbody", "tr"], 0, 0), (["tfoot"], 0, 1)]),
    "picture": ("Orden", [(["source"], 0, 0), (["img"], 1, 1)]),
    "hgroup": ("Orden", [(["p"], 0, 0), (ENCABEZADOS, 1, 1), (["p"], 0, 0)]),
    "audio": ("Orden", [(["source"], 0, 0), (["track"], 0, 0), (["*"], 0, 0)]), "video": ("Orden", [(["source"], 0, 0), (["track"], 0, 0), (["*"], 0, 0)]),
}
EXIGE = {  # cada grupo pide al menos uno. Son obligaciones del estándar: error
    "img": [["src", "srcset"]], "source": [["src", "srcset"]], "track": [["src"]], "object": [["data"]], "meter": [["value"]],
    "bdo": [["dir"]], "data": [["value"]], "map": [["name"]], "link": [["rel", "itemprop"], ["href", "imagesrcset"]], "meta": [["name", "itemprop"], ["content"]],
}
CONVIENE = {  # aviso: es válido sin ello, pero casi siempre es un descuido
    "a": [["href"]], "img": [["alt"]], "area": [["alt"]], "iframe": [["title"]], "optgroup": [["label"]],
}
CON_HREF = ["target", "download", "ping", "rel", "hreflang", "type", "referrerpolicy"]
T_TEXTO = "text search url tel email password".split()
T_FECHA = "date month week time datetime-local".split()
T_BOTON = "submit image reset button".split()
TIPOS_INPUT = T_TEXTO + T_FECHA + "number range color checkbox radio file".split() + T_BOTON + ["hidden"]
POR_TIPO = {  # atributos de `input` que solo valen con algunos `type`
    "accept": ["file"], "alpha": ["color"], "colorspace": ["color"], "alt": ["image"], "capture": ["file"], "checked": ["checkbox", "radio"],
    "switch": ["checkbox"], "src": ["image"], "width": ["image"], "height": ["image"],
    **{k: ["submit", "image"] for k in ["formaction", "formenctype", "formmethod", "formnovalidate", "formtarget"]},
    "popovertarget": T_BOTON, "popovertargetaction": T_BOTON, "dirname": T_TEXTO + ["hidden", "submit"],
    "list": T_TEXTO[:5] + T_FECHA + ["number", "range", "color"], "max": T_FECHA + ["number", "range"], "min": T_FECHA + ["number", "range"], "step": T_FECHA + ["number", "range"],
    "maxlength": T_TEXTO, "minlength": T_TEXTO, "pattern": T_TEXTO, "size": T_TEXTO, "placeholder": T_TEXTO + ["number"], "multiple": ["email", "file"],
    "readonly": T_TEXTO + T_FECHA + ["number"], "required": T_TEXTO + T_FECHA + ["number", "checkbox", "radio", "file"],
}
# Lo que añade MDN y el estándar no recoge todavía, si los navegadores lo admiten.
SOLO_MDN = {"audio": ["controlslist", "disableremoteplayback"], "video": ["controlslist", "disablepictureinpicture", "disableremoteplayback"],
            "input": ["capture", "webkitdirectory"], "dialog": ["closedby"], "img": ["elementtiming"]}
GLOBALES_MDN = ["part", "exportparts"]

# --- Valores --------------------------------------------------------------------------------

REFERRER = "no-referrer no-referrer-when-downgrade origin origin-when-cross-origin same-origin strict-origin strict-origin-when-cross-origin unsafe-url".split()
REL_ENLACE = "alternate author bookmark external help license me next nofollow noopener noreferrer opener prev privacy-policy search tag terms-of-service".split()
REL_LINK = "alternate author canonical compression-dictionary dns-prefetch expect help icon license manifest me modulepreload next pingback preconnect prefetch preload prev privacy-policy search stylesheet terms-of-service apple-touch-icon mask-icon".split()
SANDBOX = [f"allow-{x}" for x in "downloads forms modals orientation-lock pointer-lock popups popups-to-escape-sandbox presentation same-origin scripts top-navigation top-navigation-by-user-activation top-navigation-to-custom-protocols".split()]
AS = "audio-worklet document embed fetch font image json object paint-worklet report script serviceworker sharedworker style text track video worker xslt".split()
FIJOS = {  # (atributo, elemento o "") -> tipo
    ("autocomplete", "form"): ("Uno", ["on", "off"]), ("autocomplete", ""): ("Texto",),
    ("rel", "a"): ("Varios", REL_ENLACE), ("rel", "area"): ("Varios", REL_ENLACE), ("rel", "form"): ("Varios", REL_ENLACE), ("rel", "link"): ("Varios", REL_LINK),
    ("referrerpolicy", ""): ("Uno", REFERRER), ("sandbox", ""): ("Varios", SANDBOX), ("as", ""): ("Uno", AS), ("type", "input"): ("Uno", TIPOS_INPUT),
    ("translate", ""): ("SiNo",), ("hidden", ""): ("Bool",), ("crossorigin", ""): ("Uno", ["anonymous", "use-credentials"]),
    ("target", ""): ("Destino",), ("formtarget", ""): ("Destino",), ("command", ""): ("UnoOPropio", ["toggle-popover", "show-popover", "hide-popover", "close", "request-close", "show-modal"]),
    ("inputmode", ""): ("Uno", "none text tel email url numeric decimal search".split()), ("download", ""): ("Texto",), ("popover", ""): ("Uno", ["auto", "manual", "hint"]),
    ("controlslist", ""): ("Varios", ["nodownload", "nofullscreen", "noremoteplayback"]), ("disableremoteplayback", ""): ("Bool",), ("disablepictureinpicture", ""): ("Bool",),
    ("webkitdirectory", ""): ("Bool",), ("capture", ""): ("Uno", ["user", "environment"]), ("elementtiming", ""): ("Texto",), ("closedby", ""): ("Uno", ["any", "closerequest", "none"]),
    ("part", ""): ("Texto",), ("exportparts", ""): ("Texto",), ("accept-charset", ""): ("Uno", ["utf-8"]), ("blocking", ""): ("Varios", ["render"]), ("tabindex", ""): ("Entero", -32768, 32767),
    ("headingoffset", ""): ("Entero", 0, 8), ("rowspan", ""): ("Entero", 0, 65534), ("colspan", ""): ("Entero", 1, 1000), ("span", ""): ("Entero", 1, 1000),
    ("value", ""): ("Texto",), ("max", ""): ("Texto",), ("min", ""): ("Texto",), ("step", ""): ("Texto",), ("low", ""): ("Decimal",), ("high", ""): ("Decimal",), ("optimum", ""): ("Decimal",),
    ("value", "li"): ("TextoEntero",), ("value", "meter"): ("TextoDecimal",), ("value", "progress"): ("TextoDecimal",), ("max", "meter"): ("TextoDecimal",), ("max", "progress"): ("TextoDecimal",), ("min", "meter"): ("TextoDecimal",),
    ("lang", ""): ("Idioma",), ("hreflang", ""): ("Idioma",), ("srclang", ""): ("Idioma",), ("id", ""): ("Id",), ("name", "map"): ("Id",), ("name", ""): ("Texto",), ("media", ""): ("Texto",),
}
MAYOR = 2147483647

def tipo(attr, el, valor):
    for k in [(attr, el), (attr, "")]:
        if k in FIJOS:
            return FIJOS[k]
    v = valor.replace("the empty string", "")
    if "Boolean attribute" in v:
        return ("Bool",)
    dichos = re.findall(r'"([^"]*)"', v)
    if set(dichos) == {"true", "false"}:
        return ("VerdaderoFalso",)
    if dichos == ["on", "off"]:
        return ("Encendido",)
    if dichos and v.strip().startswith('"'):
        return ("Uno", dichos)
    if "non-negative integer greater than zero" in v:
        return ("Entero", 1, MAYOR)
    if "non-negative integer" in v and "month" not in v:
        return ("Entero", 0, MAYOR)
    if v.startswith("Valid integer"):
        return ("Entero", -MAYOR, MAYOR)
    if v.startswith("ID*"):
        return ("Id",)
    if "non-empty URL" in v and "Set of" not in v:
        return ("Url", True)
    if v.startswith("Valid URL"):
        return ("Url", False)
    return ("Texto",)

# --- Unión ----------------------------------------------------------------------------------

CATS = {"flow": "flujo", "phrasing": "frase", "sectioning": "seccion", "heading": "encabezado", "embedded": "incrustado", "interactive": "interactivo", "metadata": "metadatos", "palpable": "palpable"}
INTERACTIVO_SI = {"a": "href", "audio": "controls", "video": "controls", "img": "usemap", "input": "!hidden"}

def construir(d):
    T = re.findall(r"<table.*?</table>", open(f"{d}/whatwg-indices.html").read(), re.S)
    elementos, dif = {}, []
    todos = filas(T[0])[1:]
    donde = {}
    for a, els, _desc, val in [f[:4] for f in filas(T[2])[1:]]:
        els = [re.sub(r" \(.*", "", e).strip() for e in re.split(r";|(?<=video) ", els) if e.strip()]
        for e in els:
            donde.setdefault(e, {})[a] = val
    globales = donde.pop("HTML elements")
    for f in todos:
        for n in [x.strip() for x in f[0].split(",")]:
            if " " in n or n in FUERA:
                continue
            cats = sorted({CATS[c.rstrip("*")] for c in lista(f[2]) if c.rstrip("*") in CATS} - ({"interactivo"} if n == "th" else set()))
            hijos = f[4]
            cont = CONTENIDO.get(n) or (NADA if hijos == "empty" else FRASE if hijos.startswith("phrasing") else FLUJO if hijos.startswith("flow") else None)
            assert cont is not None, (n, hijos)
            attrs = {a.rstrip("*") for a in lista(f[5])} - {"globals", "any"}
            attrs |= set(SOLO_MDN.get(n, []))
            # Aquí el valor no es un atributo de HTML, pero `VNode` lo tiene como en `input`.
            valor = {"value"} if n in ("select", "textarea") else set()
            ficha = f"{d}/md/elements/{'heading_elements' if n in ENCABEZADOS else n}.md"
            vivos = mdn_atributos(open(ficha).read())
            for a in sorted(set(vivos) - attrs - set(globales)):
                dif.append((n, a, "solo MDN"))
            for a in sorted(attrs - set(vivos)):
                dif.append((n, a, "solo estándar"))
            solo = [p.rstrip("*") for p in lista(f[3])] if not cats else []
            if n == "source": solo = ["picture", "video", "audio"]
            if n == "legend": solo = ["fieldset", "optgroup"]
            if n == "area": solo = []
            elementos[n] = dict(cats=cats, cont=cont, padres=solo, attrs={a: tipo(a, n, donde.get(n, {}).get(a, "")) for a in sorted(attrs | valor) if a not in ATRIBUTOS_FUERA},
                                prohibe=PROHIBE.get(n, ("", [])), orden=ORDEN.get(n), exige=EXIGE.get(n, []), conviene=CONVIENE.get(n, []),
                                vacio=cont is NADA, ancestro="map" if n == "area" else None)
    g = {a: tipo(a, "", v) for a, v in sorted(globales.items()) if a not in ATRIBUTOS_FUERA}
    g.update({a: ("Texto",) for a in GLOBALES_MDN})
    eventos = {}
    for f in filas(T[3])[1:]:
        if f[1] != "body" and "body" not in f[1]:
            eventos[f[0][2:]] = []
    return elementos, g, eventos, dif, aria(d), roles(d)

def mdn_atributos(t):
    m = re.search(r"\n## Attributes\n(.*?)(?=\n## )", t, re.S)
    out, viejo = [], False
    for l in (m[1].split("\n") if m else []):
        if l.startswith("###"):
            viejo = "eprecat" in l or "bsolete" in l
        k = re.match(r"- \[?`([a-z-]+)`\]?(.*)", l)
        if k and not viejo and "deprecated" not in k[2] and "non-standard" not in k[2] and "experimental" not in k[2]:
            out.append(k[1])
    return out

def aria(d):
    out = {}
    enteros = {"colcount", "colindex", "colspan", "level", "posinset", "rowcount", "rowindex", "rowspan", "setsize"}
    decimales = {"valuemax", "valuemin", "valuenow"}
    ids = {"activedescendant", "controls", "describedby", "details", "errormessage", "flowto", "labelledby", "owns"}
    # Sus fichas no dan los valores como lista.
    fijos = {"busy": ["true", "false"], "checked": ["true", "false", "mixed"]}
    for f in sorted(os.listdir(f"{d}/aria/attributes")):
        n, t = f[5:-3], open(f"{d}/aria/attributes/{f}").read()
        if n in ("grabbed", "dropeffect"):  # Retirados de ARIA.
            continue
        m = re.search(r"\n## Values\n(.*?)(?=\n## )", t, re.S)
        v = [x for x in re.findall(r"^- `([^`<]+)`", m[1] if m else "", re.M) if x != "undefined"]
        v = fijos.get(n, v)
        out[n] = ("Entero", -1, MAYOR) if n in enteros else ("Decimal",) if n in decimales else ("Ids",) if n in ids else ("Varios", v) if n == "relevant" else ("Uno", v) if v else ("Texto",)
    return out

ABSTRACTOS = set("command composite input landmark range roletype section sectionhead select structure widget window structural_roles sectionheader sectionfooter".split())

def roles(d):
    out = []
    for f in sorted(os.listdir(f"{d}/aria/roles")):
        n = f[:-3].replace("_role", "")
        t = open(f"{d}/aria/roles/{f}").read()
        if n not in ABSTRACTOS | {"directory"} and not re.search(r"\{\{\s*deprecated_header", t, re.I):
            out.append(n)
    return out

# --- Salida ---------------------------------------------------------------------------------

RESERVADAS = set("module import export pub fn struct enum match const mut let if else while for in break continue return test and or not as assert panic true false".split())
fn = lambda a: a.replace("-", "_")
S = lambda x: "&[" + ", ".join(json.dumps(i, ensure_ascii=False) for i in x) + "]"
MASK = lambda cs: " | ".join(c.upper() for c in cs) or "0"

def rust_tipo(t):
    k, *r = t
    if k in ("Uno", "Varios", "UnoOPropio"):
        return f"Tipo::{k}({S(r[0])})"
    if k == "Entero":
        return f"Tipo::Entero({r[0]}, {r[1]})"
    if k == "Url":
        return f"Tipo::Url({'true' if r[0] else 'false'})"
    return f"Tipo::{k}"

def rust_orden(o):
    if not o:
        return "Orden::Libre"
    if o[0] == "Primero":
        return f"Orden::Primero({json.dumps(o[1])}, {'true' if o[2] else 'false'})"
    if o[0] == "Extremo":
        return f"Orden::Extremo({json.dumps(o[1])})"
    return "Orden::Pasos(&[" + ", ".join(f"({S(t)}, {a}, {b})" for t, a, b in o[1]) + "])"

def rust(E, G, V, A, R):
    o = ["// Generado por docs/html/generar.py con datos de MDN y del estándar HTML. No lo edites a mano.", "",
         "use super::{Atributo, Contenido, Elemento, Orden, Tipo};", ""]
    for i, c in enumerate(CATS.values()):
        o.append(f"pub const {c.upper()}: u16 = 1 << {i};")
    o += ["", "pub static ELEMENTOS: &[Elemento] = &["]
    for n, e in sorted(E.items()):
        c = e["cont"]
        at = ", ".join(f"Atributo {{ nombre: {json.dumps(a)}, tipo: {rust_tipo(t)}, solo_con: {S(CON_HREF and ['href'] if n in ('a', 'area') and a in CON_HREF else [])}, tipos_input: {S(POR_TIPO.get(a, []) if n == 'input' else [])} }}" for a, t in e["attrs"].items())
        o.append(f"    Elemento {{ nombre: {json.dumps(n)}, categorias: {MASK(e['cats'])}, interactivo_si: {json.dumps(INTERACTIVO_SI.get(n, ''))}, vacio: {str(e['vacio']).lower()}, "
                 f"contenido: Contenido {{ categorias: {MASK(c['cats'])}, etiquetas: {S(c['tags'])}, texto: {str(c['texto']).lower()}, transparente: {str(c['trans']).lower()} }}, "
                 f"padres: {S(e['padres'])}, ancestro: {json.dumps(e['ancestro'] or '')}, prohibe: {MASK(e['prohibe'][0].split())}, prohibe_etiquetas: {S(e['prohibe'][1])}, orden: {rust_orden(e['orden'])}, "
                 f"exige: &[{', '.join(S(x) for x in e['exige'])}], conviene: &[{', '.join(S(x) for x in e['conviene'])}], atributos: &[{at}] }},")
    o += ["];", "", "pub static GLOBALES: &[Atributo] = &["]
    o += [f"    Atributo {{ nombre: {json.dumps(a)}, tipo: {rust_tipo(t)}, solo_con: &[], tipos_input: &[] }}," for a, t in G.items()]
    o += ["];", "", "/// Sin el prefijo `aria-`.", "pub static ARIA: &[(&str, Tipo)] = &["] + [f"    ({json.dumps(a)}, {rust_tipo(t)})," for a, t in A.items()] + ["];", ""]
    o += [f"pub static ROLES: &[&str] = {S(R)};", "", "/// Sin el prefijo `on`.", f"pub static EVENTOS: &[&str] = {S(V)};", ""]
    o += ["/// Etiqueta obsoleta y qué usar en su lugar.", "pub static OBSOLETAS: &[(&str, &str)] = &["] + [f"    ({json.dumps(a)}, {json.dumps(b)})," for a, b in OBSOLETOS.items()] + ["];", ""]
    o += ["pub static ATRIBUTOS_OBSOLETOS: &[(&str, &str)] = &["] + [f"    ({json.dumps(a)}, {json.dumps(b)})," for a, b in ATRIBUTOS_OBSOLETOS.items()] + ["];", ""]
    for nombre, tabla, doc in [("ETIQUETAS_FUERA", FUERA, "Etiquetas que RT+ no deja crear y el motivo, en español e inglés."), ("ATRIBUTOS_FUERA", ATRIBUTOS_FUERA, "Atributos que RT+ no deja poner y el motivo, en español e inglés.")]:
        o += [f"/// {doc}", f"pub static {nombre}: &[(&str, &str, &str)] = &["] + [f"    ({json.dumps(a)}, {json.dumps(b[0], ensure_ascii=False)}, {json.dumps(b[1])})," for a, b in tabla.items()] + ["];", ""]
    return "\n".join(o)

def md_tipo(t):
    k, *r = t
    n = {"Bool": "`bool`", "VerdaderoFalso": "`bool`", "SiNo": "`bool`", "Encendido": "`bool`", "Decimal": "`float`"}
    if k in ("Uno", "UnoOPropio"): return "`str`: " + ", ".join(f"`{x}`" for x in r[0]) + (" o uno propio que empiece por `--`" if k == "UnoOPropio" else "")
    if k == "Varios": return "`str`, separados por espacios: " + ", ".join(f"`{x}`" for x in r[0])
    if k == "Entero":
        return "`int`" + (f", de {r[0]} a {r[1]}" if r[1] != MAYOR else f", desde {r[0]}" if r[0] in (0, 1) else "")
    if k == "Url": return "`str`, dirección" + (" no vacía" if r[0] else "")
    return n.get(k, {"Id": "`str`, un `id`", "Ids": "`str`, uno o más `id`", "Idioma": "`str`, código de idioma", "Destino": "`str`, `_blank`, `_self`, `_parent`, `_top` o un nombre", "TextoEntero": "`str` con un entero", "TextoDecimal": "`str` con un número"}.get(k, "`str`"))

def md_contenido(e):
    if e["vacio"]: return "Nada"
    c = e["cont"]; p = []
    if c["trans"]: p.append("lo que admita su padre")
    p += [{"flujo": "flujo", "frase": "frase", "encabezado": "encabezados", "metadatos": "metadatos"}[x] for x in c["cats"]] + [f"`{t}`" for t in c["tags"]]
    if c["texto"]: p.append("texto")
    s = ", ".join(p)
    pc, pt = e["prohibe"]
    no = [{"interactivo": "interactivos", "encabezado": "encabezados", "seccion": "secciones"}[x] for x in pc.split()] + [f"`{t}`" for t in pt]
    return s + (f". Sin {', '.join(no)} dentro" if no else "")

def main():
    d = os.path.abspath(sys.argv[1])
    if "--descargar" in sys.argv: descargar(d)
    E, G, V, dif, A, R = construir(d)
    V = sorted(V)
    open(f"{RAIZ}/src/html/estandar.rs", "w").write(rust(E, G, V, A, R))
    o = ["# Elementos", "", "Generado por [`generar.py`](generar.py). No lo edites a mano.", "", f"{len(E)} elementos, uno por función de `std/tag`.", "",
         "| Función | Contenido | Padres | Exige | Conviene | Atributos propios |", "|---|---|---|---|---|---|"]
    u = lambda gs: "; ".join(" o ".join(f"`{x}`" for x in g) for g in gs)
    for n, e in sorted(E.items()):
        o.append(f"| `tag.{fn(n)}` | {md_contenido(e)} | {', '.join(f'`{p}`' for p in e['padres'])} | {u(e['exige'])} | {u(e['conviene'])} | {', '.join(f'`{a}`' for a in e['attrs'])} |")
    o += ["", "## No se ofrecen", "", "| Etiqueta | Motivo |", "|---|---|"] + [f"| `{a}` | {b[0][0].upper() + b[0][1:]} |" for a, b in FUERA.items()] + [f"| `{a}` | Obsoleta. En su lugar, {b if 'CSS' in b else f'`{b}`'} |" for a, b in OBSOLETOS.items()]
    o += ["", "## Diferencias entre MDN y el estándar", "", "Se admite lo del estándar y, de lo que solo está en MDN, lo que recoge `SOLO_MDN`.", "", "| Elemento | Atributo | Dónde está |", "|---|---|---|"] + [f"| `{n}` | `{a}` | {q} |" for n, a, q in dif]
    open(f"{RAIZ}/docs/html/elementos.md", "w").write("\n".join(o) + "\n")
    por = {}
    for n, e in E.items():
        for a, t in e["attrs"].items(): por.setdefault(a, {}).setdefault(md_tipo(t), []).append(n)
    o = ["# Atributos, eventos y ARIA", "", "Generado por [`generar.py`](generar.py). No lo edites a mano.", "", "## De cada elemento", "", "| Función | Valor | En |", "|---|---|---|"]
    for a, vs in sorted(por.items()):
        for v, ns in vs.items(): o.append(f"| `html.{fn(a)}` | {v} | {', '.join(f'`{n}`' for n in sorted(ns))} |")
    o += ["", "## Globales", "", "| Función | Valor |", "|---|---|"] + [f"| `html.{fn(a)}` | {md_tipo(t)} |" for a, t in G.items()]
    o += ["", "## Eventos", "", ", ".join(f"`html.on_{v}`" for v in V), "", "## ARIA", "", "Con `html.aria(_, \"nombre\", valor)`.", "", "| Nombre | Valor |", "|---|---|"] + [f"| `{a}` | {md_tipo(t)} |" for a, t in A.items()]
    o += ["", "## Roles", "", ", ".join(f"`{r}`" for r in R)]
    o += ["", "## No se ofrecen", "", "| Atributo | Motivo |", "|---|---|"] + [f"| `{a}` | {b[0][0].upper() + b[0][1:]} |" for a, b in ATRIBUTOS_FUERA.items()] + [f"| `{a}` | Obsoleto. En su lugar, {b} |" for a, b in ATRIBUTOS_OBSOLETOS.items()]
    open(f"{RAIZ}/docs/html/atributos.md", "w").write("\n".join(o) + "\n")
    # Una función tiene un solo tipo aunque su atributo esté en varios elementos.
    familia = lambda t: {"Bool": "bool", "VerdaderoFalso": "bool", "SiNo": "bool", "Encendido": "bool", "Entero": "int", "Decimal": "float"}.get(t[0], "str")
    choques = {}
    for a, t in [(a, t) for e in E.values() for a, t in e["attrs"].items()] + list(G.items()): choques.setdefault(a, set()).add(familia(t))
    print(len(E), "elementos,", len(por), "atributos propios,", len(G), "globales,", len(V), "eventos,", len(A), "aria,", len(R), "roles")
    print("atributos con dos tipos:", {a: v for a, v in choques.items() if len(v) > 1})
    print("nombres reservados:", sorted(a for a in {*por, *G, *E} if fn(a) in RESERVADAS))
    print("etiqueta y atributo iguales:", sorted(set(por) & set(E)))

if __name__ == "__main__":
    main()
