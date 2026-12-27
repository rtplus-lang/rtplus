# AGENTS.md — Guía Técnica del Compilador `rt+`

Este documento describe la arquitectura, invariantes, contratos internos y reglas de verificación de **`rt+` (Rufus y Tito Mejorado)** para agentes de código y mantenedores.

---

## 1. Invariantes del Proyecto

1. **Cero dependencias externas en Rust**: `[dependencies]` en `Cargo.toml` debe permanecer vacío (`edition = "2024"`). Todo (lexer, parser, sema, opt, LEB128, emisor `.wasm`, WasmGC, WAT, Source Map v3, `.d.mts`, micro-puente `.mjs`, servidor HTTP dev, `prerender` SSR, `rt.toml`/`rtplus test` y LSP JSON-RPC) está implementado sobre `std`.
2. **Compilación limpia**: `cargo build --all-targets` debe terminar con **0 errores y 0 advertencias**.
3. **Validación real en V8 / Node.js**: cualquier cambio en `src/codegen/` o `src/sema/` debe pasar `WebAssembly.validate` y ejecutarse en Node.js mediante `tests/e2e_wasm.rs`.
4. **Principio *pay-as-you-go***: los módulos que no usan memoria dinámica, listas, Command Buffer o clausuras no deben recibir helpers internos `__rt_*` ni imports innecesarios en `.wasm` o `.mjs`.
5. **Compatibilidad hacia atrás con v0.1**: `examples/math/math.rt` y `tests/fixtures/v0/counter.rt` deben seguir compilando y validando sin regresiones.
6. **Multiparadigma, con preferencia funcional**: la biblioteca, los ejemplos y el manual enseñan primero la forma funcional (datos que no cambian, `list_*`, `match`) y la declarativa (`std/app`, `std/ui`). `let mut`, `while` y `push` solo aparecen sobre datos creados en la misma función. Una función nueva de `std` devuelve el valor nuevo en lugar de cambiar el que recibe. Los programas con globales `mut` o `std/dom` siguen compilando, pero no se ponen de ejemplo salvo para explicar esos módulos.

---

## 2. Pipeline y Mapa de Archivos

```text
archivo.rt (y sus imports)
  └─► loader.rs        (resolución multi-archivo + namespaces/pub + 33 std/*)
        └─► lexer.rs   (tokens + Span.file_id + "${...}" + preceded_by_newline)
              └─► parser.rs  (recursivo descendente + Pratt + desazucarado |>)
                    └─► sema/    (genéricos monomorfizados, tuplas, match anidado/GcPathStep, test)
                          └─► opt.rs  (plegado extendido + inlining + DCE BFS + reindexación)
                                ├─► codegen/wasm_binary.rs  (--target wasm + runtime_wasm.rs + "name")
                                ├─► codegen/wasm_gc.rs      (--target wasm-gc, por defecto: rec/sub/0x5F/0x5E)
                                │     └─► codegen/wat.rs    (texto .wat, a partir del binario)
                                ├─► codegen/sourcemap.rs    (Source Map v3 multi-archivo VLQ)
                                ├─► codegen/dts.rs          (definiciones TypeScript .d.mts)
                                └─► codegen/js_bridge.rs    (.mjs tree-shaken)
```

### Inventario Completo

