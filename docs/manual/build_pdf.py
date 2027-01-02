#!/usr/bin/env python3
"""Generador reproducible de docs/manual/Como-programar-en-RT+.pdf.

Convierte los capítulos Markdown de docs/manual/ a un libro HTML con tipografía
de impresión, resaltado de sintaxis, diagramas SVG y marcadores, y genera el PDF
mediante Google Chrome / Chromium en modo headless.

Uso:
    python3 docs/manual/build_pdf.py
"""

from __future__ import annotations

import base64
import datetime
import html
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

MANUAL_DIR = Path(__file__).resolve().parent
REPO_ROOT = MANUAL_DIR.parent.parent
OUTPUT_PDF = MANUAL_DIR / "Como-programar-en-RT+.pdf"
# El de RT+ va en la portada; el de RFJ Software, en el pie de cada página.
COVER_LOGO = REPO_ROOT / "docs" / "logo" / "rtplus-claro.png"
LOGO = MANUAL_DIR / "img" / "logo-rfj.png"
LOGO_SIZE = (1200, 164)

# Ejemplos `error_*` que compilan con un aviso; en modo estricto es un error.
WARNING_ONLY = {"error_compartir", "error_resta", "error_resultado"}

BOOK_PARTS: list[tuple[str, str, list[tuple[str, str, str]]]] = [
    (
        "Parte I",
        "Empezar",
        [
            ("1", "21-empezar-desde-cero.md", "Empezar desde cero"),
            ("2", "22-programar-con-ia.md", "Programar con ayuda de una IA"),
            ("3", "12-aprender-rtplus.md", "Qué es RT+ y por dónde empezar"),
            ("4", "01-instalacion-y-hola-mundo.md", "Instalación y primer hola mundo"),
        ],
    ),
    (
        "Parte II",
        "El lenguaje",
        [
            ("5", "08-el-lenguaje.md", "El lenguaje RT+"),
            ("6", "13-desde-otros-lenguajes.md", "Si vienes de JavaScript, PHP o Python"),
        ],
    ),
    (
        "Parte III",
        "Tu primera aplicación",
        [
            ("7", "03-estado-y-render.md", "Modelo, mensajes y vista"),
            ("8", "02-tutorial-lista-de-tareas.md", "Tutorial: una lista de tareas"),
            ("9", "09-tutorial-gastos.md", "Tutorial: una app de gastos"),
        ],
    ),
    (
        "Parte IV",
        "Una aplicación real",
        [
            ("10", "07-aplicaciones-de-gestion.md", "Aplicaciones de gestión"),
            ("11", "11-css-y-rtplus.md", "CSS y RT+"),
            ("12", "17-bibliotecas-de-javascript.md", "Usar bibliotecas de JavaScript"),
            ("13", "20-recetas.md", "Recetas prácticas"),
        ],
    ),
    (
        "Parte V",
        "Comandos, WebAssembly y errores",
        [
            ("14", "05-comandos.md", "Comandos y configuración"),
            ("15", "10-webassembly.md", "Qué WebAssembly usa RT+"),
            ("16", "14-errores-comunes.md", "Errores comunes al empezar"),
        ],
    ),
    (
        "Apéndices",
        "Consulta rápida y referencia",
        [
            ("A", "19-chuleta.md", "Chuleta rápida"),
            ("B", "15-ejercicios.md", "Ejercicios y soluciones"),
            ("C", "04-referencia-std.md", "Referencia de la biblioteca estándar"),
            ("D", "18-uso-avanzado.md", "Uso avanzado (std/dom, std/http)"),
            ("E", "06-problemas-y-limites.md", "Solución de problemas y límites conocidos"),
            ("F", "16-glosario.md", "Glosario"),
        ],
    ),
]

FILE_TO_CHAP_ID: dict[str, str] = {}
FILE_TO_CHAP_NUM: dict[str, str] = {}
for _part_code, _part_title, _chapters in BOOK_PARTS:
    for _num, _fname, _title in _chapters:
        FILE_TO_CHAP_ID[_fname] = f"chap-{_num.lower()}"
        FILE_TO_CHAP_NUM[_fname] = _num


def git_info() -> tuple[str, str]:
    version = "0.2.1"
    cargo_toml = REPO_ROOT / "Cargo.toml"
    if cargo_toml.exists():
        m = re.search(r'^version\s*=\s*"([^"]+)"', cargo_toml.read_text("utf-8"), re.M)
        if m:
            version = m.group(1)
    commit = "local"
    try:
        out = subprocess.check_output(
            ["git", "rev-parse", "--short", "HEAD"],
            cwd=REPO_ROOT,
            stderr=subprocess.DEVNULL,
            text=True,
        ).strip()
        if out:
            commit = out
    except Exception:
        pass
    return version, commit


def spanish_date() -> str:
    months = [
        "enero", "febrero", "marzo", "abril", "mayo", "junio",
        "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre",
    ]
    today = datetime.date.today()
    return f"{today.day} de {months[today.month - 1]} de {today.year}"


def slugify(text: str) -> str:
    """El mismo identificador que da GitHub a un encabezado, para que sirvan los enlaces."""
    s = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text).replace("`", "").strip().lower()
    return re.sub(r"[^\w\- ]", "", s).replace(" ", "-") or "sec"


def data_uri(path: Path) -> str:
    return "data:image/png;base64," + base64.b64encode(path.read_bytes()).decode()


def footer_logo() -> str:
    """El logo como SVG con el tamaño del pie: una imagen en un margen no se puede escalar con CSS."""
    w, h = LOGO_SIZE
    svg = (
        f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
        f'width="24mm" height="{24 * h / w:.2f}mm" viewBox="0 0 {w} {h}">'
        f'<image width="{w}" height="{h}" xlink:href="{data_uri(LOGO)}"/></svg>'
    )
    return "data:image/svg+xml;base64," + base64.b64encode(svg.encode()).decode()


