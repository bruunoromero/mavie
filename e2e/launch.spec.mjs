// The Launch Sequence: two steps from a chosen slot to the check-in, and the ways out of them.
import { AFTER_WORK, FRIDAY, LATER, LATER_CALLED, SKIP, SMALLER, expect, test } from "./mavie.mjs";

const NOTE = "Quero subir a escada brincando.";

test("two taps lead from the slot to the check-in", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:44`, AFTER_WORK);
  await mavie.act({ write_fuel: { id: 1, text: NOTE } });
  const page = await mavie.open();
  await mavie.says("Combinado: às 19:00");
  await mavie.passInApp(`${FRIDAY} 18:45`);
  await mavie.says("Está quase na hora!");
  await mavie.passUntil(`${FRIDAY} 19:00`);
  await mavie.says("Chegou a nossa hora!");
  const note = mavie.main.getByText(NOTE);
  await expect(note).toBeVisible();

  await mavie.tap("Tô indo");
  await mavie.says("Me avisa quando chegar.");
  await expect(note).toBeHidden();
  expect((await mavie.screen()).checked_in).toBe(false);

  await mavie.tap("Cheguei");
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect((await mavie.screen()).checked_in).toBe(true);
  await page.reload();
  await mavie.tap("Desfazer");
  await mavie.says("Me avisa quando chegar.");
});

test("it can start early, and goes on where it was, also at night", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`, AFTER_WORK);
  const page = await mavie.open();
  await mavie.tap("Já quero ir");
  await mavie.says("Me avisa quando chegar.");
  await page.reload();
  await mavie.says("Me avisa quando chegar.");
  await mavie.passUntil(`${FRIDAY} 22:00`);
  await mavie.says("Me avisa quando chegar.");
  await mavie.passUntil("2026-12-26 09:00");
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
});

test("both steps have a way out that leads back to them", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  await mavie.act({ write_fuel: { id: 1, text: NOTE } });
  await mavie.open();
  const note = mavie.main.getByText(NOTE);
  await expect(note).toBeVisible();
  await mavie.tap("Não dá agora");
  await mavie.says("Sem problema.");
  await expect(note).toBeHidden();
  // The slot itself doesn't interrupt the owner here.
  await mavie.passInApp(`${FRIDAY} 19:00`);
  await mavie.says("Sem problema.");
  await mavie.tap("Voltar");
  await mavie.says("Chegou a nossa hora!");

  await mavie.tap("Tô indo");
  await mavie.tap("Não dá agora");
  await mavie.says("Sem problema.");
  await mavie.tap("Voltar");
  await mavie.says("Me avisa quando chegar.");
});

test("setting off that isn't saved is not shown as done", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  const page = await mavie.open();
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Tô indo");
  await mavie.says("Não consegui salvar.");
  await page.unroute("**/api/actions");
  await mavie.tap("Tô indo");
  await mavie.says("Me avisa quando chegar.");
});

test("Mavie stays where they are while an answer that got lost is looked up", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, set_off: { day: FRIDAY, at: "2026-12-25T21:46:00Z" } });
  const page = await mavie.open();
  const gym = page.locator("main .fill-treadmill").first();
  const room = page.locator("main .fill-rug");
  await expect(gym).toBeVisible();
  // Nothing is saved, and the new screen comes only when `answer` is called.
  let answer;
  await page.route("**/api/actions", (route) => route.abort());
  await page.route("**/api/screen", async (route) => {
    await new Promise((resolve) => (answer = resolve));
    await route.continue();
  });
  const failsIn = async (place, act) => {
    answer = undefined;
    await act();
    await expect.poll(() => answer).toBeDefined();
    await expect(mavie.actions).toHaveCount(0);
    await expect(place).toBeVisible();
    answer();
    await mavie.says("Não consegui salvar.");
    await expect(place).toBeVisible();
  };
  await failsIn(gym, () => mavie.tap("Cheguei"));
  await mavie.tap("Não dá agora");
  await expect(room).toBeVisible();
  await failsIn(room, () => mavie.tap(LATER));
  // The choice is still there to try again.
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
  await mavie.offers([LATER, SMALLER, SKIP, "Voltar"]);
  await mavie.tap(LATER);
  await mavie.says("Combinado!");
  await mavie.offers(["Mudar o horário", "Já posso ir"]);
  await mavie.tap("Mudar o horário");
  await mavie.says("Qual horário fica melhor?");
  const times = ["13:00 Almoço", "19:00 Depois", "Hoje é diferente", "Deixar como está"];
  await mavie.offers(times);
  await mavie.tap("Hoje é diferente");
  await mavie.offers(["Hoje não", "Escritório", "Já comecei", "Voltar"]);
  // Each way back leads one step back, and changes nothing.
  await mavie.tap("Voltar");
  await mavie.offers(times);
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
  expect(await mavie.state()).toMatchObject({ meeting: null, answers: { [FRIDAY]: { slot: "lunch" } } });

  // Without another slot ahead there is nothing to change to.
  await mavie.passUntil(`${FRIDAY} 18:59`);
  await mavie.tap("Não dá agora");
  await mavie.tap(LATER);
  await mavie.offers(["Mudar o horário", "Já posso ir"]);
  await mavie.tap("Mudar o horário");
  await mavie.passInApp(`${FRIDAY} 19:00`);
  await mavie.offers(["Já posso ir"]);
  await mavie.tap("Já posso ir");
  await mavie.says("Me avisa quando chegar.");
  expect((await mavie.state()).meeting.ended).toBe(true);
});

test("not today can become a rest, and both can be taken back", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 13:01`, { answers: { [FRIDAY]: { slot: "lunch" } } });
  const page = await mavie.open();
  await mavie.tap("Não dá agora");
  await mavie.tap(SKIP);
  await mavie.says("Tudo bem, hoje não.");
  await mavie.offers(["Mudei de ideia", "Já comecei", "Não estou bem"]);
  await mavie.tap("Não estou bem");
  await mavie.says("Então hoje é descanso.");
  await page.reload();
  await mavie.says("Então hoje é descanso.");
  expect(await mavie.screen()).toMatchObject({ answer: "skip", resting: true });
  await mavie.tap("Desfazer");
  await mavie.says("Quando a gente se mexe hoje?");
  expect(await mavie.screen()).toMatchObject({ answer: null, resting: false });
});

test("a day of rest lasts until it is over, and a new one asks again", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, resting: FRIDAY });
  await mavie.open();
  await mavie.says("Então hoje é descanso.");
  await mavie.passUntil(`${FRIDAY} 22:00`);
  await mavie.says("Então hoje é descanso.");
  await mavie.passUntil("2026-12-26 09:00");
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
});

test("later only puts the first step off, also into the night", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 19:46`, { ...AFTER_WORK, set_off: { day: FRIDAY, at: "2026-12-25T22:40:00Z" } });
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
  await mavie.passInApp(`${FRIDAY} 20:15`);
  await mavie.says("Combinado!");
  await mavie.passInApp(`${FRIDAY} 20:17`);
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
