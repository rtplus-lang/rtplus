# RT+

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/logo/rtplus-oscuro-en.svg">
  <img src="docs/logo/rtplus-claro-en.svg" alt="RT+ logo" width="360">
</picture>

**English** · [Español](README.es.md)

RT+ is a statically typed language for building the frontend of business applications. It compiles to WebAssembly and includes a standard library with forms, tables, permissions, and components.

> **Why RT+?** The name stands for **Rufus & Tito Improved**, a tribute to its original inspiration and evolution into a full WebAssembly compiler.

The compiler, `rtplus`, is written in Rust with no external dependencies. It also provides the development server, test runner, formatter, and language server.

```rust
module counter

import "std/app"

enum Msg { Increment }

fn update(count: int, msg: Msg) -> int {
    match msg {
        Msg::Increment => count + 1,
    }
}

fn view(count: int, send: fn(Msg)) -> VNode {
    ui_btn("primary", "Clicks: ${count}", || send(Msg::Increment))
}

export fn init() {
    app_run("#app", 0, update, view)
}

test "increment adds one" {
    assert(update(1, Msg::Increment) == 2, "1 + 1")
}
```

`update` takes the current model and a message, and returns the new model. `view` describes the interface from the model.

## Contents

- [Project status](#project-status)
- [Features](#features)
- [Installation](#installation)
- [Getting started](#getting-started)
- [Standard library](#standard-library)
- [Command line](#command-line)
- [Output size](#output-size)
- [Browser support](#browser-support)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [Sponsoring](#sponsoring)
- [License](#license)

## Project status

RT+ is at version 0.1.0 and has no public release yet. The language and the standard library may still change.

- `wasm-gc` is the default compilation target, and `wasm` (linear-memory GC) is available via `--no-wasm-gc` or `wasm_gc = false`. The manual explains [when to choose each target](docs/manual/10-webassembly.md).
- The compiler speaks Spanish and English: help, `guide`, templates, errors, and warnings (`--lang es|en` or `RTPLUS_LANG`; `lang = "en"` in `rt.toml` applies to the project's builds). `guide <module>`, the user manual, and the specification are in Spanish.
- [Known limitations](docs/manual/06-problemas-y-limites.md#límites-conocidos) are documented in the manual.

## Features

### Language

- **Functional by preference.** Data is immutable by default, and interfaces are declarative. `let mut`, `while`, and `push` are available for computations inside a function.
- **Static types.** `struct`, `enum` with payloads, tuples, generics, `Option<T>`, and `Result<T, E>`. There is no `null`.
- **Exhaustive `match`**, with nested patterns, alternatives (`|`), and guards (`if`).
- **First-class functions**, closures, and the `|>` pipeline operator.
- **Modules** with namespaces and explicit visibility (`pub`).
- **Tail calls** that do not consume stack, including mutual recursion.

RT+ draws on three languages: Gleam for its functional style, `|>`, and exhaustive `match`; Rust for the syntax of `fn`, `struct`, `enum`, and `let mut`, and for generics; and Python for readability, with `and`, `or`, `not`, and `for x in xs`.

### Compiler and runtime

- **Pay-as-you-go output.** Unused functions and runtime helpers are left out of both the `.wasm` module and its JavaScript bridge.
- **Diagnostics.** Errors report the file, line, and cause, and suggest a correction for common mistakes. [Strict mode](docs/manual/05-comandos.md#modo-estricto) turns warnings into errors.
- **Runtime checks.** Out-of-range indexes, division by zero, integer overflow, and failed assertions stop the program with a [located error](docs/manual/06-problemas-y-limites.md#problemas-al-ejecutar). Published builds show only a code, which `rtplus error` resolves.
- **Automatic memory management**, with a default limit of 512 MB that can be changed with `max_memory` in `rt.toml`.
- **Security defaults.** Inserting unfiltered HTML or accessing memory directly [requires permission in `rt.toml`](docs/manual/05-comandos.md#seguridad), and the development server sends a Content Security Policy.
- **JavaScript interoperability.** The compiler generates an ES module, TypeScript definitions, and source maps. JavaScript libraries are declared in the [`[js]` section](docs/manual/17-bibliotecas-de-javascript.md) of `rt.toml`.
- **Editor support** for [VS Code](editors/vscode/README.md), [Zed](editors/zed/README.md), and [Emacs](editors/emacs/rt-mode.el) through the language server.

## Installation

Requirements:

- Rust 1.97 or later, with Cargo.
- Node.js 22 or later, for `rtplus test`, `rtplus prerender`, and the compiler's test suite.

From the root of the repository:

```bash
cargo install --path .
```

```bash
rtplus --version
```

To run the compiler without installing it, replace `rtplus <command>` with `cargo run -- <command>`.

## Getting started

Create a project (add `--lang en` for an English project template) and start the development server:

```bash
rtplus new my_app --lang en
```

```bash
cd my_app
```

```bash
rtplus dev
```

The application is served at `http://127.0.0.1:8080` and reloads when a source file changes.

Run the project's tests, then build the files to publish:

```bash
rtplus test
```

```bash
rtplus build --js --out-dir dist
```

The [examples](examples/) directory contains complete applications. The most extensive is [`examples/envios`](examples/envios/), a management tool with permissions, invoices, users, and two languages.

## Standard library

| Area | Modules |
|---|---|
| Application and interface | `std/app`, `std/ui`, `std/part`, `std/kit`, `std/router` |
| Business applications | `std/api`, `std/auth`, `std/form`, `std/combo`, `std/table`, `std/report` |
| Formats and languages | `std/format`, `std/date`, `std/decimal`, `std/i18n`, `std/json`, `std/csv`, `std/file` |
| Data | `std/list`, `std/text`, `std/map`, `std/math`, `std/ref` |
| Browser | `std/storage`, `std/time`, `std/canvas`, `std/gpu`, `std/ws` |
| Applications split into modules | `std/shell` |
| Advanced | `std/dom`, `std/http` |
| Background work and tests | `std/task`, `std/test` |

See the [standard library reference](docs/manual/04-referencia-std.md) and the chapter on [business applications](docs/manual/07-aplicaciones-de-gestion.md). `rtplus guide <module>` prints the functions of a module.

## Command line

In a project with an `rt.toml` file, the source file is optional for `check`, `build`, `dev`, `stats`, `emit-wat`, and `prerender`.

| Command | Description |
|---|---|
| `rtplus new <name> [--template app\|lib] [--lang es\|en]` | Creates a project |
| `rtplus dev [file.rt] [--port 8080]` | Starts the development server with live reload |
| `rtplus check [file.rt]` | Checks syntax, modules, and types |
| `rtplus test [path] [--timeout 30]` | Runs `test` blocks in Node.js |
| `rtplus build [file.rt] [options]` | Generates the files to publish |
| `rtplus prerender [file.rt] [options]` | Generates static HTML |
| `rtplus fmt <file.rt> [--write]` | Formats source code |
| `rtplus migrate <path> [--write]` | Lists warnings, adds missing `mut` declarations and updates old names |
| `rtplus guide [module]` | Summarizes the language or a standard library module |
| `rtplus error <code> [--dir folder]` | Explains an error code from a published build |
| `rtplus stats [file.rt]` | Shows output size and removed functions |
| `rtplus emit-wat [file.rt] [-o out.wat]` | Generates WebAssembly text |
| `rtplus lex <file.rt>`, `rtplus parse <file.rt>` | Show the tokens or the syntax tree |
| `rtplus lsp` | Starts the language server |

Main `build` options:

| Option | Effect |
|---|---|
| `--js` | Generates the `.mjs` bridge and the `.start.js` loader, both required on a web page |
| `--out-dir <folder>`, `-o <path>` | Output folder, or exact path of the `.wasm` file |
| `--dts` | Generates TypeScript definitions (`.d.mts`) |
| `--wit` | Generates WebAssembly Component Model interface (`.wit`, requires `--target wasm`) |
| `--component` | Generates WebAssembly Component Model binary (`.component.wasm`, requires `--target wasm`) |
| `--no-producer` | Omits the standard WebAssembly `producers` custom section from `.wasm` |
| `--obfuscate` | Mangles internal bridge identifiers in `.mjs` under `--release` (static, CSP-safe) |
| `--source-map` | Generates a source map, which contains the source code |
| `--wat` | Also generates WebAssembly text |
| `--debug` | Includes debugging data. Do not publish the result |
| `--gzip` | Also generates a compressed copy (`.gz`) of each file |
| `--no-wasm-gc` | Uses linear memory with its own garbage collector |
| `--no-wasm-gc --no-tail-calls` | Supports [older browsers](#browser-support) |
| `--lang es\|en` | Selects compiler and CLI language (also via `RTPLUS_LANG` or `rt.toml`) |

`rtplus --help` lists every option. The [commands chapter](docs/manual/05-comandos.md) covers them together with the `rt.toml` settings.

## Output size

Published builds, in uncompressed bytes, measured on December 26, 2026 with `rtplus build --js`:

| Example | `.wasm` | `.mjs` |
|---|---:|---:|
| [Counter without the standard library](tests/fixtures/v0/counter.rt) | 595 | 4,692 |
| [Counter with `std/app`](examples/counter/counter.rt) | 11,606 | 12,297 |
| [Task list](examples/tasks/tasks.rt) | 14,764 | 12,314 |
| [Expenses, with a form and a table](examples/gastos/gastos.rt) | 68,589 | 18,934 |
| [Complete management tool](examples/envios/envios.rt) | 192,449 | 25,954 |

## Browser support

| Build | Chrome and Edge | Firefox | Safari |
|---|---:|---:|---:|
| Default (`wasm-gc`) | 119 | 121 | 18.2 |
| `--no-wasm-gc` | 112 | 121 | 18.2 |
| `--no-wasm-gc --no-tail-calls` | 89 | 89 | 15.1 |

The Firefox, Safari, and Edge minimums come from MDN compatibility data and have not been verified in those browsers. Some standard library modules raise the minimums in the last row. See [WebAssembly features and browsers](docs/manual/10-webassembly.md).

## Documentation

The documentation is in Spanish.

- [User manual](docs/manual/README.md): installation, tutorials, exercises, and reference.
- [PDF manual (`Como-programar-en-RT+.pdf`)](docs/manual/Como-programar-en-RT+.pdf): complete book edition ready to read or print.
- [Quick cheat sheet](docs/manual/19-chuleta.md) and [practical recipes](docs/manual/20-recetas.md).
- [Where to start](docs/manual/12-aprender-rtplus.md): a learning path in stages.
- [Coming from JavaScript, PHP, or Python](docs/manual/13-desde-otros-lenguajes.md).
- [Language specification](docs/spec.md): syntax, types, and ABI.
- [Technical manual](docs/manual-tecnico.md) ([PDF `Manual-Tecnico-RT+.pdf`](docs/Manual-Tecnico-RT+.pdf)): compiler architecture, Wasm 3.0, WIT, micro-frontends, OWASP, SSR, and tooling.
- [Technical guide](AGENTS.md): compiler architecture and internal contracts.

## Contributing

Contributions are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) (in Spanish) describes the environment, the project rules, and the review process. Before opening a pull request, run:

```bash
cargo build --all-targets
```

```bash
cargo test
```

```bash
cargo run -- test examples/
```

The build must finish without warnings, and all tests must pass.

## Sponsoring

If RT+ is useful to you or your company, you can support ongoing development through [Ko-fi](https://ko-fi.com/rfjsoftware), [GitHub Sponsors](https://github.com/sponsors/rtplus-lang), or see full details at [rtplus.dev/comunidad](https://rtplus.dev/comunidad). Direct commercial invoicing is available for corporate sponsorships via [hello@rtplus.dev](mailto:hello@rtplus.dev).

| Tier | Category | Amount | Recognition / Benefit |
|---|---|---:|---|
| [**Supporter**](https://ko-fi.com/summary/16833fdf-3259-4f66-9718-323ab75491e8) | Individual | $5 USD / mo | Official sponsor recognition in community & release notes, acknowledgment in `CONTRIBUTORS.md`, support open infrastructure |
| [**Builder**](https://ko-fi.com/summary/4cad6595-3834-4844-ab1a-b88af3c8c847) | Individual | $15 USD / mo | Everything in Supporter + early access to tech notes & RFC drafts + vote in quarterly `std/` priority polls |
| [**Sustainer**](https://ko-fi.com/summary/77cd833b-8d19-4176-9228-27ba9fca12fc) | Individual | $50 USD / mo | Everything in Builder + featured mention on `rtplus.dev/comunidad` + priority review on technical questions or proposals |
| [**Bronze Sponsor**](https://ko-fi.com/summary/70719507-ed45-4f1b-a159-772157ef5e54) | Corporate | $100 USD / mo | Company logo and link on `rtplus.dev/comunidad`, recognition in minor (`0.x`) release notes, direct invoicing via RFJ Software |
| [**Silver Sponsor**](https://ko-fi.com/summary/1f5c6930-3b65-46d7-9339-ff5c7d11c320) | Corporate | $350 USD / mo | Everything in Bronze + logo in `README.md`, priority issue/regression triage, quarterly 30-min technical session with the core team |
| [**Gold Sponsor**](https://ko-fi.com/summary/134865be-43e2-49a7-9a3c-229ce81829bd) | Corporate | $1,000+ USD / mo | Featured presence on the `rtplus.dev` homepage, direct influence on `std/` & `wasm-gc` roadmap, direct maintainer channel for architecture support |

## License

Built by **RFJ Software**. Copyright (c) 2026 RFJ Software.

Dual-licensed under either the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT License](LICENSE-MIT), at your option. See [LICENSE](LICENSE).
