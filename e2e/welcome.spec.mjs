// What a new owner goes through before anything else.
import { FRIDAY, TEXT_SIZES, expect, install, notes, test } from "./mavie.mjs";

const ABOUT = "Que bom que você chegou!";
const DAYS = "Em que dias a gente se mexe?";
const SILENCE = "Quando eu fico em silêncio?";
const BOTTLE = "E a sua garrafa de água?";
const AGREED = "Tudo combinado!";
const USE = "Usar assim";
const INVITATION = "Posso te chamar na hora certa?";

test.beforeEach(async ({ mavie, context }) => {
  mavie.isNew = true;
  await install(context);
  await context.addInitScript(() => {
    // It was never asked.
    Object.defineProperty(Notification, "permission", { get: () => "default" });
  });
});

test("each question is accepted with one tap, and a change on the way is saved first", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 12:00`);
  // Another page can't be reached yet.
  const page = await mavie.open("/settings");
  const field = (name) => mavie.main.getByLabel(name, { exact: true });
  const looks = async ({ mayScroll = false } = {}) => {
    for (const size of TEXT_SIZES) {
      await mavie.useSmallestPhone(size);
      await mavie.fits();
      if (size !== "100%" || mayScroll) continue;
      const tooTall = () => page.evaluate(() => document.documentElement.scrollHeight - innerHeight);
      await expect.poll(tooTall, "a new owner must scroll").toBeLessThanOrEqual(0);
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
  await expect(mavie.switch("Anotar o uso")).toBeChecked();
  await mavie.tap("Vamos lá");

  await mavie.says(DAYS);
  expect((await mavie.settings()).measures_use).toBe(true);
  await looks();
  // Friday is selected, switched off and on again faster than any of it is saved, and has its time
  // back. A day that is added has that of the others.
  await mavie.tap("Sexta, 18:00");
  const toggle = (name, taps) =>
    mavie.switch(name).evaluate((it, taps) => {
      for (let tap = 0; tap < taps; tap++) it.click();
    }, taps);
  await toggle("Sexta", 2);
  await expect(mavie.button("Sexta, 18:00")).toHaveAttribute("aria-pressed", "true");
  await mavie.tap("Sábado, livre");
  await toggle("Sábado", 1);
  await expect(mavie.button("Sábado, 18:00")).toBeVisible();
  await mavie.main.locator("input[type=time]").fill("10:00");
  // The field still has the focus, which an iPhone leaves there.
  await mavie.tap(USE);
  await mavie.says(SILENCE);
  const { week } = await mavie.settings();
  expect([week[4], week[5]]).toEqual([{ at: "18:00:00" }, { at: "10:00:00" }]);

  await looks();
  await page.reload();
  await mavie.says(SILENCE);
  await mavie.tap("Voltar");
  await mavie.says(DAYS);
  await expect(mavie.button("Sábado, 10:00")).toBeVisible();

  // One that can't be holds the welcome up, and its day is shown, also if another was tapped.
  await mavie.tap("Sábado, 10:00");
  await mavie.main.locator("input[type=time]").fill("06:00");
  await mavie.tap("Domingo, livre");
  await expect(mavie.button("Sábado, 10:00")).toHaveAttribute("aria-pressed", "true");
  await expect(mavie.objection).toContainText("Às 06:00 eu ainda estou em silêncio.");
  await expect(mavie.button(USE)).toBeDisabled();
  await looks({ mayScroll: true });
  await mavie.tap("Deixar como está");
  await expect(mavie.objection).toHaveCount(0);
  await mavie.tap(USE);

  await mavie.says(SILENCE);
  await field("Termina").fill("09:00");
  await mavie.tap(USE);

  await mavie.says(BOTTLE);
  await looks();
  await field("Tamanho da garrafa").fill("750");
  await mavie.tap(USE);
  await mavie.says(AGREED);
  expect((await mavie.settings()).bottle_ml).toBe(750);

  // Pushes come last, and the welcome ends without them.
  await expect(page.getByText(INVITATION)).toBeVisible();
  await expect(mavie.button("Permitir notificações")).toBeVisible();
  await looks({ mayScroll: true });
  await mavie.tap("Agora não");
  await expect(page.getByText(INVITATION)).toHaveCount(0);
  await mavie.tap("Bora!");
  await expect(page.getByRole("dialog")).toContainText("Aqui ficam as suas notas.");
  expect((await mavie.screen()).welcome).toBeNull();
});

test("whoever doesn't want to be measured says so before anything is", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 12:00`);
  await mavie.open();
  await mavie.says(ABOUT);
  // Off, on and off again, faster than any of it is saved.
  await mavie.switch("Anotar o uso").evaluate((it) => {
    for (let tap = 0; tap < 3; tap++) it.click();
  });
  await mavie.tap("Vamos lá");
  await mavie.says(DAYS);
  expect((await mavie.settings()).measures_use).toBe(false);
});

