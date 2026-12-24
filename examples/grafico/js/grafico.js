// Une la biblioteca con el programa: cada `export` es una función de `import grafico...`.
import { Barras } from "./barras.js";

let grafico = null;

// La primera vez crea el gráfico; después solo cambia sus datos.
export function pintar(id, json, elegida, alElegir) {
  const caja = document.getElementById(id);
  if (grafico?.caja !== caja) {
    quitar();
    grafico = new Barras(caja, { alElegir });
  }
  grafico.poner(JSON.parse(json).ventas, elegida);
}

export function quitar() {
  grafico?.destruir();
  grafico = null;
}
