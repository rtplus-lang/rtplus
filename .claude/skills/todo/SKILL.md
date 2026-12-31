---
name: todo
description: Cómo crear, escribir, actualizar y borrar los documentos de docs/todo, donde se guardan los problemas de diseño pendientes. Úsala cuando se pida anotar un problema, una mejora o un pendiente, al tocar cualquier archivo de docs/todo y al terminar de resolver uno.
---

# Pendientes en `docs/todo`

Cada archivo de `docs/todo` expone **un problema de diseño sin resolver**. No receta la solución.

Un documento atado a una solución caduca cuando se cambia de idea, aunque el problema siga ahí. Si describe el problema, solo caduca cuando el problema desaparece. La solución se debate al abordarlo.

## Nombre

- `docs/todo/NNN.md`, con tres cifras: `000.md`, `001.md`, `002.md`…
- Uno nuevo toma el número siguiente al más alto usado, contando los borrados: `git log --all --name-only --format= -- docs/todo`. Si alguno no llegó a tener commit, no saldrá ahí.
- Los huecos no se rellenan ni se renumera: el número puede estar citado en otro sitio.
- El número no indica prioridad.
- La primera línea es `# NNN.` y el problema en una frase, como lo contaría quien lo sufre.

| No | Sí |
|---|---|
| Añadir `ui_attrs` | Describir un elemento obliga a elegir la función según lo que lleva |
| Operador `?` | Pasar un error hacia arriba ocupa más que el trabajo |

## Antes de escribir

1. **Mira si ya está.** Si es el mismo problema, amplía ese documento.
2. **Reprodúcelo.** Ejecuta el ejemplo y copia la salida real. No escribas de memoria qué hace el compilador.
3. **Mide lo que afirmes.** «129 campos en `src/std`», no «muchos campos». Si no se puede medir, dilo.
4. **Busca el problema de fondo.** Pregunta por qué molesta hasta que la respuesta no sea «falta la función X». Un síntoma suele venir con otros: júntalos si tienen la misma causa, y sepáralos si no.

## Partes

Usa solo las que aporten algo, en este orden:

| Parte | Qué cuenta |
|---|---|
| **El problema** | Qué intenta hacer alguien y con qué se topa, con un ejemplo corto |
| **La prueba** o **A quién afecta** | Datos medidos, casos reales, cuándo ocurre |
| **La tensión de fondo** | Qué dos cosas buenas chocan, y por qué no es trivial |
| **Qué hay hoy** | Cómo se esquiva y qué cuesta esquivarlo |
| **Condiciones** | Lo que cualquier solución debe respetar |
| **Resuelto cuando** | Lista `- [ ]` de lo que notaría quien usa el proyecto |

«El problema» y «Resuelto cuando» van siempre.

## Qué no poner

- La solución: nada de «propongo», nombres de funciones nuevas, sintaxis inventada ni archivos que tocar.
- Una casilla de «Resuelto cuando» que solo se cumpla con una solución concreta. «Existe `option_or`» no; «un proyecto no necesita escribir sus propias ayudas» sí.
- Decisiones, historial o fechas.

El código que alguien probaría de forma natural y no funciona sí puede ir: muestra lo que espera, no lo que hay que hacer.

Si no está claro que el problema importe, escríbelo: es parte de la descripción.

**Comprobación:** imagina que se elige una solución distinta de la que tienes en mente. Si habría que cambiar el documento, todavía receta.

## Estilo

- En español, con frases cortas y sin suponer que quien lee conoce el código por dentro.
- Un documento por problema. Si pasa de una página, quizá son dos.
- Enlaces relativos: `../manual/08-el-lenguaje.md`.

## Al resolverlo

El archivo **se borra en el mismo cambio que resuelve el problema**. No se marca como hecho ni se archiva.

1. Comprueba cada punto de «Resuelto cuando». Si falta alguno, no lo borres: deja escrito solo lo que queda.
2. Salva lo que siga siendo útil. Lo que deba saber quien usa el proyecto va al manual; lo que afecte a otro pendiente, a su documento.
3. Busca quién lo cita, `grep -rnw NNN docs --include=*.md`, y arregla esas menciones.
4. Borra el archivo.

Bórralo también si el problema deja de existir por otro motivo o se decide no resolverlo, pero en ese segundo caso pregunta antes.

## Plantilla

````markdown
# NNN. El problema en una frase

## El problema

Qué intenta hacer alguien y qué pasa.

```rust
// ejemplo mínimo, ejecutado
```

## La prueba

## La tensión de fondo

## Qué hay hoy

## Condiciones

## Resuelto cuando

- [ ] Algo que notaría quien usa el proyecto.
````
