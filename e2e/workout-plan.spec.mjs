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

const SEARCH = "Buscar ou criar exercício";
const search = (mavie) => sheet(mavie).getByRole("searchbox", { name: SEARCH });
const rows = (mavie) => sheet(mavie).locator("[data-exercise]");

test("the search finds in all groups, and adds what isn't there", async ({ mavie }) => {
  const page = await openPlan(mavie);
  await mavie.tap("Montar uma ficha");
  await mavie.tap("Cardio");
  await search(mavie).tap();
  await expect(search(mavie)).toBeFocused();
  await page.keyboard.type("elevacao pel");
  await expect(rows(mavie)).toHaveText(["Elevação pélvica", "Elevação pélvica na máquina"]);
  await pick(mavie, "Elevação pélvica na máquina", "1 exercício");
  await mavie.tap("Limpar busca");
  await expect(search(mavie)).toBeFocused();
  await expect(search(mavie)).toHaveValue("");
  await expect(rows(mavie)).toHaveCount(6);

  await page.keyboard.type("Remada cavalinho");
  await expect(rows(mavie)).toHaveCount(0);
  await page.keyboard.press("Enter");
  await expect(search(mavie)).not.toBeFocused();
  await mavie.tap("Criar “Remada cavalinho”");
  await isPicking(mavie, "2 exercícios");
  // It comes first in the whole list, picked and in sight.
  await expect(search(mavie)).toHaveValue("");
  await expect(rows(mavie).first()).toHaveText("Remada cavalinho");
  await expect(rows(mavie).first()).toHaveAttribute("aria-pressed", "true");
  await expect(rows(mavie).first()).toBeInViewport();
  await expect(rows(mavie).first()).toBeFocused();
  await mavie.tap("Pronto");
  await isClosed(mavie);
  await expect(mavie.main.locator("p").filter({ hasText: "cavalinho" })).toHaveText(/3 × 10/);

  // It stays in the list, for any other Routine.
  await page.reload();
  await mavie.tap("Nova ficha");
  await mavie.tap("Meus");
  await expect(rows(mavie)).toHaveText(["Remada cavalinho"]);
  await expect(rows(mavie).first()).toHaveAttribute("aria-pressed", "false");
});

test("the name of a new exercise is not lost, whatever goes wrong", async ({ mavie }) => {
  const page = await openPlan(mavie);
  const name = "Remada cavalinho";
  const create = `Criar “${name}”`;
  await mavie.tap("Montar uma ficha");
  await search(mavie).fill(name);
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap(create);
  await expect(sheet(mavie).getByRole("alert")).toContainText(NOT_SAVED);
  await expect(search(mavie)).toHaveValue(name);
  await isPicking(mavie, "Exercícios");
  // Nor by a reload or a tapped push, or by closing the sheet, which has nothing to ask about.
  await page.reload();
  await expect(search(mavie)).toHaveValue(name);
  await mavie.tapPush("home");
  await isClosed(mavie);
  await page.goto(`${mavie.url}/workout_plan`);
  await mavie.tap("Montar uma ficha");
  await expect(search(mavie)).toHaveValue(name);
  await sheet(mavie).getByRole("button", { name: "Fechar" }).tap();
  await isClosed(mavie);
  await mavie.tap("Montar uma ficha");
  await expect(search(mavie)).toHaveValue(name);

  // The answer alone gets lost.
  await page.unroute("**/api/actions");
  await page.route("**/api/actions", async (route) => {
    await route.fetch();
    await route.abort();
  });
  await mavie.tap(create);
  await isPicking(mavie, "1 exercício");
  await expect(search(mavie)).toHaveValue("");
  // What was only searched for is over with the sheet.
  await page.unroute("**/api/actions");
  await search(mavie).fill("leg");
  await mavie.tap("Pronto");
  await isClosed(mavie);
  await mavie.tap("Nova ficha");
  await expect(search(mavie)).toHaveValue("");
});

test("the search stays above the keyboard, and nothing moves under a finger", async ({ mavie }) => {
  // An iPhone lays its keyboard over the app, and only says how much of it is still seen.
  await mavie.context.addInitScript(() => {
    const seen = Object.assign(new EventTarget(), { offsetTop: 0, height: innerHeight, width: innerWidth });
    Object.defineProperty(window, "visualViewport", { configurable: true, value: seen });
    window.showKeyboard = (height, offsetTop = 0) => {
      Object.assign(seen, { offsetTop, height: document.documentElement.clientHeight - height });
      seen.dispatchEvent(new Event("resize"));
    };
  });
  const page = await openPlan(mavie);
  await mavie.useSmallestPhone("100%");
  await mavie.tap("Montar uma ficha");
  await sheet(mavie).evaluate((it) => Promise.all(it.getAnimations().map((rise) => rise.finished)));
  const field = async () => {
    const { y, height } = await search(mavie).boundingBox();
    return { top: y, bottom: y + height };
  };
  const top = () => sheet(mavie).evaluate((it) => it.getBoundingClientRect().top);
  const before = { ...(await field()), sheet: await top() };
  expect(before.bottom).toBeLessThan(667 - 16);

  await search(mavie).tap();
  await page.evaluate(() => window.showKeyboard(300));
  await expect.poll(async () => (await field()).bottom).toBeLessThan(667 - 300);
  // The bar with the tick stays where it is.
  expect(await top()).toBe(before.sheet);
  await page.evaluate(() => window.showKeyboard(300, 40));
  await expect.poll(async () => (await field()).bottom).toBeGreaterThan(667 - 300 - 40);
  expect(await top()).toBe(before.sheet + 40);
  await page.evaluate(() => window.showKeyboard(300));

  await page.keyboard.type("Remada cavalinho");
  const create = mavie.button("Criar “Remada cavalinho”");
  expect((await create.boundingBox()).y + 60).toBeLessThan((await field()).top);
  // The tap takes the focus away, and still counts where the button was.
  await create.tap();
  await isPicking(mavie, "1 exercício");
  // Also if the phone forgets to say that the keyboard is gone.
  await expect.poll(async () => (await field()).top).toBe(before.top);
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
  await search(mavie).fill("Agachamento búlgaro com halteres");
  await expect(mavie.button("Criar “Agachamento búlgaro com halteres”")).toBeVisible();
  await fits();
  await mavie.tap("Limpar busca");
  // It stays as high however little is in it, with the bar in place.
  await mavie.useSmallestPhone("100%");
  await page.setViewportSize({ width: 440, height: 956 });
  const top = () => sheet(mavie).evaluate((it) => it.offsetHeight);
  const before = await top();
  await sheet(mavie).getByRole("button", { name: "Cardio" }).tap();
  await expect(mavie.button("Leg press")).toHaveCount(0);
  expect(await top()).toBe(before);
});
