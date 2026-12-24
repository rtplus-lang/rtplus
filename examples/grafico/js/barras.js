// Hace de biblioteca de JavaScript: no sabe nada de RT+. En tu app, aquí iría la de verdad.
export class Barras {
  constructor(caja, { alElegir }) {
    this.caja = caja;
    this.alElegir = alElegir;
    caja.classList.add("barras");
  }

  poner(datos, elegida) {
    const mayor = Math.max(1, ...datos.map((d) => d.total));
    // Se conservan los botones para no perder el foco.
    while (this.caja.children.length > datos.length) this.caja.lastElementChild.remove();
    datos.forEach((d, i) => {
      let boton = this.caja.children[i];
      if (!boton) {
        boton = document.createElement("button");
        boton.type = "button";
        this.caja.append(boton);
      }
      boton.textContent = `${d.nombre}: ${d.total}`;
      boton.style.width = `${(100 * d.total) / mayor}%`;
      boton.setAttribute("aria-pressed", String(d.nombre === elegida));
      boton.onclick = () => this.alElegir(d.nombre);
    });
  }

  destruir() {
    this.caja.replaceChildren();
  }
}
