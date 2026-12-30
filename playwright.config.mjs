// The browser checks in `e2e/` (docs/agents/browser-checks.md).
import { defineConfig } from "@playwright/test";

const port = process.env.E2E_PORT ?? "8790";

export default defineConfig({
  testDir: "e2e",
  fullyParallel: true,
  // Playwright takes half of the cores, which leaves some idle. CI has two vCPUs, and tests wait
  // on Wrangler I/O and animations, so 3 workers keeps them busy without starving WebKit.
  workers: process.env.CI ? 3 : "75%",
  forbidOnly: !!process.env.CI,
  timeout: 30_000 * (process.env.E2E_SLOWER ?? 1),
  // So many mean that the server can't be used, and each of the rest would take its whole time.
  maxFailures: 10,
  expect: { timeout: 8_000 },
  reporter: "list",
  use: {
    baseURL: `http://localhost:${port}`,
    // An iPhone's size.
    viewport: { width: 393, height: 852 },
    hasTouch: true,
    locale: "pt-BR",
    timezoneId: "America/Sao_Paulo",
    // A new build would reload the app at any time. Checks about it allow it again.
    serviceWorkers: "block",
    screenshot: "only-on-failure",
  },
  projects: [
    // The full one, because its small headless version shows no notifications.
    { name: "chromium", use: { channel: "chromium", isMobile: true } },
    // The engine of iPhones, but without what iOS adds: its gestures, its keyboard, its pushes.
    { name: "webkit", use: { browserName: "webkit" }, testIgnore: "pushes.spec.mjs" },
    // Checks nothing: `npm run shots`.
    { name: "shots", use: { channel: "chromium", isMobile: true }, testMatch: "shots.mjs" },
  ],
  webServer: {
    // Another folder than `npm run dev`, so that checks never touch what is saved there.
    command: `npx wrangler dev --port ${port} --inspector-port 0 --persist-to .wrangler/e2e`,
    url: `http://localhost:${port}`,
    // The first build takes minutes.
    timeout: 20 * 60_000,
    reuseExistingServer: !process.env.CI,
    gracefulShutdown: { signal: "SIGTERM", timeout: 5_000 },
  },
});
