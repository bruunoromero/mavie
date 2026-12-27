// The evening's question about meals, on the home. Its push is in pushes.spec.mjs.
import { FRIDAY, TEXT_SIZES, expect, test } from "./mavie.mjs";

const QUESTION = "Você comeu de um jeito que te fez bem hoje?";
const WAY_IN = "Como foi a comida hoje?";
const WAY_TO_CHANGE = "Mudar a resposta da comida";
const CHOICES = ["Sim", "Mais ou menos", "Não"];
const rested = { rested: [FRIDAY] };
const onTheWay = { set_off: { day: FRIDAY, at: "2026-12-25T23:50:00Z" } };
const started = { check_ins: [{ habit: "movement", day: FRIDAY }] };

for (const [name, state, title] of [
  ["at night", {}, "Boa noite!"],
  ["on a day of rest", rested, "Então hoje é descanso."],
  ["on the way", onTheWay, "Me avisa quando chegar."],
  ["after a start", started, "Você começou!"],
]) {
  test(`the home leads to the question ${name}, and back to where it was`, async ({ mavie }) => {
    await mavie.setUp(`${FRIDAY} 21:00`, state);
    await mavie.open();
    await mavie.says(title);
    await mavie.tap(WAY_IN);
    await mavie.says(QUESTION);
    await mavie.offers([...CHOICES, "Voltar"]);
    await expect(mavie.button(WAY_IN)).toBeHidden();
    await mavie.tap("Mais ou menos");
    await mavie.says("Boa! Conta para hoje.");
    await mavie.tap("Voltar");
    await mavie.says(title);
    await expect(mavie.button(WAY_TO_CHANGE)).toBeVisible();
    // It is no check-in for Movement.
    expect((await mavie.screen()).checked_in).toBe(name === "after a start");
  });
}

test("it is offered from 20:00 until the day ends, also in an app that stays open", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 19:55`);
  const page = await mavie.open();
  await mavie.says("Chegou a nossa hora!");
  await expect(mavie.button(WAY_IN)).toBeHidden();
  await mavie.passUntil(`${FRIDAY} 20:00`);
  await mavie.tap(WAY_IN);
  await mavie.tap("Sim");
  await expect(mavie.main.getByText("Aproveita a noite.", { exact: true })).toBeVisible();
  await mavie.passUntil(`${FRIDAY} 22:00`);
  await expect(mavie.main.getByText("Dorme bem.", { exact: true })).toBeVisible();

  // The next day has nothing to ask yet, whatever the address says.
  await mavie.passUntil("2026-12-26 09:00");
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
  await expect(page).toHaveURL(`${mavie.url}/`);
  await page.goto(mavie.url + "/meals");
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
  await expect(page).toHaveURL(`${mavie.url}/`);
});

test("an answer can be changed, and one that isn't saved is told", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 22:30`);
  const page = await mavie.open("/meals");
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Não");
  await mavie.says("Não consegui salvar.");
  await page.unroute("**/api/actions");
  await mavie.offers([...CHOICES, "Voltar"]);
  await mavie.tap("Não");
  await mavie.says("Valeu por me contar.");
  await expect(mavie.main.getByText("Amanhã tem café da manhã de novo.", { exact: true })).toBeVisible();

  // From the home it leads to the choices at once.
  await mavie.tap("Voltar");
  await mavie.tap(WAY_TO_CHANGE);
  await mavie.says(QUESTION);
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Sim");
  await mavie.says("Não consegui salvar.");
  await mavie.offers([...CHOICES, "Deixar como está"]);
  await page.unroute("**/api/actions");
  await mavie.tap("Sim");
  await mavie.says("Boa! Conta para hoje.");
  // Whoever keeps the answer has nothing left that wasn't saved.
  for (const way of ["Deixar como está", "Sim"]) {
    await mavie.tap("Mudar a resposta");
    await page.route("**/api/actions", (route) => route.abort());
    await mavie.tap("Não");
    await mavie.says("Não consegui salvar.");
    await page.unroute("**/api/actions");
    await mavie.tap(way);
    await mavie.says("Boa! Conta para hoje.");
  }
  expect((await mavie.screen()).meal_answer).toBe("yes");
  await page.reload();
  await mavie.says("Boa! Conta para hoje.");
  await expect(mavie.main.getByText("Dorme bem.", { exact: true })).toBeVisible();
});

test("the question fits the smallest iPhone, also with large text", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 22:30`);
  await mavie.open("/meals");
  const fits = async (names) => {
    await mavie.offers(names);
    for (const size of TEXT_SIZES) {
      await mavie.useSmallestPhone(size);
      await mavie.fits();
    }
  };
  await fits([...CHOICES, "Voltar"]);
  await mavie.tap("Sim");
  await fits(["Mudar a resposta", "Voltar"]);
});
