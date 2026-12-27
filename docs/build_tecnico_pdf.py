#!/usr/bin/env python3
"""Generador reproducible de docs/Manual-Tecnico-RT+.pdf."""

from __future__ import annotations

import html
import subprocess
import sys
import tempfile
from pathlib import Path

DOCS_DIR = Path(__file__).resolve().parent
MANUAL_DIR = DOCS_DIR / "manual"
INPUT_MD = DOCS_DIR / "manual-tecnico.md"
OUTPUT_PDF = DOCS_DIR / "Manual-Tecnico-RT+.pdf"

sys.path.insert(0, str(MANUAL_DIR))
import build_pdf as bp  # noqa: E402


def build_technical_html() -> str:
    md_text = INPUT_MD.read_text("utf-8")
    body_html, h2_list = bp.markdown_to_html(
        md_text,
        "manual-tecnico",
        "REF",
        "Manual Técnico de RT+",
        "manual-tecnico.md",
    )
    _, commit = bp.git_info()
    date_str = bp.spanish_date()
    logo_uri = bp.data_uri(bp.COVER_LOGO)
    toc_items = "".join(
        f'<li><a href="#{html.escape(hid)}">{html.escape(htitle)}</a></li>'
        for hid, htitle in h2_list
    )
    cover = f"""
    <section class="cover">
      <div class="cover-logo"><img src="{logo_uri}" alt="RT+" />{bp.footer_preload()}</div>
      <div>
        <div class="cover-kicker">Arquitectura del compilador</div>
        <h1>Manual Técnico de RT+</h1>
        <p class="cover-sub">
          Lenguaje, pipeline del compilador en Rust sin dependencias, WebAssembly 3.0 (WasmGC),
          Component Model (WIT), Micro-Frontends, HTML5 seguro, Web Workers, WebGPU, OWASP y SSR.
        </p>
      </div>
      <div class="cover-meta">
        Desarrollado por RFJ Software<br />
        <span>{html.escape(date_str)}</span> ·
        <span>commit <code>{html.escape(commit)}</code></span>
      </div>
    </section>
    """
    toc = f"""
    <section class="toc">
      <h2>Índice técnico</h2>
      <ol class="toc-list">{toc_items}</ol>
    </section>
    """
    return f"""<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="utf-8" />
  <title>Manual Técnico de RT+</title>
  <style>{bp.CSS.replace("/*LOGO*/", bp.footer_logo()).replace("¿Cómo programar en RT+?", "Manual Técnico de RT+")}
  .toc-list {{ list-style: none; padding-left: 0; }}</style>
</head>
<body>
  {cover}
  {toc}
  {body_html}
</body>
</html>
"""


def main() -> int:
    chrome = bp.find_chrome()
    html_doc = build_technical_html()
    with tempfile.TemporaryDirectory() as tmp:
        html_path = Path(tmp) / "manual-tecnico.html"
        html_path.write_text(html_doc, "utf-8")
        res = subprocess.run(
            [
                chrome,
                "--headless",
                "--disable-gpu",
                "--no-sandbox",
                "--no-pdf-header-footer",
                f"--print-to-pdf={OUTPUT_PDF}",
                html_path.as_uri(),
            ],
            capture_output=True,
            text=True,
        )
        if res.returncode != 0 or not OUTPUT_PDF.exists():
            sys.stderr.write(res.stderr or "Error al generar el PDF técnico\n")
            return 1
    size_kb = OUTPUT_PDF.stat().st_size // 1024
    print(f"PDF técnico generado: {OUTPUT_PDF} ({size_kb} KB)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
