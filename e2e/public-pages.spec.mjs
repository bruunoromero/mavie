// What anyone can read without signing in, and Google links to.
import { expect, test, TEXT_SIZES } from "./mavie.mjs";

test.use({ serviceWorkers: "allow" });

const PAGES = { "/sobre": "Oi, eu sou Mavie!", "/privacidade": "Privacidade", "/termos": "Termos de uso" };

test("the public pages open without signing in, also where the app is kept", async ({ page }) => {
  for (const isKept of [false, true]) {
    if (isKept) {
      await page.goto("/");
      await page.evaluate(() => navigator.serviceWorker.ready);
      await page.reload();
      await page.waitForFunction(() => navigator.serviceWorker.controller);
    }
    for (const [path, title] of Object.entries(PAGES)) {
      await page.goto(path);
      await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);
      await expect(page.locator("main")).toHaveCSS("font-family", /Fredoka/);
      for (const size of TEXT_SIZES) {
        await page.evaluate((size) => (document.documentElement.style.fontSize = size), size);
        expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
      }
    }
  }
});

test("the page about Mavie leads to what is kept", async ({ page }) => {
  await page.goto("/sobre");
  await page.getByRole("main").getByRole("link", { name: "Privacidade" }).click();
  await expect(page).toHaveURL(/\/privacidade$/);
  await page.getByRole("link", { name: "Termos de uso" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Termos de uso");
});