| Ruta | Responsabilidad |
|---|---|
| `Cargo.toml` | Manifiesto `rtplus` v0.1.0, `edition = "2024"`, cero dependencias |
| `README.md`, `README.es.md` | Presentación del proyecto, en inglés y en español. Dicen lo mismo: si cambia uno, cambia el otro |
| `docs/spec.md` | Especificación formal del lenguaje, tipos, ABI y puente `"rt"` |
| `docs/ia/nucleo.md` | Guía corta que muestra `rtplus guide`. Va dentro del compilador; `cargo test` compila sus ejemplos. Que no pase de 7 000 caracteres |
| `docs/manual/` | Manual de usuario, en 22 capítulos: el 21 y el 22 son para quien nunca ha programado o trabaja con una IA, del 12 al 16 y el 8, para quien no conoce RT+, y el 18 reúne lo que una app normal no necesita. `cargo test` compila sus programas completos y ejecuta sus pruebas. Si cambia algo que ve quien usa RT+, se actualiza en la misma rama |
| `docs/logo/`, `src/assets/favicon.ico` | Logotipo de RT+: versión clara y oscura (README y portada de los PDF), icono, y favicon que `rtplus new` pone en `public/` |
| `CONTRIBUTING.md` | Guía para colaborar: entorno, pruebas, reglas y pull requests |
| `.github/workflows/pruebas.yml` | Integración continua: compila sin advertencias y pasa `cargo test` y `rtplus test examples/` en `master` y en cada pull request |
| `src/span.rs` | `Span { start, end, line, col, file_id }`, `SourceFile` y `display_names`, los nombres de archivo que se pueden publicar |
| `src/diagnostic.rs` | `Severity`, `Diagnostic`, `Diagnostics` con renderizado GNU multi-archivo (`render_all_files`). Descarta los mensajes que contienen un tipo desconocido (ver trampa 40) |
| `src/lexer.rs` | Tokenizador manual (`//`, `/* /* */ */`, escapes `\u{...}`, `\${`, interpolación `${...}`, sufijos, `preceded_by_newline`) |
| `src/ast.rs` | Nodos AST (`Program`, `TopLevel`, `TypeName`, `Block`, `Stmt`, `Expr`, `Pattern`) |
| `src/parser.rs` | Parser Pratt, desazucarado de `\|>` con `_`, `allow_struct_lit` para `if`/`while`/`match` |
| `src/json_derive.rs` | Conversiones de `json struct` y `json enum`: escribe código RT+ y lo devuelve como tokens con el `Span` del campo |
| `src/std/kit.css` | Estilos de `std/kit`, en `@layer rt.kit`. `loader.rs` los pone en lugar de `KIT_CSS`, con el tema de `[css] theme` detrás |
| `src/themes.rs`, `src/std/themes/*.css` | Temas del kit y `rtplus theme`. Van en `@layer rt.theme`, que gana a `rt.kit`; los colores, dentro de `@media screen`. `light.css` repite las variables de `kit.css`: si cambias unas, cambia las otras |
| `src/css.rs` | Clases de los `.css` del proyecto, para avisar de las que no tienen estilo. Ante la duda da la clase por buena |
| `src/loader.rs` | Carga multi-archivo en dos pasos (leer cada archivo una vez; después nombrar y unir) con detección de ciclos, mangling higiénico por `file_id`, alias por archivo, y módulos virtuales `std/dom`, `std/http`, `std/storage`, `std/canvas`, `std/router`, `std/map`, `std/ui`, `std/app`, `std/json`, `std/list`, `std/text`, `std/math`, `std/time`, `std/ws`, `std/test`, `std/api`, `std/auth`, `std/form`, `std/table`, `std/format`, `std/date`, `std/decimal`, `std/i18n`, `std/kit`, `std/csv`, `std/file`, `std/report`, `std/ref`, `std/task`, `std/combo`, `std/part`, `std/gpu`, `std/shell`. La lista completa es `STD_MODULES` |
| `src/std/*.rt` | Fuente de los módulos virtuales más nuevos, incluida con `include_str!`. Los demás siguen dentro de `loader.rs` |
| `src/test_dom.js` | Página simulada de `rtplus test`: elementos, eventos, foco, ratón, teclado, diálogos y selectores sencillos. `mouse` mueve el foco antes del clic, como los navegadores |
| `src/sema/` (`mod.rs`, `checker.rs`, `types.rs`, `match_lower.rs`) | Verificador de tipos, genéricos monomorfizados, tuplas, `GcPathStep`, `check_with_tests`, layouts `StructLayout`/`EnumLayout`, clausuras lifted, `StringPool` |
| `src/opt.rs` | Plegado de constantes (`i32`/`i64`/`f64`/`if`/`and`/`or`) + *inlining* de funciones pequeñas + DCE BFS desde `exports` |
| `src/codegen/mod.rs` | Agregador de submódulos de generación de código |
| `src/codegen/leb128.rs` | Codificadores `u32`, `i32`, `i64` LEB128, `f32`/`f64` IEEE 754 LE y `write_name` |
| `src/codegen/asm.rs` | Ensamblador mínimo (`Asm`) para escribir código auxiliar |
| `src/codegen/text_ops.rs` | `Features` y las funciones que dependen de ellas: copiar, comparar y buscar bytes con `memory.copy`, SIMD o bucles |
| `src/codegen/runtime_wasm.rs` | `RuntimeNeeds::analyze` y cuerpos WASM de `__rt_alloc`, `__rt_memcpy`, `__rt_str_*`, `__rt_int_to_str`, `__rt_char_to_str`, `__rt_list_push_{4,8}`, `__rt_cmd_flush`, `__rt_invoke_*`, `__rt_alloc_str` |
| `src/codegen/tail.rs` | Análisis de posición de cola compartido por `wasm_binary` y `wasm_gc` |
| `src/codegen/gc_linear.rs` | Recolector de la memoria lineal: reserva, marcado y barrido, escritos con `Asm`. En `wasm-gc` solo guarda textos (`texts_only`) |
| `src/codegen/gc_trace.rs` | Recorre las estructuras de `wasm-gc` para marcar los textos que hay dentro |
| `src/codegen/wasm_binary.rs` | Emisor binario WebAssembly 1.0 MVP + `memory.copy`/`memory.fill` + llamadas de cola (`return_call`) + máximo de memoria + Table/Element `funcref` + Custom `"name"` + `"sourceMappingURL"` |
| `src/codegen/wasm_gc.rs` | Backend por defecto (`--target wasm-gc`, WebAssembly 3.0; ver 3.3) con grupos `rec` (`0x4E`), subtipado (`0x50`/`0x4F`), `struct` (`0x5F`), `array` (`0x5E`), listas dinámicas, `match` y clausuras GC |
| `src/codegen/wat.rs` | Desensamblador del `.wasm` emitido a texto `.wat`, para ambos targets |
| `src/codegen/sourcemap.rs` | Generador Source Map v3 con Base64 VLQ |
| `src/codegen/minify.rs` | Quita comentarios y espacios del `.mjs` publicado |
| `src/codegen/shrink.rs` | Reduce el código ya generado en `--release`: código que no se ejecuta, locales compartidas y funciones idénticas |
| `src/codegen/stops.rs` | Motivos por los que se detiene un programa, números de las comprobaciones en `--release`, archivo `.errores.txt` y `rtplus error` |
| `src/codegen/wit.rs` | Contrato `.wit` (`--wit`): tipos y funciones exportadas, con los nombres en `kebab-case`. Solo con `--target wasm` |
| `src/codegen/component.rs` | Envoltorio Component Model (`--component`, `.component.wasm`). Escalares y `str`, sin importaciones. Los bytes de cada tipo tienen prueba unitaria; si cambias el formato, compruébalo además con `jco transpile` |
| `src/codegen/gzip.rs` | Compresor gzip propio para `--gzip` |
| `src/codegen/dts.rs` | Generador TypeScript `.d.mts` (`--dts`) para integración en Astro/React/Angular/Vite |
| `src/codegen/js_bridge.rs` | Generador ES Module `.mjs` con tree-shaking estricto por imports, DOM handles, `dom_flush`, `http_get`, `__rt_trap`, tabla de llamadas (`call_table`), filas visibles, tareas en Workers y modo `--release`. También `<modulo>.start.js` (`start_function`, `start_script`), que carga la página y llama a `init` o `main` |
| `src/fmt.rs` | Formateador idempotente sobre los tokens originales: solo cambia espacios y verifica que los tokens no cambien |
| `src/dev_server.rs` | Servidor HTTP local con `std::net::TcpListener` y recarga SSE (`/__rt_reload`) al cambiar `.rt`/`.html`/`.css`, fallback a `index.html` en rutas de cliente y proxy HTTP/WebSocket (`[dev] proxy`) |
| `src/hints.rs`, `src/guide.rs` | Sugerencias de los errores y `rtplus guide` |
| `src/lint.rs`, `src/migrate.rs` | Avisos sobre estado que cambia desde fuera, valores que se pierden y código que no se ejecuta, y `rtplus migrate`, que aplica los que llevan `Diagnostic.fix` |
| `src/paths.rs` | Rutas y direcciones `file://` iguales en Linux, macOS y Windows (`canonical`, `to_url`, `from_url`) |
| `src/lsp.rs` | Servidor LSP JSON-RPC 2.0 sobre `stdin`/`stdout` (`publishDiagnostics`, `hover`, `definition`, `completion`, `formatting`) |
| `src/i18n.rs` | Idioma de la CLI: `--lang`, `RTPLUS_LANG` y `[package] lang`. Todo mensaje nuevo lleva los dos textos: `tr("es", "en")`, o `trf!("es {}", "en {}", x)` si tiene datos |
| `src/codegen/bridge_en.rs` | Textos en inglés del puente `.mjs`. Si añades o cambias uno en `js_bridge.rs`, cambia aquí su pareja: una prueba lo comprueba |
| `src/shell.rs` | Aplicaciones divididas en módulos (`[shell]` y `[[modules]]`): compila cada módulo en `chunks/` y escribe `manifest.json`, `shell.wit` y `rt-shell.mjs` |
| `src/prerender.rs` | Pre-renderizado SSR (`rtplus prerender`) sobre DOM virtual serializable en Node.js |
| `src/manifest.rs` | Lectura de `rt.toml` línea a línea y errores de secciones y claves desconocidas |
| `src/project.rs` | Manifiesto `rt.toml`, `rtplus new` (plantillas `app`/`lib`) y runner nativo `rtplus test` sobre Node.js/V8 |
| `src/security.rs` | Sección `[security]` de `rt.toml`: permisos (`check_permissions`) y cabeceras de `rtplus dev` |
| `src/lib.rs` | API pública (`CompileOptions`, `CompileOutput`, `compile_source*`, `compile_file_with_options`, `format_source`) |
| `src/main.rs` | CLI: `lex`, `parse`, `check`, `emit-wat`, `build`, `stats`, `fmt`, `dev`, `new`, `test`, `migrate`, `guide`, `theme`, `error`, `prerender`, `lsp` |
| `examples/math/math.rt` | Módulo puro WASM (`fib`, `factorial`, `gcd`, `newton_sqrt`, `\|>`, `i64`, `str_len`) |
| `examples/counter/` | Contador con `std/app` (`counter.rt`, `index.html`, `dist/`) |
| `examples/tasks/` | Tareas con `std/app` en dos archivos: `state.rt` (modelo y `update`) y `tasks.rt` (vista) |
| `examples/notes/` | App con `std/app` (`update`/`view` puras, `app_run_fx` para `localStorage`, bloques `test`) |
| `examples/envios/` | Herramienta de gestión con `std/api`, `std/auth`, `std/form`, `std/combo`, `std/table`, `std/kit`, política de seguridad estricta (`csp = "strict"`), facturas, usuarios, dos idiomas, servidor de demostración y pruebas de pantalla |
| `examples/gastos/` | App pequeña del [segundo tutorial](docs/manual/09-tutorial-gastos.md): dos páginas, formulario, tabla y `localStorage`. El capítulo copia su código: si cambias uno, cambia el otro |
| `examples/gpu/` | Cálculos en la tarjeta gráfica con `std/gpu` |
| `examples/grafico/` | Gráfico dibujado por una biblioteca de JavaScript (`js/barras.js`) con la sección `[js]` de `rt.toml` |
| `examples/temas/` | Todos los componentes del kit en una página, para ver cada tema (`[css] theme`) |
| `examples/studio/` | Notas y gráfica con `std/app` (`std/json`, `std/canvas`, `std/router`, `std/http`) |
| `examples/shop/` | Tienda con `std/app` (`app_run_fx`, `ui_form`, `ui_input`, `ui_keyed`, `attrs`, `http_post_json`, `Json::Float`, History API) |
| `tests/fixtures/v0/` | Los cuatro primeros ejemplos como eran, con globales `mut` y `std/dom`: comprueban que los programas antiguos siguen funcionando |
| `bench/ia/` | Banco de 20 encargos y 25 errores típicos para medir cuánto le cuesta a una IA escribir RT+ (`node bench/ia/medir.mjs`) |
| `editors/vscode/` | Extensión para `.rt`: colores (`rtplus.tmLanguage.json`) y cliente de `rtplus lsp` (`extension.js`, con `vscode-languageclient`). Pruebas en `test/`, dentro de un VS Code aparte: `xvfb-run -a npm test` |
| `editors/zed/` | Extensión para Zed: consultas Tree-sitter (`languages/rtplus/`) y programa que arranca `rtplus lsp` (`src/lib.rs`, paquete de Cargo aparte). Usa la gramática del commit `rev` de `extension.toml` |
| `editors/tree-sitter-rtplus/` | Gramática Tree-sitter. Al cambiar `src/lexer.rs` o `src/parser.rs`, cámbiala también: `npm run generate` y `npm test`, y después `rev` |
| `editors/emacs/rt-mode.el` | Modo mayor Emacs `rt-mode` con `font-lock` y configuración `eglot` para `rtplus lsp` |
| `tests/e2e_wasm.rs` | Suite E2E (176 pruebas) ejecutada en Node.js / V8 |
| `tests/fixtures/*.rt` | Pruebas de la biblioteca escritas en RT+, que ejecuta la suite E2E: `empresa` (API, tablas, formularios), `gestion` (el resto), `fallos` (recuperación de `std/app`), `ref`, `breve` (rangos y funciones anónimas sin tipos), `fechas` (`std/date`) y `piezas` (`std/part`) |

