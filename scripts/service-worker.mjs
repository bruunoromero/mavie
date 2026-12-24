// Adds the service worker to the built frontend, with the list of files it saves.
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const frontend = join(import.meta.dirname, "../frontend");
const dist = join(frontend, "dist");
const worker = "service-worker.js";

const files = readdirSync(dist, { recursive: true, withFileTypes: true })
  // Trunk leaves a hidden lock file behind.
  .filter((entry) => entry.isFile() && !entry.name.startsWith("."))
  .map((entry) => join(entry.parentPath, entry.name).slice(dist.length))
  .filter((path) => path !== `/${worker}`)
  .sort()
  .map((path) => {
    const hash = createHash("sha256").update(readFileSync(dist + path));
    // Cloudflare serves index.html at "/" and redirects its own name there.
    return [path === "/index.html" ? "/" : path, `sha256-${hash.digest("base64")}`];
  });

writeFileSync(
  join(dist, worker),
  `const FILES = ${JSON.stringify(Object.fromEntries(files), null, 2)};\n\n` +
    readFileSync(join(frontend, worker), "utf8"),
);
