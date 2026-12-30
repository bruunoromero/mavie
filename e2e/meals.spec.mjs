// The evening's question about meals, as a half sheet over the home. Its push is in pushes.spec.mjs.
import { FRIDAY, TEXT_SIZES, expect, notes, test } from "./mavie.mjs";

const QUESTION = "Você comeu de um jeito que te fez bem hoje?";
const WAY_IN = "Comida hoje? Toca para contar";
const WAY_TO_CHANGE = "Comida Mudar resposta";
const CHOICES = ["Sim", "Mais ou menos", "Não"];
const onTheWay = { set_off: { day: FRIDAY, at: "2026-12-25T23:50:00Z" } };
const started = { check_ins: [{ habit: "movement", day: FRIDAY }] };

test("the home opens the meals half sheet from any evening situation, and returns to where it was", async ({ mavie }) => {
  let page;
  for (const [name, state, title] of [
    ["at night", { fuel: notes(1) }, "Boa noite!"],
    ["on the way", onTheWay, "Me avisa quando chegar."],
    ["after a start", started, "Você começou!"],
  ]) {
    await mavie.setUp(`${FRIDAY} 21:00`, state);
    if (!page) page = await mavie.open();
    else await page.reload();
    await mavie.says(title);
    if (name === "at night") await expect(mavie.skyNote).toBeVisible();
    await mavie.tap(WAY_IN);
    await mavie.says(QUESTION);
    await mavie.offers(CHOICES);
    await expect(mavie.button("Fechar")).toBeVisible();
    await mavie.tap("Mais ou menos");
    await mavie.says("Boa! Conta para hoje.");
    await expect(mavie.main.getByRole("status")).toHaveText("Boa! Conta para hoje. Aproveita a noite.");
    await mavie.offers(["Mudar a resposta", "Pronto"]);
    await mavie.tap("Pronto");
    await mavie.says(title);
    await expect(mavie.button(WAY_TO_CHANGE)).toBeVisible();
    if (name === "at night") await expect(mavie.skyNote).toBeVisible();
    // It is no check-in for Movement.
    expect((await mavie.screen()).checked_in, name).toBe(name === "after a start");
  }
});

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

test("an answer can be changed, Escape closes the sheet, and an unsaved answer is told", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 22:30`);
  const page = await mavie.open("/meals");
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Não");
  await mavie.says("Não consegui salvar.");
  await page.unroute("**/api/actions");
  await mavie.offers(CHOICES);
  await mavie.tap("Não");
  await mavie.says("Valeu por me contar.");
  await expect(mavie.main.getByText("Amanhã tem café da manhã de novo.", { exact: true })).toBeVisible();

  // Escape closes the half sheet back to the home, where tapping Comida opens the choices at once.
  await page.keyboard.press("Escape");
  await mavie.says("Boa noite!");
  await mavie.button(WAY_TO_CHANGE).focus();
  await page.keyboard.press("Enter");
  await mavie.says(QUESTION);
  await page.keyboard.press("Escape");
  await mavie.says("Boa noite!");
  await expect(mavie.button(WAY_TO_CHANGE)).toBeFocused();
  await mavie.tap(WAY_TO_CHANGE);
  await mavie.says(QUESTION);
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Sim");
  await mavie.says("Não consegui salvar.");
  await mavie.offers(CHOICES);
  await page.unroute("**/api/actions");
  await mavie.tap("Sim");
  await mavie.says("Boa! Conta para hoje.");

  // Whoever picks the existing answer keeps it with nothing left unsaved.
  await mavie.tap("Mudar a resposta");
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Não");
  await mavie.says("Não consegui salvar.");
  await page.unroute("**/api/actions");
  await mavie.tap("Sim");
  await mavie.says("Boa! Conta para hoje.");

  // Closing clears a failed change as well.
  await mavie.tap("Mudar a resposta");
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Não");
  await mavie.says("Não consegui salvar.");
  await page.unroute("**/api/actions");
  await mavie.tap("Fechar");
  await mavie.says("Boa noite!");
  expect((await mavie.screen()).meal_answer).toBe("yes");
  await page.goto(mavie.url + "/meals");
  await mavie.says("Boa! Conta para hoje.");
  await expect(mavie.main.getByText("Dorme bem.", { exact: true })).toBeVisible();
});

test("the question fits the smallest iPhone, also with large text", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 22:30`);
  await mavie.open("/meals");
  const fits = async (names) => {
    await mavie.offers(names);
    await expect(mavie.button("Fechar")).toBeVisible();
    for (const size of TEXT_SIZES) {
      await mavie.useSmallestPhone(size);
      await mavie.fits();
      // Clear of the edges, with the way out at the leading one.
      const dialog = mavie.page.getByRole("dialog");
      await dialog.evaluate((it) => Promise.all(it.getAnimations().map((animation) => animation.finished)));
      const sheet = await dialog.boundingBox();
      expect(sheet.x, size).toBeGreaterThanOrEqual(8);
      expect(sheet.x + sheet.width, size).toBeLessThanOrEqual(375 - 8);
      expect(sheet.y + sheet.height, size).toBeLessThanOrEqual(667 - 8);
      const close = await mavie.button("Fechar").boundingBox();
      expect(close.x + close.width, size).toBeLessThan(375 / 2);
    }
  };
  await fits(CHOICES);
  await mavie.tap("Sim");
  await fits(["Mudar a resposta", "Pronto"]);
});
