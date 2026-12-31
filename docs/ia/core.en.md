# RT+ Quick Guide

RT+ is a statically typed, functional-first language that compiles directly to WebAssembly 3.0 (`wasm-gc` by default, or linear `wasm` / WIT Component Model) with zero external Rust dependencies.

## Types and Values

- Scalars: `int` (32-bit), `i64` (64-bit), `float` (64-bit), `f32`, `bool`, `str` (UTF-8 with `"${expr}"` interpolation).
- Compound: `struct`, `enum`, `Option<T>` (`Some(v)`, `None`), `Result<T, E>` (`Ok(v)`, `Err(e)`), lists `[T]`, tuples `(T1, T2)`, `json struct` / `json enum`.
- Functional updates: `Item { ..item, count: 2 }`.

## Functions, `match`, and Pipelines

- `fn add(a: int, b: int) -> int { a + b }` (last expression is returned).
- `match` is exhaustive and supports `|` alternatives and `if` guards.
- Pipe operator `|>`: `xs |> list_filter(_, |x| x > 0) |> list_map(_, |x| x * 2)`.

## Elm Web Apps (`std/app`, `std/ui`, `std/kit`)

- `app_run("#app", init_model, update, view)` or `app_run_fx(..., effect)`.
- HTML: `import "std/tag" as tag` and `import "std/html" as html` (alias required). `tag.p() |> html.text(_, "Hello")`. After a dot, `html.for` and `html.as` are names.
- `std/kit`: accessible HTML5 components (`kit_start()`, `kit_title`, `kit_card`, `kit_button`, `kit_html`, etc.).
- `std/router`: `router_resolve`, `router_parse_url`, `router_push`, `router_on_popstate`, `route_guard`.
- `std/shell`: micro-frontend shell communication (`[shell]` + `[[modules]]` in `rt.toml`).

## Commands

- `rtplus new my_app [--lang en|es]`
- `rtplus dev` / `rtplus test` / `rtplus check` / `rtplus build` / `rtplus prerender` / `rtplus error <code>`
- `rtplus guide <module>` for any `std/*` module (`app`, `ui`, `tag`, `html`, `kit`, `router`, `shell`, `form`, `table`, `api`, `auth`, `http`, `ws`, `json`, `task`, `gpu`, `decimal`, `date`, `format`, `i18n`, `csv`, `file`, `storage`, `canvas`, `map`, `list`, `text`, `math`, `time`, `ref`, `report`).