---

## 3. Contratos Internos Críticos

### 3.1 Mapa de Memoria Lineal (Backend `wasm`)

```text
[0 .. 16)              : Zona reservada
[16 .. 1024)           : Command Buffer DOM (capacidad 1008 bytes; auto-flush al llenarse)
[1024 .. data_end)     : StringPool estático deduplicado ([u32 len LE][bytes UTF-8][pad a 4B])
[end_offset .. heap)   : Arena dinámica (__rt_heap_ptr, alineado a 8B, crece con memory.grow)
```

- **Tope**: el módulo declara un máximo de 512 MB, o `[build] max_memory` (16 a 4095). Con recolector, el montón usa hasta 3/4 y el resto queda para limpiar.

- **Con recolector** (`RuntimeNeeds.gc`), cada bloque lleva delante `[u32 tamaño][u32 estado]`; el puntero que ve el programa apunta detrás. El mapa de bits y la pila de marcado se crean por encima del final del montón solo mientras dura la limpieza.
- `__rt_gc_due`, `__rt_gc_begin`, `__rt_gc_mark(ptr)` y `__rt_gc_end` se exportan para el puente. Solo pueden llamarse sin funciones WASM a medias: no se mira la pila. Sin callbacks (`gc_calls`) no hay microtarea en la que confiar: `loadRtModule` cuenta la profundidad de las llamadas y limpia al acabar la de fuera. Todo lo que el puente llame del programa debe pasar por `getInstance()`, que también las cuenta.

