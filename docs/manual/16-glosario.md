# 16. Glosario

Las palabras que usa este manual, explicadas sin dar por sabido ninguna otra.

## Del lenguaje

| Palabra | Qué es |
|---|---|
| **Alias** | El nombre corto que das a un archivo importado: en `import "./precios.rt" as precios`, `precios` |
| **Aviso** | Un mensaje del compilador que no impide compilar, salvo con el [modo estricto](05-comandos.md#modo-estricto). Señala algo que probablemente dará problemas |
| **Brazo** | Cada línea de un `match`: un patrón, `=>` y lo que da |
| **Clausura** | Una función anónima que recuerda variables de fuera. RT+ guarda una copia de su valor en ese momento |
| **Compilar** | Comprobar el código y convertirlo en algo que se puede ejecutar. Ocurre en tu equipo, antes de publicar |
| **Efecto** | Lo que hace un programa además de calcular: pedir datos a la red, guardar, cambiar la dirección |
| **`enum`** | Un tipo que es una de varias posibilidades. Cada una puede llevar datos |
| **Exhaustivo** | Un `match` que trata todos los casos posibles. RT+ lo exige |
| **`export`** | Permite llamar a una función desde JavaScript. `init` lo necesita |
| **Función anónima** | Una función sin nombre, escrita donde se usa: `\|n\| n * 2`. En otros lenguajes, *lambda* o *arrow function* |
| **Función pura** | Una función que, con los mismos datos, da siempre lo mismo y no cambia nada de fuera. `update` y `view` deben serlo |
| **Genérico** | Un tipo o una función que sirve para cualquier tipo, escrito `<T>` |
| **Inmutable** | Que no cambia después de crearse. En RT+, los `let` y los campos de un `struct` |
| **Integrada** | Una función que existe sin importar nada, como `len` |
| **Interpolación** | Insertar un valor en un texto: `"Hola ${nombre}"` |
| **Módulo** | Un archivo `.rt`. También cada parte de la biblioteca, como `std/list` |
| **`Option<T>`** | Un valor que puede faltar: `Some(valor)` o `None` |
| **Patrón** | Lo que va a la izquierda de `=>` en un `match`. Describe una forma y puede guardar partes de ella |
| **`pub`** | Permite usar algo desde otros archivos RT+ con alias |
| **`Result<T, E>`** | El resultado de algo que puede fallar: `Ok(valor)` o `Err(motivo)` |
| **`struct`** | Un grupo de campos con nombre y tipo. Como un objeto sin métodos |
| **Tubería, `\|>`** | Pasa un valor a la función siguiente. `_` marca dónde |
| **Tupla** | Varios valores juntos sin nombre: `("Ana", 30)` |
| **Variante** | Cada posibilidad de un `enum`, como `Pago::Efectivo` |

## De las aplicaciones

| Palabra | Qué es |
|---|---|
| **Clave** | Un texto único y estable que identifica una fila, con `ui_keyed`, o un componente con estado propio, con `app_part` |
| **Componente** | Una función que devuelve un `VNode`. Con [`std/part`](07-aplicaciones-de-gestion.md#stdpart) puede guardar su propio estado |
| **`effect`** | La función donde van los efectos en `app_run_fx`. Se llama después de dibujar |
| **Estado** | Todos los datos que pueden cambiar mientras se usa la aplicación |
| **Mensaje** | Un valor que dice qué ha pasado: `Msg::Borrar(7)` |
| **Modelo** | El valor que contiene todo el estado. Casi siempre, un `struct` |
| **`send`** | La función que envía un mensaje a `update` |
| **`update`** | Recibe el modelo y un mensaje, y devuelve el modelo nuevo |
| **`view`** | Recibe el modelo y devuelve la descripción de la página |
| **`VNode`** | La descripción de un elemento de la página. No es el elemento: RT+ la compara con la anterior y cambia solo lo distinto |

## De la compilación y la web

| Palabra | Qué es |
|---|---|
| **API** | Las direcciones de tu servidor que devuelven o reciben datos, no páginas |
| **Biblioteca estándar, `std`** | Los módulos que vienen con RT+ |
| **Código de error** | Lo que muestra la página publicada cuando se detiene, como `4F2-A91C3F`. Lo lee [`rtplus error`](05-comandos.md#rtplus-error) |
| **CSP** | Política de seguridad que limita qué puede cargar y ejecutar la página. Mira el [capítulo 11](11-css-y-rtplus.md#política-de-seguridad-csp) |
| **`dist`** | La carpeta con los archivos que se publican |
| **`dist-privado`** | La carpeta con los datos para leer los códigos de error. No se publica |
| **DOM** | Los elementos de la página tal como los guarda el navegador |
| **JSON** | Formato de texto para intercambiar datos con un servidor |
| **LSP** | Lo que conecta tu editor con `rtplus lsp` para marcar errores y completar nombres |
| **Memoria, liberar** | Recuperar el espacio de los datos que ya no se usan. RT+ lo hace solo, entre un evento y el siguiente |
| **Proxy de desarrollo** | `rtplus dev` reenvía a tu servidor las peticiones que indiques, para que la página y la API compartan dirección |
| **Puente** | El archivo `.mjs` que conecta el programa con el navegador. Lo genera el compilador |
| **`rt.toml`** | La configuración del proyecto |
| **WebAssembly, `.wasm`** | El formato en el que RT+ entrega tu programa. Lo ejecuta el navegador |
| **WasmGC** | Una variante experimental de WebAssembly. [No la uses en tus aplicaciones](06-problemas-y-limites.md#wasmgc) |

Volver al [índice](README.md)
