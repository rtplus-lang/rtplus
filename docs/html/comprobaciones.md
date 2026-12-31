# Qué se comprueba

## Error o aviso

| | Cuándo |
|---|---|
| **Error** | El estándar lo prohíbe, o el navegador haría otra cosa que la escrita |
| **Aviso** | Es HTML válido, pero casi siempre es un descuido |
| **Nada** | No se puede saber |

Un aviso para la compilación con el [modo estricto](../manual/05-comandos.md#modo-estricto), como los demás. Por eso **un aviso falso es peor que uno que falta**: ante la duda, no se avisa.

Cada mensaje dice qué pasa y, en la nota, qué hacer. En español e inglés.

## Errores

| Id | Qué | Ejemplo |
|---|---|---|
| E1 | El elemento no tiene ese atributo | `tag.span() \|> html.href(_, …)` |
| E2 | Valor fuera de la lista | `html.type(_, "emial")`: «¿querías decir `email`?» |
| E3 | Número fuera de rango | `html.colspan(_, 0)` |
| E4 | Valor mal formado | `id` vacío o con espacios, dirección vacía donde no puede estarlo, idioma imposible |
| E5 | El elemento no admite contenido | `tag.br() \|> html.text(_, …)` |
| E6 | Ese hijo no puede ir ahí | `tag.p()` con un `tag.div()` dentro: el navegador cierra el párrafo antes |
| E7 | Ese descendiente no puede estar, a ninguna profundidad | Un botón dentro de un enlace, un formulario dentro de otro |
| E8 | Orden o cantidad | `summary` que no es el primero, dos `caption` |
| E9 | Falta un atributo obligatorio | `tag.img()` sin `src` ni `srcset` |
| E10 | Atributos que no pueden ir juntos | `target` en un `a` sin `href`; `checked` en un `input` de tipo `email` |
| E11 | `text` y `children` en la misma cadena | |
| E12 | Dos `id` iguales en la misma vista | Solo si los dos están escritos en el código y pueden aparecer a la vez |
| E13 | Etiqueta o atributo que RT+ no ofrece | `tag.center()`: «está obsoleta; usa CSS `text-align`» |
| E14 | `aria` o `role` que no existe, o valor que no admite | `html.aria(_, "expandido", …)` |

## Avisos

| Id | Qué | Por qué |
|---|---|---|
| A1 | `a` sin `href` | No se puede pulsar con el teclado. Para una acción, `button` |
| A2 | `img` o `area` sin `alt` | Con `""` si es decorativa |
| A3 | `iframe` sin `title`, `optgroup` sin `label` | No tienen nombre para un lector de pantalla |
| A4 | `button` sin `type` dentro de un `form` | Envía el formulario al pulsarlo |
| A5 | El mismo atributo dos veces en una cadena | El primero se pierde |
| A6 | Enlace, botón o encabezado vacío | Sin texto, sin hijos y sin `aria-label` |
| A7 | `tabindex` mayor que 0 | Rompe el orden del teclado |
| A8 | `role` igual al que ya tiene el elemento | Sobra. En `ul` y `ol` no se avisa: Safari olvida que son listas si el CSS les quita la viñeta |
| A9 | `html.attr` con un nombre que no es de HTML, sin `data-` | En un elemento propio no se avisa |

## Cuándo se sabe

El compilador sigue los elementos por el código, sin ejecutarlo:

| Escrito así | ¿Se comprueba? |
|---|---|
| Una cadena, con los hijos en una lista | Sí |
| Un hijo dentro de `if` o `match` | Sí, cada rama por separado |
| Un `let` que guarda un elemento o una lista | Sí |
| Una función del programa que devuelve un elemento | Sí: se mira qué etiquetas puede devolver |
| `list_map(xs, fila)`, `list_concat`, `list_add` | Sí |
| Un parámetro: `fn caja(hijos: [VNode])` | No |
| Un elemento hecho con `std/ui` | No |
| Un valor que no está escrito, como `html.type(_, x)` | Solo su tipo |

Lo que no se sabe no da error ni aviso.

**Cuándo falta un atributo.** E9, E10 y los avisos por ausencia esperan a que el elemento esté terminado: cuando es hijo de otro, o cuando ya tiene texto o hijos. Así, una función puede devolver `tag.img()` para que otra le ponga el `src`.

**Contenido transparente.** Elementos como `a`, `ins` o `map` admiten lo que admita su padre. Sus hijos se comprueban al colocarlos en él.

## Lo demás, al ejecutar

`rtplus test` y `rtplus prerender` tienen la página entera. Al acabar de dibujar comprueban E1 a E10, E12 y E14 con las mismas reglas, también en lo hecho con `std/ui`.

- Son avisos y no detienen nada: una página que ya funcionaba no puede dejar de compilar. Con `--strict`, detienen la orden.
- Cada uno dice la ruta hasta el elemento: `main > p > div`. No hay línea, porque en la página dibujada ya no se sabe.
- El mismo problema en varios elementos iguales sale una vez, con cuántas veces aparece.
- En el navegador no se comprueba nada, para no añadir peso.