- **Command Buffer (`dom_flush(ptr, len)`)**:
  - `1` (`9 B`): `SET_TEXT(handle: i32, str_ptr: i32)`
  - `2` (`9 B`): `SET_INT(handle: i32, val: i32)`
  - `3` (`9 B`): `SET_HTML(handle: i32, str_ptr: i32)`
  - `4` (`9 B`): `ADD_CLASS(handle: i32, cls_ptr: i32)`
  - `5` (`9 B`): `REMOVE_CLASS(handle: i32, cls_ptr: i32)`
  - `6` (`13 B`): `SET_ATTR(handle: i32, key_ptr: i32, val_ptr: i32)`
  - `7` (`5 B`): `CLEAR(handle: i32)`
  - `8` (`17 B`): `CREATE_APPEND_TEXT(parent: i32, tag_ptr: i32, text_ptr: i32, cls_ptr: i32)`
  - `9` (`9 B`): `REMOVE_ATTR(handle: i32, key_ptr: i32)`
  - `10` (`9 B`): `SET_PROP_VALUE(handle: i32, val_ptr: i32)`
  - `11` (`13 B`): `SET_STYLE(handle: i32, prop_ptr: i32, val_ptr: i32)`

### 3.2 Layouts de Datos en Memoria
- **`str`**: puntero `i32` a `[u32 len][UTF-8 bytes]`.
- **`struct`**: campos alineados a 4 u 8 bytes según tamaño; tamaño total alineado a 8 bytes.
- **`enum` / `Option<T>` / `Result<T, E>`**: `[u32 tag (offset 0)][pad (4..8)][payloads desde offset 8]`.
  - `Option<T>`: `0 = None`, `1 = Some`, 16 bytes.
  - `Result<T, E>`: `0 = Ok`, `1 = Err`, 16 bytes.
- **Listas `[T]`**: cabecera de 12 bytes `[u32 len][u32 cap][u32 data_ptr]`; `push` duplica capacidad (`max(4, cap * 2)`).
- **Clausuras `fn(...) -> ...`**: `[u32 table_idx][capturas...]`. Toda función en `fn_table` recibe `env_ptr: i32` como parámetro `0` (tanto lambdas lifted `__rt_lambda_*` como wrappers de funciones nombradas `__rt_wrap_*`).

### 3.3 Modelo Híbrido WasmGC (`--target wasm-gc`, por defecto)

`wasm-gc` es el target por defecto para aplicaciones WebAssembly 3.0; `wasm` (memoria lineal) sigue activo para compatibilidad ampliada, `shrink`, WIT y Component Model (`--wit` / `--component`). Ambos targets deben pasar las pruebas de paridad.

Diferencias que siguen abiertas:

- **Índice fuera de la lista**: el error no dice el índice ni el tamaño.
- **Component Model** (`--wit`, `--component`): solo `wasm`.
- **`shrink.rs`**: solo `wasm`.

- **Heap GC nativo (grupo `rec` `0x4E` + subtipado `0x50`/`0x4F`)**: todos los `struct` (incluyendo recursivos), tuplas, `enum`, `Option<T>`, `Result<T, E>`, listas dinámicas `[T]` (`$list_T = (struct (mut i32) (mut (ref null $arr_T)))`) y entornos de clausura (`$EnvBase` + subtipos finales) viven en el heap GC de V8.
- **Textos**: los `str` creados al ejecutar están en memoria lineal, y el navegador no los ve. `gc_trace.rs` genera una función por tipo que llega a un texto (`GcTypeRegistry::holds`), los marca con `__rt_gc_mark` y `gc_linear.rs` barre. Los tipos que pueden repetirse o contenerse llevan al final un campo `i32` con el número de la última limpieza (`mark_field`).
- **Memoria lineal compartida**: `StringPool`, cadenas dinámicas `str` y el Command Buffer DOM (`16..1024`) permanecen en memoria lineal para mantener compatibilidad 100% con `js_bridge.rs` y `dom_flush`.

---

## 4. Trampas a Evitar al Modificar el Compilador

