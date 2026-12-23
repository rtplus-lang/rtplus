// API de demostración con datos en memoria: `node server.mjs`. No es un servidor de producción.
import http from "node:http";
import { randomUUID } from "node:crypto";

const PORT = Number(process.env.PORT ?? 8787);
const USERS = [
  { correo: "ana@ejemplo.com", clave: "demo", nombre: "Ana Ruiz", rol: "operador" },
  { correo: "luis@ejemplo.com", clave: "demo", nombre: "Luis Vega", rol: "consulta" },
];
const cities = ["Monterrey", "Guadalajara", "Puebla", "Mérida", "Querétaro", "Tijuana", "León"];
const states = ["pendiente", "ruta", "entregado", "cancelado"];
const clients = ["Aceros del Norte", "Café Sierra", "Librería Central", "Óptica Luz", "Textiles Maya"].map((nombre, i) => ({
  id: i + 1, nombre, ciudad: cities[i], contactos: [{ nombre: `Contacto ${i + 1}`, correo: `contacto${i + 1}@ejemplo.com` }],
}));
const shipments = Array.from({ length: 57 }, (_, i) => ({
  id: `ENV-${1001 + i}`, cliente_id: (i % 5) + 1, ciudad: cities[i % 7], peso: 1.5 + (i % 9), costo: 12550 + i * 1375,
  entrega: new Date(Date.UTC(2026, 11, 1 + (i * 3) % 45)).toISOString().slice(0, 10),
  estado: states[i % 4], notas: i % 4 === 3 ? "Dirección incorrecta" : "", version: 1,
}));
const sessions = new Map();

const shown = (s) => ({ ...s, cliente: clients.find((c) => c.id === s.cliente_id)?.nombre ?? "" });
const plain = (s) => String(s).normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
const isDate = (s) => typeof s === "string" && /^\d{4}-\d\d-\d\d$/.test(s) && !Number.isNaN(Date.parse(s)) && new Date(s).toISOString().startsWith(s);

// El navegador ya comprueba lo mismo, pero no se puede confiar en él.
const checkShipment = (b) => {
  const e = {};
  if (!clients.some((c) => c.id === b.cliente_id)) e.cliente_id = "Elige un cliente";
  if (!String(b.ciudad ?? "").trim()) e.ciudad = "Escribe la ciudad de destino";
  if (!(b.peso >= 0.1 && b.peso <= 1000)) e.peso = "Escribe un peso entre 0.1 y 1000 kg";
  if (!Number.isSafeInteger(b.costo) || b.costo <= 0) e.costo = "Escribe un importe mayor que cero";
  if (!isDate(b.entrega)) e.entrega = "Esa fecha no existe";
  if (!states.includes(b.estado)) e.estado = "Elige un estado";
  if (String(b.notas ?? "").length > 200) e.notas = "Usa 200 caracteres como máximo";
  if (b.estado === "cancelado" && !b.notas) e.notas = "Escribe el motivo";
  return e;
};
const fields = (b) => ({ cliente_id: b.cliente_id, ciudad: b.ciudad, peso: b.peso, costo: b.costo, entrega: b.entrega, estado: b.estado, notas: b.notas ?? "" });

