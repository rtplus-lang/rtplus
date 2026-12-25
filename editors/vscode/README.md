# rt+ para VS Code

Para archivos `.rt`:

- colores;
- errores y avisos subrayados mientras escribes, con la ayuda del compilador;
- arreglos rápidos (`Ctrl+.`): añadir `mut`, añadir el `import` de `std` que falta y corregir una errata;
- autocompletado, también tras `alias.` y tras una variable con tipo escrito;
- tipo o firma al pasar el ratón, con la explicación del manual en las funciones de `std`;
- ir a la definición (`F12`), también en otro archivo;
- formato al guardar.

## Instalar

Hace falta el programa `rtplus`. La extensión lo busca en el `PATH`, en `~/.local/bin` y en `~/.cargo/bin`; si está en otro sitio, escribe su ruta en el ajuste `rtplus.path`.

En esta carpeta:

```bash
npm ci
npm run package
code --install-extension rtplus.vsix
```

La extensión enseña lo que dice el `rtplus` instalado: si es antiguo, faltan avisos y arreglos. Si actualizas `rtplus`, ejecuta **rt+: Reiniciar el servidor de lenguaje** desde la paleta de comandos.

Para no dar formato al guardar, en los ajustes de VS Code:

```json
"[rtplus]": { "editor.formatOnSave": false }
```

## Límites

- Los errores de un archivo importado se actualizan al guardarlo, no mientras lo escribes.
- Los errores que están dentro de un archivo importado salen en su `import`, o en la primera línea si lo importa otro archivo. Sus avisos solo salen al abrirlo.
- No se puede ir a la definición de los módulos `std/*`: van dentro del compilador.
- Un archivo con errores de sintaxis no se formatea.
- El autocompletado de campos necesita el tipo escrito: `let p: Punto = ...` o `|p: Punto| ...`.

## Probar los cambios

```bash
npm test
```

Abre un VS Code aparte, con un perfil temporal, y comprueba cada función. Sin pantalla, `xvfb-run -a npm test`. Con `RTPLUS_VSIX=rtplus.vsix` prueba el paquete en vez de la carpeta.
