# Elementos

Generado por [`generar.py`](generar.py). No lo edites a mano.

107 elementos, uno por función de `std/tag`.

| Función | Contenido | Padres | Exige | Conviene | Atributos propios |
|---|---|---|---|---|---|
| `tag.a` | lo que admita su padre, texto. Sin interactivos, `a` dentro |  |  | `href` | `download`, `href`, `hreflang`, `ping`, `referrerpolicy`, `rel`, `target`, `type` |
| `tag.abbr` | frase, texto |  |  |  |  |
| `tag.address` | flujo, texto. Sin encabezados, secciones, `address`, `header`, `footer` dentro |  |  |  |  |
| `tag.area` | Nada |  |  | `alt` | `alt`, `coords`, `download`, `href`, `ping`, `referrerpolicy`, `rel`, `shape`, `target` |
| `tag.article` | flujo, texto |  |  |  |  |
| `tag.aside` | flujo, texto |  |  |  |  |
| `tag.audio` | lo que admita su padre, `source`, `track`, texto. Sin `audio`, `video` dentro |  |  |  | `autoplay`, `controls`, `controlslist`, `crossorigin`, `disableremoteplayback`, `loading`, `loop`, `muted`, `preload`, `src` |
| `tag.b` | frase, texto |  |  |  |  |
| `tag.bdi` | frase, texto |  |  |  |  |
| `tag.bdo` | frase, texto |  | `dir` |  |  |
| `tag.blockquote` | flujo, texto |  |  |  | `cite` |
| `tag.br` | Nada |  |  |  |  |
| `tag.button` | frase, `selectedcontent`, texto. Sin interactivos dentro |  |  |  | `command`, `commandfor`, `disabled`, `form`, `formaction`, `formenctype`, `formmethod`, `formnovalidate`, `formtarget`, `name`, `popovertarget`, `popovertargetaction`, `type`, `value` |
| `tag.canvas` | lo que admita su padre, texto |  |  |  | `height`, `width` |
| `tag.caption` | flujo, texto. Sin `table` dentro | `table` |  |  |  |
| `tag.cite` | frase, texto |  |  |  |  |
| `tag.code` | frase, texto |  |  |  |  |
| `tag.col` | Nada | `colgroup` |  |  | `span` |
| `tag.colgroup` | `col`, `template` | `table` |  |  | `span` |
| `tag.data` | frase, texto |  | `value` |  | `value` |
| `tag.datalist` | frase, `option`, texto |  |  |  |  |
| `tag.dd` | flujo, texto | `dl`, `div` |  |  |  |
| `tag.del` | lo que admita su padre, texto |  |  |  | `cite`, `datetime` |
| `tag.details` | flujo, `summary`, texto |  |  |  | `name`, `open` |
| `tag.dfn` | frase, texto. Sin `dfn` dentro |  |  |  |  |
| `tag.dialog` | flujo, texto |  |  |  | `closedby`, `open` |
| `tag.div` | flujo, `dt`, `dd`, `option`, `optgroup`, `legend`, texto |  |  |  |  |
| `tag.dl` | `dt`, `dd`, `div`, `template` |  |  |  |  |
| `tag.dt` | flujo, texto. Sin encabezados, secciones, `header`, `footer` dentro | `dl`, `div` |  |  |  |
| `tag.em` | frase, texto |  |  |  |  |
| `tag.embed` | Nada |  |  |  | `height`, `src`, `type`, `width` |
| `tag.fieldset` | flujo, `legend`, texto |  |  |  | `disabled`, `form`, `name` |
| `tag.figcaption` | flujo, texto | `figure` |  |  |  |
| `tag.figure` | flujo, `figcaption`, texto |  |  |  |  |
| `tag.footer` | flujo, texto. Sin `header`, `footer` dentro |  |  |  |  |
| `tag.form` | flujo, texto. Sin `form` dentro |  |  |  | `accept-charset`, `action`, `autocomplete`, `enctype`, `method`, `name`, `novalidate`, `rel`, `target` |
| `tag.h1` | frase, texto |  |  |  |  |
| `tag.h2` | frase, texto |  |  |  |  |
| `tag.h3` | frase, texto |  |  |  |  |
| `tag.h4` | frase, texto |  |  |  |  |
| `tag.h5` | frase, texto |  |  |  |  |
| `tag.h6` | frase, texto |  |  |  |  |
| `tag.header` | flujo, texto. Sin `header`, `footer` dentro |  |  |  |  |
| `tag.hgroup` | `h1`, `h2`, `h3`, `h4`, `h5`, `h6`, `p`, `template` |  |  |  |  |
| `tag.hr` | Nada |  |  |  |  |
| `tag.i` | frase, texto |  |  |  |  |
| `tag.iframe` | Nada |  |  | `title` | `allow`, `allowfullscreen`, `height`, `loading`, `name`, `referrerpolicy`, `sandbox`, `src`, `width` |
| `tag.img` | Nada |  | `src` o `srcset` | `alt` | `alt`, `controls`, `crossorigin`, `decoding`, `elementtiming`, `fetchpriority`, `height`, `ismap`, `loading`, `referrerpolicy`, `sizes`, `src`, `srcset`, `usemap`, `width` |
| `tag.input` | Nada |  |  |  | `accept`, `alpha`, `alt`, `autocomplete`, `capture`, `checked`, `colorspace`, `dirname`, `disabled`, `form`, `formaction`, `formenctype`, `formmethod`, `formnovalidate`, `formtarget`, `height`, `list`, `max`, `maxlength`, `min`, `minlength`, `multiple`, `name`, `pattern`, `placeholder`, `popovertarget`, `popovertargetaction`, `readonly`, `required`, `size`, `src`, `step`, `switch`, `type`, `value`, `webkitdirectory`, `width` |
| `tag.ins` | lo que admita su padre, texto |  |  |  | `cite`, `datetime` |
| `tag.kbd` | frase, texto |  |  |  |  |
| `tag.label` | frase, texto. Sin `label` dentro |  |  |  | `for` |
| `tag.legend` | frase, encabezados, texto | `fieldset`, `optgroup` |  |  |  |
| `tag.li` | flujo, texto | `ol`, `ul`, `menu` |  |  | `value` |
| `tag.link` | Nada |  | `rel` o `itemprop`; `href` o `imagesrcset` |  | `as`, `blocking`, `color`, `crossorigin`, `disabled`, `fetchpriority`, `href`, `hreflang`, `imagesizes`, `imagesrcset`, `integrity`, `media`, `referrerpolicy`, `rel`, `sizes`, `type` |
| `tag.main` | flujo, texto |  |  |  |  |
| `tag.map` | lo que admita su padre, `area`, texto |  | `name` |  | `name` |
| `tag.mark` | frase, texto |  |  |  |  |
| `tag.menu` | `li`, `template` |  |  |  |  |
| `tag.meta` | Nada |  | `name` o `itemprop`; `content` |  | `content`, `media`, `name` |
| `tag.meter` | frase, texto. Sin `meter` dentro |  | `value` |  | `high`, `low`, `max`, `min`, `optimum`, `value` |
| `tag.nav` | flujo, texto |  |  |  |  |
| `tag.noscript` | lo que admita su padre, texto. Sin `noscript` dentro |  |  |  |  |
| `tag.object` | lo que admita su padre, texto |  | `data` |  | `data`, `form`, `height`, `name`, `type`, `width` |
| `tag.ol` | `li`, `template` |  |  |  | `reversed`, `start`, `type` |
| `tag.optgroup` | `option`, `legend`, `div`, `noscript`, `template` | `select`, `div` |  | `label` | `disabled`, `label` |
| `tag.option` | frase, `div`, texto | `select`, `datalist`, `optgroup`, `div` |  |  | `disabled`, `label`, `selected`, `value` |
| `tag.output` | frase, texto |  |  |  | `for`, `form`, `name` |
| `tag.p` | frase, texto |  |  |  |  |
| `tag.picture` | `source`, `img`, `template` |  |  |  |  |
| `tag.pre` | frase, texto |  |  |  |  |
| `tag.progress` | frase, texto. Sin `progress` dentro |  |  |  | `max`, `value` |
| `tag.q` | frase, texto |  |  |  | `cite` |
| `tag.rp` | texto | `ruby` |  |  |  |
| `tag.rt` | frase, texto | `ruby` |  |  |  |
| `tag.ruby` | frase, `rt`, `rp`, texto |  |  |  |  |
| `tag.s` | frase, texto |  |  |  |  |
| `tag.samp` | frase, texto |  |  |  |  |
| `tag.search` | flujo, texto |  |  |  |  |
| `tag.section` | flujo, texto |  |  |  |  |
| `tag.select` | `option`, `optgroup`, `hr`, `button`, `div`, `noscript`, `template` |  |  |  | `autocomplete`, `disabled`, `form`, `multiple`, `name`, `required`, `size`, `value` |
| `tag.selectedcontent` | Nada | `button` |  |  |  |
| `tag.slot` | lo que admita su padre, texto |  |  |  | `name` |
| `tag.small` | frase, texto |  |  |  |  |
| `tag.source` | Nada | `picture`, `video`, `audio` | `src` o `srcset` |  | `height`, `media`, `sizes`, `src`, `srcset`, `type`, `width` |
| `tag.span` | frase, texto |  |  |  |  |
| `tag.strong` | frase, texto |  |  |  |  |
| `tag.style` | texto |  |  |  | `blocking`, `media` |
| `tag.sub` | frase, texto |  |  |  |  |
| `tag.summary` | frase, encabezados, texto | `details` |  |  |  |
| `tag.sup` | frase, texto |  |  |  |  |
| `tag.table` | `caption`, `colgroup`, `thead`, `tbody`, `tfoot`, `tr`, `template` |  |  |  |  |
| `tag.tbody` | `tr`, `template` | `table` |  |  |  |
| `tag.td` | flujo, texto | `tr` |  |  | `colspan`, `headers`, `rowspan` |
| `tag.template` | flujo, metadatos, frase, `li`, `tr`, `td`, `th`, `option`, `dt`, `dd`, `col`, texto |  |  |  | `for`, `shadowrootclonable`, `shadowrootcustomelementregistry`, `shadowrootdelegatesfocus`, `shadowrootmode`, `shadowrootserializable`, `shadowrootslotassignment` |
| `tag.textarea` | texto |  |  |  | `autocomplete`, `cols`, `dirname`, `disabled`, `form`, `maxlength`, `minlength`, `name`, `placeholder`, `readonly`, `required`, `rows`, `value`, `wrap` |
| `tag.tfoot` | `tr`, `template` | `table` |  |  |  |
| `tag.th` | flujo, texto. Sin encabezados, secciones, `header`, `footer` dentro | `tr` |  |  | `abbr`, `colspan`, `headers`, `rowspan`, `scope` |
| `tag.thead` | `tr`, `template` | `table` |  |  |  |
| `tag.time` | frase, texto |  |  |  | `datetime` |
| `tag.tr` | `td`, `th`, `template` | `table`, `thead`, `tbody`, `tfoot` |  |  |  |
| `tag.track` | Nada | `audio`, `video` | `src` |  | `default`, `kind`, `label`, `src`, `srclang` |
| `tag.u` | frase, texto |  |  |  |  |
| `tag.ul` | `li`, `template` |  |  |  |  |
| `tag.var` | frase, texto |  |  |  |  |
| `tag.video` | lo que admita su padre, `source`, `track`, texto. Sin `audio`, `video` dentro |  |  |  | `autoplay`, `controls`, `controlslist`, `crossorigin`, `disablepictureinpicture`, `disableremoteplayback`, `height`, `loading`, `loop`, `muted`, `playsinline`, `poster`, `preload`, `src`, `width` |
| `tag.wbr` | Nada |  |  |  |  |