def footer_preload() -> str:
    """Chrome no pinta la imagen de un margen si la página no la ha cargado antes: va invisible en la portada."""
    return f'<img src="{footer_logo()}" alt="" style="position:absolute;width:1px;height:1px;opacity:0"/>'


def highlight_code(code: str, lang: str) -> str:
    lang = lang.lower().strip()
    escaped = html.escape(code, quote=False)
    if lang not in ("rust", "rt", "rtplus", "js", "javascript", "bash", "sh", "toml", "css"):
        return escaped

    if lang in ("rust", "rt", "rtplus"):
        token_re = re.compile(
            r"(?P<comment>//[^\n]*)"
            r"|(?P<string>\"(?:\\.|[^\"\\])*\")"
            r"|(?P<kw>\b(?:module|import|export|pub|fn|struct|enum|match|let|mut|const|if|else|for|in|while|break|continue|return|and|or|not|as|assert|panic|true|false|test|json)\b)"
            r"|(?P<ty>\b(?:int|i32|i64|f32|f64|float|bool|str|void|Option|Result|Some|None|Ok|Err|VNode|Attr|Json|Api|ApiError|Form|FormMsg|FormRule|Table|TableState|TableMsg|Part|FileRef|TaskError)\b)"
            r"|(?P<num>\b\d+(?:\.\d+)?(?:i64|f32)?\b)"
        )
    elif lang in ("bash", "sh"):
        token_re = re.compile(
            r"(?P<comment>#[^\n]*)"
            r"|(?P<string>\"(?:\\.|[^\"\\])*\"|'[^']*')"
            r"|(?P<kw>\b(?:rtplus|cargo|cd|python3|npm|git)\b)"
        )
    elif lang == "toml":
        token_re = re.compile(
            r"(?P<comment>#[^\n]*)"
            r"|(?P<string>\"(?:\\.|[^\"\\])*\")"
            r"|(?P<kw>^\[[^\]]+\]|\b(?:true|false)\b)"
            r"|(?P<num>\b\d+\b)"
        )
    else:
        token_re = re.compile(
            r"(?P<comment>/\*[\s\S]*?\*/|//[^\n]*)"
            r"|(?P<string>\"(?:\\.|[^\"\\])*\"|'[^']*')"
        )

    def repl(m: re.Match[str]) -> str:
        for kind in ("comment", "string", "kw", "ty", "num"):
            if kind in m.groupdict() and m.group(kind) is not None:
                return f'<span class="tok-{kind}">{m.group(kind)}</span>'
        return m.group(0)

    return token_re.sub(repl, escaped)


