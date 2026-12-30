// A Workout, from "Começar" to "Terminar". The rules for when one ends are tested in rules/.
import { AFTER_WORK, FRIDAY, TEXT_SIZES, expect, movingAt, test } from "./mavie.mjs";

const RUNNING = { workouts: [{ id: 1, day: FRIDAY, started: "2026-12-25T17:00:00Z", day_ends: "2026-12-26T07:00:00Z", finished: null }] };

test("one goes from the home to its celebration, also over a reload", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, ...movingAt("outside") });
  const page = await mavie.open();
  await mavie.tap("Começar");
  await mavie.says("Treino de hoje");
  await mavie.offers(["Começar", "Já me mexi"]);
  await mavie.tap("Começar");
  await mavie.says("Vai no seu ritmo");
  await expect(page).toHaveURL(/\/workout$/);
  expect((await mavie.screen()).checked_in).toBe(false);

  await page.reload();
  await mavie.says("Vai no seu ritmo");
  await mavie.pageRests();
  await mavie.tap("Voltar ao início");
  await mavie.isHome();
  await mavie.says("Treino rolando");
  await mavie.offers(["Continuar"]);
  await expect(page.locator("main .fill-trail")).toHaveCount(1);
  await mavie.foot.getByRole("button").first().tap();
  await expect(mavie.bottle("1 de 2")).toBeVisible();
  await page.reload();
  await mavie.says("Treino rolando");

  await mavie.tap("Continuar");
  await mavie.says("Vai no seu ritmo");
  await mavie.pageRests();
  await mavie.tap("Terminar");
  await expect(page.locator("[data-celebration]")).toHaveCount(1);
  await mavie.isHome();
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect(await mavie.screen()).toMatchObject({ checked_in: true, days_moved: 1, workout: null });
});

test("closing the sheet starts nothing, and moving without the app counts at once", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open();
  await mavie.tap("Hoje é diferente");
  await mavie.offers(["Hoje não", "Escritório", "Já me mexi", "Começar agora"]);
  await mavie.tap("Começar agora");
  await mavie.says("Treino de hoje");
  await mavie.tap("Fechar");
  await mavie.says("Como é hoje?");
  expect((await mavie.state()).workouts).toEqual([]);

  await mavie.checkIn("Começar agora");
  await expect(page.locator("[data-celebration]")).toHaveCount(1);
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect(await mavie.state()).toMatchObject({ check_ins: [{ day: FRIDAY }], workouts: [] });
});

test("discarding asks first, and leads back to where the day was", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  const page = await mavie.open();
  await mavie.startWorkout();
  const confirmation = page.getByRole("dialog");
  await mavie.tap("Descartar treino");
  await expect(confirmation).toContainText("Descartar este treino?");
  await confirmation.getByRole("button", { name: "Continuar treinando" }).tap();
  await expect(confirmation).toHaveCount(0);
  await expect(mavie.button("Descartar treino")).toBeFocused();

  await mavie.tap("Descartar treino");
  await confirmation.getByRole("button", { name: "Descartar", exact: true }).tap();
  await mavie.isHome();
  await mavie.says("Está quase na hora!");
  expect((await mavie.state()).workouts).toEqual([]);
});

test("nothing is shown as started, finished or discarded if it isn't saved", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  const page = await mavie.open();
  const lose = () => page.route("**/api/actions", (route) => route.abort());
  const find = () => page.unroute("**/api/actions");
  await lose();
  await mavie.tap("Começar");
  await mavie.tap("Começar");
  await mavie.says("Não consegui salvar.");
  await expect(mavie.frame).toHaveCount(0);
  await find();
  await mavie.startWorkout();

  const trouble = mavie.main.getByRole("alert").filter({ hasText: "Não consegui salvar." });
  await lose();
  await mavie.tap("Terminar");
  await expect(trouble).toBeVisible();
  await mavie.says("Vai no seu ritmo");
  await mavie.tap("Descartar treino");
  await page.getByRole("dialog").getByRole("button", { name: "Descartar", exact: true }).tap();
  await expect(trouble).toBeVisible();
  await find();
  await mavie.tap("Terminar");
  await expect(mavie.button("Desfazer")).toBeVisible();
});

test("one that was saved while its answer got lost is found and celebrated", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  const page = await mavie.open();
  const loseAnswer = () =>
    page.route("**/api/actions", async (route) => {
      await route.fetch();
      await route.abort();
    });
  await loseAnswer();
  await mavie.tap("Começar");
  await mavie.tap("Começar");
  await mavie.says("Vai no seu ritmo");
  await mavie.pageRests();
  await mavie.tap("Terminar");
  await expect(page.locator("[data-celebration]")).toHaveCount(1);
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect(await mavie.state()).toMatchObject({ check_ins: [{ day: FRIDAY }], workouts: [{ day: FRIDAY }] });
});

test("a forgotten one goes from the open page, and its address leads home", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 14:00`, RUNNING);
  const page = await mavie.open("/workout");
  await mavie.says("Vai no seu ritmo");
  await mavie.pageRests();
  await mavie.passUntil(`${FRIDAY} 17:00`);
  await mavie.isHome();
  await expect(mavie.main.getByRole("alert").filter({ hasText: /./ })).toHaveCount(0);
  expect((await mavie.screen()).checked_in).toBe(false);
  await page.goto(new URL("/workout", mavie.url).href);
  await mavie.isHome();
});

test("the sheet and the page fit the smallest iPhone with normal and large text", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  await mavie.open();
  await mavie.tap("Começar");
  for (const textSize of TEXT_SIZES) {
    await mavie.useSmallestPhone(textSize);
    await mavie.fits();
  }
  await mavie.tap("Começar");
  await mavie.says("Vai no seu ritmo");
  await mavie.pageRests();
  for (const textSize of TEXT_SIZES) {
    await mavie.useSmallestPhone(textSize);
    await mavie.fits();
    await expect(mavie.button("Terminar")).toBeInViewport({ ratio: 0.99 });
  }
});
