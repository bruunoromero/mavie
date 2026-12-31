// What a new owner goes through before anything else.
import { FRIDAY, TEXT_SIZES, expect, test } from "./mavie.mjs";

const ABOUT = "Que bom que você chegou!";
const DAYS = "Em que dias você costuma ficar em casa?";
const SILENCE = "Quando eu fico em silêncio?";
const SLOTS = "Que horários são bons para se mexer?";
const BOTTLE = "E a sua garrafa de água?";
const AGREED = "Tudo combinado!";
const USE = "Usar assim";
const INVITATION = "Posso te chamar na hora certa?";

test.beforeEach(async ({ mavie, context }) => {
  mavie.isNew = true;
  await context.addInitScript(() => {
    // Installed, on a phone that was never asked.
    const { matchMedia } = window;
    window.matchMedia = (query) =>
      query === "(display-mode: standalone)" && !window.isComputer ? { matches: true } : matchMedia.call(window, query);
    Object.defineProperty(Notification, "permission", { get: () => "default" });
  });
});

test("each question is accepted with one tap, and a change on the way is saved first", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 12:00`);
  // Another page can't be reached yet.
  const page = await mavie.open("/settings");
  const field = (name) => mavie.main.getByLabel(name, { exact: true });
  const looks = async () => {
    for (const size of TEXT_SIZES) {
      await mavie.useSmallestPhone(size);
      await mavie.fits();
    }
    await page.evaluate(() => (document.documentElement.style.fontSize = ""));
  };
  await mavie.says(ABOUT);
  await expect(page).toHaveURL(`${mavie.url}/`);
  await expect(mavie.main.getByText("tecnicamente")).toBeVisible();
  await expect(mavie.foot).toHaveCount(0);
  await expect(mavie.button("Ajustes")).toHaveCount(0);
  await expect(page.getByText(INVITATION)).toHaveCount(0);
  await looks();
  await mavie.tap("Vamos lá");

  await mavie.says(DAYS);
  await looks();
  await mavie.tap("Sábado");
  await expect(mavie.button("Sábado")).toHaveAttribute("aria-pressed", "false");
  await mavie.tap(USE);

  await mavie.says(SILENCE);
  await looks();
  await field("Termina").fill("09:00");
  // The field still has the focus, which an iPhone leaves there.
  await mavie.tap(USE);
  await mavie.says(SLOTS);
  expect((await mavie.settings()).silence.until).toBe("09:00:00");

  await looks();
  await page.reload();
  await mavie.says(SLOTS);
  await mavie.tap("Voltar");
  await mavie.says(SILENCE);
  await expect(field("Termina")).toHaveValue("09:00");
  await mavie.tap(USE);
  await mavie.says(SLOTS);

  // One that can't be holds the welcome up.
  await field("Almoço").fill("18:30");
  await mavie.tap(USE);
  await expect(mavie.objection).toContainText("pelo menos uma hora");
  await expect(mavie.button(USE)).toBeDisabled();
  await looks();
  await mavie.tap("Pode ser");
  await expect(mavie.objection).toHaveCount(0);
  await mavie.says(SLOTS);
  await mavie.tap(USE);

  await mavie.says(BOTTLE);
  await looks();
  await field("Tamanho da garrafa").fill("500");
  await mavie.tap(USE);
  await mavie.says(AGREED);
  expect((await mavie.settings()).bottle_ml).toBe(500);

  // Pushes come last, and the welcome ends without them.
  await expect(page.getByText(INVITATION)).toBeVisible();
  await looks();
  await mavie.tap("Agora não");
  await expect(page.getByText(INVITATION)).toHaveCount(0);
  await mavie.tap("Bora!");
  await expect(mavie.foot).toBeVisible();
  await mavie.isHome();
  expect((await mavie.screen()).welcome).toBeNull();
});

test("the second of two quick taps accepts no question that nobody saw", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 12:00`);
  await mavie.act({ welcome: "slots" });
  const page = await mavie.open();
  await mavie.says(SLOTS);
  // Right when the next question has come, which can be sooner than a second tap.
  await page.evaluate(async (use) => {
    const tap = () => [...document.querySelectorAll("main button")].find((it) => it.textContent.trim() === use).click();
    tap();
    while (!document.querySelector("main").textContent.includes("Tamanho da garrafa")) {
      await new Promise(requestAnimationFrame);
    }
    tap();
  }, USE);
  // One accepted unseen would be saved by then.
  await page.waitForTimeout(500); // real time
  await mavie.says(BOTTLE);
  await mavie.tap(USE);
  await mavie.says(AGREED);
});

test("an answer that isn't saved is asked again", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 12:00`);
  await mavie.act({ welcome: "bottle" });
  const page = await mavie.open();
  await mavie.says(BOTTLE);
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.main.getByLabel("Tamanho da garrafa", { exact: true }).fill("500");
  await mavie.tap(USE);
  await mavie.says("Não consegui salvar.");
  await expect(mavie.button(USE)).toBeVisible();
  await page.unroute("**/api/actions");
  await mavie.tap(USE);
  await mavie.says(AGREED);
});

test("a computer isn't asked for pushes, and the welcome ends there too", async ({ mavie, context }) => {
  await context.addInitScript(() => (window.isComputer = true));
  await mavie.setUp(`${FRIDAY} 23:30`);
  await mavie.act({ welcome: "pushes" });
  const page = await mavie.open();
  await mavie.says(AGREED);
  await expect(page.getByText(INVITATION)).toHaveCount(0);
  await mavie.tap("Bora!");
  await expect(mavie.foot).toBeVisible();
});
