// The Workout Plan: Routines are made by picking exercises in a sheet, and nothing picked is lost.
import { putFinger } from "./finger.mjs";
import { FRIDAY, TEXT_SIZES, expect, holdFrames, isUpdated, openBeforeUpdate, test } from "./mavie.mjs";

const NOT_SAVED = "Não consegui salvar.";
const DISCARD = "Descartar o que você escolheu?";

/** What the state holds of a Routine with ten repetitions of each of these. */
const routine = (id, name, ...exercises) => ({
  id,
  name,
  exercises: exercises.map((exercise) => ({ exercise, amount: { repetitions: { sets: 3, repetitions: 10 } } })),
});
const sheet = (mavie) => mavie.page.locator("[data-sheet]");
/** Without the tiny ones, of which one is there from the start. */
const plan = async (mavie) =>
  (await mavie.screen()).routines.filter((it) => !it.is_tiny).map(({ name, exercises }) => [name, exercises.length]);
const openPlan = async (mavie, state) => {
  await mavie.setUp(`${FRIDAY} 15:00`, state);
  const page = await mavie.open("/workout_plan");
  await mavie.says("Plano de treino");
  return page;
};
/** Opens Ficha A with these exercises, over the plan. */
const openRoutine = async (mavie, ...exercises) => {
  const page = await openPlan(mavie, { workout_plan: [routine(1, "Ficha A", ...exercises)] });
  await mavie.main.getByRole("button", { name: /^Ficha A/ }).tap();
  await mavie.says("Ficha A");
  await mavie.pageRests();
  return page;
};
/** The exercises of the open Routine, without what is below them. */
const rows = (mavie) => mavie.main.locator(".grouped-list").first().locator("button").filter({ hasText: /×|min/ });
const names = async (mavie) =>
  (await mavie.screen()).routines[0]?.exercises.map(({ exercise }) => exercise.own ?? exercise);
/** What a finger drags the row of this exercise by. */
const handle = (mavie, name) =>
  mavie.main.locator(".list-row").filter({ hasText: name }).locator("[data-drags]");
const middle = async (it) => {
  const { x, y, width, height } = await it.boundingBox();
  return [x + width / 2, y + height / 2];
};
/** In the sheet, whose title counts what is picked. */
const pick = async (mavie, name, title) => {
  await mavie.tap(name);
  await expect(mavie.button(name)).toHaveAttribute("aria-pressed", "true");
  await expect(sheet(mavie).locator("h1")).toHaveText(title);
};
const isPicking = (mavie, title) => expect(sheet(mavie).locator("h1")).toHaveText(title);
const isAt = (mavie, place) => expect(mavie.button(place)).toHaveAttribute("aria-pressed", "true");
const isClosed = (mavie) => expect(sheet(mavie)).toHaveCount(0);

