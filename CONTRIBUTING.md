# Cómo colaborar en RT+

RT+ es un lenguaje para el frontend de aplicaciones empresariales. Compila a WebAssembly y trae formularios, tablas, permisos y componentes en su biblioteca estándar.

No hace falta saber de compiladores para empezar. Gran parte de la biblioteca estándar está escrita en el propio RT+, y ahí hay trabajo útil desde el primer día.

## Preparar el entorno

Necesitas acceso al repositorio (es privado; pídeselo a quien lo mantiene) y:

- Rust 1.85 o posterior, con Cargo.
- Node.js 22 o posterior, porque las pruebas ejecutan el WebAssembly ahí.

```bash
git clone git@github.com:jorgehc1/rtplus.git
cd rtplus
cargo build --all-targets
cargo test
```

La compilación debe terminar sin advertencias y todas las pruebas deben pasar. Si algo falla en una copia recién clonada, avisa: es un fallo del proyecto, no tuyo.

## Tu primera hora

1. Haz el [hola mundo](docs/manual/01-instalacion-y-hola-mundo.md) y el [tutorial](docs/manual/02-tutorial-lista-de-tareas.md) del manual. Así conoces el lenguaje desde fuera.
2. Abre la aplicación de ejemplo, que usa casi toda la biblioteca. En una terminal, arranca su servidor de demostración:

   ```bash
   node examples/envios/server.mjs
   ```

   En otra, la aplicación:

   ```bash
   cargo run -- dev examples/envios/envios.rt
   ```

   Entra en `http://127.0.0.1:8080`. Los usuarios de prueba están al principio de `examples/envios/server.mjs`.
