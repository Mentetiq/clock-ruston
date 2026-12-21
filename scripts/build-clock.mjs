// Builds the Rust Clock app to WebAssembly and refreshes the generated glue
// committed under src/clock-wasm, so `npm run build` stays Node-only.
//
// Requires: Rust stable with the wasm32-unknown-unknown target + wasm-pack.
// Usage: npm run build:clock              (release + wasm-opt, narrows ~6.4 MB to ~550 KB)
//        npm run build:clock -- --no-opt  (skips wasm-opt if it cannot be downloaded)

import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, readdirSync, rmSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const pkgDir = path.join(root, "target", "clock-pkg");
const destDir = path.join(root, "src", "clock-wasm");
const skipWasmOpt = process.argv.includes("--no-opt");

rmSync(pkgDir, { recursive: true, force: true });
mkdirSync(destDir, { recursive: true });

const args = [
  "build",
  "crates/clock-app",
  "--target",
  "web",
  "--release",
  "--out-dir",
  "../../target/clock-pkg",
  "--out-name",
  "clock",
];
if (skipWasmOpt) args.push("--no-opt");

const command = process.platform === "win32" ? "wasm-pack.exe" : "wasm-pack";
const result = spawnSync(command, args, { cwd: root, stdio: "inherit" });

if (result.error) {
  console.error(`[build:clock] Не удалось запустить ${command}: ${result.error.message}`);
  process.exit(1);
}
if (result.status !== 0) {
  process.exit(result.status ?? 1);
}

for (const file of ["clock.js", "clock.d.ts", "clock_bg.wasm"]) {
  copyFileSync(path.join(pkgDir, file), path.join(destDir, file));
}

const wasmBytes = readdirSync(pkgDir)
  .filter((name) => name.endsWith(".wasm"))
  .map((name) => name);
console.log(`[build:clock] Обновлены src/clock-wasm/{clock.js,clock.d.ts,clock_bg.wasm} (${wasmBytes.join(", ")})`);
