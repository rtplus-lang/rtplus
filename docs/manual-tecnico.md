# Manual Técnico de `rt+` (RT+)

**`rt+`** es un lenguaje de programación tipado, multiparadigma con preferencia funcional e inmutable, y un compilador autocontenido en Rust (cero dependencias externas en `Cargo.toml`, `edition = "2024"`) que compila directamente a **WebAssembly 3.0 (`WasmGC`)**, **WebAssembly lineal (`wasm`)** y **Component Model (`WIT`)**, junto con un micro-puente JavaScript *tree-shaken*, servidor de desarrollo, *prerender* SSR y herramientas de productividad.

---

## 1. Principios de Diseño e Invariantes

1. **Cero dependencias externas**: todo el compilador (lexer, parser, verificador de tipos, optimizador, emisores binarios `.wasm` / `WasmGC` / `Component`, Source Map v3, `.d.mts`, `.wit`, `.mjs`, compresor gzip, servidor HTTP/SSE dev, SSR y LSP) está implementado sobre `std`.
2. **Pay-as-you-go**: los módulos que no usan memoria dinámica, listas, *Command Buffer*, clausuras, Web Workers, GPU o WIT no reciben helpers ni imports innecesarios.
3. **Preferencia funcional y seguridad por defecto**: datos inmutables, arquitectura Elm (`Model -> update -> view`), comprobaciones en tiempo de ejecución (índices, división entre cero, desbordamiento de enteros/decimales) y protección OWASP integrada.
4. **Retrocompatibilidad**: los programas v0.1 con globales `mut` y `std/dom` siguen compilando y ejecutándose.

---

## 2. Pipeline del Compilador

```text
archivo.rt (+ imports + std/*)
  └─► loader.rs        (resolución multiarchivo, namespaces, ciclos, 30+ std/*)
        └─► lexer.rs   (tokens + Span.file_id + "${...}" + preceded_by_newline)
              └─► parser.rs  (Pratt + recursivo descendente + desazucarado |>)
                    └─► sema/ (monomorfización, tuplas, match, layouts, StringPool)
                          └─► opt.rs  (plegado, simplificación, propagación, inlining, DCE)
                                ├─► codegen/wasm_gc.rs      (--target wasm-gc, por defecto)
                                ├─► codegen/wasm_binary.rs  (--target wasm + Canonical ABI)
                                ├─► codegen/wit.rs          (--wit)
                                ├─► codegen/component.rs    (--component, binario 0x0D)
                                ├─► codegen/wat.rs          (--wat, emit-wat)
                                ├─► codegen/sourcemap.rs    (Source Map v3 VLQ)
                                ├─► codegen/dts.rs          (TypeScript .d.mts)
                                └─► codegen/js_bridge.rs    (.mjs tree-shaken + .start.js)
```

---

## 3. El Lenguaje RT+

### Tipos y Estructuras
- **Escalares**: `int` (`i32`), `i64`, `float` (`f64`), `f32`, `bool`, `str` (UTF-8).
- **Compuestos**: `struct` (con actualización funcional `Pedido { ..p, pagado: true }`), `enum` (sum types con o sin datos), `Option<T>`, `Result<T, E>`, listas `[T]`, tuplas `(T1, T2)`, genéricos monomorfizados y clausuras `fn(...) -> ...`.
- **Control de flujo y expresiones**:
  - `match` exhaustivo con guardas (`if`) y alternativas (`|`).
  - Operador pipeline (`|>` con marcador `_`).
  - Interpolación de cadenas `"Hola, ${nombre}"`.
  - Bucles `for x in lista`, `for i in a..b`, `while cond` con `break` y `continue`.
- **JSON automático**: `json struct` y `json enum` generan en compilación `*_to_json` y `*_from_json` con mensajes de error con ruta exacta (`clientes[2].id: falta`) y renombrado `as "clave"`.

---

## 4. Backends WebAssembly 3.0, WIT y Component Model

### 4.1 `wasm-gc` (Por defecto, WebAssembly 3.0)
- Emite grupos `rec` (`0x4E`), subtipado (`0x50`/`0x4F`), `struct` (`0x5F`) y `array` (`0x5E`) gestionados por el recolector nativo del motor (V8).
- Emite **`return_call`** para llamadas en posición de cola (recursión funcional sin crecer la pila).
- Los textos (`str`) creados al ejecutar viven en memoria lineal. RT+ los libera entre eventos: recorre las estructuras en uso, marca sus textos y reutiliza el resto.
- Soporta `bulk-memory` (`memory.copy`/`memory.fill`) y `--simd` (operaciones vectoriales de 16 bytes en texto).