const handle = (method, url, body, user, res) => {
  const send = (status, data, headers = {}) => {
    res.writeHead(status, { "Content-Type": "application/json", "Cache-Control": "no-store", ...headers });
    res.end(data === undefined ? "" : JSON.stringify(data));
  };
  const path = url.pathname.replace(/^\/api/, ""), route = `${method} ${path}`;
  if (route === "POST /sesion") {
    const u = USERS.find((x) => x.correo === body.correo && x.clave === body.clave);
    if (!u) return send(401, {});
    const id = randomUUID();
    sessions.set(id, u);
    // En producción añade `Secure`.
    return send(200, { nombre: u.nombre, rol: u.rol }, { "Set-Cookie": `sesion=${id}; HttpOnly; SameSite=Lax; Path=/` });
  }
  if (!user) return send(401, {});
  if (route === "GET /sesion") return send(200, { nombre: user.user.nombre, rol: user.user.rol });
  if (route === "DELETE /sesion") { sessions.delete(user.id); return send(204, undefined, { "Set-Cookie": "sesion=; Max-Age=0; Path=/" }); }
  if (method !== "GET" && user.user.rol !== "operador") return send(403, {});

  if (route === "GET /envios") {
    const q = url.searchParams, find = plain(q.get("q") ?? ""), key = q.get("sort") || "entrega", sign = q.get("dir") === "desc" ? -1 : 1;
    const size = Math.min(100, Math.max(1, Number(q.get("size")) || 10));
    const all = shipments.map(shown).filter((s) => plain(`${s.id} ${s.cliente} ${s.ciudad}`).includes(find));
    all.sort((a, b) => sign * (typeof a[key] === "number" ? a[key] - b[key] : String(a[key]).localeCompare(String(b[key]), "es")) || a.id.localeCompare(b.id));
    const at = (Math.max(1, Number(q.get("page")) || 1) - 1) * size;
    return send(200, { filas: all.slice(at, at + size), total: all.length });
  }
  if (route === "POST /envios/entregar") {
    let cambiados = 0;
    for (const s of shipments) if (body.ids?.includes(s.id) && s.estado !== "entregado" && s.estado !== "cancelado") { s.estado = "entregado"; s.version++; cambiados++; }
    return send(200, { cambiados });
  }
  if (route === "POST /envios") {
    const errors = checkShipment(body);
    if (Object.keys(errors).length) return send(422, { errors });
    const s = { id: `ENV-${1001 + shipments.length}`, ...fields(body), version: 1 };
    shipments.push(s);
    return send(201, shown(s));
  }
  const one = path.match(/^\/envios\/([^/]+)$/);
  if (one) {
    const s = shipments.find((x) => x.id === decodeURIComponent(one[1]));
    if (!s) return send(404, {});
    if (method === "GET") return send(200, shown(s));
    if (method === "PUT") {
      if (body.version !== s.version) return send(409, {});
      const errors = checkShipment(body);
      if (Object.keys(errors).length) return send(422, { errors });
      Object.assign(s, fields(body), { version: s.version + 1 });
      return send(200, shown(s));
    }
  }
  if (route === "GET /clientes") return send(200, { filas: clients });
  if (route === "POST /clientes") {
    const errors = {};
    if (!body.nombre) errors.nombre = "Escribe el nombre";
    else if (clients.some((c) => plain(c.nombre) === plain(body.nombre))) errors.nombre = "Ya hay un cliente con ese nombre";
    if (!body.ciudad) errors.ciudad = "Escribe la ciudad";
    (body.contactos ?? []).forEach((c, i) => { if (!/^\S+@\S+\.\S+$/.test(c.correo)) errors[`contactos.${i}.correo`] = "Ese correo no es válido"; });
    if (Object.keys(errors).length) return send(422, { errors });
    const c = { id: clients.length + 1, nombre: body.nombre, ciudad: body.ciudad, contactos: body.contactos ?? [] };
    clients.push(c);
    return send(201, c);
  }
  send(404, {});
};

http.createServer(async (req, res) => {
  try {
    let text = "";
    for await (const part of req) { text += part; if (text.length > 1e5) { res.writeHead(413).end(); return; } }
    const id = req.headers.cookie?.match(/(?:^|; )sesion=([^;]+)/)?.[1], user = sessions.get(id);
    handle(req.method, new URL(req.url, "http://localhost"), text ? JSON.parse(text) : {}, user && { id, user }, res);
  } catch (e) {
    if (!res.headersSent) res.writeHead(e instanceof SyntaxError || e instanceof URIError ? 400 : 500);
    res.end();
  }
}).listen(PORT, "127.0.0.1", () => console.log(`API de demostración en http://127.0.0.1:${PORT}/api`));
