# RT+

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/logo/rtplus-oscuro.svg">
  <img src="docs/logo/rtplus-claro.svg" alt="Logotipo de RT+" width="360">
</picture>

[English](README.md) · **Español**

RT+ es un lenguaje con tipos estáticos para desarrollar el frontend de aplicaciones empresariales. Compila a WebAssembly e incluye una biblioteca estándar con formularios, tablas, permisos y componentes.

> **¿Por qué RT+?** El nombre viene de **Rufus y Tito Mejorado** (*Rufus & Tito Improved*), como homenaje a su inspiración original y su evolución hacia un compilador completo a WebAssembly.

El compilador, `rtplus`, está escrito en Rust sin dependencias externas. Incluye también el servidor de desarrollo, el ejecutor de pruebas, el formateador y el servidor de lenguaje.

```rust
module contador

import "std/app"

enum Msg { Sumar }

fn update(clics: int, msg: Msg) -> int {
    match msg {
        Msg::Sumar => clics + 1,
    }
}

fn view(clics: int, send: fn(Msg)) -> VNode {
    ui_btn("primary", "Clics: ${clics}", || send(Msg::Sumar))
}

export fn init() {
    app_run("#app", 0, update, view)
}

test "sumar añade uno" {
    assert(update(1, Msg::Sumar) == 2, "1 + 1")
}
```

`update` recibe el modelo actual y un mensaje, y devuelve el modelo nuevo. `view` describe la interfaz a partir del modelo.

## Contenido

