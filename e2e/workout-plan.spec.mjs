// The Workout Plan: Routines are made by picking exercises in a sheet, and nothing picked is lost.
import { FRIDAY, TEXT_SIZES, expect, isUpdated, openBeforeUpdate, test } from "./mavie.mjs";

const NOT_SAVED = "Não consegui salvar.";
const DISCARD = "Descartar o que você escolheu?";

/** What the state holds of a Routine with ten repetitions of each of these. */
const routine = (id, name, ...exercises) => ({
  id,
  name,
  exercises: exercises.map((exercise) => ({ exercise, amount: { repetitions: { sets: 3, repetitions: 10 } } })),
});
const sheet = (mavie) => mavie.page.locator("[data-sheet]");
const plan = async (mavie) => (await mavie.screen()).routines.map(({ name, exercises }) => [name, exercises.length]);
const openPlan = async (mavie, state) => {
  await mavie.setUp(`${FRIDAY} 15:00`, state);
  const page = await mavie.open("/workout_plan");
  await mavie.says("Plano de treino");
  return page;
};
/** In the sheet, whose title counts what is picked. */
const pick = async (mavie, name, title) => {
  await mavie.tap(name);
  await expect(mavie.button(name)).toHaveAttribute("aria-pressed", "true");
  await expect(sheet(mavie).locator("h1")).toHaveText(title);
};
const isPicking = (mavie, title) => expect(sheet(mavie).locator("h1")).toHaveText(title);
const isClosed = (mavie) => expect(sheet(mavie)).toHaveCount(0);

