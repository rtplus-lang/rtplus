# RT+ para Zed

Para archivos `.rt`:

- colores, sangría y corchetes;
- esquema del archivo (`Ctrl+Shift+O`) con funciones, structs, enums, constantes y pruebas;
- errores subrayados mientras escribes;
- autocompletado, tipo o firma al pasar el ratón e ir a la definición (`F12`);
- formato con `Ctrl+Shift+I`.

En macOS, usa `Cmd` en lugar de `Ctrl`.

## Instalar

La extensión no está publicada: se instala desde esta carpeta, como extensión de desarrollo. Hace falta:

- **Zed** actualizado. Está probada con la versión 1.33.
- **Rust instalado con [rustup](https://rustup.rs)**. Zed compila la extensión en tu equipo y añade solo lo que le falte.
- **Acceso al repositorio por SSH**, porque Zed descarga de GitHub la gramática. Compruébalo con `git ls-remote ssh://git@github.com/jorgehc1/rtplus`.
- **El programa `rtplus`**. Se busca en el `PATH`, en `~/.local/bin` y en `~/.cargo/bin`.

Después:

1. En Zed, abre la paleta de comandos (`Ctrl+Shift+P`) y elige **zed: install dev extension**.
2. Elige la carpeta `editors/zed` del repositorio.
3. Espera a que compile. La primera vez descarga unas herramientas y tarda alrededor de un minuto.
4. Abre un archivo `.rt`. Abajo a la derecha debe poner **RT+**.

Si algo falla, **zed: open log** muestra la causa.

## Ajustes

En los ajustes de Zed (**zed: open settings file**). Zed no da formato al guardar si no se lo pides:

```json
{
  "languages": {
    "RT+": { "format_on_save": "on" }
  },
  "lsp": {
    "rtplus": { "binary": { "path": "/otra/ruta/rtplus" } }
  }
}
```

La parte de `lsp` solo hace falta si `rtplus` está en otro sitio. Si pones también `arguments`, incluye `"lsp"`.

Si actualizas `rtplus`, ejecuta **editor: restart language server**. Si reinstalas la extensión y no aparecen los errores, cierra y abre Zed.

## Límites

- Los errores de un archivo importado se actualizan al volver a editar el que lo importa.
- No se puede ir a la definición de los módulos `std/*`: van dentro del compilador.
- El autocompletado de campos necesita el tipo escrito: `let p: Punto = ...` o `|p: Punto| ...`.

## Cambiar la extensión

| Quiero cambiar... | Mira en... |
|---|---|
| Colores, sangría, corchetes o esquema | `languages/rtplus/*.scm` |
| Cómo se busca y arranca `rtplus` | `src/lib.rs` |
| La sintaxis que se reconoce | [`../tree-sitter-rtplus`](../tree-sitter-rtplus/README.md) |

Para ver el cambio, instala otra vez la extensión con los mismos pasos.

Zed no usa la gramática de tu carpeta, sino la del commit `rev` de `extension.toml`. Tras cambiarla, súbela a GitHub y actualiza `rev`. Para probarla antes de subirla, haz un commit local y pon, sin guardarlo en Git, `repository = "file:///ruta/a/rtplus"` y el `rev` de ese commit. Borra también `editors/zed/grammars/`, que Zed crea al instalar.