### 4.2 `wasm` (Memoria Lineal) y Recolector
- Mapa de memoria lineal: `[0..16)` reservado, `[16..1024)` *Command Buffer* DOM, `[1024..data_end)` `StringPool` deduplicado, `[end_offset..)` arena dinámica con recolector `gc_linear.rs` y tope configurable (`max_memory = 16..4095` MB).

### 4.3 WebAssembly Component Model (`--wit` y `--component`)
- Sobre `--target wasm`:
  - `--wit`: genera `<modulo>.wit` (`package`, `interface exports`, `world`) mapeando escalares, `string`, `record`, `variant`/`enum`, `option`, `result`, `list` y `tuple`.
  - `--component`: exporta `cabi_realloc` + wrappers Canonical ABI `__wit_*` y emite el binario Component Model (`\0asm\x0d\x00\x01\x00`) sin herramientas externas. Solo funciones con números, `bool` y `str`, en módulos sin importaciones; comprobado con `jco` 1.44.0.
- **Sección `producers`**: todos los `.wasm` emiten la Custom Section estándar `"producers"` (`"processed-by": "rtplus <versión>"`), desactivable con `--no-producer` o `[build] producer = false`.

---

## 5. UI Web, HTML5 Seguro, Temas CSS y Router HTTP

### 5.1 Arquitectura Elm (`std/app`) y Virtual DOM (`std/ui`)
- `app_run` y `app_run_fx` ejecutan `(M, G) -> M`, dibujan con `ui_render` / `ui_patch` (reconciliación por `ui_keyed`) y ejecutan efectos (`effect`) tras actualizar el DOM.
- Recuperación transaccional (`app_try` / `app_restore`): si falla el renderizado, la pantalla no queda a medias.
- Todas las mutaciones del DOM se empaquetan en el *Command Buffer* binario (`dom_flush`) para minimizar cruces WASM ↔ JS.

### 5.2 HTML5 al 100% Seguro (`std/kit` + `std/ui`)
- `std/ui` soporta cualquier etiqueta HTML5, SVG y MathML (`http://www.w3.org/1998/Math/MathML`), además de `ui_bool_attr`, `ui_data`, `ui_aria`, `ui_var` (variables CSS) y `ui_dialog` (`showModal()`).
- `dom_flush` sincroniza propiedades vivas (`checked`, `selected`, `muted`, `open`) y `evValue` captura `toggle`, `scroll`, `key*`, `input` y `change`.
- `std/kit` ofrece componentes accesibles en `@layer rt.kit`:
  - Regiones semánticas: `kit_header`, `kit_nav`, `kit_main`, `kit_aside`, `kit_footer`, `kit_article`.
  - Componentes: `kit_button`, `kit_submit`, `kit_title`, `kit_card`, `kit_badge`, `kit_notice`, `kit_loading`, `kit_empty`, `kit_failed`, `kit_progress`, `kit_confirm`, `kit_tabs`, `kit_details`, `kit_figure`, `kit_meter`, `kit_video`, `kit_audio`, `kit_code`, `kit_pre`, `kit_kbd`, `kit_blockquote`.
  - Acceso universal HTML5 sin importar `std/ui`: `kit_html`, `kit_html_leaf`, `kit_attr`, `kit_bool_attr`, `kit_data`, `kit_aria`.
- **Temas y CSS externo**: `light`, `dark`, `corporate`, `bootstrap`, `auto`, además de `[css] libs` en `rt.toml` (con apertura automática de orígenes en CSP) y verificación estática de clases CSS sin definir.

