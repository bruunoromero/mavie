// When it is time: one tap from a chosen slot to the check-in, and the ways out.
import { AFTER_WORK, FRIDAY, LATER, LATER_CALLED, SKIP, SMALLER, expect, test } from "./mavie.mjs";

const NOTE = "Quero subir a escada brincando.";

test("it gets time in an open app, and one tap is the check-in", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:44`, AFTER_WORK);
  await mavie.act({ write_fuel: { id: 1, text: NOTE, original: "" } });
  const page = await mavie.open();
  await mavie.says("Combinado: às 19:00");
  await mavie.passInApp(`${FRIDAY} 18:45`);
  await mavie.says("Está quase na hora!");
  await mavie.passUntil(`${FRIDAY} 19:00`);
  await mavie.says("Chegou a nossa hora!");
  await expect(mavie.main.getByText(NOTE)).toBeVisible();

  await mavie.tap("Comecei");
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect((await mavie.screen()).checked_in).toBe(true);
  await page.reload();
  await mavie.tap("Desfazer");
  await mavie.says("Chegou a nossa hora!");
});

test("the way out leads back, and the slot itself doesn't interrupt it", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  await mavie.act({ write_fuel: { id: 1, text: NOTE, original: "" } });
  await mavie.open();
  const note = mavie.main.getByText(NOTE);
  await expect(note).toBeVisible();
  await mavie.tap("Não dá agora");
  await mavie.says("Sem problema.");
  await expect(note).toBeHidden();
  await mavie.passInApp(`${FRIDAY} 19:00`);
  await mavie.says("Sem problema.");
  await mavie.tap("Voltar");
  await mavie.says("Chegou a nossa hora!");
});

test("Mavie stays where they are while an answer that got lost is looked up", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, tiny: { day: FRIDAY, at: "2026-12-25T21:46:00Z" } });
  const page = await mavie.open();
  const gym = page.locator("main .fill-treadmill").first();
  await expect(gym).toBeVisible();
  // Nothing is saved, and the new screen comes only when `answer` is called.
  let answer;
  await page.route("**/api/actions", (route) => route.abort());
  await page.route("**/api/screen", async (route) => {
    await new Promise((resolve) => (answer = resolve));
    await route.continue();
  });
  await mavie.tap("Comecei");
  await expect.poll(() => answer).toBeDefined();
  await expect(mavie.actions).toHaveCount(0);
  await expect(gym).toBeVisible();
  answer();
  await mavie.says("Não consegui salvar.");
  await expect(gym).toBeVisible();
  // It is still there to try again.
  await page.unroute("**/api/actions");
  await page.unroute("**/api/screen");
  await mavie.tap("Comecei");
  await expect(mavie.button("Desfazer")).toBeVisible();
});

test("a later that isn't saved is still there to try again", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  const page = await mavie.open();
  await mavie.tap("Não dá agora");
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap(LATER);
  await mavie.says("Não consegui salvar.");
  await page.unroute("**/api/actions");
  await mavie.tap(LATER);
  await mavie.says("Combinado!");
});

test("another slot can be picked after later, but not the one that waits", async ({ mavie }) => {
  // Nobody answered, and the slot that stands is at 11:00.
  await mavie.setUp(`${FRIDAY} 10:46`, { answers: { "2026-12-22": { slot: "before_work" } } });
  const page = await mavie.open();
  await mavie.says("Está quase na hora!");
  await mavie.tap("Não dá agora");
  await mavie.offers([LATER, SMALLER, SKIP]);
  await expect(mavie.button("Voltar")).toBeVisible();
  await mavie.tap(LATER);
  await mavie.says("Combinado!");
  await mavie.offers(["Mudar o horário", "Já comecei"]);
  await mavie.tap("Mudar o horário");
  await mavie.says("Qual horário fica melhor?");
  const times = ["13:00 Almoço", "19:00 Depois"];
  await mavie.offers(times);
  await expect(mavie.button("Deixar como está")).toBeVisible();
  await mavie.tap("Deixar como está");
  await mavie.says("Combinado!");
  expect((await mavie.screen()).answer).toBeNull();

  // An answer that isn't saved is still there to try again.
  await mavie.tap("Mudar o horário");
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("13:00 Almoço");
  await mavie.says("Não consegui salvar.");
  await page.unroute("**/api/actions");
  await mavie.tap("13:00 Almoço");
  await mavie.says("Combinado: às 13:00");
  expect(await mavie.state()).toMatchObject({ later: null, answers: { [FRIDAY]: { slot: "lunch" } } });

  // Without another slot ahead there is nothing to change to.
  await mavie.passUntil(`${FRIDAY} 18:59`);
  await mavie.tap("Não dá agora");
  await mavie.tap(LATER);
  await mavie.offers(["Mudar o horário", "Já comecei"]);
  await mavie.tap("Mudar o horário");
  await mavie.passInApp(`${FRIDAY} 19:00`);
  await mavie.offers(["Já comecei"]);
  await mavie.tap("Já comecei");
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect((await mavie.state()).later.ended).toBe(true);
});

test("it is time again after a later, also at night", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 19:44`, AFTER_WORK);
  const page = await mavie.open();
  await mavie.tap("Não dá agora");
  // No phone gets pushes here, so Mavie doesn't promise to come back.
  await expect(mavie.button(LATER_CALLED)).toHaveCount(0);
  await mavie.tap(LATER);
  await mavie.says("Combinado!");
  await expect(mavie.main.locator("h1 + p")).toHaveText("Quando der, me avisa aqui.");
  await page.reload();
  await mavie.says("Combinado!");
  // The open app moves on by itself, at times that only its screen knows.
  await mavie.passInApp(`${FRIDAY} 20:13`);
  await mavie.says("Combinado!");
  await mavie.passInApp(`${FRIDAY} 20:15`);
  await mavie.says("Chegou a nossa hora!");
  await mavie.passInApp(`${FRIDAY} 21:30`);
  await mavie.says("Boa noite!");
});

test("the three ways out are side by side on the smallest iPhone, and wrap when the text is large", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  await mavie.open();
  const lines = async () => new Set(await mavie.places((await mavie.actions.all()).slice(0, 3))).size;
  await mavie.tap("Não dá agora");
  await mavie.useSmallestPhone("100%");
  await mavie.fits();
  expect(await lines()).toBe(1);
  await mavie.useSmallestPhone("150%");
  await mavie.fits();
  expect(await lines()).toBeGreaterThan(1);
});
