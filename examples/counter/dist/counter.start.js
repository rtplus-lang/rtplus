// Generado por rtplus: no lo edites.
const wasm = fetch(new URL("./counter.wasm?v=97ccd57703", import.meta.url));
wasm.catch(() => {}); // El fallo lo dice loadRtModule.
const { loadRtModule } = await import("./counter.mjs?v=97ccd57703");
const { exports } = await loadRtModule(wasm);
exports.init();