def mermaid_to_svg(src: str) -> str:
    """Convierte diagramas Mermaid conocidos del manual en SVG nítidos para impresión."""
    if "update(modelo, msg)" in src:
        return """
<figure class="diagram">
  <svg viewBox="0 0 720 185" width="100%" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="Ciclo TEA de std/app">
    <defs>
      <marker id="arr" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#00166e"/>
      </marker>
    </defs>
    <rect x="16" y="24" width="132" height="52" rx="8" fill="#eef4fb" stroke="#00166e" stroke-width="1.5"/>
    <text x="82" y="46" text-anchor="middle" font-size="12" font-weight="700" fill="#10253f">Evento</text>
    <text x="82" y="63" text-anchor="middle" font-size="10.5" fill="#3a5372">clic, tecla, input</text>

    <rect x="192" y="24" width="150" height="52" rx="8" fill="#e6f4ea" stroke="#1b6b3a" stroke-width="1.5"/>
    <text x="267" y="46" text-anchor="middle" font-size="12" font-weight="700" fill="#0f4223">update(modelo, msg)</text>
    <text x="267" y="63" text-anchor="middle" font-size="10.5" fill="#2c5e3f">función pura → Modelo</text>

    <rect x="386" y="24" width="142" height="52" rx="8" fill="#eef4fb" stroke="#00166e" stroke-width="1.5"/>
    <text x="457" y="46" text-anchor="middle" font-size="12" font-weight="700" fill="#10253f">view(modelo, send)</text>
    <text x="457" y="63" text-anchor="middle" font-size="10.5" fill="#3a5372">describe la pantalla</text>

    <rect x="572" y="24" width="132" height="52" rx="8" fill="#fef7e0" stroke="#9a6700" stroke-width="1.5"/>
    <text x="638" y="46" text-anchor="middle" font-size="12" font-weight="700" fill="#5c3d00">VNode → DOM</text>
    <text x="638" y="63" text-anchor="middle" font-size="10.5" fill="#7a5600">parche mínimo</text>

    <rect x="210" y="114" width="230" height="50" rx="8" fill="#f5eef8" stroke="#6a329f" stroke-width="1.5"/>
    <text x="325" y="136" text-anchor="middle" font-size="12" font-weight="700" fill="#411b63">effect(modelo, msg, send)</text>
    <text x="325" y="153" text-anchor="middle" font-size="10.5" fill="#5c3580">HTTP, storage, workers (app_run_fx)</text>

    <line x1="148" y1="50" x2="189" y2="50" stroke="#00166e" stroke-width="1.5" marker-end="url(#arr)"/>
    <line x1="342" y1="50" x2="383" y2="50" stroke="#00166e" stroke-width="1.5" marker-end="url(#arr)"/>
    <line x1="528" y1="50" x2="569" y2="50" stroke="#00166e" stroke-width="1.5" marker-end="url(#arr)"/>
    <path d="M 638 76 L 638 95 L 82 95 L 82 79" fill="none" stroke="#5b708b" stroke-width="1.3" stroke-dasharray="4 3" marker-end="url(#arr)"/>
    <path d="M 267 76 L 267 111" fill="none" stroke="#6a329f" stroke-width="1.3" stroke-dasharray="4 3" marker-end="url(#arr)"/>
    <path d="M 210 139 L 170 139 L 170 62 L 189 62" fill="none" stroke="#6a329f" stroke-width="1.3" stroke-dasharray="4 3" marker-end="url(#arr)"/>
  </svg>
  <figcaption>Ciclo unidireccional de <code>std/app</code> y efectos asíncronos con <code>app_run_fx</code>.</figcaption>
</figure>"""

    if "loader" in src or "sema" in src:
        return """
<figure class="diagram">
  <svg viewBox="0 0 720 140" width="100%" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="Flujo de compilación de RT+">
    <defs>
      <marker id="arr2" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#00166e"/>
      </marker>
    </defs>
    <rect x="14" y="42" width="128" height="52" rx="8" fill="#eef4fb" stroke="#00166e" stroke-width="1.5"/>
    <text x="78" y="64" text-anchor="middle" font-size="12" font-weight="700" fill="#10253f">archivo.rt</text>
    <text x="78" y="81" text-anchor="middle" font-size="10.5" fill="#3a5372">+ módulos std/*</text>

    <rect x="182" y="42" width="176" height="52" rx="8" fill="#e6f4ea" stroke="#1b6b3a" stroke-width="1.5"/>
    <text x="270" y="64" text-anchor="middle" font-size="12" font-weight="700" fill="#0f4223">Compilador rtplus</text>
    <text x="270" y="81" text-anchor="middle" font-size="10.5" fill="#2c5e3f">loader → sema → opt</text>

    <rect x="398" y="14" width="150" height="32" rx="6" fill="#fef7e0" stroke="#9a6700" stroke-width="1.4"/>
    <text x="473" y="34" text-anchor="middle" font-size="11" font-weight="700" fill="#5c3d00">app.wasm (lógica + UI)</text>

    <rect x="398" y="54" width="150" height="32" rx="6" fill="#fef7e0" stroke="#9a6700" stroke-width="1.4"/>
    <text x="473" y="74" text-anchor="middle" font-size="11" font-weight="700" fill="#5c3d00">app.mjs (puente DOM)</text>

    <rect x="398" y="94" width="150" height="32" rx="6" fill="#fef7e0" stroke="#9a6700" stroke-width="1.4"/>
    <text x="473" y="114" text-anchor="middle" font-size="11" font-weight="700" fill="#5c3d00">app.start.js (arranque)</text>

    <rect x="586" y="42" width="120" height="52" rx="8" fill="#eef4fb" stroke="#00166e" stroke-width="1.5"/>
    <text x="646" y="64" text-anchor="middle" font-size="12" font-weight="700" fill="#10253f">Navegador</text>
    <text x="646" y="81" text-anchor="middle" font-size="10.5" fill="#3a5372">index.html</text>

    <line x1="142" y1="68" x2="179" y2="68" stroke="#00166e" stroke-width="1.5" marker-end="url(#arr2)"/>
    <path d="M 358 68 L 378 68 L 378 30 L 395 30" fill="none" stroke="#00166e" stroke-width="1.4" marker-end="url(#arr2)"/>
    <line x1="358" y1="68" x2="395" y2="68" stroke="#00166e" stroke-width="1.4" marker-end="url(#arr2)"/>
    <path d="M 358 68 L 378 68 L 378 110 L 395 110" fill="none" stroke="#00166e" stroke-width="1.4" marker-end="url(#arr2)"/>
    <path d="M 548 30 L 568 30 L 568 68 L 583 68" fill="none" stroke="#00166e" stroke-width="1.4" marker-end="url(#arr2)"/>
    <line x1="548" y1="68" x2="583" y2="68" stroke="#00166e" stroke-width="1.4" marker-end="url(#arr2)"/>
    <path d="M 548 110 L 568 110 L 568 68 L 583 68" fill="none" stroke="#00166e" stroke-width="1.4" marker-end="url(#arr2)"/>
  </svg>
  <figcaption>Del código fuente <code>.rt</code> a los tres artefactos que ejecuta el navegador.</figcaption>
</figure>"""

    if "tareas_v1" in src:
        return """
<figure class="diagram">
  <svg viewBox="0 0 720 155" width="100%" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="Flujo de la aplicación de tareas">
    <defs>
      <marker id="arr3" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#00166e"/>
      </marker>
    </defs>
    <rect x="18" y="24" width="176" height="52" rx="8" fill="#eef4fb" stroke="#00166e" stroke-width="1.5"/>
    <text x="106" y="46" text-anchor="middle" font-size="11.5" font-weight="700" fill="#10253f">Vista</text>
    <text x="106" y="62" text-anchor="middle" font-size="10" fill="#3a5372">input, botones, ui_keyed</text>

    <rect x="242" y="24" width="172" height="52" rx="8" fill="#e6f4ea" stroke="#1b6b3a" stroke-width="1.5"/>
    <text x="328" y="46" text-anchor="middle" font-size="11.5" font-weight="700" fill="#0f4223">update(Modelo, Msg)</text>
    <text x="328" y="62" text-anchor="middle" font-size="10" fill="#2c5e3f">añade, alterna, filtra</text>

    <rect x="462" y="24" width="236" height="52" rx="8" fill="#fef7e0" stroke="#9a6700" stroke-width="1.5"/>
    <text x="580" y="46" text-anchor="middle" font-size="11.5" font-weight="700" fill="#5c3d00">Modelo</text>
    <text x="580" y="62" text-anchor="middle" font-size="10" fill="#7a5600">{ tareas, texto, filtro }</text>

    <rect x="242" y="102" width="172" height="42" rx="8" fill="#f5eef8" stroke="#6a329f" stroke-width="1.5"/>
    <text x="328" y="121" text-anchor="middle" font-size="11" font-weight="700" fill="#411b63">localStorage</text>
    <text x="328" y="136" text-anchor="middle" font-size="9.8" fill="#5c3580">effect → tareas_v1</text>

    <line x1="194" y1="50" x2="239" y2="50" stroke="#00166e" stroke-width="1.5" marker-end="url(#arr3)"/>
    <line x1="414" y1="50" x2="459" y2="50" stroke="#00166e" stroke-width="1.5" marker-end="url(#arr3)"/>
    <path d="M 580 76 L 580 92 L 106 92 L 106 79" fill="none" stroke="#5b708b" stroke-width="1.3" stroke-dasharray="4 3" marker-end="url(#arr3)"/>
    <line x1="328" y1="76" x2="328" y2="99" stroke="#6a329f" stroke-width="1.3" stroke-dasharray="4 3" marker-end="url(#arr3)"/>
  </svg>
  <figcaption>Flujo de datos en la aplicación de tareas con <code>std/app</code> y <code>std/storage</code>.</figcaption>
</figure>"""

    if "std/router" in src and "std/table" in src:
        return """
<figure class="diagram">
  <svg viewBox="0 0 720 175" width="100%" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="Arquitectura de la app de gastos">
    <defs>
      <marker id="arr4" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#00166e"/>
      </marker>
    </defs>
    <rect x="16" y="14" width="180" height="38" rx="7" fill="#eef4fb" stroke="#00166e" stroke-width="1.4"/>
    <text x="106" y="37" text-anchor="middle" font-size="11" font-weight="700" fill="#10253f">std/router (/, /nuevo)</text>

    <rect x="16" y="66" width="180" height="38" rx="7" fill="#eef4fb" stroke="#00166e" stroke-width="1.4"/>
    <text x="106" y="89" text-anchor="middle" font-size="11" font-weight="700" fill="#10253f">std/form (reglas)</text>

    <rect x="16" y="118" width="180" height="38" rx="7" fill="#eef4fb" stroke="#00166e" stroke-width="1.4"/>
    <text x="106" y="141" text-anchor="middle" font-size="11" font-weight="700" fill="#10253f">std/table (orden y filtro)</text>

    <rect x="252" y="60" width="150" height="50" rx="8" fill="#fef7e0" stroke="#9a6700" stroke-width="1.5"/>
    <text x="327" y="82" text-anchor="middle" font-size="11.5" font-weight="700" fill="#5c3d00">view(Modelo, send)</text>
    <text x="327" y="98" text-anchor="middle" font-size="10" fill="#7a5600">std/kit</text>

    <rect x="456" y="60" width="160" height="50" rx="8" fill="#e6f4ea" stroke="#1b6b3a" stroke-width="1.5"/>
    <text x="536" y="82" text-anchor="middle" font-size="11.5" font-weight="700" fill="#0f4223">update(Modelo, Msg)</text>
    <text x="536" y="98" text-anchor="middle" font-size="10" fill="#2c5e3f">nuevo estado puro</text>

    <rect x="456" y="126" width="160" height="38" rx="7" fill="#f5eef8" stroke="#6a329f" stroke-width="1.4"/>
    <text x="536" y="149" text-anchor="middle" font-size="11" font-weight="700" fill="#411b63">std/storage (gastos)</text>

    <path d="M 196 33 L 224 33 L 224 76 L 249 76" fill="none" stroke="#00166e" stroke-width="1.4" marker-end="url(#arr4)"/>
    <line x1="196" y1="85" x2="249" y2="85" stroke="#00166e" stroke-width="1.4" marker-end="url(#arr4)"/>
    <path d="M 196 137 L 224 137 L 224 94 L 249 94" fill="none" stroke="#00166e" stroke-width="1.4" marker-end="url(#arr4)"/>
    <line x1="402" y1="85" x2="453" y2="85" stroke="#00166e" stroke-width="1.5" marker-end="url(#arr4)"/>
    <line x1="536" y1="110" x2="536" y2="123" stroke="#6a329f" stroke-width="1.3" stroke-dasharray="4 3" marker-end="url(#arr4)"/>
  </svg>
  <figcaption>Módulos de gestión combinados en la aplicación de gastos.</figcaption>
</figure>"""

    return f'<pre class="code-block"><code>{html.escape(src)}</code></pre>'


