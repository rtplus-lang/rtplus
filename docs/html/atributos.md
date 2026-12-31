# Atributos, eventos y ARIA

Generado por [`generar.py`](generar.py). No lo edites a mano.

## De cada elemento

| Función | Valor | En |
|---|---|---|
| `html.abbr` | `str` | `th` |
| `html.accept` | `str` | `input` |
| `html.accept_charset` | `str`: `utf-8` | `form` |
| `html.action` | `str`, dirección no vacía | `form` |
| `html.allow` | `str` | `iframe` |
| `html.allowfullscreen` | `bool` | `iframe` |
| `html.alpha` | `bool` | `input` |
| `html.alt` | `str` | `area`, `img`, `input` |
| `html.as` | `str`: `audio-worklet`, `document`, `embed`, `fetch`, `font`, `image`, `json`, `object`, `paint-worklet`, `report`, `script`, `serviceworker`, `sharedworker`, `style`, `text`, `track`, `video`, `worker`, `xslt` | `link` |
| `html.autocomplete` | `str`: `on`, `off` | `form` |
| `html.autocomplete` | `str` | `input`, `select`, `textarea` |
| `html.autoplay` | `bool` | `audio`, `video` |
| `html.blocking` | `str`, separados por espacios: `render` | `link`, `style` |
| `html.capture` | `str`: `user`, `environment` | `input` |
| `html.checked` | `bool` | `input` |
| `html.cite` | `str`, dirección | `blockquote`, `del`, `ins`, `q` |
| `html.closedby` | `str`: `any`, `closerequest`, `none` | `dialog` |
| `html.color` | `str` | `link` |
| `html.colorspace` | `str`: `limited-srgb`, `display-p3` | `input` |
| `html.cols` | `int`, desde 1 | `textarea` |
| `html.colspan` | `int`, de 1 a 1000 | `td`, `th` |
| `html.command` | `str`: `toggle-popover`, `show-popover`, `hide-popover`, `close`, `request-close`, `show-modal` o uno propio que empiece por `--` | `button` |
| `html.commandfor` | `str`, un `id` | `button` |
| `html.content` | `str` | `meta` |
| `html.controls` | `bool` | `audio`, `img`, `video` |
| `html.controlslist` | `str`, separados por espacios: `nodownload`, `nofullscreen`, `noremoteplayback` | `audio`, `video` |
| `html.coords` | `str` | `area` |
| `html.crossorigin` | `str`: `anonymous`, `use-credentials` | `audio`, `img`, `link`, `video` |
| `html.data` | `str`, dirección no vacía | `object` |
| `html.datetime` | `str` | `del`, `ins`, `time` |
| `html.decoding` | `str`: `sync`, `async`, `auto` | `img` |
| `html.default` | `bool` | `track` |
| `html.dirname` | `str` | `input`, `textarea` |
| `html.disabled` | `bool` | `button`, `fieldset`, `input`, `link`, `optgroup`, `option`, `select`, `textarea` |
| `html.disablepictureinpicture` | `bool` | `video` |
| `html.disableremoteplayback` | `bool` | `audio`, `video` |
| `html.download` | `str` | `a`, `area` |
| `html.elementtiming` | `str` | `img` |
| `html.enctype` | `str`: `application/x-www-form-urlencoded`, `multipart/form-data`, `text/plain` | `form` |
| `html.fetchpriority` | `str`: `auto`, `high`, `low` | `img`, `link` |
| `html.for` | `str`, un `id` | `label` |
| `html.for` | `str` | `output`, `template` |
| `html.form` | `str`, un `id` | `button`, `fieldset`, `input`, `object`, `output`, `select`, `textarea` |
| `html.formaction` | `str`, dirección no vacía | `button`, `input` |
| `html.formenctype` | `str`: `application/x-www-form-urlencoded`, `multipart/form-data`, `text/plain` | `button`, `input` |
| `html.formmethod` | `str`: `get`, `post`, `dialog` | `button`, `input` |
| `html.formnovalidate` | `bool` | `button`, `input` |
| `html.formtarget` | `str`, `_blank`, `_self`, `_parent`, `_top` o un nombre | `button`, `input` |
| `html.headers` | `str` | `td`, `th` |
| `html.height` | `int`, desde 0 | `canvas`, `embed`, `iframe`, `img`, `input`, `object`, `source`, `video` |
| `html.high` | `float` | `meter` |
| `html.href` | `str`, dirección | `a`, `area` |
| `html.href` | `str`, dirección no vacía | `link` |
| `html.hreflang` | `str`, código de idioma | `a`, `link` |
| `html.imagesizes` | `str` | `link` |
| `html.imagesrcset` | `str` | `link` |
| `html.integrity` | `str` | `link` |
| `html.ismap` | `bool` | `img` |
| `html.kind` | `str`: `subtitles`, `captions`, `descriptions`, `chapters`, `metadata` | `track` |
| `html.label` | `str` | `optgroup`, `option`, `track` |
| `html.list` | `str`, un `id` | `input` |
| `html.loading` | `str`: `lazy`, `eager` | `audio`, `iframe`, `img`, `video` |
| `html.loop` | `bool` | `audio`, `video` |
| `html.low` | `float` | `meter` |
| `html.max` | `str` | `input` |
| `html.max` | `str` con un número | `meter`, `progress` |
| `html.maxlength` | `int`, desde 0 | `input`, `textarea` |
| `html.media` | `str` | `link`, `meta`, `source`, `style` |
| `html.method` | `str`: `get`, `post`, `dialog` | `form` |
| `html.min` | `str` | `input` |
| `html.min` | `str` con un número | `meter` |
| `html.minlength` | `int`, desde 0 | `input`, `textarea` |
| `html.multiple` | `bool` | `input`, `select` |
| `html.muted` | `bool` | `audio`, `video` |
| `html.name` | `str` | `button`, `details`, `fieldset`, `form`, `iframe`, `input`, `meta`, `object`, `output`, `select`, `slot`, `textarea` |
| `html.name` | `str`, un `id` | `map` |
| `html.novalidate` | `bool` | `form` |
| `html.open` | `bool` | `details`, `dialog` |
| `html.optimum` | `float` | `meter` |
| `html.pattern` | `str` | `input` |
| `html.ping` | `str` | `a`, `area` |
| `html.placeholder` | `str` | `input`, `textarea` |
| `html.playsinline` | `bool` | `video` |
| `html.popovertarget` | `str`, un `id` | `button`, `input` |
| `html.popovertargetaction` | `str`: `toggle`, `show`, `hide` | `button`, `input` |
| `html.poster` | `str`, dirección no vacía | `video` |
| `html.preload` | `str`: `none`, `metadata`, `auto` | `audio`, `video` |
| `html.readonly` | `bool` | `input`, `textarea` |
| `html.referrerpolicy` | `str`: `no-referrer`, `no-referrer-when-downgrade`, `origin`, `origin-when-cross-origin`, `same-origin`, `strict-origin`, `strict-origin-when-cross-origin`, `unsafe-url` | `a`, `area`, `iframe`, `img`, `link` |
| `html.rel` | `str`, separados por espacios: `alternate`, `author`, `bookmark`, `external`, `help`, `license`, `me`, `next`, `nofollow`, `noopener`, `noreferrer`, `opener`, `prev`, `privacy-policy`, `search`, `tag`, `terms-of-service` | `a`, `area`, `form` |
| `html.rel` | `str`, separados por espacios: `alternate`, `author`, `canonical`, `compression-dictionary`, `dns-prefetch`, `expect`, `help`, `icon`, `license`, `manifest`, `me`, `modulepreload`, `next`, `pingback`, `preconnect`, `prefetch`, `preload`, `prev`, `privacy-policy`, `search`, `stylesheet`, `terms-of-service`, `apple-touch-icon`, `mask-icon` | `link` |
| `html.required` | `bool` | `input`, `select`, `textarea` |
| `html.reversed` | `bool` | `ol` |
| `html.rows` | `int`, desde 1 | `textarea` |
| `html.rowspan` | `int`, de 0 a 65534 | `td`, `th` |
| `html.sandbox` | `str`, separados por espacios: `allow-downloads`, `allow-forms`, `allow-modals`, `allow-orientation-lock`, `allow-pointer-lock`, `allow-popups`, `allow-popups-to-escape-sandbox`, `allow-presentation`, `allow-same-origin`, `allow-scripts`, `allow-top-navigation`, `allow-top-navigation-by-user-activation`, `allow-top-navigation-to-custom-protocols` | `iframe` |
| `html.scope` | `str`: `row`, `col`, `rowgroup`, `colgroup` | `th` |
| `html.selected` | `bool` | `option` |
| `html.shadowrootclonable` | `bool` | `template` |
| `html.shadowrootcustomelementregistry` | `bool` | `template` |
| `html.shadowrootdelegatesfocus` | `bool` | `template` |
| `html.shadowrootmode` | `str`: `open`, `closed` | `template` |
| `html.shadowrootserializable` | `bool` | `template` |
| `html.shadowrootslotassignment` | `str`: `named`, `manual` | `template` |
| `html.shape` | `str`: `circle`, `default`, `poly`, `rect` | `area` |
| `html.size` | `int`, desde 1 | `input`, `select` |
| `html.sizes` | `str` | `img`, `link`, `source` |
| `html.span` | `int`, de 1 a 1000 | `col`, `colgroup` |
| `html.src` | `str`, dirección no vacía | `audio`, `embed`, `iframe`, `img`, `input`, `source`, `track`, `video` |
| `html.srclang` | `str`, código de idioma | `track` |
| `html.srcset` | `str` | `img`, `source` |
| `html.start` | `int` | `ol` |
| `html.step` | `str` | `input` |
| `html.switch` | `bool` | `input` |
| `html.target` | `str`, `_blank`, `_self`, `_parent`, `_top` o un nombre | `a`, `area`, `form` |
| `html.type` | `str` | `a`, `embed`, `link`, `object`, `source` |
| `html.type` | `str`: `submit`, `reset`, `button` | `button` |
| `html.type` | `str`: `text`, `search`, `url`, `tel`, `email`, `password`, `date`, `month`, `week`, `time`, `datetime-local`, `number`, `range`, `color`, `checkbox`, `radio`, `file`, `submit`, `image`, `reset`, `button`, `hidden` | `input` |
| `html.type` | `str`: `1`, `a`, `A`, `i`, `I` | `ol` |
| `html.usemap` | `str` | `img` |
| `html.value` | `str` | `button`, `data`, `input`, `option`, `select`, `textarea` |
| `html.value` | `str` con un entero | `li` |
| `html.value` | `str` con un número | `meter`, `progress` |
| `html.webkitdirectory` | `bool` | `input` |
| `html.width` | `int`, desde 0 | `canvas`, `embed`, `iframe`, `img`, `input`, `object`, `source`, `video` |
| `html.wrap` | `str`: `soft`, `hard` | `textarea` |

