import fs from "node:fs";
import path from "node:path";

import { instantiate } from "./wasm/bones_engine_lib_ai.js";
import { createNodeHost } from "./node-host.mjs";
import { wasiImports } from "./wasi-shim.mjs";

export { createNodeHost };

const wasmDir = path.join(import.meta.dirname, "wasm");
const moduleCache = new Map();

function loadCoreModule(modulePath) {
  let compiled = moduleCache.get(modulePath);
  if (!compiled) {
    const bytes = fs.readFileSync(path.join(wasmDir, modulePath));
    compiled = WebAssembly.compile(bytes);
    moduleCache.set(modulePath, compiled);
  }
  return compiled;
}

/**
 * Instantiates the `bones-engine-lib-ai` WebAssembly component.
 *
 * @param {{ host?: ReturnType<typeof createNodeHost>, allowLinks?: boolean, homeDir?: string | null }} [options]
 */
export async function createLibAi(options = {}) {
  const host =
    options.host ??
    createNodeHost({
      allowLinks: options.allowLinks,
      homeDir: options.homeDir,
    });
  const instance = await instantiate(loadCoreModule, {
    ...wasiImports,
    "bones:lib-ai/host": host,
  });
  return instance.api;
}
