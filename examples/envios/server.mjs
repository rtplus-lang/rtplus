// API de demostración con datos en memoria: `node server.mjs`. No es un servidor de producción.
import http from "node:http";
import { randomUUID } from "node:crypto";

const PORT = Number(process.env.PORT ?? 8787);
// Qué puede hacer cada uno. La aplicación recibe esta lista para saber qué mostrar.
const GRANTS = {
  admin: ["*"],
  operador: ["envios.editar", "clientes.editar", "facturas.ver", "facturas.adjuntar"],
  consulta: ["facturas.ver"],
};
const USERS = [
  { id: 1, correo: "eva@ejemplo.com", clave: "demo", nombre: "Eva Soto", rol: "admin" },
  { id: 2, correo: "ana@ejemplo.com", clave: "demo", nombre: "Ana Ruiz", rol: "operador" },
  { id: 3, correo: "luis@ejemplo.com", clave: "demo", nombre: "Luis Vega", rol: "consulta" },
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
const invoices = Array.from({ length: 14 }, (_, i) => ({
  id: `F-${2001 + i}`, cliente: clients[i % 5].nombre, fecha: new Date(Date.UTC(2026, 10, 3 + i * 3)).toISOString().slice(0, 10), iva: "16",
  lineas: [
    { concepto: `Envío a ${cities[i % 7]}`, cantidad: String(1 + (i % 4)), precio: (125.5 + i * 13.75).toFixed(2) },
    { concepto: "Seguro", cantidad: "1", precio: "10.35" },
  ],
  adjuntos: [],
}));
const sessions = new Map();
let failures = 0;

const shown = (s) => ({ ...s, cliente: clients.find((c) => c.id === s.cliente_id)?.nombre ?? "" });
const plain = (s) => String(s).normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
const isDate = (s) => typeof s === "string" && /^\d{4}-\d\d-\d\d$/.test(s) && !Number.isNaN(Date.parse(s)) && new Date(s).toISOString().startsWith(s);

const allowed = (u, wanted) => GRANTS[u.rol].some((g) => g === "*" || g === wanted);
const person = ({ id, nombre, correo, rol }) => ({ id, nombre, correo, rol });
const session = (u) => ({ nombre: u.nombre, permisos: GRANTS[u.rol] });

// El navegador ya comprueba lo mismo, pero no se puede confiar en él.
const checkShipment = (b, say) => {
  const e = {};
  if (!clients.some((c) => c.id === b.cliente_id)) e.cliente_id = say("Elige un cliente", "Choose a client");
  if (!String(b.ciudad ?? "").trim()) e.ciudad = say("Escribe la ciudad de destino", "Enter the city");
  if (!(b.peso >= 0.1 && b.peso <= 1000)) e.peso = say("Escribe un peso entre 0.1 y 1000 kg", "Enter a weight between 0.1 and 1000 kg");
  if (!Number.isSafeInteger(b.costo) || b.costo <= 0) e.costo = say("Escribe un importe mayor que cero", "Enter an amount above zero");
  if (!isDate(b.entrega)) e.entrega = say("Esa fecha no existe", "That date doesn't exist");
  if (!states.includes(b.estado)) e.estado = say("Elige un estado", "Choose a status");
  if (String(b.notas ?? "").length > 200) e.notas = say("Usa 200 caracteres como máximo", "Use 200 characters at most");
  if (b.estado === "cancelado" && !b.notas) e.notas = say("Escribe el motivo", "Enter the reason");
  return e;
};
const fields = (b) => ({ cliente_id: b.cliente_id, ciudad: b.ciudad, peso: b.peso, costo: b.costo, entrega: b.entrega, estado: b.estado, notas: b.notas ?? "" });

const handle = (method, url, body, user, say, res) => {
  const send = (status, data, headers = {}) => {
    res.writeHead(status, { "Content-Type": "application/json", "Cache-Control": "no-store", ...headers });
    res.end(data === undefined ? "" : JSON.stringify(data));
  };
  const path = url.pathname.replace(/^\/api/, ""), route = `${method} ${path}`;
  // Fallos del programa. Se aceptan sin sesión: también puede fallar la página de acceso.
  if (route === "POST /fallos") {
    if (failures++ < 1000) console.error("Fallo en el navegador:", JSON.stringify(body).slice(0, 1000));
    return send(204);
  }
  if (route === "POST /sesion") {
    const u = USERS.find((x) => x.correo === body.correo && x.clave === body.clave);
    if (!u) return send(401, {});
    const id = randomUUID();
    sessions.set(id, u);
    // En producción añade `Secure`.
    return send(200, session(u), { "Set-Cookie": `sesion=${id}; HttpOnly; SameSite=Lax; Path=/` });
  }
  if (!user) return send(401, {});
  if (route === "GET /sesion") return send(200, session(user.user));
  if (route === "DELETE /sesion") { sessions.delete(user.id); return send(204, undefined, { "Set-Cookie": "sesion=; Max-Age=0; Path=/" }); }
  const can = (wanted) => allowed(user.user, wanted);
  const needs = path.startsWith("/usuarios") ? (method === "GET" ? "usuarios.ver" : "usuarios.editar")
    : path.startsWith("/facturas") ? (method === "GET" ? "facturas.ver" : "facturas.adjuntar")
    : method === "GET" ? "" : path.startsWith("/clientes") ? "clientes.editar" : "envios.editar";
  if (needs && !can(needs)) return send(403, {});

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
    const errors = checkShipment(body, say);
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
      if (body.costo !== s.costo && !can("envios.costo")) return send(403, {});
      const errors = checkShipment(body, say);
      if (Object.keys(errors).length) return send(422, { errors });
      Object.assign(s, fields(body), { version: s.version + 1 });
      return send(200, shown(s));
    }
  }
  // Con `q`, los 20 primeros que la contienen: es la búsqueda del campo Cliente.
  if (route === "GET /clientes") {
    const q = url.searchParams.get("q");
    return send(200, { filas: q === null ? clients : clients.filter((c) => plain(c.nombre).includes(plain(q))).slice(0, 20) });
  }
  // La usa el formulario mientras se rellena. Al guardar se comprueba otra vez.
  if (route === "GET /clientes/libre") return send(200, { libre: !clients.some((c) => plain(c.nombre) === plain(url.searchParams.get("nombre") ?? "")) });
  if (route === "POST /clientes") {
    const errors = {};
    if (!body.nombre) errors.nombre = say("Escribe el nombre", "Enter the name");
    else if (clients.some((c) => plain(c.nombre) === plain(body.nombre))) errors.nombre = say("Ya hay un cliente con ese nombre", "There is already a client with that name");
    if (!body.ciudad) errors.ciudad = say("Escribe la ciudad", "Enter the city");
    (body.contactos ?? []).forEach((c, i) => { if (!/^\S+@\S+\.\S+$/.test(c.correo)) errors[`contactos.${i}.correo`] = say("Ese correo no es válido", "That email isn't valid"); });
    if (Object.keys(errors).length) return send(422, { errors });
    const c = { id: clients.length + 1, nombre: body.nombre, ciudad: body.ciudad, contactos: body.contactos ?? [] };
    clients.push(c);
    return send(201, c);
  }
  if (route === "GET /facturas") return send(200, { filas: invoices });
  const invoice = path.match(/^\/facturas\/([^/]+)(\/adjuntos)?$/);
  if (invoice) {
    const f = invoices.find((x) => x.id === decodeURIComponent(invoice[1]));
    if (!f) return send(404, {});
    if (method === "GET" && !invoice[2]) return send(200, f);
    if (method === "POST" && invoice[2]) {
      const file = body.archivo;
      // Un servidor de verdad mira además el contenido, y guarda el archivo con otro nombre.
      if (!(file instanceof File) || file.size > 2e6 || !(file.type === "application/pdf" || file.type.startsWith("image/"))) return send(422, { errors: {} });
      f.adjuntos.push({ nombre: file.name, bytes: file.size });
      return send(200, f);
    }
  }
  if (route === "GET /usuarios") return send(200, { filas: USERS.map(person) });
  const account = path.match(/^\/usuarios\/(\d+)$/);
  if (account && method === "PUT") {
    const u = USERS.find((x) => x.id === Number(account[1]));
    if (!u) return send(404, {});
    if (!Object.hasOwn(GRANTS, body.rol)) return send(422, { errors: { rol: say("Elige un permiso", "Choose a permission") } });
    if (u === user.user && body.rol !== "admin") return send(422, { errors: { rol: say("No puedes quitarte la administración a ti mismo.", "You can't remove your own administrator permission.") } });
    u.rol = body.rol;
    return send(200, person(u));
  }
  send(404, {});
};

http.createServer(async (req, res) => {
  try {
    const type = req.headers["content-type"] ?? "", upload = type.startsWith("multipart/form-data");
    const parts = [];
    let size = 0;
    for await (const part of req) { parts.push(part); size += part.length; if (size > (upload ? 2.1e6 : 1e5)) { res.writeHead(413).end(); return; } }
    const raw = Buffer.concat(parts);
    const body = upload ? Object.fromEntries(await new Response(raw, { headers: { "Content-Type": type } }).formData()) : size ? JSON.parse(raw.toString()) : {};
    const say = (es, en) => (req.headers["accept-language"]?.startsWith("en") ? en : es);
    const id = req.headers.cookie?.match(/(?:^|; )sesion=([^;]+)/)?.[1], user = sessions.get(id);
    handle(req.method, new URL(req.url, "http://localhost"), body, user && { id, user }, say, res);
  } catch (e) {
    if (!res.headersSent) res.writeHead(e instanceof SyntaxError || e instanceof URIError ? 400 : 500);
    res.end();
  }
}).listen(PORT, "127.0.0.1", () => console.log(`API de demostración en http://127.0.0.1:${PORT}/api`));