## Globales

| Función | Valor |
|---|---|
| `html.accesskey` | `str` |
| `html.autocapitalize` | `str`: `on`, `off`, `none`, `sentences`, `words`, `characters` |
| `html.autocorrect` | `bool` |
| `html.autofocus` | `bool` |
| `html.class` | `str` |
| `html.contenteditable` | `str`: `true`, `false`, `plaintext-only` |
| `html.customelementregistry` | `bool` |
| `html.dir` | `str`: `ltr`, `rtl`, `auto` |
| `html.draggable` | `bool` |
| `html.enterkeyhint` | `str`: `enter`, `done`, `go`, `next`, `previous`, `search`, `send` |
| `html.headingoffset` | `int`, de 0 a 8 |
| `html.headingreset` | `bool` |
| `html.hidden` | `bool` |
| `html.id` | `str`, un `id` |
| `html.inert` | `bool` |
| `html.inputmode` | `str`: `none`, `text`, `tel`, `email`, `url`, `numeric`, `decimal`, `search` |
| `html.is` | `str` |
| `html.itemid` | `str`, dirección |
| `html.itemprop` | `str` |
| `html.itemref` | `str` |
| `html.itemscope` | `bool` |
| `html.itemtype` | `str` |
| `html.lang` | `str`, código de idioma |
| `html.popover` | `str`: `auto`, `manual`, `hint` |
| `html.slot` | `str` |
| `html.spellcheck` | `bool` |
| `html.tabindex` | `int`, de -32768 a 32767 |
| `html.title` | `str` |
| `html.translate` | `bool` |
| `html.writingsuggestions` | `bool` |
| `html.part` | `str` |
| `html.exportparts` | `str` |

