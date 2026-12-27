import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const npmDir = import.meta.dirname;
const repoRoot = path.resolve(npmDir, "..", "..", "..");
const distDir = path.join(npmDir, "dist");
const wasmOutDir = path.join(distDir, "wasm");

fs.rmSync(distDir, { recursive: true, force: true });
fs.mkdirSync(wasmOutDir, { recursive: true });

// Build the release WASM component optimized for size.
execFileSync(
  "cargo",
  [
    "rustc",
    "-p",
    "bones-engine-lib-ai",
    "--target",
    "wasm32-wasip2",
    "--no-default-features",
    "--features",
    "wasm",
    "--lib",
    "--crate-type",
    "cdylib",
    "--release",
  ],
  {
    cwd: repoRoot,
    stdio: "inherit",
    env: {
      ...process.env,
      CARGO_PROFILE_RELEASE_OPT_LEVEL: "s",
      CARGO_PROFILE_RELEASE_LTO: "true",
      CARGO_PROFILE_RELEASE_STRIP: "true",
    },
  },
);

const wasmPath = path.join(
  repoRoot,
  "target",
  "wasm32-wasip2",
  "release",
  "bones_engine_lib_ai.wasm",
);

const jcoBin = path.join(
  npmDir,
  "node_modules",
  "@bytecodealliance",
  "jco",
  "dist",
  "jco.js",
);

execFileSync(
  process.execPath,
  [
    jcoBin,
    "transpile",
    wasmPath,
    "-o",
    wasmOutDir,
    "--no-nodejs-compat",
    "--instantiation",
    "async",
  ],
  { cwd: npmDir, stdio: "inherit" },
);

for (const file of ["index.mjs", "index.d.mts", "node-host.mjs", "wasi-shim.mjs"]) {
  fs.copyFileSync(path.join(npmDir, "src", file), path.join(distDir, file));
}

console.log(`Built @bones-engine/lib-ai in ${distDir}`);