def render_inline(text: str, current_file: str) -> str:
    """Código, enlaces y énfasis. El código se aparta primero: puede ir dentro de los otros dos."""
    codes: list[str] = []

    def keep(m: re.Match[str]) -> str:
        codes.append(f"<code>{html.escape(m.group(2).strip(), quote=False)}</code>")
        return f"\x00{len(codes) - 1}\x00"

    out = re.sub(r"(`+)(.+?)\1(?!`)", keep, text)
    out = html.escape(out, quote=False)
    out = re.sub(r"&lt;(https?://[^&\s]+)&gt;", r'<a href="\1">\1</a>', out)
    out = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", lambda m: _render_link(m.group(1), m.group(2), current_file), out)
    out = _format_emphasis(out)
    return re.sub(r"\x00(\d+)\x00", lambda m: codes[int(m.group(1))], out)


def _render_link(label: str, href: str, current_file: str) -> str:
    href = href.strip()
    if href.startswith(("http://", "https://")):
        return f'<a href="{href}">{label}</a>'
    path, _, anchor = href.partition("#")
    fname = Path(path).name if path else current_file
    if fname not in FILE_TO_CHAP_ID:
        return label  # Un archivo del repositorio no se puede abrir desde el libro.
    # Los capítulos del libro van en otro orden que los archivos.
    num = FILE_TO_CHAP_NUM[fname]
    if num.isdigit():
        label = re.sub(r"([Cc]apítulo) \d+", rf"\1 {num}", label)
    else:
        label = re.sub(r"([Cc])apítulo \d+", lambda m: f"{'A' if m.group(1) == 'C' else 'a'}péndice {num}", label)
    target = FILE_TO_CHAP_ID[fname] + (f"-{anchor}" if anchor else "")
    LINKS.add(target)
    return f'<a href="#{target}">{label}</a>'


LINKS: set[str] = set()


def _format_emphasis(s: str) -> str:
    s = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", s)
    s = re.sub(r"(?<!\*)\*([^*]+)\*(?!\*)", r"<em>\1</em>", s)
    return s