## Eventos

`html.on_auxclick`, `html.on_beforeinput`, `html.on_beforematch`, `html.on_beforetoggle`, `html.on_blur`, `html.on_cancel`, `html.on_canplay`, `html.on_canplaythrough`, `html.on_change`, `html.on_click`, `html.on_close`, `html.on_command`, `html.on_contextlost`, `html.on_contextmenu`, `html.on_contextrestored`, `html.on_copy`, `html.on_cuechange`, `html.on_cut`, `html.on_dblclick`, `html.on_drag`, `html.on_dragend`, `html.on_dragenter`, `html.on_dragleave`, `html.on_dragover`, `html.on_dragstart`, `html.on_drop`, `html.on_durationchange`, `html.on_emptied`, `html.on_ended`, `html.on_error`, `html.on_focus`, `html.on_formdata`, `html.on_input`, `html.on_invalid`, `html.on_keydown`, `html.on_keypress`, `html.on_keyup`, `html.on_load`, `html.on_loadeddata`, `html.on_loadedmetadata`, `html.on_loadstart`, `html.on_mousedown`, `html.on_mouseenter`, `html.on_mouseleave`, `html.on_mousemove`, `html.on_mouseout`, `html.on_mouseover`, `html.on_mouseup`, `html.on_paste`, `html.on_pause`, `html.on_play`, `html.on_playing`, `html.on_progress`, `html.on_ratechange`, `html.on_reset`, `html.on_resize`, `html.on_scroll`, `html.on_scrollend`, `html.on_securitypolicyviolation`, `html.on_seeked`, `html.on_seeking`, `html.on_select`, `html.on_slotchange`, `html.on_stalled`, `html.on_submit`, `html.on_suspend`, `html.on_timeupdate`, `html.on_toggle`, `html.on_volumechange`, `html.on_waiting`, `html.on_wheel`