- [Estado del proyecto](#estado-del-proyecto)
- [Características](#características)
- [Instalación](#instalación)
- [Primeros pasos](#primeros-pasos)
- [Biblioteca estándar](#biblioteca-estándar)
- [Línea de comandos](#línea-de-comandos)
- [Tamaño de los archivos](#tamaño-de-los-archivos)
- [Navegadores compatibles](#navegadores-compatibles)
- [Documentación](#documentación)
- [Contribuir](#contribuir)
- [Patrocinar](#patrocinar)
- [Licencia](#licencia)

## Estado del proyecto

RT+ está en la versión 0.1.0 y todavía no se ha publicado. El lenguaje y la biblioteca estándar pueden cambiar.

- `wasm-gc` es el modo de compilación por defecto, y `wasm` (recolector propio en memoria lineal) está disponible con `--no-wasm-gc` o `wasm_gc = false`. El manual explica [cuándo elegir cada modo](docs/manual/10-webassembly.md).
- El compilador habla español e inglés: ayuda, `guide`, plantillas, errores y avisos (`--lang es|en` o `RTPLUS_LANG`; `lang = "en"` en `rt.toml` vale para las compilaciones del proyecto). `guide <módulo>`, el manual y la especificación están en español.
- Los [límites conocidos](docs/manual/06-problemas-y-limites.md#límites-conocidos) están documentados en el manual.

## Características

### Lenguaje

- **Preferencia funcional.** Los datos son inmutables por defecto y las interfaces, declarativas. `let mut`, `while` y `push` están disponibles para cálculos dentro de una función.
- **Tipos estáticos.** `struct`, `enum` con datos, tuplas, genéricos, `Option<T>` y `Result<T, E>`. No existe `null`.
- **`match` exhaustivo**, con patrones anidados, alternativas (`|`) y condiciones (`if`).
- **Funciones de primera clase**, clausuras y el operador de encadenamiento `|>`.
- **Módulos** con espacios de nombres y visibilidad explícita (`pub`).
- **Llamadas de cola** que no consumen pila, incluida la recursión mutua.

RT+ toma ideas de tres lenguajes: de Gleam, el estilo funcional, `|>` y el `match` exhaustivo; de Rust, la sintaxis de `fn`, `struct`, `enum` y `let mut`, y los genéricos; y de Python, la legibilidad, con `and`, `or`, `not` y `for x in xs`.

### Compilador y ejecución

- **Solo se incluye lo que se usa.** Las funciones y el código auxiliar sin usar quedan fuera del módulo `.wasm` y de su puente de JavaScript.
- **Diagnósticos.** Los errores indican archivo, línea y causa, y proponen una corrección para los fallos habituales. El [modo estricto](docs/manual/05-comandos.md#modo-estricto) convierte los avisos en errores.
- **Comprobaciones al ejecutar.** Un índice fuera de rango, una división entre cero, un desbordamiento de enteros o un `assert` fallido detienen el programa con un [error localizado](docs/manual/06-problemas-y-limites.md#problemas-al-ejecutar). Las versiones publicadas muestran solo un código, que `rtplus error` interpreta.
- **Gestión automática de la memoria**, con un límite predeterminado de 512 MB que se cambia con `max_memory` en `rt.toml`.
- **Seguridad por defecto.** Insertar HTML sin filtrar o acceder directamente a la memoria [requiere permiso en `rt.toml`](docs/manual/05-comandos.md#seguridad), y el servidor de desarrollo envía una política de seguridad de contenido (CSP).
- **Interoperabilidad con JavaScript.** El compilador genera un módulo ES, definiciones de TypeScript y mapas de código fuente. Las bibliotecas de JavaScript se declaran en la [sección `[js]`](docs/manual/17-bibliotecas-de-javascript.md) de `rt.toml`.
- **Editores.** Compatibilidad con [VS Code](editors/vscode/README.md), [Zed](editors/zed/README.md) y [Emacs](editors/emacs/rt-mode.el) mediante el servidor de lenguaje.

## Instalación

Requisitos:

- Rust 1.97 o posterior, con Cargo.
- Node.js 22 o posterior, para `rtplus test`, `rtplus prerender` y las pruebas del compilador.

Desde la raíz del repositorio:

```bash
cargo install --path .
```

```bash
rtplus --version
```

Para usar el compilador sin instalarlo, sustituye `rtplus <comando>` por `cargo run -- <comando>`.

## Primeros pasos

Crea un proyecto (añade `--lang en` si lo quieres con plantilla en inglés) e inicia el servidor de desarrollo:

```bash
rtplus new mi_app
```

```bash
cd mi_app
```

```bash
rtplus dev
```

La aplicación queda disponible en `http://127.0.0.1:8080` y se recarga al cambiar un archivo de código.

Ejecuta las pruebas del proyecto y genera los archivos para publicar:

```bash
rtplus test
```

```bash
rtplus build --js --out-dir dist
```

La carpeta [examples](examples/) contiene aplicaciones completas. La más amplia es [`examples/envios`](examples/envios/), una herramienta de gestión con permisos, facturas, usuarios y dos idiomas.

## Biblioteca estándar

| Área | Módulos |
|---|---|
| Aplicación e interfaz | `std/app`, `std/ui`, `std/part`, `std/kit`, `std/router` |
| Aplicaciones empresariales | `std/api`, `std/auth`, `std/form`, `std/combo`, `std/table`, `std/report` |
| Formatos e idiomas | `std/format`, `std/date`, `std/decimal`, `std/i18n`, `std/json`, `std/csv`, `std/file` |
| Datos | `std/list`, `std/text`, `std/map`, `std/math`, `std/ref` |
| Navegador | `std/storage`, `std/time`, `std/canvas`, `std/gpu`, `std/ws` |
| Aplicaciones divididas en módulos | `std/shell` |
| Uso avanzado | `std/dom`, `std/http` |
| Segundo plano y pruebas | `std/task`, `std/test` |

Consulta la [referencia de la biblioteca estándar](docs/manual/04-referencia-std.md) y el capítulo de [aplicaciones de gestión](docs/manual/07-aplicaciones-de-gestion.md). `rtplus guide <módulo>` muestra las funciones de un módulo.

## Línea de comandos

En un proyecto con `rt.toml`, el archivo es opcional en `check`, `build`, `dev`, `stats`, `emit-wat` y `prerender`.

| Comando | Descripción |
|---|---|
| `rtplus new <nombre> [--template app\|lib] [--lang es\|en]` | Crea un proyecto |
| `rtplus dev [archivo.rt] [--port 8080]` | Inicia el servidor de desarrollo con recarga automática |
| `rtplus check [archivo.rt]` | Comprueba sintaxis, módulos y tipos |
| `rtplus test [ruta] [--timeout 30]` | Ejecuta los bloques `test` en Node.js |
| `rtplus build [archivo.rt] [opciones]` | Genera los archivos para publicar |
| `rtplus prerender [archivo.rt] [opciones]` | Genera HTML estático |
| `rtplus fmt <archivo.rt> [--write]` | Da formato al código |
| `rtplus migrate <ruta> [--write]` | Reúne los avisos, añade las declaraciones `mut` que faltan y cambia los nombres anteriores |
| `rtplus guide [módulo]` | Resume el lenguaje o un módulo de la biblioteca estándar |
| `rtplus error <código> [--dir carpeta]` | Explica un código de error de una versión publicada |
| `rtplus stats [archivo.rt]` | Muestra tamaños y funciones eliminadas |
| `rtplus emit-wat [archivo.rt] [-o out.wat]` | Genera el texto WebAssembly |
| `rtplus lex <archivo.rt>`, `rtplus parse <archivo.rt>` | Muestran los tokens o el árbol sintáctico |
| `rtplus lsp` | Inicia el servidor de lenguaje |

Opciones principales de `build`:

| Opción | Efecto |
|---|---|
| `--js` | Genera el puente `.mjs` y el cargador `.start.js`, necesarios en una página web |
| `--out-dir <carpeta>`, `-o <ruta>` | Carpeta de salida, o ruta exacta del archivo `.wasm` |
| `--dts` | Genera definiciones de TypeScript (`.d.mts`) |
| `--wit` | Genera interfaz WebAssembly Component Model (`.wit`, requiere `--target wasm`) |
| `--component` | Genera binario WebAssembly Component Model (`.component.wasm`, requiere `--target wasm`) |
| `--no-producer` | Omite la sección estándar WebAssembly `producers` del `.wasm` |
| `--obfuscate` | Ofusca identificadores internos del puente `.mjs` en `--release` (estático, compatible con CSP) |
| `--source-map` | Genera un mapa de código fuente, que contiene el código |
| `--wat` | Genera también el texto WebAssembly |
| `--debug` | Incluye datos de depuración. No publiques el resultado |
| `--gzip` | Genera también una copia comprimida (`.gz`) de cada archivo |
| `--no-wasm-gc` | Usa memoria lineal con recolector propio |
| `--no-wasm-gc --no-tail-calls` | Admite [navegadores anteriores](#navegadores-compatibles) |
| `--lang es\|en` | Elige el idioma del compilador y la CLI (también con `RTPLUS_LANG` o `rt.toml`) |

`rtplus --help` muestra todas las opciones. El [capítulo de comandos](docs/manual/05-comandos.md) las explica junto con las claves de `rt.toml`.

## Tamaño de los archivos

Versiones para publicar, en bytes sin comprimir, medidas el 26 de diciembre de 2026 con `rtplus build --js`:

| Ejemplo | `.wasm` | `.mjs` |
|---|---:|---:|
| [Contador sin biblioteca estándar](tests/fixtures/v0/counter.rt) | 595 | 4692 |
| [Contador con `std/app`](examples/counter/counter.rt) | 11 606 | 12 297 |
| [Lista de tareas](examples/tasks/tasks.rt) | 14 764 | 12 314 |
| [Gastos, con formulario y tabla](examples/gastos/gastos.rt) | 68 589 | 18 934 |
| [Herramienta de gestión completa](examples/envios/envios.rt) | 192 449 | 25 954 |

## Navegadores compatibles

| Compilación | Chrome y Edge | Firefox | Safari |
|---|---:|---:|---:|
| Predeterminada (`wasm-gc`) | 119 | 121 | 18.2 |
| `--no-wasm-gc` | 112 | 121 | 18.2 |
| `--no-wasm-gc --no-tail-calls` | 89 | 89 | 15.1 |

Los mínimos de Firefox, Safari y Edge proceden de los datos de compatibilidad de MDN y no se han comprobado en esos navegadores. Algunos módulos de la biblioteca estándar elevan los mínimos de la última fila. Consulta [WebAssembly y navegadores](docs/manual/10-webassembly.md).

## Documentación

- [Manual de usuario](docs/manual/README.md): instalación, tutoriales, ejercicios y referencia.
- [Manual en PDF (`Como-programar-en-RT+.pdf`)](docs/manual/Como-programar-en-RT+.pdf): libro completo listo para leer o imprimir.
- [Chuleta rápida](docs/manual/19-chuleta.md) y [recetas prácticas](docs/manual/20-recetas.md).
- [Por dónde empezar](docs/manual/12-aprender-rtplus.md): una ruta de aprendizaje por etapas.
- [Si vienes de JavaScript, PHP o Python](docs/manual/13-desde-otros-lenguajes.md).
- [Especificación del lenguaje](docs/spec.md): sintaxis, tipos y ABI.
- [Manual técnico](docs/manual-tecnico.md) ([PDF `Manual-Tecnico-RT+.pdf`](docs/Manual-Tecnico-RT+.pdf)): arquitectura del compilador, Wasm 3.0, WIT, micro-frontends, OWASP, SSR y tooling.
- [Guía técnica](AGENTS.md): arquitectura del compilador y contratos internos.

## Contribuir

Las contribuciones son bienvenidas. [CONTRIBUTING.md](CONTRIBUTING.md) describe el entorno, las reglas del proyecto y el proceso de revisión. Antes de abrir un pull request, ejecuta:

```bash
cargo build --all-targets
```

```bash
cargo test
```

```bash
cargo run -- test examples/
```

La compilación debe terminar sin advertencias y todas las pruebas deben pasar.

## Patrocinar

Si RT+ te resulta útil a ti o a tu empresa, puedes apoyar su desarrollo continuo a través de [Ko-fi](https://ko-fi.com/rfjsoftware), [GitHub Sponsors](https://github.com/sponsors/rtplus-lang), o consultar el detalle completo en [rtplus.dev/comunidad](https://rtplus.dev/comunidad). Los patrocinios corporativos cuentan con facturación directa vía [hello@rtplus.dev](mailto:hello@rtplus.dev).

| Nivel | Categoría | Importe | Reconocimiento / Beneficio |
|---|---|---:|---|
| [**Supporter**](https://ko-fi.com/summary/16833fdf-3259-4f66-9718-323ab75491e8) | Individual | $5 USD / mes | Reconocimiento oficial en la comunidad y notas de versión, mención en `CONTRIBUTORS.md` y apoyo a la infraestructura abierta |
| [**Builder**](https://ko-fi.com/summary/4cad6595-3834-4844-ab1a-b88af3c8c847) | Individual | $15 USD / mes | Todo lo incluido en Supporter + acceso anticipado a notas técnicas y borradores de RFCs + voto en encuestas trimestrales de `std/` |
| [**Sustainer**](https://ko-fi.com/summary/77cd833b-8d19-4176-9228-27ba9fca12fc) | Individual | $50 USD / mes | Todo lo incluido en Builder + mención destacada en `rtplus.dev/comunidad` + prioridad al revisar dudas técnicas o propuestas |
| [**Sponsor Bronce**](https://ko-fi.com/summary/70719507-ed45-4f1b-a159-772157ef5e54) | Corporativo | $100 USD / mes | Logo y enlace de tu empresa en `rtplus.dev/comunidad`, reconocimiento en versiones menores (`0.x`) y facturación directa vía RFJ Software |
| [**Sponsor Plata**](https://ko-fi.com/summary/1f5c6930-3b65-46d7-9339-ff5c7d11c320) | Corporativo | $350 USD / mes | Todo lo incluido en Bronce + logo en `README.md`, triaje prioritario en issues críticos o regresiones y sesión técnica trimestral (30 min) con el equipo core |
| [**Sponsor Oro**](https://ko-fi.com/summary/134865be-43e2-49a7-9a3c-229ce81829bd) | Corporativo | $1,000+ USD / mes | Presencia destacada en la portada de `rtplus.dev`, influencia directa en la hoja de ruta de `std/` y `wasm-gc`, y canal directo con mantenedores |

## Licencia

Construido por **RFJ Software**. Copyright (c) 2026 RFJ Software.

Licencia dual bajo [Apache License, Version 2.0](LICENSE-APACHE) o [MIT License](LICENSE-MIT), a tu elección. Consulta [LICENSE](LICENSE).