1. **Nunca compartir locales scratch en `wasm_binary.rs`**: usa siempre `self.alloc_scratch(Type::I32)` fresco en cada `ListNew`, `StructNew`, `TagNew`, `ClosureNew`, `ListGet`, `ListSetAt`, `CallIndirect` y `emit_cmd_write_header`. Reutilizar un mismo local provoca corrupción cuando se anidan expresiones (ej. `[Task { ... }, Task { ... }]`).
2. **Pila WASM balanceada**: toda `TypedStmt::Expr(e)` con `e.ty != Void && e.ty != Never` (y el `tail` de un `while`) debe emitir `drop` (`0x1A`).
3. **`break` y `continue` anidados**: nunca hardcodear `br 1`/`br 0`; calcular siempre la profundidad desde `control_stack` hasta el `ControlFrame::WhileBreak` (`break_depth`) o `ControlFrame::WhileLoop` (`continue_depth`) más cercano.
4. **Reglas de nueva línea y lookahead en `parser.rs`**:
   - `(` y `-` binarios no continúan una expresión tras salto de línea (`preceded_by_newline == true`); `|>` sí continúa pipelines multilínea.
   - Pasar `allow_struct_lit = false` al parsear condiciones de `if`/`while` y scrutinee de `match` para evitar ambigüedad con `{ ... }`.
5. **Reindexación de funciones en `opt.rs` y `wasm_binary.rs`**:
   - El orden de índices en WASM es `[imports usuario] + [extra_imports (__rt_trap, dom_flush)] + [funciones usuario] + [helpers runtime __rt_*]`.
   - Cualquier cambio en `extra_imports` debe reflejarse mediante `remap_func_idx` en `Call`, `Export` y `Element`.
6. **Backend `wasm_gc.rs`**:
   - Todos los tipos GC (`struct`, `enum`, `Option`, `Result`, listas y clausuras) deben emitirse dentro del grupo `rec` (`0x4E`) antes de las firmas de función (`0x60`), usando `0x50` (base no final) y `0x4F` (subtipo final).
   - `Option::None` (que `sema.rs` baja como `I32Const(none_ptr)` con `ty: Type::Option(_)`) debe emitirse como `i32.const 0; struct.new $none_tidx`; la navegación en `match` usa `GcPathStep` con `ref.cast` (`0xFB 0x17`) + `struct.get`.
7. **Inlining en `opt.rs`**:
   - Solo se hace *inlining* de funciones privadas (no exportadas, no en `fn_table`, no `is_closure_fn`, no recursivas, sin `Return` temprano y `<= 12` nodos).
   - `shift_expr_locals` debe desplazar todos los índices locales (`LocalGet`, `LocalSet`, `Match.scrutinee_local` y `MatchArm.bindings[k].0`) al bloque del *caller*.
8. **Expresiones `never`**: un `if`, `match` o bloque de tipo `Never` no deja valor en la pila; `emit_expr` añade `unreachable` detrás en ambos backends. Las locales `Never` ocupan índice (se emiten como `i32`).
9. **Igualdad de tipos compuestos**: no comparar punteros ni referencias. `sema.rs` baja `==` a `__rt_eq_*` (`eq_func`), IR tipado normal compartido por los dos backends. La excepción son las cajas de `std/ref` (`is_ref`), que se comparan por identidad: por contenido, un ciclo no terminaría. Se reconocen por su campo `__rt_ref`, no por el nombre del tipo.
10. **DCE y `fn_table`**: al eliminar funciones hay que podar la tabla y reindexar `ClosureNew.table_idx`.
11. **Alias de `import`**: `Program.module_aliases` va por `file_id`. Al resolver `alias.nombre` se usa el `file_id` del `Span` de la referencia, así que un nodo AST sintético con `alias.` necesita un span de su archivo.
12. **Nombres repetidos entre archivos**: `loader.rs` (`final_names`, `module_renames`) decide qué símbolo conserva su nombre y renombra el resto a `m<file_id>__nombre`. Los `import rt.x` idénticos cuentan como uno solo. Un nombre ambiguo se sustituye por un texto que no es identificador, para que `sema.rs` lo muestre en el error.
13. **Orden en `std/ui`**: `cmd_*` se aplaza hasta el flush y `dom_*` es inmediato. Lo que deba ocurrir antes de insertar hijos necesita `cmd_flush()`, y el `value` de un `select` va después de sus opciones.
14. **Genéricos recursivos**: `enter_generic` limita a 16 las instancias anidadas del mismo genérico; cada nivel gasta mucha pila en depuración.

