// The evening's question about meals, on the home. Its push is in pushes.spec.mjs.
import { FRIDAY, expect, test } from "./mavie.mjs";

const QUESTION = "Você comeu de um jeito que te fez bem hoje?";
const WAY_IN = "Como foi a comida hoje?";
const WAY_TO_CHANGE = "Mudar a resposta da comida";
const CHOICES = ["Sim", "Mais ou menos", "Não"];
const rested = { resting: FRIDAY };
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
  await expect(mavie.main.getByText("Aproveita a noite.")).toBeVisible();
  await mavie.passUntil(`${FRIDAY} 22:00`);
  await expect(mavie.main.getByText("Dorme bem.")).toBeVisible();

  // The next day has nothing to ask yet, whatever the address says.
  await mavie.passUntil("2026-12-26 09:00");
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
  await expect(page).toHaveURL(`${mavie.url}/`);
  await page.goto("/meals");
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
  await expect(mavie.main.getByText("Amanhã tem café da manhã de novo.")).toBeVisible();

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
  await mavie.tap("Mudar a resposta");
  await mavie.tap("Deixar como está");
  await mavie.says("Boa! Conta para hoje.");
  await mavie.tap("Mudar a resposta");
  await mavie.tap("Sim");
  await mavie.says("Boa! Conta para hoje.");
  expect((await mavie.screen()).meal_answer).toBe("yes");
  await page.reload();
  await mavie.says("Boa! Conta para hoje.");
  await expect(mavie.main.getByText("Dorme bem.")).toBeVisible();
});

test("the question fits the smallest iPhone, also with large text", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 22:30`);
  const page = await mavie.open("/meals");
  await page.setViewportSize({ width: 375, height: 667 });
  const fits = async (names) => {
    await mavie.offers(names);
    for (const size of ["100%", "150%"]) {
      await page.evaluate((size) => (document.documentElement.style.fontSize = size), size);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(375);
      for (const button of await mavie.main.getByRole("button").all()) {
        const [width, height] = await button.evaluate((it) => [it.offsetWidth, it.offsetHeight]);
        expect(Math.min(width, height)).toBeGreaterThanOrEqual(44);
      }
    }
  };
  await fits([...CHOICES, "Voltar"]);
  await mavie.tap("Sim");
  await fits(["Mudar a resposta", "Voltar"]);
});