test("a Routine takes a tap for each exercise, and more can be made and extended", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`);
  const page = await mavie.open();
  await mavie.tap("Ajustes");
  await mavie.tap("Plano de treino");
  await mavie.says("Plano de treino");
  await mavie.pageRests();
  await mavie.tap("Montar uma ficha");
  await isPicking(mavie, "Exercícios");
  await expect(mavie.button("Pronto")).toBeDisabled();
  await expect(mavie.frame).toHaveAttribute("inert", "");
  await pick(mavie, "Leg press", "1 exercício");
  await mavie.tap("Abdômen");
  await expect(mavie.button("Leg press")).toHaveCount(0);
  await pick(mavie, "Prancha", "2 exercícios");
  await mavie.tap("Cardio");
  await pick(mavie, "Esteira", "3 exercícios");
  await mavie.tap("Pronto");
  await isClosed(mavie);
  await expect(mavie.main.locator("p").filter({ hasText: /×|min/ })).toHaveText([
    /Leg press\s*3 × 10/,
    /Prancha\s*3 × 30 s/,
    /Esteira\s*10 min/,
  ]);

  await mavie.tap("Nova ficha");
  await pick(mavie, "Avanço", "1 exercício");
  await mavie.tap("Pronto");
  await isClosed(mavie);
  await expect(mavie.main.locator("h2")).toHaveText(["Ficha A", "Ficha B"]);

  await page.reload();
  await mavie.says("Plano de treino");
  await mavie.button("Adicionar exercícios").last().tap();
  await expect(mavie.button("Avanço")).toHaveAttribute("aria-pressed", "true");
  await pick(mavie, "Stiff", "2 exercícios");
  await mavie.tap("Pronto");
  await isClosed(mavie);
  expect(await plan(mavie)).toEqual([
    ["Ficha A", 3],
    ["Ficha B", 2],
  ]);
  await mavie.tap("Voltar");
  await expect(mavie.main.getByRole("button", { name: "Plano de treino Ficha A, Ficha B" })).toBeVisible();
});

test("the cross asks before it loses something, and only then", async ({ mavie }) => {
  const page = await openPlan(mavie);
  await mavie.tap("Montar uma ficha");
  await page.keyboard.press("Escape");
  await isClosed(mavie);
  await expect(mavie.button("Montar uma ficha")).toBeFocused();

  await mavie.tap("Montar uma ficha");
  await pick(mavie, "Leg press", "1 exercício");
  const question = page.getByRole("dialog", { name: DISCARD });
  const goOn = question.getByRole("button", { name: "Continuar escolhendo" });
  const cross = sheet(mavie).getByRole("button", { name: "Fechar" });
  // The cross, a tap beside the sheet and Escape.
  for (const leave of [
    () => cross.tap(),
    () => page.touchscreen.tap(200, 20),
    () => page.keyboard.press("Escape"),
  ]) {
    await leave();
    await expect(goOn).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(question.getByRole("button", { name: "Descartar" })).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(question).toHaveCount(0);
    await expect(cross).toBeFocused();
    await isPicking(mavie, "1 exercício");
  }
  await cross.tap();
  await question.getByRole("button", { name: "Descartar" }).tap();
  await isClosed(mavie);
  await expect(mavie.frame).not.toHaveAttribute("inert", "");
  await page.reload();
  await mavie.says("Plano de treino");
  await isClosed(mavie);
  expect(await plan(mavie)).toEqual([]);
});

test("a save that fails loses nothing that was picked", async ({ mavie }) => {
  const page = await openPlan(mavie);
  await mavie.tap("Montar uma ficha");
  await pick(mavie, "Leg press", "1 exercício");
  await pick(mavie, "Avanço", "2 exercícios");
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Pronto");
  await expect(sheet(mavie).getByRole("alert")).toContainText(NOT_SAVED);
  await isPicking(mavie, "2 exercícios");
  // Nor does a login that is over.
  await page.unroute("**/api/actions");
  await page.route("**/api/actions", (route) => route.fulfill({ status: 401 }));
  await mavie.tap("Pronto");
  await mavie.says("Oi, eu sou Mavie!");
  await isClosed(mavie);
  await page.reload();
  await isPicking(mavie, "2 exercícios");
  // Nor a tapped push, or an app that was closed.
  await mavie.tapPush("home");
  await isClosed(mavie);
  await page.goto(mavie.url);
  await isPicking(mavie, "2 exercícios");
  await expect(page).toHaveURL(`${mavie.url}/workout_plan`);
  await page.unroute("**/api/actions");

  // The answer alone gets lost.
  await page.route("**/api/actions", async (route) => {
    await route.fetch();
    await route.abort();
  });
  await mavie.tap("Pronto");
  await isClosed(mavie);
  expect(await plan(mavie)).toEqual([["Ficha A", 2]]);
});

test("a new build waits until the sheet is closed", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`, { workout_plan: [routine(1, "Ficha A", "lunge")] });
  const update = await openBeforeUpdate(mavie, "/workout_plan");
  await mavie.tap("Adicionar exercícios");
  await pick(mavie, "Stiff", "2 exercícios");
  await update();
  await mavie.page.clock.runFor(1_000);
  expect(await mavie.page.evaluate(() => window.isOld)).toBe(true);
  await mavie.tap("Pronto");
  await isUpdated(mavie);
  expect(await plan(mavie)).toEqual([["Ficha A", 2]]);
});

test("the plan and the sheet fit the smallest iPhone with normal and large text", async ({ mavie }) => {
  const page = await openPlan(mavie, { workout_plan: [routine(1, "Ficha A", "incline_dumbbell_press", "lunge")] });
  const fits = async () => {
    for (const textSize of TEXT_SIZES) {
      await mavie.useSmallestPhone(textSize);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(375);
      const small = await mavie.main.evaluate((main) =>
        [...main.querySelectorAll("button:not([data-unseen])")]
          .filter((it) => Math.min(it.offsetWidth, it.offsetHeight) < 44)
          .map((it) => it.innerText),
      );
      expect(small).toEqual([]);
    }
  };
  await fits();
  await mavie.tap("Adicionar exercícios");
  await isPicking(mavie, "2 exercícios");
  await fits();
  // It stays as high however little is in it, with the bar in place.
  await mavie.useSmallestPhone("100%");
  await page.setViewportSize({ width: 440, height: 956 });
  const top = () => sheet(mavie).evaluate((it) => it.offsetHeight);
  const before = await top();
  await sheet(mavie).getByRole("button", { name: "Cardio" }).tap();
  await expect(mavie.button("Leg press")).toHaveCount(0);
  expect(await top()).toBe(before);
});