## ARIA

Con `html.aria(_, "nombre", valor)`.

| Nombre | Valor |
|---|---|
| `activedescendant` | `str`, uno o más `id` |
| `atomic` | `str`: `false`, `true` |
| `autocomplete` | `str`: `none`, `inline`, `list`, `both` |
| `braillelabel` | `str` |
| `brailleroledescription` | `str` |
| `busy` | `str`: `true`, `false` |
| `checked` | `str`: `true`, `false`, `mixed` |
| `colcount` | `int` |
| `colindex` | `int` |
| `colindextext` | `str` |
| `colspan` | `int` |
| `controls` | `str`, uno o más `id` |
| `current` | `str`: `page`, `step`, `location`, `date`, `time`, `true`, `false` |
| `describedby` | `str`, uno o más `id` |
| `description` | `str` |
| `details` | `str`, uno o más `id` |
| `disabled` | `str`: `true`, `false` |
| `errormessage` | `str`, uno o más `id` |
| `expanded` | `str`: `false`, `true` |
| `flowto` | `str`, uno o más `id` |
| `haspopup` | `str`: `false`, `true`, `menu`, `listbox`, `tree`, `grid`, `dialog` |
| `hidden` | `str`: `false`, `true` |
| `invalid` | `str`: `grammar`, `false`, `spelling`, `true` |
| `keyshortcuts` | `str` |
| `label` | `str` |
| `labelledby` | `str`, uno o más `id` |
| `level` | `int` |
| `live` | `str`: `assertive`, `off`, `polite` |
| `modal` | `str`: `false`, `true` |
| `multiline` | `str`: `true`, `false` |
| `multiselectable` | `str`: `true`, `false` |
| `orientation` | `str`: `horizontal`, `vertical` |
| `owns` | `str`, uno o más `id` |
| `placeholder` | `str` |
| `posinset` | `int` |
| `pressed` | `str`: `false`, `mixed`, `true` |
| `readonly` | `str`: `true`, `false` |
| `relevant` | `str`, separados por espacios: `additions`, `all`, `removals`, `text` |
| `required` | `str`: `true`, `false` |
| `roledescription` | `str` |
| `rowcount` | `int` |
| `rowindex` | `int` |
| `rowindextext` | `str` |
| `rowspan` | `int` |
| `selected` | `str`: `true`, `false` |
| `setsize` | `int` |
| `sort` | `str`: `ascending`, `descending`, `none`, `other` |
| `valuemax` | `float` |
| `valuemin` | `float` |
| `valuenow` | `float` |
| `valuetext` | `str` |