test("the request for pushes is within reach on the home with large text", async ({ mavie }) => {
  mavie.isNew = false;
  await mavie.setUp(`${FRIDAY} 12:00`, { fuel: notes(1) });
  const page = await mavie.open();
  await expect(page.getByText(INVITATION)).toBeVisible();
  await expect(mavie.button("Permitir notificações")).toBeVisible();
  for (const size of TEXT_SIZES) {
    await mavie.useSmallestPhone(size);
    await mavie.fits();
  }
});

test("the second of two quick taps accepts no question that nobody saw", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 12:00`);
  await mavie.act({ welcome: "silent_hours" });
  const page = await mavie.open();
  await mavie.says(SILENCE);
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
  await mavie.main.getByLabel("Tamanho da garrafa", { exact: true }).fill("750");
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
  await expect(page.getByRole("dialog")).toBeVisible();
});

test("the Tour points at four things, and is over for good only once it was ended", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 12:00`);
  await mavie.act("end_welcome");
  const page = await mavie.open();
  const tour = page.getByRole("dialog");
  const next = tour.getByRole("button", { name: "Próximo" });
  const stops = [
    ["Aqui ficam as suas notas.", "[data-tour=notes]"],
    ["Aqui fica o plano de treino.", "[data-tour=workout_plan]"],
    ["Aqui ficam os ajustes.", "[data-tour=settings]"],
    ["Cada botão espera um dia.", "[data-tour=flowers]"],
  ];
  const goOn = async () => {
    // Two quick taps would count as one.
    await page.clock.fastForward(500);
    await next.tap();
  };
  await goOn();
  await expect(tour).toContainText(stops[1][0]);
  await page.reload();
  for (const [at, [title, target]] of stops.entries()) {
    await expect(tour).toContainText(title);
    await expect(page.getByText(INVITATION)).toHaveCount(0);
    for (const size of TEXT_SIZES) {
      await mavie.useSmallestPhone(size);
      // The light is on it, and the whole card is in view below.
      const isSeen = () =>
        page.evaluate((target) => {
          const box = (it) => document.querySelector(it).getBoundingClientRect();
          const [light, it, card] = ["[data-light]", target, "[role=dialog]"].map(box);
          const isLit = light.top <= it.top && light.bottom >= it.bottom && light.left <= it.left && light.right >= it.right;
          return isLit && light.height < it.height + 20 && it.top >= 0 && card.top >= light.bottom && card.bottom <= innerHeight;
        }, target);
      await expect.poll(isSeen, `${title} ${size}`).toBe(true);
    }
    if (at < stops.length - 1) await goOn();
  }
  await expect(tour.getByRole("button", { name: "Pular" })).toHaveCount(0);
  await page.clock.fastForward(500);
  await tour.getByRole("button", { name: "Pronto" }).tap();
  await expect(tour).toHaveCount(0);
  await expect(page.getByText(INVITATION)).toBeVisible();
  await mavie.stored((state) => state.tour).toEqual({ over: FRIDAY });
  await page.reload();
  await mavie.isHome();
  await expect(tour).toHaveCount(0);
});

test("skipping the Tour gives the home back", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 12:00`);
  await mavie.act("end_welcome");
  const page = await mavie.open();
  await expect(page.getByRole("dialog")).toBeVisible();
  // While the app looks for a new screen, as on coming back to it.
  let answer;
  const isAsked = new Promise((asked) =>
    page.route("**/api/screen*", async (route) => {
      asked();
      await new Promise((done) => (answer = done));
      await route.continue();
    }),
  );
  await page.evaluate(() => document.dispatchEvent(new Event("visibilitychange", { bubbles: true })));
  await isAsked;
  await page.getByRole("dialog").getByRole("button", { name: "Pular" }).tap();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  answer();
  await mavie.stored((state) => state.tour).toEqual({ over: FRIDAY });
  await mavie.tap("Suas notas");
  await mavie.says("Suas notas");
});
