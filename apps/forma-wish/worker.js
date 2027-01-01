// Starts FORMA in a worker of Wish's page (src/main.rs). Both files lie beside this one.
import init from "./forma-wish.js";

// A start that fails is the worker's error, which the page that made it sees.
init({ module_or_path: new URL("./forma-wish_bg.wasm", import.meta.url) }).catch((error) => setTimeout(() => { throw error; }));