test("a Routine takes a tap for each exercise, and more can be made and extended", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`);
  const page = await mavie.open();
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
  await mavie.says("Ficha A");
  await expect(rows(mavie)).toHaveText([/Leg press\s*3 × 10/, /Prancha\s*3 × 30 s/, /Esteira\s*10 min/]);

  await mavie.tap("Voltar");
  await mavie.pageRests();
  await mavie.tap("Nova ficha");
  await pick(mavie, "Avanço", "1 exercício");
  await mavie.tap("Pronto");
  await mavie.says("Ficha B");

  await page.reload();
  await mavie.says("Ficha B");
  await mavie.pageRests();
  await mavie.tap("Adicionar exercícios");
  await expect(mavie.button("Avanço")).toHaveAttribute("aria-pressed", "true");
  await pick(mavie, "Stiff", "2 exercícios");
  await mavie.tap("Pronto");
  await isClosed(mavie);
  expect(await plan(mavie)).toEqual([
    ["Ficha A", 3],
    ["Ficha B", 2],
  ]);
  await mavie.tap("Voltar");
  await mavie.says("Plano de treino");
  await expect(mavie.button("Ficha A Leg press, Prancha, Esteira")).toBeVisible();
  await mavie.pageRests();
  await mavie.tap("Fechar");
  await mavie.isHome();
  await expect(page).toHaveURL(`${mavie.url}/`);
});

test("the place narrows the list, and is kept with what is picked", async ({ mavie }) => {
  const page = await openPlan(mavie);
  await mavie.tap("Montar uma ficha");
  await expect(sheet(mavie).getByRole("group", { name: "Lugar" }).getByRole("button")).toHaveText(["Academia", "Em casa", "Na rua"]);
  await isAt(mavie, "Academia");
  await expect(mavie.button("Caminhada")).toHaveCount(0);
  await pick(mavie, "Leg press", "1 exercício");
  await pick(mavie, "Remada na máquina", "2 exercícios");
  // Nothing for the shoulders is there outside, so no filter leads to an empty list.
  await mavie.tap("Ombros");
  await mavie.tap("Na rua");
  await expect(mavie.button("Ombros")).toHaveCount(0);
  await isAt(mavie, "Todos");
  await expect(mavie.button("Caminhada")).toBeVisible();
  await expect(mavie.button("Esteira")).toHaveCount(0);
  // One that was tapped away stays below the finger.
  await mavie.tap("Remada na máquina");
  await isPicking(mavie, "1 exercício");
  await expect(mavie.button("Remada na máquina")).toHaveAttribute("aria-pressed", "false");

  await page.reload();
  await isPicking(mavie, "1 exercício");
  await isAt(mavie, "Na rua");
  await isAt(mavie, "Leg press");
  await mavie.tap("Em casa");
  await expect(mavie.button("Remada na máquina")).toHaveCount(0);
  await isAt(mavie, "Leg press");
  // The search finds all, and the place means nothing there.
  await search(mavie).fill("remada na maq");
  await expect(mavie.button("Remada na máquina")).toBeVisible();
  await expect(mavie.button("Em casa")).toHaveCount(0);
  await mavie.tap("Limpar busca");
  await isAt(mavie, "Em casa");
  await mavie.tap("Pronto");
  await isClosed(mavie);
  await mavie.says("Ficha A");
  await isAt(mavie, "Em casa");
  expect((await mavie.screen()).routines.at(-1)).toMatchObject({ name: "Ficha A", place: "home" });
});

test("the place changes on the page of a Routine, takes nothing out, and comes back if that fails", async ({ mavie }) => {
  const page = await openRoutine(mavie, "leg_press", "lunge");
  await isAt(mavie, "Academia");
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Na rua");
  await expect(mavie.main.getByRole("alert").first()).toContainText(NOT_SAVED);
  await isAt(mavie, "Academia");
  await page.unroute("**/api/actions");
  await mavie.tap("Em casa");
  await isAt(mavie, "Em casa");
  await expect.poll(async () => (await mavie.screen()).routines[0].place).toBe("home");
  await page.reload();
  await isAt(mavie, "Em casa");
  expect(await names(mavie)).toEqual(["leg_press", "lunge"]);

  // A new place alone is something to lose in the sheet.
  await mavie.tap("Adicionar exercícios");
  await isPicking(mavie, "2 exercícios");
  await sheet(mavie).getByRole("button", { name: "Na rua" }).tap();
  await sheet(mavie).getByRole("button", { name: "Fechar" }).tap();
  await expect(page.getByRole("dialog", { name: DISCARD })).toBeVisible();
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

test("the sheet is pulled down like a page, and loses nothing that was picked", async ({ mavie }) => {
  const page = await openPlan(mavie);
  await page.emulateMedia({ reducedMotion: "no-preference" });
  const cross = sheet(mavie).getByRole("button", { name: "Fechar" });
  const isInPlace = () => expect.poll(() => sheet(mavie).evaluate((it) => getComputedStyle(it).transform)).toBe("none");
  const open = async () => {
    await mavie.tap("Montar uma ficha");
    await sheet(mavie).evaluate((it) => Promise.all(it.getAnimations().map((animation) => animation.finished)));
  };
  /** The title in the bar, or a heading in what scrolls. */
  const pull = async (it, ...moves) => {
    const finger = await putFinger(page, ...(await middle(it)));
    for (const [across, down] of moves) await finger.move(across, down, 300);
    const offset = await sheet(mavie).evaluate((it) => new DOMMatrix(getComputedStyle(it).transform).m42);
    await finger.rest(200);
    await finger.lift();
    return offset;
  };
  const bar = sheet(mavie).locator("h1");
  const content = sheet(mavie).locator("h2").first();
  /** One of the capsules that narrow the list. */
  const group = sheet(mavie).locator("button[aria-pressed]:not([data-exercise])").nth(1);

  await open();
  for (const from of [bar, content]) {
    expect(await pull(from, [0, 100])).toBeGreaterThan(70);
    await isInPlace();
    await isPicking(mavie, "Exercícios");
  }
  // Sideways, as over the groups, and in a list that isn't at its top.
  expect(await pull(group, [-60, 10], [0, 400])).toBe(0);
  await sheet(mavie).evaluate((it) => (it.querySelector("h2").closest(".overflow-y-auto").scrollTop = 40));
  expect(await pull(sheet(mavie).locator("[data-exercise]").nth(3), [0, 400])).toBe(0);
  await sheet(mavie).evaluate((it) => (it.querySelector("h2").closest(".overflow-y-auto").scrollTop = 0));
  // Until the browser's own scroll is over.
  await page.waitForTimeout(500); // real time
  await isPicking(mavie, "Exercícios");
  for (const from of [bar, content]) {
    await pull(from, [0, 450]);
    await isClosed(mavie);
    await expect(mavie.button("Montar uma ficha")).toBeFocused();
    await open();
  }

  // While it is being saved, nothing takes it away.
  await pick(mavie, "Leg press", "1 exercício");
  let answer;
  await page.route("**/api/actions", (route) => (answer = () => route.abort()));
  await mavie.tap("Pronto");
  await expect(cross).toBeDisabled();
  expect(await pull(bar, [0, 450])).toBeGreaterThan(350);
  await isInPlace();
  await expect.poll(() => Boolean(answer)).toBe(true);
  await answer();
  await expect(sheet(mavie).getByRole("alert")).toContainText(NOT_SAVED);

  const question = page.getByRole("dialog", { name: DISCARD });
  await pull(bar, [0, 450]);
  await expect(question.getByRole("button", { name: "Continuar escolhendo" })).toBeFocused();
  await isInPlace();
  // It comes out of the cross, where that belongs.
  await question.evaluate((it) => Promise.all(it.getAnimations().map((animation) => animation.finished)));
  const [asked, from] = [await question.boundingBox(), await cross.boundingBox()];
  expect(Math.abs(asked.y - (from.y + from.height))).toBeLessThan(12);
  await question.getByRole("button", { name: "Continuar escolhendo" }).tap();
  await isPicking(mavie, "1 exercício");
  // With reduced motion it is gone or back at once.
  await page.emulateMedia({ reducedMotion: "reduce" });
  await pull(bar, [0, 450]);
  await question.getByRole("button", { name: "Descartar" }).tap();
  await isClosed(mavie);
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
const found = (mavie) => sheet(mavie).locator("[data-exercise]");

test("the search finds in all groups, and adds what isn't there", async ({ mavie }) => {
  const page = await openPlan(mavie);
  await mavie.tap("Montar uma ficha");
  await mavie.tap("Cardio");
  await search(mavie).tap();
  await expect(search(mavie)).toBeFocused();
  await page.keyboard.type("elevacao pel");
  await expect(found(mavie)).toHaveText(["Elevação pélvica", "Elevação pélvica na máquina"]);
  await pick(mavie, "Elevação pélvica na máquina", "1 exercício");
  await mavie.tap("Limpar busca");
  await expect(search(mavie)).toBeFocused();
  await expect(search(mavie)).toHaveValue("");
  await expect(found(mavie)).toHaveCount(5);

  await page.keyboard.type("Remada cavalinho");
  await expect(found(mavie)).toHaveCount(0);
  await page.keyboard.press("Enter");
  await expect(search(mavie)).not.toBeFocused();
  await mavie.tap("Criar “Remada cavalinho”");
  await isPicking(mavie, "2 exercícios");
  // It comes first in the whole list, picked and in sight.
  await expect(search(mavie)).toHaveValue("");
  await expect(found(mavie).first()).toHaveText("Remada cavalinho");
  await expect(found(mavie).first()).toHaveAttribute("aria-pressed", "true");
  await expect(found(mavie).first()).toBeInViewport();
  await expect(found(mavie).first()).toBeFocused();
  await mavie.tap("Pronto");
  await isClosed(mavie);
  await expect(rows(mavie).last()).toHaveText(/Remada cavalinho\s*3 × 10/);

  // It stays in the list, for any other Routine.
  await page.reload();
  await mavie.tap("Voltar");
  await mavie.tap("Nova ficha");
  await mavie.tap("Meus");
  await expect(found(mavie)).toHaveText(["Remada cavalinho"]);
  await expect(found(mavie).first()).toHaveAttribute("aria-pressed", "false");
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
  await mavie.tap("Voltar");
  await mavie.tap("Nova ficha");
  await expect(search(mavie)).toHaveValue("");
});

test("the search stays above the keyboard, and the bar where it is", async ({ mavie }) => {
  await mavie.fakeKeyboard();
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
  await mavie.tap("Ficha A Avanço");
  await mavie.pageRests();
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
  const own = { own: "Uma remada na máquina nova do fundo da academia" };
  const page = await openPlan(mavie, {
    workout_plan: [
      routine(1, "W".repeat(40), "overhead_triceps_extension", own),
      { ...routine(2, "M".repeat(40), own), is_tiny: true },
    ],
  });
  const fits = async () => {
    await mavie.pageRests();
    for (const textSize of TEXT_SIZES) {
      await mavie.useSmallestPhone(textSize);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(375);
      const small = await mavie.main.evaluate((main) =>
        [...main.querySelectorAll("button:not([data-unseen])")]
          // Too small to tap, or for its words.
          .filter((it) => Math.min(it.offsetWidth, it.offsetHeight) < 44 || (it.closest("[role=group]") && it.scrollWidth > it.clientWidth))
          .map((it) => it.innerText),
      );
      expect(small).toEqual([]);
    }
  };
  await fits();
  await mavie.main.getByRole("button", { name: /^W/ }).tap();
  await fits();
  // The long name ends before the button beside it, also in the larger text of the last size.
  const name = await mavie.main.locator("h1").boundingBox();
  expect(name.x + name.width).toBeLessThanOrEqual((await mavie.button("Editar").boundingBox()).x);
  await rows(mavie).first().tap();
  await fits();
  await mavie.tap("Voltar");
  await mavie.pageRests();
  await mavie.tap("Editar");
  await fits();
  await mavie.tap("Pronto");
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

test("a finger drags an exercise to another place, and neither scrolls nor moves the page", async ({ mavie }) => {
  const page = await openRoutine(mavie, "leg_press", "lunge", "plank", "crunch");
  await mavie.tap("Editar");
  await mavie.savesSlowly();
  const order = () => mavie.main.locator(".list-row:has([data-drags]) > span:nth-child(2)").allInnerTexts();
  const isStill = () =>
    page.evaluate(() => {
      const frame = document.querySelector("#pages");
      const body = [...frame.querySelectorAll("main:not([inert]) [data-scrolls]")].at(-1);
      return [getComputedStyle(frame).transform, body.scrollTop, scrollY];
    });

  // Down over two others, although the page could be pulled by such a finger.
  const [x, y] = await middle(handle(mavie, "Leg press"));
  const [, onPlank] = await middle(handle(mavie, "Prancha"));
  const finger = await putFinger(page, x, y);
  await finger.move(0, onPlank - y, 300);
  await expect(mavie.main.locator("[data-is-dragged=true]")).toContainText("Leg press");
  expect(await isStill()).toEqual(["none", 0, 0]);
  await finger.lift();
  // At once, before it is saved.
  expect(await order()).toEqual(["Avanço", "Prancha", "Leg press", "Abdominal curto"]);
  await expect.poll(() => names(mavie)).toEqual(["lunge", "plank", "leg_press", "crunch"]);

  // Up, further than the list goes.
  const again = await putFinger(page, ...(await middle(handle(mavie, "Abdominal curto"))));
  await again.move(-40, -400, 300);
  await again.lift();
  await expect.poll(() => names(mavie)).toEqual(["crunch", "lunge", "plank", "leg_press"]);

  // One that is interrupted, as by a call, changes nothing.
  const lost = await putFinger(page, ...(await middle(handle(mavie, "Avanço"))));
  await lost.move(0, 130, 300);
  await lost.interrupt();
  expect(await order()).toEqual(["Abdominal curto", "Avanço", "Prancha", "Leg press"]);
  await expect(mavie.main.locator("[data-is-dragged=true]")).toHaveCount(0);
  expect(await isStill()).toEqual(["none", 0, 0]);
  await mavie.tap("Pronto");
  await expect(rows(mavie).first()).toContainText("Abdominal curto");
  expect(await names(mavie)).toEqual(["crunch", "lunge", "plank", "leg_press"]);
});

test("a dragged exercise takes a long list along", async ({ mavie }) => {
  const many = ["leg_press", "lunge", "plank", "crunch", "walk", "bench_press", "push_up", "lat_pulldown", "face_pull"];
  const page = await openRoutine(mavie, ...many);
  await mavie.useSmallestPhone("100%");
  await mavie.tap("Editar");
  const [x, y] = await middle(handle(mavie, "Leg press"));
  const finger = await putFinger(page, x, y);
  await finger.move(0, 640 - y, 300);
  const seen = mavie.main.locator("[data-scrolls]");
  await expect.poll(() => seen.evaluate((it) => it.scrollTop)).toBeGreaterThan(50);
  // It stops once the row can go no further.
  let before = -1;
  await expect
    .poll(async () => {
      const at = await seen.evaluate((it) => it.scrollTop);
      const rests = at === before;
      before = at;
      return rests;
    })
    .toBe(true);
  await finger.lift();
  await expect.poll(() => names(mavie)).toEqual([...many.slice(1), "leg_press"]);
});

test("the keyboard and VoiceOver reorder with buttons, and keep their place", async ({ mavie }) => {
  const page = await openRoutine(mavie, "leg_press", "lunge", "plank");
  await mavie.tap("Editar");
  await expect(mavie.button("Subir Leg press")).toHaveCount(0);
  await mavie.button("Descer Leg press").focus();
  await page.keyboard.press("Enter");
  await expect(mavie.main.getByRole("status")).toHaveText("Leg press: 2 de 3");
  await expect(mavie.button("Descer Leg press")).toBeFocused();
  await page.keyboard.press("Enter");
  // It is last now, so only the way back is left.
  await expect(mavie.button("Subir Leg press")).toBeFocused();
  await expect.poll(() => names(mavie)).toEqual(["lunge", "plank", "leg_press"]);
  await mavie.tap("Tirar Avanço");
  await expect(mavie.button("Tirar Prancha")).toBeFocused();
  await expect.poll(() => names(mavie)).toEqual(["plank", "leg_press"]);
});

test("quick taps on plus and minus all count, and a finger that stays counts on", async ({ mavie }) => {
  const page = await openRoutine(mavie, "leg_press");
  await rows(mavie).first().tap();
  await mavie.says("Leg press");
  await mavie.pageRests();
  await mavie.savesSlowly();
  const value = (part) => mavie.main.getByRole("status", { name: part });
  await mavie.button("Mais: Repetições").evaluate((it) => {
    for (let taps = 0; taps < 5; taps += 1) it.click();
  });
  await expect(value("Repetições")).toHaveText("15");
  await mavie.tap("Menos: Séries");
  await mavie.tap("Menos: Séries");
  await mavie.button("Menos: Séries").evaluate((it) => it.click());
  await expect(value("Séries")).toHaveText("1");
  await expect(mavie.button("Menos: Séries")).toHaveAttribute("aria-disabled", "true");
  const amount = async () => (await mavie.screen()).routines[0].exercises[0].amount.repetitions;
  await expect.poll(amount).toEqual({ sets: 1, repetitions: 15 });

  const finger = await putFinger(page, ...(await middle(mavie.button("Mais: Repetições"))));
  await expect.poll(async () => Number(await value("Repetições").innerText())).toBeGreaterThan(17);
  // Neither the click that follows nor the count itself may add to what stood there.
  await value("Repetições").evaluate((it) => {
    addEventListener("pointerup", () => (window.atLift = it.innerText), true);
  });
  await finger.lift();
  const at = await page.evaluate(() => window.atLift);
  await page.clock.runFor(400);
  await expect(value("Repetições")).toHaveText(at);
  await expect.poll(amount).toEqual({ sets: 1, repetitions: Number(at) });
});

test("a name is saved once its field is left, never blank, and never lost", async ({ mavie }) => {
  const page = await openRoutine(mavie, "leg_press");
  await mavie.tap("Editar");
  const field = mavie.main.getByRole("textbox", { name: "Nome" });
  await field.fill("  ");
  await field.press("Enter");
  await expect(mavie.objection).toContainText("Toda ficha precisa de um nome");
  await expect(field).toHaveValue("Ficha A");
  // The arrow leaves the field too.
  await field.fill("Dia de perna");
  await mavie.tap("Voltar");
  await mavie.says("Plano de treino");
  await expect(mavie.button("Dia de perna Leg press")).toBeVisible();
  await mavie.pageRests();

  await mavie.tap("Dia de perna Leg press");
  await mavie.pageRests();
  await mavie.tap("Editar");
  await page.route("**/api/actions", (route) => route.abort());
  await field.fill("Pernas fortes");
  await field.press("Enter");
  await expect(mavie.objection.first()).toContainText(NOT_SAVED);
  await expect(field).toHaveValue("Pernas fortes");
  await page.reload();
  await expect(field).toHaveValue("Pernas fortes");
  await expect(mavie.objection).toContainText("Este nome ainda não foi salvo.");
  await page.unroute("**/api/actions");
  await mavie.tap("Tentar de novo");
  await expect(mavie.objection).toHaveCount(0);
  await mavie.says("Pernas fortes");
  expect(await plan(mavie)).toEqual([["Pernas fortes", 1]]);
});

test("the name keeps the finger's focus when the frame after a tap comes late", async ({ mavie }) => {
  const page = await openRoutine(mavie, "leg_press", "lunge");
  const field = mavie.main.getByRole("textbox", { name: "Nome" });
  const typesBeforeFrame = async (tapped, name) => {
    const letFramesCome = await holdFrames(page);
    await mavie.tap(tapped);
    await field.tap();
    await field.selectText();
    expect(await letFramesCome()).toBeGreaterThan(0);
    // Real keys, because `fill` still reaches a field that lost the focus in Chromium.
    await page.keyboard.type(name);
    await expect(field).toHaveValue(name);
    await page.keyboard.press("Enter");
    await expect.poll(async () => (await plan(mavie))[0][0]).toBe(name);
  };
  await typesBeforeFrame("Editar", "Pernas fortes");
  await typesBeforeFrame("Tirar Avanço", "Dia de perna");
});

test("the search keeps the finger's focus when a frame comes late", async ({ mavie }) => {
  const page = await openPlan(mavie);
  await mavie.pageRests();
  let letFramesCome = await holdFrames(page);
  await mavie.tap("Montar uma ficha");
  await search(mavie).tap();
  expect(await letFramesCome()).toBeGreaterThan(0);
  await page.keyboard.type("Remo novo");
  await expect(search(mavie)).toHaveValue("Remo novo");

  // The same once an exercise of their own is there.
  letFramesCome = await holdFrames(page);
  await mavie.tap("Criar “Remo novo”");
  await expect(search(mavie)).toHaveValue("");
  await search(mavie).tap();
  expect(await letFramesCome()).toBeGreaterThan(0);
  await page.keyboard.type("Prancha");
  await expect(search(mavie)).toHaveValue("Prancha");
});

test("a Routine goes only after a question, also with its last exercise", async ({ mavie }) => {
  const page = await openRoutine(mavie, "leg_press", "lunge");
  await rows(mavie).first().tap();
  await mavie.says("Leg press");
  await mavie.pageRests();
  await mavie.tap("Tirar da ficha");
  await mavie.says("Ficha A");
  await expect(rows(mavie)).toHaveText([/Avanço/]);
  await mavie.pageRests();

  const question = page.getByRole("dialog");
  const keep = question.getByRole("button", { name: "Ficar com a ficha" });
  await rows(mavie).first().tap();
  await mavie.pageRests();
  await mavie.tap("Tirar da ficha");
  await expect(keep).toBeFocused();
  await keep.tap();
  await expect(mavie.button("Tirar da ficha")).toBeFocused();
  await mavie.tap("Voltar");
  await mavie.pageRests();
  await mavie.tap("Editar");
  for (const name of ["Tirar Avanço", "Apagar ficha"]) {
    await mavie.tap(name);
    await expect(keep).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(question).toHaveCount(0);
  }
  expect(await names(mavie)).toEqual(["lunge"]);
  await mavie.tap("Tirar Avanço");
  await question.getByRole("button", { name: "Apagar ficha" }).tap();
  await mavie.says("Plano de treino");
  await expect(mavie.button("Montar uma ficha")).toBeVisible();
  await expect.poll(() => plan(mavie)).toEqual([]);
});

test("the switch for hard days moves a Routine to the group of those, and it comes back if that fails", async ({ mavie }) => {
  const page = await openPlan(mavie, {
    workout_plan: [routine(1, "Ficha A", "lunge"), { ...routine(2, "Uma volta", "walk"), is_tiny: true }],
  });
  const groups = () => mavie.main.locator(".grouped-list").allInnerTexts();
  const tiny = mavie.switch("Para dias difíceis");
  expect(await groups()).toEqual([expect.stringMatching(/^Ficha A/), expect.stringMatching(/^Uma volta/)]);
  await mavie.tap("Ficha A Avanço");
  await mavie.pageRests();
  await page.route("**/api/actions", (route) => route.abort());
  await tiny.tap();
  await expect(mavie.main.getByRole("alert").first()).toContainText(NOT_SAVED);
  await expect(tiny).toHaveAttribute("aria-checked", "false");
  await page.unroute("**/api/actions");

  // Quick taps all count.
  await mavie.savesSlowly();
  for (const is of ["true", "false", "true"]) {
    await tiny.tap();
    await expect(tiny).toHaveAttribute("aria-checked", is);
  }
  await expect.poll(() => plan(mavie)).toEqual([]);
  await mavie.tap("Voltar");
  await mavie.says("Plano de treino");
  await mavie.pageRests();
  expect(await groups()).toEqual([expect.stringMatching(/^Ficha A[^]*Uma volta/)]);
  await expect(mavie.button("Montar uma ficha")).toBeVisible();
});

test("what another device changed stays, and Mavie says so", async ({ mavie }) => {
  const page = await openRoutine(mavie, "leg_press", "lunge");
  const OVERTAKEN = "Esta ficha mudou em outro aparelho.";
  const elsewhere = async (change) => {
    const [before] = (await mavie.screen()).routines;
    await mavie.act({ write_routine: { before, after: { ...before, ...change } } });
  };
  await rows(mavie).first().tap();
  await mavie.says("Leg press");
  await mavie.pageRests();
  await elsewhere({ name: "Pernas" });
  await mavie.tap("Mais: Séries");
  await expect(mavie.main.getByRole("alert").first()).toContainText(OVERTAKEN);
  await expect(mavie.main.getByRole("status", { name: "Séries" })).toHaveText("3");
  await mavie.tap("Mais: Séries");
  await expect.poll(async () => (await mavie.screen()).routines[0].exercises[0].amount.repetitions.sets).toBe(4);
  await mavie.tap("Voltar");
  await mavie.says("Pernas");
  await mavie.pageRests();

  // What is picked here joins it.
  await mavie.tap("Adicionar exercícios");
  await pick(mavie, "Stiff", "3 exercícios");
  const [{ exercises }] = (await mavie.screen()).routines;
  await elsewhere({ exercises: exercises.slice(0, 1) });
  await mavie.tap("Pronto");
  await expect(sheet(mavie).getByRole("alert")).toContainText(OVERTAKEN);
  await isPicking(mavie, "2 exercícios");
  await mavie.tap("Pronto");
  await isClosed(mavie);
  expect(await names(mavie)).toEqual(["leg_press", "stiff_leg_deadlift"]);

  // Gone altogether.
  const [routine] = (await mavie.screen()).routines;
  await mavie.act({ delete_routine: routine });
  await rows(mavie).first().tap();
  await mavie.pageRests();
  await mavie.tap("Mais: Séries");
  await mavie.says("Plano de treino");
  await expect(mavie.main.getByRole("alert").first()).toContainText(OVERTAKEN);
});