### 5.3 Enrutador HTTP / SPA (`std/router`)
- History API (`router_get_path`, `router_push`, `router_replace`, `router_back_history`, `router_on_popstate`, `router_navigate`) y hash.
- Parseo y construcción de URLs: `UrlParts`, `router_parse_url`, `router_query`, `router_query_all`, `router_build_url`, `url_encode`, `url_decode`.
- Tabla de rutas declarativa: `Route`, `RouteHit`, `router_resolve` (soporta `:param` y comodín `*`), `route_match`, `route_is`, `route_param`.
- Seguridad de rutas: `route_guard` y `route_back` (bloquea *Open Redirects* como `//evil.com` o `\`).

---

## 6. Arquitectura Empresarial de Micro-Frontends (`[shell]` + `[[modules]]`)

Cuando `rt.toml` define `[shell]` y `[[modules]]`:
- Cada módulo se compila como un **chunk aislado** (*shared-nothing*) en `dist/chunks/<nombre>.wasm` (+ `.mjs`, o `.component.wasm` si `component = true`).
- Se generan `dist/chunks/shell.wit`, `dist/chunks/manifest.json` y el orquestador `dist/chunks/rt-shell.mjs` (`createShell`, `startRouter`).
- `std/shell` expone `shell_get_session()`, `shell_emit_event(topic, payload)`, `shell_on_context(cb)` y `shell_on_event(topic, cb)`.
- Cada chunk ejecuta su propio ciclo Elm dentro del contenedor asignado por `mount(container)` y libera sus suscripciones e instancia al ejecutarse `unmount()`.

---

## 7. Biblioteca de Negocio, Concurrencia y WebGPU

- **Negocio y formato**: `std/api` (clientes HTTP con cancelación/timeout), `std/auth` (RBAC), `std/form` (validación local y remota), `std/table` (ordenación, paginación y ventana virtual), `std/combo`, `std/decimal` (aritmética decimal exacta), `std/date`, `std/format` (`Intl`), `std/i18n`, `std/csv`, `std/file`, `std/report`, `std/json`, `std/map`, `std/list`, `std/text`, `std/math`, `std/time`, `std/ws`, `std/canvas`, `std/ref`.
- **Paralelismo (`std/task`)**: `task_run`, `task_all`, `task_run_file` ejecutan cómputo en Web Workers con instancias aisladas.
- **GPU (`std/gpu`)**: cómputo paralelo con *compute shaders* WGSL sobre WebGPU (`gpu_available`, `gpu_compute`).

---

## 8. Seguridad OWASP por Diseño

- **Anti-XSS e Inyección (A03)**: `std/ui`/`std/kit` escriben `textContent`; `dom_set_html`/`cmd_set_html` exigen `[security] allow = ["html"]`; `SAFE_TAG` neutraliza `<script>` y `<base>`; `dom_flush` bloquea `on*`, `srcdoc`, `http-equiv`, `javascript:`, `vbscript:`, `data:text/html`, `data:image/svg+xml`, `data:application/xhtml+xml` y `data:text|application/xml`.
- **CSP y Trusted Types (A05)**: `rtplus new` activa `csp = "strict"` con `default-src 'none'`, `require-trusted-types-for 'script'`, `frame-ancestors 'none'`, `X-Frame-Options: DENY`, `X-Content-Type-Options: nosniff`, `Referrer-Policy`, `Permissions-Policy` y `Cross-Origin-Resource-Policy: same-origin`.
- **Despliegue seguro**: `rtplus build` emite `dist/_headers` automáticamente cuando `csp = "strict"`, inyecta `<meta http-equiv="Content-Security-Policy">` en `dist/index.html` como respaldo para servidores propios, avisa si una app compila sin `csp = "strict"`, genera plantillas (`nginx.conf`, `Caddyfile`, `.htaccess`, `_redirects`) con `--deploy` / `[build] deploy`, y aísla los mapas de código y tablas de errores en `logs/` (ignorado por `.gitignore`).
- **Anti-Path Traversal (A01)**: `rtplus dev`, `rtplus build` y `loader.rs` bloquean rutas fuera del proyecto, *symlinks* externos y archivos ocultos (salvo `.well-known`).

---

## 9. SSR, SEO/GEO, `dist/` Autocontenido y Tooling

- **SSR y SEO/GEO (`rtplus prerender`)**: ejecuta la app sobre un DOM virtual en Node.js e inyecta `<title>`, `<meta name="description">`, Open Graph, `<link rel="canonical">` y `<script type="application/ld+json">` (`page_title`, `page_meta`, `page_canonical`, `page_json_ld`).
- **Contenido estático (`public/` / `static/`)**: `rtplus new` crea `public/favicon.ico`, `public/robots.txt` y `public/llms.txt`. `rtplus dev` los sirve en `/` y `rtplus build` los copia a `dist/`.
- **Paquete `dist/` autocontenido**: `rtplus build` genera `dist/index.html` (quitando `dist/` de las direcciones: `/dist/x` pasa a `/x`, y `./dist/x`, a `./x`), copia `styles.css`, copia los módulos `[js]` y lo que importan a `dist/js/` y las librerías CSS locales, y precomprime `.gz` con `--gzip`.
- **CLI y editores**: `new`, `dev` (SSE live-reload + proxy HTTP/WS), `build`, `test` (DOM simulado + HTTP mock), `check`, `fmt`, `migrate`, `stats`, `prerender`, `guide`, `theme`, `error` y `lsp` (VS Code, Zed, Emacs y Tree-sitter).
