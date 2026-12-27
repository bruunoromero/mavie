// A Vacation: turned on in the settings, over by itself or with one tap there or on the home.
import { FRIDAY, expect, isUpdated, openBeforeUpdate, test } from "./mavie.mjs";

const TITLE = "Boas férias!";
const QUESTION = "Quando a gente se mexe hoje?";
const WELCOME = "Que bom que você voltou!";
const AWAY = { vacations: [{ from: FRIDAY, back: "2026-12-29" }] };
const CANNOT_BE = "Esse dia não dá. Pode ser de amanhã até daqui a um ano.";
const START = "Começar as férias";

const field = (mavie) => mavie.main.getByLabel("Dia da volta", { exact: true });
const backOn = async (mavie) => (await mavie.screen()).back_on;
const meetsAgain = (mavie, day) =>
  expect(mavie.main.getByText(`Aproveita. A gente se vê dia ${day}.`, { exact: true })).toBeVisible();

test("it is turned on in the settings and ended on the home", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 14:00`);
  await mavie.open();
  await mavie.says(QUESTION);
  await mavie.tap("Ajustes");
  await expect(field(mavie)).toHaveValue("2027-01-01");
  await mavie.tap(START);
  await expect(mavie.button("Já voltei")).toBeVisible();
  expect(await backOn(mavie)).toBe("2027-01-01");

  await mavie.tap("Fechar");
  await mavie.says(TITLE);
  await meetsAgain(mavie, "1º de janeiro");
  await mavie.offers(["Já voltei", "Já comecei"]);
  await expect(mavie.bottle("0 hoje")).toBeVisible();

  await mavie.tap("Já voltei");
  await mavie.says(QUESTION);
  await expect(mavie.bottle("0 de 2")).toBeVisible();
  expect(await backOn(mavie)).toBeNull();
});

test("the day back is changed and the Vacation ended in the settings", async ({ mavie }) => {
  await mavie.setUp("2026-12-26 14:00", AWAY);
  await mavie.open();
  await mavie.says(TITLE);
  await meetsAgain(mavie, "29 de dezembro");
  await mavie.tap("Ajustes");
  await expect(field(mavie)).toHaveValue("2026-12-29");
  // Closing the page leaves the field too, and saves it.
  await field(mavie).fill("2027-01-05");
  await mavie.tap("Fechar");
  await meetsAgain(mavie, "5 de janeiro");
  expect(await backOn(mavie)).toBe("2027-01-05");

  await mavie.tap("Ajustes");
  await mavie.tap("Já voltei");
  await expect(mavie.button(START)).toBeVisible();
  await mavie.tap("Fechar");
  await mavie.says(WELCOME);
});

test("a day that can't be is said, and nothing is saved", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 14:00`);
  await mavie.open();
  await mavie.tap("Ajustes");
  for (const day of [FRIDAY, "2027-12-26", ""]) {
    await field(mavie).fill(day);
    // The tap leaves the field first, or an iPhone lets it stay there.
    await mavie.tap(START);
    await expect(mavie.objection).toContainText(CANNOT_BE);
    await expect(field(mavie)).toHaveValue(day);
    expect(await backOn(mavie)).toBeNull();
  }
  await mavie.tap("Deixar como está");
  await expect(mavie.objection).toHaveCount(0);
  await expect(field(mavie)).toHaveValue("2027-01-01");

  await field(mavie).fill("2027-12-25");
  await mavie.button(START).evaluate((it) => it.click());
  await expect(mavie.button("Já voltei")).toBeVisible();
  expect(await backOn(mavie)).toBe("2027-12-25");
  await field(mavie).fill(FRIDAY);
  await field(mavie).blur();
  await expect(mavie.objection).toContainText(CANNOT_BE);
  expect(await backOn(mavie)).toBe("2027-12-25");
});

test("a new build waits until the day back is saved", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 14:00`);
  const update = await openBeforeUpdate(mavie);
  await mavie.tap("Ajustes");
  await field(mavie).fill("2027-01-10");
  await field(mavie).blur();
  await update();
  await mavie.page.clock.fastForward(1_000);
  expect(await mavie.page.evaluate(() => window.isOld === true)).toBe(true);
  await mavie.tap(START);
  await isUpdated(mavie);
  expect(await backOn(mavie)).toBe("2027-01-10");
});

test("a check-in is celebrated on the hill, and its undo leads back to the beach", async ({ mavie }) => {
  await mavie.setUp("2026-12-26 14:00", AWAY);
  const page = await mavie.open();
  const beach = page.locator("main .fill-parasol");
  const sunglasses = page.locator("[data-mavie] .fill-sunglasses");
  const flower = mavie.main.getByRole("img", { name: "Uma flor aberta nesta semana" });
  await mavie.says(TITLE);
  await expect(beach).toHaveCount(1);
  await expect(sunglasses).toHaveCount(1);
  await expect(page.locator("main .fill-flower")).toHaveCount(0);
  await mavie.tap("Já comecei");
  await expect(flower).toBeVisible();
  await expect(beach).toHaveCount(0);
  await expect(sunglasses).toHaveCount(0);
  // The first tap may only end the celebration.
  await expect(async () => {
    await mavie.tap("Desfazer");
    await expect(mavie.button("Já voltei")).toBeVisible({ timeout: 500 });
  }).toPass();
  await mavie.says(TITLE);
  await expect(beach).toHaveCount(1);
  await expect(flower).toHaveCount(0);
});

test("what is tapped on a screen from before counts, and ends no Vacation", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 12:00`);
  await mavie.open();
  await mavie.says(QUESTION);
  // On another device.
  await mavie.act({ go_on_vacation: { back: "2026-12-29" } });
  await mavie.tap("19:00 Depois");
  await mavie.says(TITLE);
  await mavie.tap("Já voltei");
  await mavie.says("Combinado: às 19:00");
});

test("it ends by itself, also in an open app", async ({ mavie }) => {
  await mavie.setUp("2026-12-29 03:58", AWAY);
  await mavie.open("/meals");
  await mavie.says(TITLE);
  await mavie.isHome();
  await mavie.passUntil("2026-12-29 04:01");
  await expect(mavie.button("Já voltei")).toHaveCount(0);
  await mavie.passUntil("2026-12-29 09:00");
  await mavie.says(WELCOME);
  await expect(mavie.main.getByText(`${QUESTION} Sem resposta, fica às 19:00.`, { exact: true })).toBeVisible();

  // Once there was an answer, the question is the usual one again.
  await mavie.tap("19:00 Depois");
  await mavie.says("Combinado: às 19:00");
  await mavie.passUntil("2026-12-30 09:00");
  await mavie.says("Hoje é dia de escritório.");
});

test("an Office Day and one without a slot left welcome the owner too", async ({ mavie }) => {
  await mavie.setUp("2026-12-28 12:00", AWAY);
  await mavie.open();
  await mavie.tap("Já voltei");
  await mavie.says(WELCOME);
  await expect(mavie.main.getByText("Hoje a gente só cuida da água e da comida.", { exact: true })).toBeVisible();
  // Another answer is another situation, and there is no second welcome.
  await mavie.tap("Hoje estou em casa");
  await mavie.says(QUESTION);

  await mavie.setUp("2026-12-26 19:30", AWAY);
  await mavie.open();
  await mavie.tap("Já voltei");
  await mavie.says(WELCOME);
  await expect(mavie.main.getByText("Do jeito que der. Começar já vale.", { exact: true })).toBeVisible();
});