15. **Instrucciones nuevas en los backends**: `wat.rs` lee el binario, así que cada opcode nuevo necesita su línea en `instruction`; si falta, el texto queda cortado con «sin traducir».
16. **Funciones auxiliares en RT+**: `Checker::builtin(src)` añade al módulo una función escrita en RT+ (`STR_CMP`, `I64_TO_STR`, `STR_TO_FLOAT`) la primera vez que se usa. Sus spans van con `BUILTIN_FILE` y línea 0, y dentro los intrínsecos ganan a las funciones del usuario con el mismo nombre. Prefiérelo a escribir bytes a mano.
17. **`match` con `|` y condiciones**: `lower_match` los convierte en IR ya existente; los backends y `opt.rs` no saben de ellos.
18. **Nombres de funciones integradas**: `loader.rs` marca con `INTRINSIC_PREFIX` las llamadas de los módulos que no ven una función del programa con ese nombre; `sema.rs` quita la marca y usa la integrada.
19. **Recursión del compilador**: parser, sema, optimizador y backends recorren el árbol con recursión. `with_deep_stack` ejecuta la compilación en un hilo de 1 GiB y `MAX_DEPTH` (parser) limita la profundidad. Una entrada pública nueva que compile debe pasar por él.
20. **Memoria que guarda JavaScript**: un import `rt` nuevo que conserve un callback o un puntero después de volver debe anotarlo con las marcas `@Hx@`/`@F@` de `js_bridge.rs` (`hold`). Si falta, el recolector lo libera y el fallo aparece mucho después. Los callbacks guardados en elementos van en una de las propiedades de `CBS`.
21. **Punteros en memoria lineal**: el recolector solo reconoce el inicio de un bloque, en una palabra alineada a 4. No guardes punteros interiores ni disfrazados.
22. **Eventos de `std/ui`**: van en `VNode.events` y en el DOM en `__rtEv`, que el recolector también marca. Quitar o mover un nodo se hace dentro de `still` (`js_bridge.rs`) porque el navegador dispara `blur` en ese momento, a mitad de un dibujo.
23. **`rtplus test`** carga el puente generado y sustituye lo de `TEST_RUNNER` (`project.rs`). Un import `rt` nuevo que sea asíncrono necesita ahí su versión simulada; el resto funciona solo.
24. **Imports `rt` que llaman a un callback o devuelven `str`**: hay que añadirlos a las dos listas de `analyze`, en `runtime_wasm.rs` y en `wasm_gc.rs`.
25. **Imports `rt` sin usar**: en `wasm`, `opt.rs` quita todos los que el programa no usa. Si uno activaba algo más que su llamada, como el recolector o los avisos de error, guárdalo en `UnusedBridge`. En `wasm-gc` solo quita los de `is_optional_import`.
26. **Foco**: lo que mueva el foco (`dom_focus`, `showModal`) va en `env.queueMicrotask ?? queueMicrotask`, para que ocurra tras el dibujo y `rtplus test` pueda ejecutarlo.
27. **`effect` de `std/app`** solo ve el modelo nuevo: no puede saber si `sending` ya era `true`. Por eso `form_view` corta el segundo envío.
28. **Archivos**: `FILES_BRIDGE` guarda los `File` en `files` y solo entra si el programa usa un import `file_*` que lo necesite. `evValue` los convierte en texto.
29. **Valor de un campo**: `ui_patch` escribe `value` solo si cambia entre dos vistas. No lo fuerces siempre: borraría lo escrito en campos que el programa no guarda.
30. **Clases y variables CSS del kit**: con los prefijos `rt-` y `--rt-`, para no chocar con las de una app. Son públicas: no las renombres sin avisar. `OLD_KIT_CLASSES` (`loader.rs`) solo guarda los nombres de antes del prefijo; no añadas clases nuevas ahí. `ui_var` guarda la variable en `VNode.attrs` con su nombre `--x`, y el puente la separa de los atributos en las operaciones 6 y 9.
31. **Enteros que se desbordan**: en `wasm`, `+`, `-`, `*`, el signo e `i64 as int` se detienen (`emit_checked_arith`, `emit_narrow`). El código de `std` que lea números del usuario debe limitar las cifras antes de calcular, no después, y el plegado de `opt.rs` no pliega lo que desborda. Ese aviso no pide el import `__rt_trap`: un módulo de solo cuentas debe cargarse sin imports.
32. **Textos largos**: no acumules con `+` en un bucle; guarda los trozos en una lista y usa `str_concat`. Al recorrer un texto, avanza por posición: cortar el resto con `str_slice` en cada vuelta lo copia entero cada vez. `__rt_str_new` y `__rt_str_put` solo se pueden usar desde `Checker::builtin`.
33. **Fallos en `std/app`**: el modelo se guarda después del dibujo; no lo adelantes. `app_try` relanza el error, para que `std/report` y las pruebas lo vean. En `js_bridge.rs`, el código que entregue al programa el valor de un campo debe pasar por `edit`, que lo devuelve a su valor anterior si el programa falla.
34. **Falta de memoria**: toda reserva pasa por `emit_grow` o `gc_linear.rs`, que avisan con `OOM_MSG` (`-2`). El recolector no puede reservar: usa el cuarto del tope que deja libre `top_limit`. `__rt_trap` pide una limpieza en ese caso; si no, el siguiente clic volvería a fallar.
35. **Funciones con permiso**: `sema.rs` anota cada uso en `TypedModule.restricted` y quien compila llama a `security::check_permissions`. Un comando nuevo debe llamarla, con `ProjectConfig::compile_options`. Una función nueva que inserte HTML o ejecute texto va en `restrict_import`.
36. **Filas visibles de `std/table`**: `ROWS_BRIDGE` mide tras cada dibujo y al desplazar, y `table_scrolled` decide si pide otras. Entra en el puente si el programa contiene el texto `rt-table-window`. `TABLE_NEAR` debe ser bastante menor que `TABLE_SPARE`, o la tabla se redibujaría en cada píxel. Todo lo que `table_view` haga por cada fila de la página, dibujada o no, se repite en cada dibujo: nada de recorrer listas dentro (usa `table_has`).
37. **Tareas de `std/task`**: el Worker carga el mismo `.mjs` y crea otra instancia con el `WebAssembly.Module` ya compilado. Solo viajan los dos índices de `fn_table` de `task_job` y de `work`, por eso `check_task_work` (`sema.rs`) rechaza las capturas y el puente conoce la forma de la clausura de `task_job` (`taskCode`, `runRtTask`). Un import `rt` nuevo no funciona en una tarea salvo que esté en `TASK_SAFE`; añade solo los que no usen la página ni llamen a un callback. `rtplus test` usa un `Worker` simulado con el mismo `runRtTask`.
38. **Errores de ejecución**: cada comprobación llama a `emit_trap` con el `Span` de la expresión; `trap_place` guarda ahí el archivo. Los textos están en `stops::REASONS`, y `rtplus test` usa ese mismo puente. Un código nuevo necesita su constante en `wasm_binary.rs`, su texto en `REASONS` y su línea en `docs/spec.md`. `TypedModule.files` lo rellena quien carga el programa (`display_names`): nunca pongas ahí rutas absolutas, porque se publican. Las divisiones y conversiones solo se comprueban si el módulo ya importa `__rt_trap`.
39. **Líneas desde la pila**: `mark_call` (`wasm_binary.rs`) anota la posición de cada llamada y `call_table` (`js_bridge.rs`) la guarda en el `.mjs`. Una instrucción nueva que llame a una función debe llamar antes a `mark_call`, o el error señalará la línea de la llamada anterior. El puente se genera después del `.wasm` (`generate_with_calls`). Chrome solo guarda diez marcos: usa `withFrames` al entrar en el programa desde un sitio nuevo. En `--release` la tabla no lleva archivos, líneas ni nombres: cada función y cada llamada es un número de `Sites` (`PLACES_PARTS`).
40. **Tipos con error**: tras un error, `sema.rs` devuelve `Type::Unknown`, y `Diagnostics::push` descarta los mensajes que lo contienen. No inventes un tipo como `i32` para seguir: daría un segundo error falso.
41. **`env.simulated`**: lo ponen `rtplus test` y `prerender`. Un aviso nuevo sobre el contenido de la página debe callarse ahí.
42. **Errores en `--release`**: el programa solo lleva el número de cada comprobación (`Sites`) y `CODE_BRIDGE` lo muestra. Los textos de `assert` y `panic` están en `TypedModule.messages`; quien compile sin `release` llama antes a `place_messages`. `build` depende del `.wasm` terminado, así que `BUILD_MARK` se sustituye al final. Un aviso nuevo que diga un archivo, una línea o un nombre necesita ahí su versión con código, y su detalle en `stops::explain`.
43. **Nada privado en la carpeta de salida**: `build` compila en `release` salvo con `--debug`, en los dos targets. Lo que revele el código va a `private_dir` (`main.rs`), y los nombres de archivo salen de `TypedModule.files`, nunca de `SourceFile.name`.
44. **Límite de variables**: los navegadores rechazan una función con más de 50 000 (`MAX_LOCALS`). Las cuenta `wasm_binary.rs` al emitir, con los temporales incluidos, por eso `build` y `test` dan el error y `check` no.
45. **Llamadas de cola a JavaScript**: un import se llama siempre con `call`, aunque esté en posición de cola. Con `return_call`, la función que llama desaparece de la pila y los avisos pierden su línea.
46. **Política de seguridad**: `BASE_POLICY` (`security.rs`) y la cabecera del capítulo 11 del manual deben decir lo mismo: la gente la copia en su servidor. El puente no puede usar `eval`, scripts en línea ni el atributo `style`; `ui_var` funciona porque escribe con `setProperty`.
47. **Importes grandes**: `format_money` no pasa por un decimal desde 10^15 (`fmt_money_big`). No conviertas un `i64` a `float` para mostrarlo: pierde céntimos.
48. **Instrucciones opcionales**: `memory.copy`, `memory.fill` y todo `v128` solo pueden salir si `CompileOptions.features` lo permite. Se eligen con `--simd`, `--no-bulk-memory` y `--no-wasm-gc`, o en `[build]` de `rt.toml` (`simd`, `bulk_memory`, `wasm_gc`), igual que `--no-tail-calls` (`tail_calls`). Un navegador sin esa característica rechaza el módulo entero, así que no basta con no llegar a ejecutarlas. Usa `Asm::copy` en vez de escribir `memory.copy` a mano. `e2e_disabled_wasm_features_leave_no_instructions` lo comprueba en todos los ejemplos.
49. **Ayuda en los errores**: `src/hints.rs` conoce los nombres de otros lenguajes y los de `std`, y `Diagnostic.hint` sale como `nota:`. `rtplus guide módulo` saca las firmas del código de `std` y las explicaciones de las tablas de los capítulos 4, 7 y 18 del manual. En `std`, lo que puede usar un programa lleva `pub`, también en `pub import rt.x`, y tiene que estar en uno de esos capítulos (`e2e_std_shows_only_what_the_manual_explains`). Lo demás da un error desde un programa: el código que escribe el compilador, como el de `json_derive.rs`, llega a ello con `STD_PREFIX`. Para cambiar un nombre, deja el anterior funcionando y añádelo a `RENAMED`: el aviso y `rtplus migrate` salen de ahí.
50. **Avisos**: `src/lint.rs` recorre el AST sin conocer los tipos. Antes de avisar calcula qué funciones, también las de `std`, devuelven algo que ya tenía otro (`Returned`). También calcula qué parámetros guarda cada una, dentro de su resultado (`inside`) o fuera (`kept`), y anota qué variable lleva dentro la lista de otra (`Link`). Un cambio en esa lista solo es un aviso si esa variable se usa después (`Pending`). Esos conjuntos tienen que crecer en cada vuelta y compararse sin orden, o `check` no terminaría. De una función que llega en una variable solo conoce el tipo escrito (`Func::Unknown`): si no devuelve nada, pudo guardar la lista; si devuelve un dato que puede llevarla, avisa cuando ese dato se usa; con un número, un texto o un tipo sin escribir, calla. Una función anónima guardada con `let` se mira aparte (`Func::Known`). Prefiere callar a avisar de más. No revisa `std`. Un `push` dentro de `std` o del código que genera `json struct` debe ir igualmente sobre una lista propia. Un módulo nuevo de `std` cuyas funciones solo calculan va en `PURE_MODULES`; una función que cambia lo que recibe, en `MUTATORS`. Los avisos que necesitan los tipos (`Result` sin leer, caso de `match` inútil, caja `Ref` en el modelo) están en `sema.rs`. El de la caja no cuenta las que un struct de `std` guarda para sí, como la de `Form`. Con el modo estricto (`CompileOptions.strict`) un aviso es un error: quien compruebe un programa llama a `Diagnostics::make_strict` al final, menos `migrate`. Un aviso nuevo detiene, por tanto, los proyectos estrictos: debe tener una forma clara de resolverse y no saltar en código correcto. Los ejemplos y los programas completos del manual no pueden dar avisos: `e2e_examples_and_manual_give_no_warnings` lo comprueba, salvo en los módulos `error_*`.
51. **`shrink.rs`** (`--release`, `wasm`): cambia los números de funciones y locales después de generar el código. Todo lo que guarde un número de función en el `.wasm` tiene que pasar por `final_idx`, y lo que llame JavaScript o la tabla tiene que estar en `roots`. Si `wasm_binary.rs` emite una instrucción nueva, añádela a `decode`: con una que no conoce, el `.wasm` sale sin reducir (en las pruebas falla un `debug_assert`). Un offset guardado, como los de `calls`, se corrige con `moved`.
52. **Puente publicado**: `minify.rs` solo entiende el JavaScript de `js_bridge.rs`. No escribas ahí una expresión regular justo después de `)`, `]` o `}`, ni dos instrucciones en la misma línea sin `;`. `start_script` recibe la huella (`content_version`) al publicar y nada en `--debug` ni en `dev`.
53. **Rutas de un proyecto ajeno**: compilar, probar o abrir en el editor un proyecto no debe leer ni ejecutar nada de fuera. Todo `import` pasa por `Loader::resolve_import`, que comprueba la ruta real, y todo archivo que sirve `dev`, por `can_serve`. Un texto del programa que acabe dentro de JavaScript se escribe con `{:?}`, nunca escapando las comillas a mano. La entrada de `rt.toml` pasa por `ProjectConfig::entry_path`.
54. **Claves de `rt.toml`**: una clave nueva va en `KNOWN_KEYS` y en `ProjectConfig::set` (`project.rs`), y en la tabla del capítulo 5 del manual. Lo que no se entiende es un error con su línea, nunca se ignora.
55. **Módulos de `[js]`**: quien compila copia los nombres de `CompileOptions.js_modules` a `TypedModule.js_modules` antes de `RuntimeNeeds::analyze`. Solo sus funciones pasan por `JS_BRIDGE` (`js_bridge.rs`), que convierte los valores; las de `extraImports` siguen recibiendo punteros, para no romper páginas anteriores. Un tipo nuevo va en `js_kind`, `KINDS` y `fromRt`, y en la tabla del capítulo 17. Las funciones del programa se sueltan con `FinalizationRegistry`. `check_target` rechaza los tipos que no pasan, y `ProjectConfig::js_for` los archivos de fuera del proyecto.
56. **Comprobaciones de `std/form`**: `form_update` y `form_submit` solo apuntan en `Form.checks` lo que hay que preguntar; las peticiones las hace `form_effect`. Cada una se busca por su dirección, que lleva el valor, nunca por el nombre del campo: `form_remove_row` renumera los campos. Lo que cambie un dato del formulario debe poner `waiting` en `false`.
57. **Tipos deducidos**: `TypeName::Infer` solo aparece en los parámetros de una función anónima y lo resuelve `check_lambda`, con lo que da quien la usa (`known`). Un sitio nuevo que espere una función debe pasar su tipo a `check_expr`; si no, `|x| ...` da error ahí. En una llamada genérica, el tipo esperado del resultado solo sirve para esos parámetros: usarlo para el retorno cambiaría lo que se deduce en programas que ya compilan. `for i in a..b` es un `Stmt::For` con `end` y se convierte en un `while` en `sema.rs`, así que los backends no lo ven.
58. **`x += y`**: el parser guarda en `Stmt::Assign` el valor ya escrito como `x + y` y el signo en `op`. Solo `check_assigned` (`sema.rs`) mira `op`, para rechazar lo que no es un número; el resto del compilador ve la forma larga.

