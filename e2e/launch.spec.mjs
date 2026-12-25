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
  await mavie.setUp(`${FRIDAY} 18:50`, { ...afterWork, not_well: FRIDAY });
  await mavie.open();
  await mavie.says("Então hoje é descanso.");
  await mavie.passUntil(`${FRIDAY} 22:00`);
  await mavie.says("Então hoje é descanso.");
  await mavie.passUntil("2026-12-26 09:00");
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
});
