# Manual de usuario de RT+

RT+ es un lenguaje pequeño, con tipos estáticos, que compila a WebAssembly. Este manual explica cómo usarlo para hacer aplicaciones web. No hace falta saber Rust ni WebAssembly. Si nunca has programado, empieza por [Empezar desde cero](21-empezar-desde-cero.md).

RT+ es multiparadigma, con preferencia por la programación funcional: los datos no cambian, la pantalla se describe a partir del estado y los bucles con variables que cambian se quedan dentro de una función. [Qué estilo usar](08-el-lenguaje.md#qué-estilo-usar) lo resume.

## Contenido

**Si nunca has programado, o trabajas con una IA**

- [21. Empezar desde cero](21-empezar-desde-cero.md): la terminal, la instalación y tu primera página, sin dar nada por sabido
- [22. Programar con ayuda de una IA](22-programar-con-ia.md): qué darle, cómo pedir, peticiones para copiar y qué revisar

**Aprender**, en este orden

- [12. Aprender RT+: por dónde empezar](12-aprender-rtplus.md): qué es, las ideas que cambian y una ruta por etapas. **Empieza aquí si ya programas**
- [1. Instalación y primer hola mundo](01-instalacion-y-hola-mundo.md)
- [8. El lenguaje](08-el-lenguaje.md): tipos, `struct`, `enum`, `match`, errores, listas, genéricos y módulos
- [13. Si vienes de JavaScript, PHP o Python](13-desde-otros-lenguajes.md): equivalencias y diferencias
- [15. Ejercicios](15-ejercicios.md): nueve, con pruebas y solución
- [2. Tutorial: una lista de tareas](02-tutorial-lista-de-tareas.md)
- [3. Modelo, mensajes y vista](03-estado-y-render.md)
- [9. Tutorial: una app de gastos](09-tutorial-gastos.md): dos páginas, formulario, tabla y datos guardados

**Resolver dudas**

- [14. Errores comunes al empezar](14-errores-comunes.md): el mensaje, la causa y el arreglo
- [6. Solución de problemas y límites conocidos](06-problemas-y-limites.md)
- [16. Glosario](16-glosario.md)

**Consultar**

- [4. Referencia de la biblioteca estándar](04-referencia-std.md)
- [5. Comandos](05-comandos.md)
- [7. Aplicaciones de gestión](07-aplicaciones-de-gestion.md): acceso, API, formularios, tablas, permisos, idiomas, archivos y componentes, también con estado propio
- [Manual Técnico completo](../manual-tecnico.md) ([PDF](../Manual-Tecnico-RT+.pdf)): arquitectura del compilador, Wasm 3.0, WIT, micro-frontends, OWASP, SSR y tooling
- [10. Qué WebAssembly usa RT+](10-webassembly.md): características de cada modo y navegadores mínimos
- [11. CSS y RT+](11-css-y-rtplus.md): qué va en cada lado, nombres de clases, temas, valores calculados, Tailwind y otras librerías, y CSP
- [17. Usar bibliotecas de JavaScript](17-bibliotecas-de-javascript.md): mapas, gráficos y otras que RT+ no tiene
- [18. Uso avanzado](18-uso-avanzado.md): dividir una aplicación en módulos, usar un módulo fuera del navegador, `std/dom`, `cmd_*`, `std/http` y los nombres anteriores
- [19. Chuleta rápida](19-chuleta.md): sintaxis, tipos, `std/app`, `json struct` y comandos en una página
- [20. Recetas prácticas](20-recetas.md): formularios con API, tablas con CSV, workers (`std/task`) y piezas (`std/part`)

## Versión en PDF y otros documentos

- [Manual completo en PDF (`Como-programar-en-RT+.pdf`)](Como-programar-en-RT+.pdf): edición en formato libro generada desde estos capítulos con `python3 docs/manual/build_pdf.py`.
- [Especificación del lenguaje](../spec.md): sintaxis, tipos y ABI.
- [Ejemplos](../../examples/): aplicaciones completas del repositorio.

Los ejemplos de este manual se compilaron y ejecutaron con `rtplus` 0.2.0, Node.js 24 y Google Chrome.
