// Adds the service worker to the built frontend, with the list of files it saves and the
// first wording of each push. It runs while the app is closed, so it can't ask the app for them.
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const frontend = join(import.meta.dirname, "../frontend");
const dist = join(frontend, "dist");
const worker = "service-worker.js";

// Pages beside the app, always from the network: Cloudflare serves them without their ending.
const publicFiles = readdirSync(join(frontend, "public")).map((name) => `/${name}`);
const publicPages = publicFiles
  .filter((path) => path.endsWith(".html"))
  .map((path) => path.slice(0, -".html".length));

const files = readdirSync(dist, { recursive: true, withFileTypes: true })
  // Trunk leaves a hidden lock file behind.
  .filter((entry) => entry.isFile() && !entry.name.startsWith("."))
  .map((entry) => join(entry.parentPath, entry.name).slice(dist.length))
  .filter((path) => path !== `/${worker}` && !publicFiles.includes(path))
  .sort()
  .map((path) => {
    const hash = createHash("sha256").update(readFileSync(dist + path));
    // Cloudflare serves index.html at "/" and redirects its own name there.
    return [path === "/index.html" ? "/" : path, `sha256-${hash.digest("base64")}`];
  });

const locale = JSON.parse(readFileSync(join(frontend, "locales/pt-BR.json"), "utf8"));
const messages = Object.entries(locale.push).map(([name, wordings]) => [name, wordings.wording_1]);

writeFileSync(
  join(dist, worker),
  `const MESSAGES = ${JSON.stringify(Object.fromEntries(messages), null, 2)};\n\n` +
    `const PUBLIC_PAGES = ${JSON.stringify(publicPages)};\n\n` +
    `const FILES = ${JSON.stringify(Object.fromEntries(files), null, 2)};\n\n` +
    readFileSync(join(frontend, worker), "utf8"),
);
