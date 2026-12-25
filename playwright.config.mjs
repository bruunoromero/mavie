// The browser checks in `e2e/` (docs/agents/browser-checks.md).
import { defineConfig } from "@playwright/test";

const port = process.env.E2E_PORT ?? "8790";

export default defineConfig({
  testDir: "e2e",
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  timeout: 30_000,
  expect: { timeout: 8_000 },
  reporter: "list",
  use: {
    baseURL: `http://localhost:${port}`,
    // The full Chromium, because its small headless version shows no notifications.
    channel: "chromium",
    // An iPhone's size, but not its browser: Safari's own behaviour isn't checked.
    viewport: { width: 393, height: 852 },
    hasTouch: true,
    isMobile: true,
    locale: "pt-BR",
    timezoneId: "America/Sao_Paulo",
    // A new build would reload the app at any time. Checks about it allow it again.
    serviceWorkers: "block",
    screenshot: "only-on-failure",
  },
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
