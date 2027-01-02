// When it is time: from the Movement Time to the check-in, and the ways out.
import { FRIDAY, LATER, LATER_CALLED, SKIP, expect, movesAt, test } from "./mavie.mjs";

const NOTE = "Quero subir a escada brincando.";

test("it gets time in an open app, and leads to the check-in", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:44`);
  await mavie.act({ write_fuel: { id: 1, text: NOTE, original: "" } });
  const page = await mavie.open();
  await mavie.says("Combinado: às 19:00");
  await mavie.passInApp(`${FRIDAY} 18:45`);
  await mavie.says("Está quase na hora!");
  await mavie.passUntil(`${FRIDAY} 19:00`);
  await mavie.says("Chegou a nossa hora!");
  await expect(mavie.main.getByText(NOTE)).toBeVisible();

  await mavie.checkIn();
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect((await mavie.screen()).checked_in).toBe(true);
  await page.reload();
  await mavie.tap("Desfazer");
  await mavie.says("Chegou a nossa hora!");
});

test("the way out leads back, and the time itself doesn't interrupt it", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`);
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
  await mavie.setUp(`${FRIDAY} 14:00`);
  await mavie.act({ go_on_vacation: { back: "2026-12-29" } });
  const page = await mavie.open();
  const beach = page.locator("main .fill-parasol").first();
  await expect(beach).toBeVisible();
  // Nothing is saved, and the new screen comes only when `answer` is called.
  let answer;
  await page.route("**/api/actions", (route) => route.abort());
  await page.route("**/api/screen", async (route) => {
    await new Promise((resolve) => (answer = resolve));
    await route.continue();
  });
  await mavie.checkIn("Começar agora");
  await expect.poll(() => answer).toBeDefined();
  await expect(mavie.actions).toHaveCount(0);
  await expect(beach).toBeVisible();
  answer();
  await mavie.says("Não consegui salvar.");
  await expect(beach).toBeVisible();
  // It is still there to try again.
  await page.unroute("**/api/actions");
  await page.unroute("**/api/screen");
  await mavie.checkIn("Começar agora");
  await expect(mavie.button("Desfazer")).toBeVisible();
});

test("a later that isn't saved is still there to try again", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`);
  const page = await mavie.open();
  await mavie.tap("Não dá agora");
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap(LATER);
  await mavie.says("Não consegui salvar.");
  await page.unroute("**/api/actions");
  await mavie.tap(LATER);
  await mavie.says("Combinado!");
});

test("another time can be picked after later", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 12:46`, movesAt("13:00"));
  const page = await mavie.open();
  await mavie.says("Está quase na hora!");
  await mavie.tap("Não dá agora");
  await mavie.offers([LATER, SKIP]);
  await expect(mavie.button("Voltar")).toBeVisible();
  await mavie.tap(LATER);
  await mavie.says("Combinado!");
  await mavie.offers(["Mudar hoje", "Começar agora"]);
  await mavie.tap("Mudar hoje");
  await mavie.says("O que muda hoje?");
  await mavie.tap("Voltar");
  await mavie.says("Combinado!");

  // A time that isn't saved is still there to try again.
  await mavie.tap("Mudar hoje");
  await mavie.time.fill("16:20");
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Usar assim");
  await mavie.says("Não consegui salvar.");
  await expect(mavie.time).toHaveValue("16:20");
  await page.unroute("**/api/actions");
  await mavie.tap("Usar assim");
  await mavie.says("Combinado: às 16:20");
  expect((await mavie.state()).later).toBeNull();

  // The day goes on without them, and the way out leads to a check-in too.
  await mavie.passUntil(`${FRIDAY} 16:30`);
  await mavie.tap("Não dá agora");
  await mavie.tap(LATER);
  await mavie.says("Combinado!");
  await mavie.tap("Mudar hoje");
  await mavie.tap("Já me mexi");
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect((await mavie.state()).later.ended).toBe(true);
});

test("it is time again after a later, also at night", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 19:44`);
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