def split_table_row(line: str) -> list[str]:
    stripped = line.strip()
    if stripped.startswith("|"):
        stripped = stripped[1:]
    if stripped.endswith("|"):
        stripped = stripped[:-1]
    # Respetar `|` dentro de `...`
    cells: list[str] = []
    cur: list[str] = []
    in_code = False
    stripped = stripped.replace("\\|", "\x01")  # `\|` es una barra, no otra columna
    for ch in stripped:
        if ch == "`":
            in_code = not in_code
            cur.append(ch)
        elif ch == "|" and not in_code:
            cells.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
    cells.append("".join(cur).strip())
    return [c.replace("\x01", "|") for c in cells]


def markdown_to_html(
    md_text: str,
    chap_id: str,
    chap_num: str,
    chap_title: str,
    filename: str,
) -> tuple[str, list[tuple[str, str]]]:
    """Convierte un capítulo Markdown a HTML y devuelve también sus H2 para el índice."""
    lines = md_text.splitlines()
    out: list[str] = []
    h2_list: list[tuple[str, str]] = []
    i = 0
    n = len(lines)
    skipped_h1 = False

    while i < n:
        line = lines[i]

        # Bloques de código ```
        if line.strip().startswith("```"):
            lang = line.strip()[3:].strip()
            i += 1
            code_lines: list[str] = []
            while i < n and not lines[i].strip().startswith("```"):
                code_lines.append(lines[i])
                i += 1
            i += 1  # cerrar ```
            code_str = "\n".join(code_lines)
            if lang == "mermaid":
                out.append(mermaid_to_svg(code_str))
            else:
                badge = ""
                first_line = code_lines[0] if code_lines else ""
                if first_line.removeprefix("module ") in WARNING_ONLY:
                    badge = '<span class="code-badge badge-warn">Con aviso</span>'
                elif first_line.startswith("module error_"):
                    badge = '<span class="code-badge badge-err">No compila</span>'
                elif first_line.startswith("module aviso_"):
                    badge = '<span class="code-badge badge-warn">Con aviso</span>'
                highlighted = highlight_code(code_str, lang)
                # Un bloque largo se parte; uno corto pasa entero a la página siguiente.
                keep = " keep" if len(code_lines) <= 20 else ""
                out.append(
                    f'<div class="code-wrap{keep}">{badge}'
                    f'<pre class="code-block"><code>{highlighted}</code></pre></div>'
                )
            continue

        # Encabezados
        m_h = re.match(r"^(#{1,4})\s+(.+)$", line)
        if m_h:
            level = len(m_h.group(1))
            raw_title = m_h.group(2).strip()
            if level == 1 and not skipped_h1:
                skipped_h1 = True
                i += 1
                continue
            sec_id = f"{chap_id}-{slugify(raw_title)}"
            if level == 2:
                h2_list.append((sec_id, raw_title))
            tag = f"h{min(level + 1, 5)}"
            out.append(f'<{tag} id="{sec_id}">{render_inline(raw_title, filename)}</{tag}>')
            i += 1
            continue

        # Las soluciones van plegadas en la web y abiertas en el libro
        if re.match(r"^</?details>\s*$", line):
            i += 1
            continue
        m_sum = re.match(r"^<summary>(.*)</summary>\s*$", line)
        if m_sum:
            out.append(f'<p class="summary">{m_sum.group(1)}</p>')
            i += 1
            continue

        # Imágenes
        m_img = re.match(r"^!\[([^\]]*)\]\(([^)]+)\)\s*$", line)
        if m_img:
            alt = html.escape(m_img.group(1))
            src = data_uri(MANUAL_DIR / m_img.group(2))
            out.append(f'<figure class="shot"><img src="{src}" alt="{alt}"/><figcaption>{alt}</figcaption></figure>')
            i += 1
            continue

        # Separador horizontal
        if re.match(r"^-{3,}\s*$", line):
            out.append("<hr/>")
            i += 1
            continue

        # Citas / callouts
        if line.lstrip().startswith(">"):
            q_lines: list[str] = []
            while i < n and lines[i].lstrip().startswith(">"):
                q_lines.append(re.sub(r"^\s*>\s?", "", lines[i]))
                i += 1
            body = " ".join(q_lines).strip()
            out.append(f'<blockquote class="callout">{render_inline(body, filename)}</blockquote>')
            continue

        # Tablas Markdown
        if "|" in line and i + 1 < n and re.match(r"^\s*\|?[\s:\-|]+\|[\s:\-|]*$", lines[i + 1]):
            headers = split_table_row(line)
            i += 2  # saltar cabecera y separador
            rows: list[list[str]] = []
            while i < n and "|" in lines[i] and lines[i].strip():
                rows.append(split_table_row(lines[i]))
                i += 1
            thead = "".join(f"<th>{render_inline(h, filename)}</th>" for h in headers)
            tbody_rows: list[str] = []
            for r in rows:
                tds = "".join(f"<td>{render_inline(c, filename)}</td>" for c in r)
                tbody_rows.append(f"<tr>{tds}</tr>")
            out.append(
                f'<div class="table-wrap"><table><thead><tr>{thead}</tr></thead>'
                f'<tbody>{"".join(tbody_rows)}</tbody></table></div>'
            )
            continue

        # Listas no ordenadas o ordenadas
        m_ul = re.match(r"^(\s*)[-*]\s+(.+)$", line)
        m_ol = re.match(r"^(\s*)\d+\.\s+(.+)$", line)
        if m_ul or m_ol:
            is_ol = bool(m_ol)
            tag = "ol" if is_ol else "ul"
            pat = r"^(\s*)\d+\.\s+(.+)$" if is_ol else r"^(\s*)[-*]\s+(.+)$"
            items: list[str] = []
            while i < n:
                m_item = re.match(pat, lines[i])
                if not m_item:
                    break
                item = m_item.group(2).strip()
                box = item.startswith("[ ] ")
                item = render_inline(item[4:] if box else item, filename)
                items.append(f'<li class="task">{item}</li>' if box else f"<li>{item}</li>")
                i += 1
            out.append(f"<{tag}>{''.join(items)}</{tag}>")
            continue

        # Líneas vacías
        if not line.strip():
            i += 1
            continue

        # «Siguiente» sigue el orden de los archivos, no el del libro
        if re.match(r"^(Siguiente|Volver al)\b.*\]\(", line):
            i += 1
            continue

        # Párrafos
        p_lines: list[str] = []
        while i < n and lines[i].strip():
            nxt = lines[i]
            if (
                nxt.strip().startswith("```")
                or re.match(r"^#{1,4}\s+", nxt)
                or re.match(r"^-{3,}\s*$", nxt)
                or nxt.lstrip().startswith(">")
                or re.match(r"^(\s*)[-*]\s+", nxt)
                or re.match(r"^(\s*)\d+\.\s+", nxt)
                or re.match(r"^</?(details|summary)>", nxt)
            ):
                break
            if "|" in nxt and i + 1 < n and re.match(r"^\s*\|?[\s:\-|]+\|[\s:\-|]*$", lines[i + 1]):
                break
            p_lines.append(nxt.strip())
            i += 1
        # El texto que presenta un código, una tabla o una imagen no se separa de ella.
        k = i
        while k < n and not lines[k].strip():
            k += 1
        lead = ' class="lead"' if k < n and lines[k].lstrip().startswith(("```", "|", "![")) else ""
        out.append(f'<p{lead}>{render_inline(" ".join(p_lines), filename)}</p>')

    return "\n".join(out), h2_list


