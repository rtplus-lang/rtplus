#!/usr/bin/env python3
"""Generador reproducible de docs/manual/Como-programar-en-RT+.pdf.

Convierte los capítulos Markdown de docs/manual/ a un libro HTML con tipografía
de impresión, resaltado de sintaxis, diagramas SVG y marcadores, y genera el PDF
mediante Google Chrome / Chromium en modo headless.

Uso:
    python3 docs/manual/build_pdf.py
"""

from __future__ import annotations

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

BOOK_PARTS: list[tuple[str, str, list[tuple[str, str, str]]]] = [
    (
        "Parte I",
        "Empezar",
        [
            ("1", "12-aprender-rtplus.md", "Qué es RT+ y por dónde empezar"),
            ("2", "01-instalacion-y-hola-mundo.md", "Instalación y primer hola mundo"),
        ],
    ),
    (
        "Parte II",
        "El lenguaje",
        [
            ("3", "08-el-lenguaje.md", "El lenguaje RT+"),
            ("4", "13-desde-otros-lenguajes.md", "Si vienes de JavaScript, PHP o Python"),
        ],
    ),
    (
        "Parte III",
        "Tu primera aplicación",
        [
            ("5", "03-estado-y-render.md", "Modelo, mensajes y vista"),
            ("6", "02-tutorial-lista-de-tareas.md", "Tutorial: una lista de tareas"),
            ("7", "09-tutorial-gastos.md", "Tutorial: una app de gastos"),
        ],
    ),
    (
        "Parte IV",
        "Una aplicación real",
        [
            ("8", "07-aplicaciones-de-gestion.md", "Aplicaciones de gestión"),
            ("9", "11-css-y-rtplus.md", "CSS y RT+"),
            ("10", "17-bibliotecas-de-javascript.md", "Usar bibliotecas de JavaScript"),
            ("11", "20-recetas.md", "Recetas prácticas"),
        ],
    ),
    (
        "Parte V",
        "Comandos, WebAssembly y errores",
        [
            ("12", "05-comandos.md", "Comandos y configuración"),
            ("13", "10-webassembly.md", "Qué WebAssembly usa RT+"),
            ("14", "14-errores-comunes.md", "Errores comunes al empezar"),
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
for _part_code, _part_title, _chapters in BOOK_PARTS:
    for _num, _fname, _title in _chapters:
        FILE_TO_CHAP_ID[_fname] = f"chap-{_num.lower()}"


def git_info() -> tuple[str, str]:
    version = "0.1.0"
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
    s = text.lower().strip()
    for a, b in [("á", "a"), ("é", "e"), ("í", "i"), ("ó", "o"), ("ú", "u"), ("ñ", "n"), ("ü", "u")]:
        s = s.replace(a, b)
    s = re.sub(r"[^a-z0-9]+", "-", s).strip("-")
    return s or "sec"


def highlight_code(code: str, lang: str) -> str:
    lang = lang.lower().strip()
    escaped = html.escape(code)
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
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#1e3a5f"/>
      </marker>
    </defs>
    <rect x="16" y="24" width="132" height="52" rx="8" fill="#eef4fb" stroke="#1e3a5f" stroke-width="1.5"/>
    <text x="82" y="46" text-anchor="middle" font-size="12" font-weight="700" fill="#10253f">Evento</text>
    <text x="82" y="63" text-anchor="middle" font-size="10.5" fill="#3a5372">clic, tecla, input</text>

    <rect x="192" y="24" width="150" height="52" rx="8" fill="#e6f4ea" stroke="#1b6b3a" stroke-width="1.5"/>
    <text x="267" y="46" text-anchor="middle" font-size="12" font-weight="700" fill="#0f4223">update(modelo, msg)</text>
    <text x="267" y="63" text-anchor="middle" font-size="10.5" fill="#2c5e3f">función pura → Modelo</text>

    <rect x="386" y="24" width="142" height="52" rx="8" fill="#eef4fb" stroke="#1e3a5f" stroke-width="1.5"/>
    <text x="457" y="46" text-anchor="middle" font-size="12" font-weight="700" fill="#10253f">view(modelo, send)</text>
    <text x="457" y="63" text-anchor="middle" font-size="10.5" fill="#3a5372">describe la pantalla</text>

    <rect x="572" y="24" width="132" height="52" rx="8" fill="#fef7e0" stroke="#9a6700" stroke-width="1.5"/>
    <text x="638" y="46" text-anchor="middle" font-size="12" font-weight="700" fill="#5c3d00">VNode → DOM</text>
    <text x="638" y="63" text-anchor="middle" font-size="10.5" fill="#7a5600">parche mínimo</text>

    <rect x="210" y="114" width="230" height="50" rx="8" fill="#f5eef8" stroke="#6a329f" stroke-width="1.5"/>
    <text x="325" y="136" text-anchor="middle" font-size="12" font-weight="700" fill="#411b63">effect(modelo, msg, send)</text>
    <text x="325" y="153" text-anchor="middle" font-size="10.5" fill="#5c3580">HTTP, storage, workers (app_run_fx)</text>

    <line x1="148" y1="50" x2="189" y2="50" stroke="#1e3a5f" stroke-width="1.5" marker-end="url(#arr)"/>
    <line x1="342" y1="50" x2="383" y2="50" stroke="#1e3a5f" stroke-width="1.5" marker-end="url(#arr)"/>
    <line x1="528" y1="50" x2="569" y2="50" stroke="#1e3a5f" stroke-width="1.5" marker-end="url(#arr)"/>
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
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#1e3a5f"/>
      </marker>
    </defs>
    <rect x="14" y="42" width="128" height="52" rx="8" fill="#eef4fb" stroke="#1e3a5f" stroke-width="1.5"/>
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

    <rect x="586" y="42" width="120" height="52" rx="8" fill="#eef4fb" stroke="#1e3a5f" stroke-width="1.5"/>
    <text x="646" y="64" text-anchor="middle" font-size="12" font-weight="700" fill="#10253f">Navegador</text>
    <text x="646" y="81" text-anchor="middle" font-size="10.5" fill="#3a5372">index.html</text>

    <line x1="142" y1="68" x2="179" y2="68" stroke="#1e3a5f" stroke-width="1.5" marker-end="url(#arr2)"/>
    <path d="M 358 68 L 378 68 L 378 30 L 395 30" fill="none" stroke="#1e3a5f" stroke-width="1.4" marker-end="url(#arr2)"/>
    <line x1="358" y1="68" x2="395" y2="68" stroke="#1e3a5f" stroke-width="1.4" marker-end="url(#arr2)"/>
    <path d="M 358 68 L 378 68 L 378 110 L 395 110" fill="none" stroke="#1e3a5f" stroke-width="1.4" marker-end="url(#arr2)"/>
    <path d="M 548 30 L 568 30 L 568 68 L 583 68" fill="none" stroke="#1e3a5f" stroke-width="1.4" marker-end="url(#arr2)"/>
    <line x1="548" y1="68" x2="583" y2="68" stroke="#1e3a5f" stroke-width="1.4" marker-end="url(#arr2)"/>
    <path d="M 548 110 L 568 110 L 568 68 L 583 68" fill="none" stroke="#1e3a5f" stroke-width="1.4" marker-end="url(#arr2)"/>
  </svg>
  <figcaption>Del código fuente <code>.rt</code> a los tres artefactos que ejecuta el navegador.</figcaption>
</figure>"""

    if "tareas_v1" in src:
        return """
<figure class="diagram">
  <svg viewBox="0 0 720 155" width="100%" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="Flujo de la aplicación de tareas">
    <defs>
      <marker id="arr3" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#1e3a5f"/>
      </marker>
    </defs>
    <rect x="18" y="24" width="176" height="52" rx="8" fill="#eef4fb" stroke="#1e3a5f" stroke-width="1.5"/>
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

    <line x1="194" y1="50" x2="239" y2="50" stroke="#1e3a5f" stroke-width="1.5" marker-end="url(#arr3)"/>
    <line x1="414" y1="50" x2="459" y2="50" stroke="#1e3a5f" stroke-width="1.5" marker-end="url(#arr3)"/>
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
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#1e3a5f"/>
      </marker>
    </defs>
    <rect x="16" y="14" width="180" height="38" rx="7" fill="#eef4fb" stroke="#1e3a5f" stroke-width="1.4"/>
    <text x="106" y="37" text-anchor="middle" font-size="11" font-weight="700" fill="#10253f">std/router (/, /nuevo)</text>

    <rect x="16" y="66" width="180" height="38" rx="7" fill="#eef4fb" stroke="#1e3a5f" stroke-width="1.4"/>
    <text x="106" y="89" text-anchor="middle" font-size="11" font-weight="700" fill="#10253f">std/form (reglas)</text>

    <rect x="16" y="118" width="180" height="38" rx="7" fill="#eef4fb" stroke="#1e3a5f" stroke-width="1.4"/>
    <text x="106" y="141" text-anchor="middle" font-size="11" font-weight="700" fill="#10253f">std/table (orden y filtro)</text>

    <rect x="252" y="60" width="150" height="50" rx="8" fill="#fef7e0" stroke="#9a6700" stroke-width="1.5"/>
    <text x="327" y="82" text-anchor="middle" font-size="11.5" font-weight="700" fill="#5c3d00">view(Modelo, send)</text>
    <text x="327" y="98" text-anchor="middle" font-size="10" fill="#7a5600">std/kit</text>

    <rect x="456" y="60" width="160" height="50" rx="8" fill="#e6f4ea" stroke="#1b6b3a" stroke-width="1.5"/>
    <text x="536" y="82" text-anchor="middle" font-size="11.5" font-weight="700" fill="#0f4223">update(Modelo, Msg)</text>
    <text x="536" y="98" text-anchor="middle" font-size="10" fill="#2c5e3f">nuevo estado puro</text>

    <rect x="456" y="126" width="160" height="38" rx="7" fill="#f5eef8" stroke="#6a329f" stroke-width="1.4"/>
    <text x="536" y="149" text-anchor="middle" font-size="11" font-weight="700" fill="#411b63">std/storage (gastos)</text>

    <path d="M 196 33 L 224 33 L 224 76 L 249 76" fill="none" stroke="#1e3a5f" stroke-width="1.4" marker-end="url(#arr4)"/>
    <line x1="196" y1="85" x2="249" y2="85" stroke="#1e3a5f" stroke-width="1.4" marker-end="url(#arr4)"/>
    <path d="M 196 137 L 224 137 L 224 94 L 249 94" fill="none" stroke="#1e3a5f" stroke-width="1.4" marker-end="url(#arr4)"/>
    <line x1="402" y1="85" x2="453" y2="85" stroke="#1e3a5f" stroke-width="1.5" marker-end="url(#arr4)"/>
    <line x1="536" y1="110" x2="536" y2="123" stroke="#6a329f" stroke-width="1.3" stroke-dasharray="4 3" marker-end="url(#arr4)"/>
  </svg>
  <figcaption>Módulos de gestión combinados en la aplicación de gastos.</figcaption>
</figure>"""

    return f'<pre class="code-block"><code>{html.escape(src)}</code></pre>'


def render_inline(text: str, current_file: str) -> str:
    # Proteger código en línea primero
    parts: list[str] = []
    pos = 0
    for m in re.finditer(r"`([^`]+)`", text):
        parts.append(_render_inline_plain(text[pos:m.start()], current_file))
        parts.append(f"<code>{html.escape(m.group(1))}</code>")
        pos = m.end()
    parts.append(_render_inline_plain(text[pos:], current_file))
    return "".join(parts)


def _render_inline_plain(text: str, current_file: str) -> str:
    # Enlaces [texto](url)
    out: list[str] = []
    pos = 0
    for m in re.finditer(r"\[([^\]]+)\]\(([^)]+)\)", text):
        out.append(_format_emphasis(html.escape(text[pos:m.start()])))
        label = _format_emphasis(html.escape(m.group(1)))
        href = m.group(2).strip()
        target_href = _rewrite_href(href, current_file)
        out.append(f'<a href="{html.escape(target_href)}">{label}</a>')
        pos = m.end()
    out.append(_format_emphasis(html.escape(text[pos:])))
    return "".join(out)


def _rewrite_href(href: str, current_file: str) -> str:
    if href.startswith(("http://", "https://", "#")):
        return href
    base = href.split("#", 1)[0]
    fname = Path(base).name
    if fname in FILE_TO_CHAP_ID:
        return f"#{FILE_TO_CHAP_ID[fname]}"
    return href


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
    return cells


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
                if first_line.startswith("module error_"):
                    badge = '<span class="code-badge badge-err">No compila</span>'
                elif first_line.startswith("module aviso_"):
                    badge = '<span class="code-badge badge-warn">Con aviso</span>'
                highlighted = highlight_code(code_str, lang)
                out.append(
                    f'<div class="code-wrap">{badge}'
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
                items.append(f"<li>{render_inline(m_item.group(2).strip(), filename)}</li>")
                i += 1
            out.append(f"<{tag}>{''.join(items)}</{tag}>")
            continue

        # Líneas vacías
        if not line.strip():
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
            ):
                break
            if "|" in nxt and i + 1 < n and re.match(r"^\s*\|?[\s:\-|]+\|[\s:\-|]*$", lines[i + 1]):
                break
            p_lines.append(nxt.strip())
            i += 1
        out.append(f'<p>{render_inline(" ".join(p_lines), filename)}</p>')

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
  padding: 28mm 24mm;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  background: linear-gradient(155deg, #0f172a 0%, #1e3a5f 65%, #1d4ed8 100%);
  color: #f8fafc;
  page-break-after: always;
}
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
  max-width: 440px;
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
  white-space: pre;
}
.cover-meta {
  font-size: 9.5pt;
  color: #cbd5e1;
  border-top: 1px solid rgba(255,255,255,0.2);
  padding-top: 12px;
}
.front-matter, .toc-page {
  page-break-after: always;
}
.toc-part {
  font-weight: 700;
  font-size: 10.5pt;
  color: #1e3a5f;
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
.toc-chap a { color: #0f172a; text-decoration: none; }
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
  border-left: 5px solid #1d4ed8;
  padding: 14px 18px;
  margin-bottom: 18px;
  border-radius: 4px;
}
.part-banner .part-label {
  font-size: 8.5pt;
  text-transform: uppercase;
  letter-spacing: 0.1em;
  color: #1d4ed8;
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
  border-bottom: 2px solid #1e3a5f;
  padding-bottom: 8px;
  margin-bottom: 16px;
  break-after: avoid;
}
.chap-num {
  font-size: 9pt;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: #1d4ed8;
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
h3 { font-size: 11.5pt; color: #1e3a5f; }
p { margin: 0 0 9px 0; }
a { color: #1d4ed8; text-decoration: none; }
code {
  font-family: "JetBrains Mono", "Fira Code", ui-monospace, monospace;
  font-size: 8.8pt;
  background: #f1f5f9;
  color: #0f172a;
  padding: 1px 4px;
  border-radius: 3px;
}
.code-wrap {
  position: relative;
  margin: 10px 0 12px 0;
  break-inside: avoid;
}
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
  border-left: 3.5px solid #1e3a5f;
  border-radius: 5px;
  padding: 10px 12px;
  font-family: "JetBrains Mono", "Fira Code", ui-monospace, monospace;
  font-size: 8.3pt;
  line-height: 1.44;
  overflow-x: hidden;
  white-space: pre-wrap;
  word-break: break-word;
  margin: 0;
}
.code-block code { background: transparent; padding: 0; font-size: inherit; }
.tok-comment { color: #64748b; font-style: italic; }
.tok-string { color: #0f766e; }
.tok-kw { color: #1d4ed8; font-weight: 600; }
.tok-ty { color: #7c3aed; font-weight: 600; }
.tok-num { color: #b45309; }
.table-wrap {
  margin: 10px 0 14px 0;
  break-inside: avoid;
}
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
  background: #eff6ff;
  border-left: 4px solid #2563eb;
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
ul, ol { margin: 4px 0 10px 0; padding-left: 20px; }
li { margin-bottom: 3px; }
hr { border: 0; border-top: 1px solid #e2e8f0; margin: 14px 0; }
"""


def build_html() -> str:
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
                f'<div class="toc-chap"><a href="#{chap_id}">{html.escape(chap_num)}. {html.escape(chap_title)}</a></div>'
            )
            if h2_list:
                links = " ".join(
                    f'<a href="#{sid}">{render_inline(stitle, fname)}</a>' for sid, stitle in h2_list[:10]
                )
                toc_entries.append(f'<div class="toc-secs">{links}</div>')

    cover = f"""
<section class="cover">
  <div>
    <div class="cover-kicker">Manual oficial de programación</div>
    <h1>¿Cómo programar en RT+?</h1>
    <p class="cover-sub">Del primer programa a una aplicación web empresarial completa en WebAssembly, con tipos estáticos y arquitectura funcional.</p>
  </div>
  <div class="cover-code">enum Msg {{ Sumar }}

fn update(clics: int, msg: Msg) -&gt; int {{
    match msg {{
        Msg::Sumar =&gt; clics + 1,
    }}
}}</div>
  <div class="cover-meta">RT+ {html.escape(version)} · {html.escape(date_es)} · commit <code>{html.escape(commit)}</code></div>
</section>
"""

    how_to = f"""
<section class="front-matter">
  <h1>Cómo usar este manual</h1>
  <p>Este manual está pensado para quien ya programa en otro lenguaje (JavaScript, PHP, Python u otro) y quiere crear aplicaciones web con RT+. No hace falta saber Rust ni WebAssembly.</p>
  <p>Todos los bloques que empiezan por <code>module</code> son programas completos verificados automáticamente con <code>rtplus test</code>. Los marcados como <strong>No compila</strong> o <strong>Con aviso</strong> muestran errores a propósito.</p>
  <div class="table-wrap">
    <table>
      <thead><tr><th>Si quieres</th><th>Lee</th></tr></thead>
      <tbody>
        <tr><td>Ver algo en el navegador hoy</td><td>Capítulos 1 y 2</td></tr>
        <tr><td>Aprender el lenguaje</td><td>Capítulos 3 y 4, con los ejercicios 1 a 6</td></tr>
        <tr><td>Hacer tu primera aplicación</td><td>Capítulos 5, 6 y 7</td></tr>
        <tr><td>Conectar API, formularios, tablas y piezas</td><td>Capítulos 8 a 11</td></tr>
        <tr><td>Publicar, depurar o resolver errores</td><td>Capítulos 12 a 14</td></tr>
        <tr><td>Consultar sintaxis o módulos <code>std/*</code></td><td>Apéndices A, C y D</td></tr>
      </tbody>
    </table>
  </div>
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
  <style>{CSS}</style>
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


def main() -> int:
    chrome = find_chrome()
    html_doc = build_html()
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
            return 1
    size_kb = OUTPUT_PDF.stat().st_size // 1024
    print(f"PDF generado: {OUTPUT_PDF} ({size_kb} KB)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
