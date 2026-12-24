# Gramática Tree-sitter de RT+

La usa la [extensión de Zed](../zed/README.md) para los colores, la sangría y el esquema. Sirve también para otros editores con Tree-sitter.

`grammar.js` describe la sintaxis y `src/scanner.c` resuelve lo que depende de los saltos de línea. El resto de `src/` se genera y también va en Git, porque Zed lo compila sin generar nada.

Acepta algo más que el compilador: los errores los explica `rtplus lsp`.

## Al cambiar la sintaxis de RT+

`src/lexer.rs` y `src/parser.rs` mandan. Si cambian:

1. Cambia `grammar.js` y añade un ejemplo en `test/corpus/`.
2. En esta carpeta, con Node.js 22 o posterior:

   ```bash
   npm ci
   npm run generate
   npm test
   ```

   `npm test` lee también todos los `.rt` del repositorio y los módulos `std/*` de `src/loader.rs`.
3. Si hay palabras o nodos nuevos, añádelos a `../zed/languages/rtplus/highlights.scm`.
4. Sube el cambio y escribe su commit en `rev`, en `../zed/extension.toml`.