CSS = """
@page {
  size: letter;
  margin: 20mm 18mm 21mm 18mm;
  @top-left {
    content: "¿Cómo programar en RT+?";
    font-family: "Inter", "Segoe UI", system-ui, sans-serif;
    font-size: 8.5pt;
    color: #64748b;
  }
  @bottom-left {
    content: url("/*LOGO*/");
    vertical-align: middle;
  }
  @bottom-right {
    content: counter(page);
    font-family: "Inter", "Segoe UI", system-ui, sans-serif;
    font-size: 8.5pt;
    color: #475569;
  }
}
@page :first {
  margin: 0;
  @top-left { content: none; }
  @bottom-left { content: none; }
  @bottom-right { content: none; }
}
* { box-sizing: border-box; }
body {
  font-family: "Inter", "Segoe UI", system-ui, -apple-system, sans-serif;
  font-size: 10.2pt;
  line-height: 1.56;
  color: #1e293b;
  margin: 0;
}
.cover {
  height: 100vh;
  padding: 0 24mm 24mm 24mm;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  background: linear-gradient(155deg, #00166e 0%, #0039c8 100%);
  color: #f8fafc;
  page-break-after: always;
}
.cover-logo {
  background: #ffffff;
  margin: 0 -24mm;
  padding: 11mm 24mm 9mm 24mm;
}
.cover-logo img { display: block; width: 84mm; }
.cover-kicker {
  font-size: 10pt;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: #93c5fd;
  font-weight: 700;
}
.cover h1 {
  font-size: 36pt;
  line-height: 1.1;
  margin: 14px 0 18px 0;
  color: #ffffff;
}
.cover-sub {
  font-size: 13.5pt;
  line-height: 1.45;
  color: #cbd5e1;
  max-width: 540px;
}
.cover-code {
  background: rgba(15, 23, 42, 0.72);
  border: 1px solid rgba(148, 163, 184, 0.35);
  border-radius: 10px;
  padding: 16px 20px;
  font-family: "JetBrains Mono", "Fira Code", ui-monospace, monospace;
  font-size: 9.8pt;
  line-height: 1.5;
  color: #e2e8f0;
  font-variant-ligatures: none;
  white-space: pre;
}
.cover-meta {
  font-size: 9.5pt;
  color: #cbd5e1;
  border-top: 1px solid rgba(255,255,255,0.2);
  padding-top: 12px;
}
.cover-meta code { background: transparent; color: inherit; padding: 0; }
.front-matter, .toc-page {
  page-break-after: always;
}
.toc-part {
  font-weight: 700;
  font-size: 10.5pt;
  color: #00166e;
  margin: 14px 0 4px 0;
  border-bottom: 1px solid #e2e8f0;
  padding-bottom: 2px;
}
.toc-chap {
  display: flex;
  justify-content: space-between;
  font-weight: 600;
  font-size: 9.8pt;
  margin: 5px 0 2px 0;
}
.toc-chap a { color: #0f172a; text-decoration: none; flex: 1; display: flex; }
.toc-chap a::after { content: ""; flex: 1; border-bottom: 1px dotted #94a3b8; margin: 0 6px 4px 8px; }
.toc-chap { break-after: avoid; }
.toc-secs {
  margin: 0 0 6px 18px;
  font-size: 8.6pt;
  color: #475569;
  line-height: 1.45;
}
.toc-secs a { color: #475569; text-decoration: none; margin-right: 10px; }
.part-banner {
  page-break-before: always;
  background: #f1f5f9;
  border-left: 5px solid #0039c8;
  padding: 14px 18px;
  margin-bottom: 18px;
  border-radius: 4px;
}
.part-banner .part-label {
  font-size: 8.5pt;
  text-transform: uppercase;
  letter-spacing: 0.1em;
  color: #0039c8;
  font-weight: 700;
}
.part-banner .part-name {
  font-size: 18pt;
  font-weight: 700;
  color: #0f172a;
  margin-top: 2px;
}
.chapter {
  page-break-before: always;
}
.chapter.first-in-part {
  page-break-before: avoid;
}
.chap-header {
  border-bottom: 2px solid #00166e;
  padding-bottom: 8px;
  margin-bottom: 16px;
  break-after: avoid;
}
.chap-num {
  font-size: 9pt;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: #0039c8;
}
h1.chap-title {
  font-size: 20pt;
  margin: 4px 0 0 0;
  color: #0f172a;
}
h2, h3, h4, h5 {
  color: #0f172a;
  break-after: avoid;
  margin-top: 18px;
  margin-bottom: 7px;
}
h2 { font-size: 14pt; border-bottom: 1px solid #e2e8f0; padding-bottom: 3px; }
h3 { font-size: 11.5pt; color: #00166e; }
p { margin: 0 0 9px 0; }
a { color: #0039c8; text-decoration: none; }
code {
  font-family: "JetBrains Mono", "Fira Code", ui-monospace, monospace;
  font-size: 8.8pt;
  font-variant-ligatures: none;
  background: #f1f5f9;
  color: #0f172a;
  padding: 1px 4px;
  border-radius: 3px;
}
.code-wrap {
  position: relative;
  margin: 10px 0 12px 0;
}
.code-wrap.keep { break-inside: avoid; }
.code-badge {
  position: absolute;
  top: 6px;
  right: 8px;
  font-size: 7.5pt;
  font-weight: 700;
  padding: 2px 6px;
  border-radius: 4px;
  text-transform: uppercase;
}
.badge-err { background: #fee2e2; color: #991b1b; }
.badge-warn { background: #fef3c7; color: #92400e; }
.code-block {
  background: #f8fafc;
  border: 1px solid #cbd5e1;
  border-left: 3.5px solid #00166e;
  border-radius: 5px;
  padding: 10px 12px;
  font-family: "JetBrains Mono", "Fira Code", ui-monospace, monospace;
  font-size: 8.3pt;
  line-height: 1.44;
  font-variant-ligatures: none;
  -webkit-box-decoration-break: clone;
  box-decoration-break: clone;
  orphans: 3;
  widows: 3;
  white-space: pre-wrap;
  word-break: break-word;
  margin: 0;
}
.code-block code { background: transparent; padding: 0; font-size: inherit; }
.tok-comment { color: #64748b; font-style: italic; }
.tok-string { color: #0f766e; }
.tok-kw { color: #0039c8; font-weight: 600; }
.tok-ty { color: #7c3aed; font-weight: 600; }
.tok-num { color: #b45309; }
.table-wrap {
  margin: 10px 0 14px 0;
}
thead { display: table-header-group; }
tbody tr:first-child { break-after: avoid; }
tbody tr:last-child { break-before: avoid; }
table {
  width: 100%;
  border-collapse: collapse;
  font-size: 8.8pt;
}
th {
  background: #f1f5f9;
  color: #0f172a;
  text-align: left;
  padding: 6px 8px;
  border-bottom: 2px solid #cbd5e1;
  font-weight: 700;
}
td {
  padding: 5px 8px;
  border-bottom: 1px solid #e2e8f0;
  vertical-align: top;
}
tr { break-inside: avoid; }
blockquote.callout {
  margin: 10px 0;
  padding: 9px 13px;
  background: #edf3ff;
  border-left: 4px solid #006bff;
  border-radius: 4px;
  font-size: 9.4pt;
  break-inside: avoid;
}
figure.diagram {
  margin: 12px 0 14px 0;
  padding: 10px;
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  break-inside: avoid;
  text-align: center;
}
figure.diagram figcaption {
  font-size: 8.5pt;
  color: #475569;
  margin-top: 6px;
}
figure.shot { margin: 12px 0 16px 0; break-inside: avoid; }
figure.shot img { display: block; width: 92mm; border: 1px solid #cbd5e1; border-radius: 6px; }
figure.shot figcaption { font-size: 8.5pt; color: #475569; margin-top: 5px; }
p.summary { font-weight: 700; color: #00166e; margin-top: 12px; break-after: avoid; }
li.task { list-style: none; position: relative; }
li.task::before { content: ""; position: absolute; left: -17px; top: 4px; width: 9px; height: 9px; border: 1.2px solid #0039c8; border-radius: 2px; }
p { orphans: 3; widows: 3; }
p.lead { break-after: avoid; }
ul, ol { margin: 4px 0 10px 0; padding-left: 20px; }
li { margin-bottom: 3px; }
li:last-child { break-before: avoid; }
hr { border: 0; border-top: 1px solid #e2e8f0; margin: 14px 0; }
"""


