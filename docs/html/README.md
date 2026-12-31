# HTML en RT+: `std/tag` y `std/html`

Diseño de cómo RT+ describe HTML. Cubre el estándar completo y convierte los errores de HTML en errores o avisos al compilar.

```rust
import "std/html" as html
import "std/tag" as tag

tag.a()
    |> html.href(_, "https://example.com")
    |> html.children(_, [
        html.text("Example"),
        tag.span() |> html.text(_, "Span"),
        html.text("End"),
    ])
```

`tag` crea elementos y `html` los completa. Todo son funciones que reciben un elemento y devuelven otro: no hay métodos, ni un parámetro que cambie de sitio según la etiqueta.

## Documentos

| Documento | Qué decide |
|---|---|
| [api.md](api.md) | Cómo se escribe: nombres, valores, texto, hijos, eventos |
| [comprobaciones.md](comprobaciones.md) | Qué es error, qué es aviso y qué no se puede saber al compilar |
| [compilador.md](compilador.md) | Cómo se hace: tabla, funciones generadas, comprobación y fusión |
| [plan.md](plan.md) | Fases, y qué tiene que cumplir cada una |
| [elementos.md](elementos.md), [atributos.md](atributos.md) | La tabla completa. Generados |
| [generar.py](generar.py) | De dónde sale la tabla |

## Decisiones

1. **Una tabla, un solo sitio.** Elementos, atributos, valores y reglas están en `src/html/estandar.rs`. De ahí salen las funciones, las comprobaciones, la ayuda del editor y estos documentos.
2. **MDN es la fuente.** El estándar de WHATWG completa lo que MDN no da como dato. No hay un RFC vigente: el último de HTML, el 2854, remite a W3C, que hoy remite a WHATWG.
3. **Las funciones se generan.** Son funciones normales de RT+, así que sirven con `|>`, como valor y en el editor. Lo especial es lo que el compilador sabe de ellas.
4. **Lo que se sabe al compilar se dice al compilar.** Lo que depende de los datos se comprueba en `rtplus test` y `rtplus prerender`, con la misma tabla.
5. **Una cadena cuesta lo mismo que escribir el `VNode` a mano.** El compilador la funde en una sola llamada.
6. **`std/ui` sigue igual.** Las dos dan `VNode` y se pueden mezclar. Un programa actual no cambia.

## Fuera de este diseño

- SVG y MathML. Se siguen escribiendo con `ui_el_attrs` y pueden ir dentro de cualquier elemento que admita contenido incrustado.
- `html`, `head`, `body`, `base`, `title` y `script`: van en la plantilla o pueden ejecutar código. El compilador explica qué usar.
- La llamada con punto, `tag.a().href(…)`.
