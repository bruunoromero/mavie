// The Launch Sequence: two steps from a chosen slot to the check-in, and the ways out of them.
import { FRIDAY, expect, test } from "./mavie.mjs";

const afterWork = { answers: { [FRIDAY]: { slot: "after_work" } } };
const NOTE = "Quero subir a escada brincando.";

test("two taps lead from the slot to the check-in", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:44`, afterWork);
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
  await mavie.setUp(`${FRIDAY} 15:00`, afterWork);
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
  await mavie.setUp(`${FRIDAY} 18:50`, afterWork);
  await mavie.act({ write_fuel: { id: 1, text: NOTE } });
  await mavie.open();
  const note = mavie.main.getByText(NOTE);
  await expect(note).toBeVisible();
  await mavie.tap("Não dá agora");
  await mavie.says("Sem problema. O que houve?");
  await expect(note).toBeHidden();
  // The slot itself doesn't interrupt the owner here.
  await mavie.passInApp(`${FRIDAY} 19:00`);
  await mavie.says("Sem problema. O que houve?");
  await mavie.tap("Voltar");
  await mavie.says("Chegou a nossa hora!");

  await mavie.tap("Tô indo");
  await mavie.tap("Não dá agora");
  await mavie.says("Sem problema. O que houve?");
  await mavie.tap("Voltar");
  await mavie.says("Me avisa quando chegar.");
});

test("setting off that isn't saved is not shown as done", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, afterWork);
  const page = await mavie.open();
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Tô indo");
  await mavie.says("Não consegui salvar.");
  await page.unroute("**/api/actions");
  await mavie.tap("Tô indo");
  await mavie.says("Me avisa quando chegar.");
});

test("Mavie stays where they are while an answer that got lost is looked up", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...afterWork, set_off: { day: FRIDAY, at: "2026-12-25T21:46:00Z" } });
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
    await expect(mavie.main.locator("button:not(nav button)")).toHaveCount(0);
    await expect(place).toBeVisible();
    answer();
    await mavie.says("Não consegui salvar.");
    await expect(place).toBeVisible();
  };
  await failsIn(gym, () => mavie.tap("Cheguei"));
  await mavie.tap("Não dá agora");
  await expect(room).toBeVisible();
  const inMeeting = mavie.main.getByRole("button", { name: "Estou em reunião" });
  await failsIn(room, () => inMeeting.tap());
  // The choice is still there to try again.
  await page.unroute("**/api/actions");
  await inMeeting.tap();
  await mavie.says("Boa reunião!");
});

test("another slot can be picked from both steps", async ({ mavie }) => {
  // Nobody answered, and the slot that stands is at 11:00.
  await mavie.setUp(`${FRIDAY} 10:46`, { answers: { "2026-12-22": { slot: "before_work" } } });
  await mavie.open();
  await mavie.says("Está quase na hora!");
  await mavie.tap("Não dá agora");
  await mavie.tap("Mudar o horário");
  await mavie.says("Qual horário fica melhor?");
  await expect(mavie.button("Hoje não")).toBeVisible();
  // Neither the way back nor the same slot changes the plan.
  await mavie.tap("Deixar como está");
  await mavie.says("Está quase na hora!");
  await mavie.tap("Não dá agora");
  await mavie.tap("Mudar o horário");
  await mavie.tap("11:00 Antes");
  await mavie.says("Está quase na hora!");
  expect((await mavie.screen()).answer).toBeNull();

  await mavie.tap("Tô indo");
  await mavie.tap("Não dá agora");
  await mavie.tap("Mudar o horário");
  await mavie.tap("Deixar como está");
  await mavie.says("Me avisa quando chegar.");
  await mavie.tap("Não dá agora");
  await mavie.tap("Mudar o horário");
  await mavie.tap("13:00 Almoço");
  await mavie.says("Combinado: às 13:00");
  expect(await mavie.state()).toMatchObject({ set_off: null, answers: { [FRIDAY]: { slot: "lunch" } } });

  // Without a slot ahead there is nothing to change to.
  await mavie.passUntil(`${FRIDAY} 18:59`);
  await mavie.tap("Não dá agora");
  await expect(mavie.button("Mudar o horário")).toBeVisible();
  await mavie.passInApp(`${FRIDAY} 19:00`);
  await expect(mavie.button("Mudar o horário")).toBeHidden();
  await mavie.says("Sem problema. O que houve?");
});

test("not feeling well ends the day, and can be taken back", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, afterWork);
  const page = await mavie.open();
  for (const step of ["Está quase na hora!", "Me avisa quando chegar."]) {
    await mavie.says(step);
    await mavie.tap("Não dá agora");
    await mavie.main.getByRole("button", { name: "Não estou me sentindo bem" }).tap();
    await mavie.says("Então hoje é descanso.");
    await page.reload();
    await mavie.says("Então hoje é descanso.");
    expect((await mavie.screen()).answer).toBe("skip");
    await mavie.tap("Desfazer");
    await mavie.says(step);
    if (step.startsWith("Está")) await mavie.tap("Tô indo");
  }
});

test("a day of rest lasts until it is over, and a new one asks again", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...afterWork, resting: FRIDAY });
  await mavie.open();
  await mavie.says("Então hoje é descanso.");
  await mavie.passUntil(`${FRIDAY} 22:00`);
  await mavie.says("Então hoje é descanso.");
  await mavie.passUntil("2026-12-26 09:00");
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
});

test("a meeting only puts the first step off, also into the night", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 19:46`, { ...afterWork, set_off: { day: FRIDAY, at: "2026-12-25T22:40:00Z" } });
  const page = await mavie.open();
  await mavie.tap("Não dá agora");
  const inMeeting = mavie.main.getByRole("button", { name: "Estou em reunião" });
  // No phone gets pushes here, so Mavie doesn't promise to come back.
  await expect(inMeeting).toContainText("Depois a gente vai");
  await inMeeting.tap();
  await mavie.says("Boa reunião!");
  await expect(mavie.main.getByText("Volto às")).toBeHidden();
  await page.reload();
  await mavie.says("Boa reunião!");

  await mavie.tap("Já terminou");
  await mavie.says("Chegou a nossa hora!");
  await mavie.tap("Não dá agora");
  await inMeeting.tap();
  await mavie.says("Boa reunião!");
  // The open app moves on by itself, at times that only its screen knows.
  await mavie.passInApp(`${FRIDAY} 20:15`);
  await mavie.says("Boa reunião!");
  await mavie.passInApp(`${FRIDAY} 20:17`);
  await mavie.says("Chegou a nossa hora!");
  await mavie.passInApp(`${FRIDAY} 21:30`);
  await mavie.says("Boa noite!");
});