def chap(prefix: str, form: str = "") -> str:
    """Enlace a un capítulo por el número de su archivo. Con `form`, en minúscula."""
    fname = next(f for f in FILE_TO_CHAP_ID if f.startswith(prefix + "-"))
    num = FILE_TO_CHAP_NUM[fname]
    word = "capítulo" if num.isdigit() else "apéndice"
    return f'<a href="#{FILE_TO_CHAP_ID[fname]}">{word if form else word.capitalize()} {num}</a>'


def page_numbers(pdf: Path) -> dict[str, int]:
    """La página de cada capítulo, para el índice. Sin `pypdf`, el índice sale sin números."""
    try:
        from pypdf import PdfReader
    except ImportError:
        print("aviso: instala `pypdf` para que el índice lleve números de página")
        return {}
    reader = PdfReader(pdf)
    return {
        name.lstrip("/"): reader.get_destination_page_number(dest) + 1
        for name, dest in reader.named_destinations.items()
    }


def build_html(pages: dict[str, int]) -> str:
    version, commit = git_info()
    date_es = spanish_date()

    toc_entries: list[str] = []
    body_sections: list[str] = []

    for part_code, part_title, chapters in BOOK_PARTS:
        toc_entries.append(f'<div class="toc-part">{html.escape(part_code)} · {html.escape(part_title)}</div>')
        body_sections.append(
            f'<div class="part-banner"><div class="part-label">{html.escape(part_code)}</div>'
            f'<div class="part-name">{html.escape(part_title)}</div></div>'
        )
        for idx, (chap_num, fname, chap_title) in enumerate(chapters):
            chap_id = FILE_TO_CHAP_ID[fname]
            md_path = MANUAL_DIR / fname
            md_text = md_path.read_text("utf-8")
            chap_html, h2_list = markdown_to_html(md_text, chap_id, chap_num, chap_title, fname)

            label = f"Apéndice {chap_num}" if part_code == "Apéndices" else f"Capítulo {chap_num}"
            cls = "chapter first-in-part" if idx == 0 else "chapter"
            body_sections.append(
                f'<section class="{cls}" id="{chap_id}">'
                f'<div class="chap-header">'
                f'<div class="chap-num">{html.escape(label)}</div>'
                f'<h1 class="chap-title">{html.escape(chap_title)}</h1>'
                f'</div>'
                f'{chap_html}'
                f'</section>'
            )

            toc_entries.append(
                f'<div class="toc-chap"><a href="#{chap_id}">{html.escape(chap_num)}. {html.escape(chap_title)}</a>'
                f'<span class="toc-page-num">{pages.get(chap_id, "")}</span></div>'
            )
            if h2_list:
                links = " ".join(
                    f'<a href="#{sid}">{render_inline(stitle, fname)}</a>' for sid, stitle in h2_list
                )
                toc_entries.append(f'<div class="toc-secs">{links}</div>')

    cover = f"""
<section class="cover">
  <div class="cover-logo"><img src="{data_uri(COVER_LOGO)}" alt="RT+"/>{footer_preload()}</div>
  <div>
    <div class="cover-kicker">Manual oficial de programación</div>
    <h1>¿Cómo programar en RT+?</h1>
    <p class="cover-sub">De tu primera página a una aplicación web completa. Para quien empieza de cero, para quien crea con ayuda de una IA y para quien ya programa.</p>
  </div>
  <div class="cover-code">enum Msg {{ Sumar }}

fn update(clics: int, msg: Msg) -&gt; int {{
    match msg {{
        Msg::Sumar =&gt; clics + 1,
    }}
}}</div>
  <div class="cover-meta">Desarrollado por RFJ Software<br/>RT+ {html.escape(version)} · {html.escape(date_es)} · commit <code>{html.escape(commit)}</code></div>
</section>
"""

    how_to = f"""
<section class="front-matter">
  <h1>Cómo usar este manual</h1>
  <p>Este manual es para cualquiera que quiera crear aplicaciones web con RT+, sepa programar o no. No se lee entero: busca tu caso y empieza por ahí.</p>
  <div class="table-wrap">
    <table>
      <thead><tr><th>Si tú, o si quieres</th><th>Lee</th></tr></thead>
      <tbody>
        <tr><td>Nunca has programado</td><td>{chap("21")}, y después el tutorial del {chap("02", "min")}</td></tr>
        <tr><td>Creas aplicaciones pidiéndoselas a una IA</td><td>{chap("21")} y {chap("22", "min")}</td></tr>
        <tr><td>Ya programas en otro lenguaje</td><td>{chap("12")}, que propone una ruta, y las equivalencias del {chap("13", "min")}</td></tr>
        <tr><td>Aprender el lenguaje</td><td>{chap("08")}, con los ejercicios del {chap("15", "min")}</td></tr>
        <tr><td>Hacer una aplicación paso a paso</td><td>{chap("02")} y {chap("09", "min")}</td></tr>
        <tr><td>Conectar con un servidor, formularios o tablas</td><td>{chap("07")} y {chap("20", "min")}</td></tr>
        <tr><td>Entender un error</td><td>{chap("14")} y {chap("06", "min")}</td></tr>
        <tr><td>Recordar cómo se escribía algo</td><td>{chap("19")}</td></tr>
        <tr><td>Saber qué significa una palabra</td><td>{chap("16")}</td></tr>
      </tbody>
    </table>
  </div>
  <p>Cada capítulo empieza con un recuadro, <strong>En pocas palabras</strong>, que dice de qué va y si lo necesitas.</p>
  <p>Los bloques que empiezan por <code>module</code> son programas completos: cópialos en un archivo <code>.rt</code> y funcionan. Los demás son trozos de un programa mayor. Los marcados como <strong>No compila</strong> o <strong>Con aviso</strong> enseñan un error a propósito.</p>
  <blockquote class="callout"><strong>Versión:</strong> describe <code>rtplus</code> {html.escape(version)} (commit <code>{html.escape(commit)}</code>, {html.escape(date_es)}). En la terminal, <code>rtplus guide [módulo]</code> muestra la referencia al instante.</blockquote>
</section>
"""

    toc_page = f"""
<section class="toc-page">
  <h1>Índice</h1>
  {"".join(toc_entries)}
</section>
"""

    return f"""<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="utf-8"/>
  <title>¿Cómo programar en RT+?</title>
  <style>{CSS.replace("/*LOGO*/", footer_logo())}</style>
</head>
<body>
  {cover}
  {how_to}
  {toc_page}
  {"".join(body_sections)}
</body>
</html>
"""