## No se ofrecen

| Etiqueta | Motivo |
|---|---|
| `html` | Va en la plantilla de la página |
| `head` | Va en la plantilla de la página |
| `body` | Va en la plantilla de la página |
| `base` | Cambia las direcciones de toda la página y RT+ no lo permite |
| `title` | Usa `page_title`, de `std/app` |
| `script` | Ejecuta código y RT+ no lo permite; las bibliotecas de JavaScript van en `[js]` de `rt.toml` |
| `acronym` | Obsoleta. En su lugar, `abbr` |
| `big` | Obsoleta. En su lugar, CSS `font-size` |
| `center` | Obsoleta. En su lugar, CSS `text-align` |
| `dir` | Obsoleta. En su lugar, `ul` |
| `font` | Obsoleta. En su lugar, CSS |
| `frame` | Obsoleta. En su lugar, `iframe` |
| `frameset` | Obsoleta. En su lugar, `iframe` |
| `marquee` | Obsoleta. En su lugar, CSS `animation` |
| `nobr` | Obsoleta. En su lugar, CSS `white-space` |
| `noembed` | Obsoleta. En su lugar, `object` |
| `noframes` | Obsoleta. En su lugar, `iframe` |
| `param` | Obsoleta. En su lugar, `object` |
| `plaintext` | Obsoleta. En su lugar, `pre` |
| `rb` | Obsoleta. En su lugar, `ruby` |
| `rtc` | Obsoleta. En su lugar, `ruby` |
| `strike` | Obsoleta. En su lugar, `s` |
| `tt` | Obsoleta. En su lugar, `code` |
| `xmp` | Obsoleta. En su lugar, `pre` |

## Diferencias entre MDN y el estándar

Se admite lo del estándar y, de lo que solo está en MDN, lo que recoge `SOLO_MDN`.

| Elemento | Atributo | Dónde está |
|---|---|---|
| `audio` | `loading` | solo estándar |
| `dl` | `compact` | solo MDN |
| `iframe` | `credentialless` | solo MDN |
| `img` | `controls` | solo estándar |
| `input` | `alpha` | solo estándar |
| `input` | `colorspace` | solo estándar |
| `input` | `switch` | solo estándar |
| `li` | `type` | solo MDN |
| `link` | `target` | solo MDN |
| `link` | `color` | solo estándar |
| `menu` | `compact` | solo MDN |
| `template` | `for` | solo estándar |
| `template` | `shadowrootslotassignment` | solo estándar |
| `ul` | `compact` | solo MDN |
| `ul` | `type` | solo MDN |
| `video` | `loading` | solo estándar |
