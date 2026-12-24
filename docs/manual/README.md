# Manual de usuario de RT+

RT+ es un lenguaje pequeño, con tipos estáticos, que compila a WebAssembly. Este manual explica cómo usarlo para hacer aplicaciones web. No hace falta saber Rust ni WebAssembly; sí ayuda conocer HTML y algo de programación.

RT+ es multiparadigma, con preferencia por la programación funcional: los datos no cambian, la pantalla se describe a partir del estado y los bucles con variables que cambian se quedan dentro de una función. [Qué estilo usar](08-el-lenguaje.md#qué-estilo-usar) lo resume.

## Contenido

1. [Instalación y primer hola mundo](01-instalacion-y-hola-mundo.md)
2. [Tutorial: una lista de tareas](02-tutorial-lista-de-tareas.md)
3. [Modelo, mensajes y vista](03-estado-y-render.md)
4. [Referencia de la biblioteca estándar](04-referencia-std.md)
5. [Comandos](05-comandos.md)
6. [Solución de problemas y límites conocidos](06-problemas-y-limites.md)
7. [Aplicaciones de gestión](07-aplicaciones-de-gestion.md): acceso, API, formularios, tablas, permisos, idiomas, archivos y componentes
8. [El lenguaje en 15 minutos](08-el-lenguaje.md): qué estilo usar, tipos, funciones, `struct`, `enum`, listas y bucles
9. [Tutorial: una app de gastos](09-tutorial-gastos.md): dos páginas, formulario, tabla y datos guardados
10. [Qué WebAssembly usa RT+](10-webassembly.md): características de cada modo y navegadores mínimos
11. [CSS y RT+](11-css-y-rtplus.md): qué va en cada lado, nombres de clases, temas, valores calculados y CSP

Si empiezas de cero, lee en este orden: 1, 8, 2, 3 y 9. Los demás son de consulta.

## Otros documentos

- [Especificación del lenguaje](../spec.md): sintaxis, tipos y ABI.
- [Ejemplos](../../examples/): aplicaciones completas del repositorio.

Los ejemplos de este manual se compilaron y ejecutaron con `rtplus` 0.1.0, Node.js 24 y Google Chrome.
