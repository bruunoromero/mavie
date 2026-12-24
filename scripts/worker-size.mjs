// Reports the compressed size of the built Worker and fails above the
// Cloudflare free plan's limit of 3 MB.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { gzipSync } from "node:zlib";

const LIMIT = 3_000_000;
const buildDir = join(import.meta.dirname, "../backend/build");

const uploaded = readdirSync(buildDir, { recursive: true }).filter((file) =>
  /\.(js|mjs|wasm)$/.test(file),
);
if (!uploaded.some((file) => file.endsWith(".wasm"))) {
  throw new Error(`No WebAssembly found in ${buildDir}`);
}

const size = uploaded
  .map((file) => gzipSync(readFileSync(join(buildDir, file))).length)
  .reduce((total, bytes) => total + bytes, 0);

console.log(
  `Compressed Worker size: ${(size / 1000).toFixed(1)} kB of ${LIMIT / 1000} kB`,
);
if (size >= LIMIT) {
  console.error("The Worker is too large for the Cloudflare free plan.");
  process.exit(1);
}