def find_chrome() -> str:
    for candidate in ("google-chrome", "chromium", "chromium-browser"):
        found = shutil.which(candidate)
        if found:
            return found
    raise RuntimeError("No se encontró google-chrome ni chromium en PATH")


def print_pdf(chrome: str, html_doc: str) -> bool:
    with tempfile.TemporaryDirectory() as tmp:
        html_path = Path(tmp) / "manual.html"
        html_path.write_text(html_doc, "utf-8")
        cmd = [
            chrome,
            "--headless",
            "--disable-gpu",
            "--no-sandbox",
            "--no-pdf-header-footer",
            f"--print-to-pdf={OUTPUT_PDF}",
            html_path.as_uri(),
        ]
        res = subprocess.run(cmd, capture_output=True, text=True)
        if res.returncode != 0 or not OUTPUT_PDF.exists():
            sys.stderr.write(res.stderr or "Error al generar el PDF\n")
            return False
    return True


def main() -> int:
    chrome = find_chrome()
    html_doc = build_html({})
    for target in sorted(LINKS):
        if f'id="{target}"' not in html_doc:
            print(f"aviso: enlace sin destino: {target}")
    # La primera vuelta sirve para saber en qué página cae cada capítulo.
    if not print_pdf(chrome, html_doc):
        return 1
    pages = page_numbers(OUTPUT_PDF)
    if pages and not print_pdf(chrome, build_html(pages)):
        return 1
    size_kb = OUTPUT_PDF.stat().st_size // 1024
    print(f"PDF generado: {OUTPUT_PDF} ({size_kb} KB)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