58. **Rutas en Windows**: usa `paths::canonical` y nunca `fs::canonicalize`, que ahí añade `\\?\` y haría distintas dos rutas del mismo archivo. Una dirección `file://` se escribe con `paths::to_url`. En las pruebas, compara rutas con `slashes`. `.gitattributes` fija los saltos de línea porque el compilador lleva dentro partes del repositorio.
59. **Listas de opciones**: `form_wire` escucha `change` en un `select`, no `input`: ChromeDriver y EdgeDriver solo envían el primero.
60. **Componentes de `std/part`**: `app_expand` los cambia por nodos normales antes de `ui_render`; el reconciliador no sabe de ellos y así debe seguir, porque `app_restore` vuelve a montar toda la página y reiniciaría los estados. Los estados solo se guardan en `app_commit`, con el dibujo ya en pantalla. `sema.rs` llama a `app_run_parts` en lugar de `app_run_fx` si el programa carga el módulo, para que las demás apps no lleven nada de esto. Lo que venga después de cerrar componentes, como el efecto, se pasa a `app_commit` y no se escribe detrás: un `stop` puede fallar, y `app_stop` lo ejecuta igualmente.
61. **`app_slot<T>()`**: solo lo ve `std`. Da una lista estática por cada tipo concreto y sirve para reencontrar una instancia sin convertir tipos. Vacíala antes y después de usarla: un fallo a medias puede dejar algo dentro. No uses el número de una función para saber su tipo, porque `shrink.rs` une las idénticas.
62. **`std/combo`**: lo elegido vive en quien lo usa y el componente solo guarda el borrador, la lista y la petición. Qué pasa al cerrar (`ComboEnd`) lo decide la vista con lo que se ve, porque `effect` ya recibe el estado cerrado. No lo metas en `std/kit`: toda app con el kit cargaría `std/part`.
63. **Textos en `wasm-gc`**: crea las estructuras siempre con `GcTypeRegistry::struct_new`, que añade el campo de marca. Un tipo nuevo que guarde un `str` va en `ref_idx` y en `find_texts`: si falta, sus textos se liberan mientras se usan y el fallo aparece mucho después. Lo que el puente pueda guardar tiene que estar en `shared` (`gc_trace::helpers`).

---

## 5. Comandos de Verificación

```bash
# Compilación estricta (0 warnings)
cargo build --all-targets

# Suite completa: 42 unitarias + 176 E2E en Node.js / V8
cargo test

# Solo una parte: las pruebas que contienen un texto en el nombre, o un archivo de pruebas en RT+
cargo test --test e2e_wasm e2e_tasks
cargo run -- test tests/fixtures/gestion.rt

# Inspección de estadísticas, DCE, inlining y tamaños
cargo run -- stats examples/counter/counter.rt

# Build de producción (`--release` es lo normal), build de depuración completo y memoria lineal
cargo run -- build examples/counter/counter.rt --out-dir examples/counter/dist --js --release
cargo run -- build examples/tasks/tasks.rt --out-dir examples/tasks/dist --wat --js --dts --source-map --debug
cargo run -- build examples/math/math.rt --target wasm --out-dir /tmp/rtplus_lineal_check

# Tests nativos y SSR estático
cargo run -- test examples/
cargo run -- prerender examples/shop/shop.rt --entry init --root "#shop-root" --route "/productos"
```