3. Elige una de las [primeras tareas](https://github.com/jorgehc1/rtplus/issues?q=is%3Aissue+is%3Aopen+label%3A%22primera+tarea%22) y asígnatela para que nadie más la empiece.

## Dónde está cada cosa

| Quiero cambiar... | Mira en... | ¿Hace falta Rust? |
|---|---|---|
| Formularios, tablas, formatos, decimales, CSV, componentes | `src/std/*.rt` | No |
| Listas, textos, JSON, `std/ui` y `std/app` | Constantes `STD_*_SRC` de `src/loader.rs`. Es código RT+ dentro de un archivo de Rust | Casi nada |
| Aspecto de los componentes | `src/std/kit.css`. Sus clases empiezan por `rt-` | No |
| Temas del kit | `src/std/themes/*.css`, y su nombre en `src/themes.rs` | Una línea |
| Manual y especificación | `docs/manual/` y `docs/spec.md` | No |
| Ejemplos | `examples/` | No |
| Colores en VS Code y Emacs | `editors/` | No |
| Extensión de VS Code | `editors/vscode/extension.js` | No, JavaScript |
| Extensión de Zed y gramática Tree-sitter | `editors/zed/` y `editors/tree-sitter-rtplus/` | Solo para arrancar el servidor |
| Comandos `dev`, `test`, `new`, `prerender` | `src/dev_server.rs`, `src/project.rs`, `src/prerender.rs` | Sí |
| Lo que JavaScript hace por el programa | `src/codegen/js_bridge.rs` | Sí, y JavaScript |
| Sintaxis | `src/lexer.rs` y `src/parser.rs` | Sí |
| Tipos y mensajes de error | `src/sema.rs` | Sí |
| WebAssembly generado | `src/opt.rs` y `src/codegen/` | Sí |

El código recorre ese camino en orden: `loader` reúne los archivos, `lexer` y `parser` los leen, `sema` comprueba los tipos, `opt` simplifica y `codegen` escribe el resultado.

[AGENTS.md](AGENTS.md) explica cada archivo, los contratos internos y una lista de trampas conocidas. Léelo antes de tocar `src/sema.rs`, `src/opt.rs` o `src/codegen/`; para lo demás no es necesario.

## Hacer un cambio

1. Actualiza `master` y crea una rama con un nombre que diga qué hace, como `formato-semanas`.
2. Haz un solo cambio por rama. Si encuentras otro problema, anótalo como tarea aparte.
3. Añade una prueba que falle sin tu cambio y pase con él.
4. Si cambia algo que ve quien usa RT+, actualiza el manual en la misma rama.
5. Ejecuta la [lista de comprobación](#antes-de-pedir-revisión).

### Escribir una prueba

Para la biblioteca estándar, la prueba se escribe en RT+. Añade un bloque a `tests/fixtures/empresa.rt` (API, tablas, formularios) o a `tests/fixtures/gestion.rt` (el resto):

```rust
test "tamaños" {
    assert(format_size(20.0, "en") == "20 B", "bytes")
}
```

Puedes ejecutar solo ese archivo, sin esperar a toda la suite:

```bash
cargo run -- test tests/fixtures/gestion.rt
```

`cargo run` vuelve a compilar RT+ si cambiaste la biblioteca, así que no hay ningún paso más.

Para el compilador o los comandos, la prueba va en `tests/e2e_wasm.rs`: compila un programa pequeño y comprueba el resultado en Node.js. Copia una parecida como punto de partida. Para ejecutar solo las que contienen un texto en el nombre:

```bash
cargo test --test e2e_wasm e2e_business
```

### Reglas del proyecto

- **Sin dependencias.** `[dependencies]` en `Cargo.toml` se queda vacío. Tampoco se añaden paquetes de npm.
- **Funcional por defecto.** Los ejemplos, el manual y la biblioteca crean datos nuevos en lugar de cambiar los que reciben, y la pantalla se hace con `std/app`. `let mut` y `push`, solo dentro de la función que crea el dato. Lo resume [Qué estilo usar](docs/manual/08-el-lenguaje.md#qué-estilo-usar).
- **Sin advertencias** al compilar.
- **Quien no usa algo no lo paga.** Una función nueva no debe hacer crecer los programas que no la llaman.
- **`wasm` es el modo oficial.** `wasm-gc` está congelado: no recibe mejoras, pero sus pruebas deben seguir pasando.
- **No ejecutes `cargo fmt`.** El código Rust no sigue su formato y tu cambio quedaría enterrado entre cientos de líneas ajenas. Para archivos `.rt` sí hay formateador: `cargo run -- fmt archivo.rt --write`.
- **No subas `examples/*/dist` por accidente.** Al abrir o compilar un ejemplo, esos archivos generados cambian o aparecen como nuevos. Añade tus archivos por su nombre en lugar de usar `git add -A`.
- Los comentarios, los mensajes y el manual van en español, con frases cortas y sin suponer que quien lee conoce el compilador.

## Antes de pedir revisión

```bash
cargo build --all-targets
```

```bash
cargo test
```

```bash
cargo run -- test examples/
```

GitHub repite estos comandos en cada pull request y en cada cambio en `master`, y tampoco admite advertencias al compilar. Pásalos antes en tu equipo: es más rápido y no gasta minutos del plan. Revisa también `git status` y `git diff` para comprobar que solo va lo tuyo.

## Pedir revisión

Escribe el mensaje del commit en español y en presente, diciendo qué hace: «Corrige el tamaño de archivos de más de 1 GB».

Sube tu rama y abre una pull request hacia `master`. En la descripción basta con:

- qué cambia y por qué;
- cómo lo comprobaste;
- qué dudas te quedan o qué dejaste fuera.

Otra persona la revisa antes de unirla. No subas cambios directamente a `master`.

**Pregunta antes de empezar** si tu idea cambia la sintaxis, rompe programas que hoy compilan, añade un módulo a `std` o toca `src/codegen/`. Cuesta mucho menos cambiar una propuesta de diez líneas que un código terminado.

## Avisar de un fallo

Incluye el programa más pequeño que lo muestre, el comando que usaste, qué esperabas y qué pasó. Añade la salida de `rtplus --version` y, si es un fallo de pantalla, el navegador.

Si el fallo puede exponer datos o ejecutar código ajeno, cuéntaselo en privado a quien mantiene el proyecto en lugar de abrir una tarea.

## Si te atascas

Pregunta pronto: media hora sin avanzar es motivo suficiente. Si algo de esta guía no te funcionó o te hizo dudar, corregirla es una primera contribución excelente.