## Roles

`alert`, `alertdialog`, `application`, `article`, `banner`, `button`, `cell`, `checkbox`, `columnheader`, `combobox`, `comment`, `complementary`, `contentinfo`, `definition`, `dialog`, `document`, `feed`, `figure`, `form`, `generic`, `graphics-document`, `graphics-object`, `graphics-symbol`, `grid`, `gridcell`, `group`, `heading`, `img`, `link`, `list`, `listbox`, `listitem`, `log`, `main`, `mark`, `marquee`, `math`, `menu`, `menubar`, `menuitem`, `menuitemcheckbox`, `menuitemradio`, `meter`, `navigation`, `none`, `note`, `option`, `presentation`, `progressbar`, `radio`, `radiogroup`, `region`, `row`, `rowgroup`, `rowheader`, `scrollbar`, `search`, `searchbox`, `separator`, `slider`, `spinbutton`, `status`, `structurals`, `suggestion`, `switch`, `tab`, `table`, `tablist`, `tabpanel`, `term`, `textbox`, `timer`, `toolbar`, `tooltip`, `tree`, `treegrid`, `treeitem`

## No se ofrecen

| Atributo | Motivo |
|---|---|
| `style` | Usa una clase, o `html.css_var` para un valor |
| `srcdoc` | Ejecuta código y RT+ no lo permite |
| `http-equiv` | Va en la plantilla de la página |
| `charset` | Va en la plantilla de la página |
| `nonce` | Lo pone el servidor en la plantilla |
| `align` | Obsoleto. En su lugar, CSS |
| `bgcolor` | Obsoleto. En su lugar, CSS `background-color` |
| `border` | Obsoleto. En su lugar, CSS `border` |
| `cellpadding` | Obsoleto. En su lugar, CSS `padding` |
| `cellspacing` | Obsoleto. En su lugar, CSS `border-spacing` |
| `charset` | Obsoleto. En su lugar, UTF-8 |
| `clear` | Obsoleto. En su lugar, CSS `clear` |
| `compact` | Obsoleto. En su lugar, CSS |
| `frameborder` | Obsoleto. En su lugar, CSS `border` |
| `hspace` | Obsoleto. En su lugar, CSS `margin` |
| `language` | Obsoleto. En su lugar, `type` |
| `longdesc` | Obsoleto. En su lugar, `aria-describedby` |
| `marginheight` | Obsoleto. En su lugar, CSS |
| `marginwidth` | Obsoleto. En su lugar, CSS |
| `noshade` | Obsoleto. En su lugar, CSS |
| `nowrap` | Obsoleto. En su lugar, CSS `white-space` |
| `rev` | Obsoleto. En su lugar, `rel` |
| `rules` | Obsoleto. En su lugar, CSS `border` |
| `scrolling` | Obsoleto. En su lugar, CSS `overflow` |
| `summary` | Obsoleto. En su lugar, `caption` |
| `valign` | Obsoleto. En su lugar, CSS `vertical-align` |
| `vspace` | Obsoleto. En su lugar, CSS `margin` |
