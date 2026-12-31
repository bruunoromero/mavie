// What the link shows to whoever isn't signed in, on each kind of device.
import { expect, test, TEXT_SIZES } from "./mavie.mjs";

const APPLE = "AppleWebKit/605.1.15 (KHTML, like Gecko)";
const SAFARI = `Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X) ${APPLE} Version/27.0 Mobile/15E148 Safari/604.1`;
const CHROME = `Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X) ${APPLE} CriOS/145.0.0.0 Mobile/15E148 Safari/604.1`;
const ANDROID =
  "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/145.0.0.0 Mobile Safari/537.36";
const MAC = `Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) ${APPLE} Version/27.0 Safari/605.1.15`;
const IPAD = `Mozilla/5.0 (iPad; CPU OS 18_7 like Mac OS X) ${APPLE} Version/27.0 Mobile/15E148 Safari/604.1`;

const STEPS = "Adicionar à Tela de Início";
const ONLY_IPHONE = "Por enquanto, só funciono no iPhone.";
const RECOMMENDED = "No iPhone eu funciono melhor.";

test("only a computer, an iPad and the installed app offer the sign-in", async ({ browser, baseURL }) => {
  for (const { userAgent, isInstalled = false, says, signsIn } of [
    { userAgent: SAFARI, says: STEPS, signsIn: false },
    { userAgent: CHROME, says: STEPS, signsIn: false },
    { userAgent: ANDROID, says: ONLY_IPHONE, signsIn: false },
    // An iPad calls itself a Mac, unless it is asked for pages made for phones.
    { userAgent: MAC, says: RECOMMENDED, signsIn: true },
    { userAgent: IPAD, says: RECOMMENDED, signsIn: true },
    { userAgent: SAFARI, isInstalled: true, signsIn: true },
  ]) {
    const context = await browser.newContext({ userAgent });
    if (isInstalled)
      await context.addInitScript(() => {
        const { matchMedia } = window;
        window.matchMedia = (query) =>
          query === "(display-mode: standalone)" ? { matches: true } : matchMedia.call(window, query);
      });
    const page = await context.newPage();
    await page.goto(baseURL);
    await expect(page.getByRole("heading", { name: "Oi, eu sou Mavie!" })).toBeVisible();
    await expect(page.getByRole("link", { name: "Entrar com o Google" })).toHaveCount(signsIn ? 1 : 0);
    for (const text of [STEPS, ONLY_IPHONE, RECOMMENDED])
      await expect(page.getByText(text)).toHaveCount(text === says ? 1 : 0);
    for (const size of TEXT_SIZES) {
      await page.evaluate((size) => (document.documentElement.style.fontSize = size), size);
      expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
    }
    await context.close();
  }
});
