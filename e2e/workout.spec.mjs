// A Workout, from "Começar" to "Terminar". The rules for when one ends are tested in rules/.
import { AFTER_WORK, FRIDAY, TEXT_SIZES, expect, isUpdated, movingAt, openBeforeUpdate, show, test } from "./mavie.mjs";

const RUNNING = { workouts: [{ id: 1, day: FRIDAY, started: "2026-12-25T17:00:00Z", day_ends: "2026-12-26T07:00:00Z", finished: null }] };

const repetitions = (sets, repetitions) => ({ repetitions: { sets, repetitions } });
const seconds = (sets, seconds) => ({ seconds: { sets, seconds } });
const PLAN = [
  {
    id: 1,
    name: "Ficha A",
    is_tiny: false,
    exercises: [
      { exercise: "machine_shoulder_press", amount: repetitions(2, 10) },
      { exercise: "plank", amount: seconds(10, 300) },
    ],
  },
  { id: 2, name: "Ficha B", is_tiny: false, exercises: [{ exercise: "push_up", amount: repetitions(2, 1) }, { exercise: "treadmill", amount: { minutes: 10 } }] },
];

test("one goes from the home to its celebration, also over a reload", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, ...movingAt("outside") });
  const page = await mavie.open();
  await mavie.tap("Começar");
  await mavie.says("Treino de hoje");
  await mavie.offers(["Começar", "10 min de esteira", "Já me mexi"]);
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
  expect(await mavie.state()).toMatchObject({ check_ins: [], workouts: [{ day: FRIDAY }] });
  expect((await mavie.screen()).checked_in).toBe(true);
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

const legPress = (...sets) => ({ exercise: "leg_press", amount: repetitions(sets.length, 10), sets });
const forgotten = { id: 1, day: FRIDAY, started: "2026-12-25T12:00:00Z", day_ends: "2026-12-26T07:00:00Z", finished: "2026-12-25T15:00:00Z", was_forgotten: true, exercises: [legPress({ count: 10 }, null)] };

test("a forgotten one with a set counts by itself, also with the backend out of reach", async ({ mavie }) => {
  const [workout] = RUNNING.workouts;
  await mavie.setUp(`${FRIDAY} 14:00`, { workouts: [{ ...workout, exercises: forgotten.exercises }] });
  const page = await mavie.open("/workout");
  await mavie.says("Leg press");
  await mavie.pageRests();
  await page.evaluate(() => {
    window.celebrations = 0;
    new MutationObserver(() => (window.celebrations += document.querySelectorAll("[data-celebration]").length)).observe(document.body, { childList: true, subtree: true });
  });
  await page.route("**/api/**", (route) => route.abort());
  await mavie.passInApp(`${FRIDAY} 17:00`);
  await mavie.isHome();
  await mavie.says("Você se mexeu!");
  const flower = mavie.main.getByRole("img", { name: "Uma flor aberta nesta semana", exact: true });
  await expect(flower).toBeVisible();
  expect(await page.evaluate(() => window.celebrations)).toBe(0);

  await page.unroute("**/api/**");
  await mavie.setUp(`${FRIDAY} 17:00`);
  await page.reload();
  await mavie.says("Você se mexeu!");
  await expect(flower).toBeVisible();
});

test("a second one is welcome without a celebration, and undoing takes back one at a time", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 14:00`, { workouts: [forgotten] });
  const page = await mavie.open();
  await mavie.says("Você se mexeu!");
  await mavie.tap("Começar agora");
  await mavie.says("Treino de hoje");
  // The day counts already.
  await mavie.offers(["Começar", "10 min de esteira"]);
  await mavie.tap("Começar");
  await mavie.says("Vai no seu ritmo");
  await mavie.pageRests();
  await mavie.tap("Terminar");
  await mavie.isHome();
  await mavie.says("Você se mexeu!");
  await expect(page.locator("[data-celebration]")).toHaveCount(0);
  await expect(mavie.main.getByRole("img", { name: "Uma flor aberta nesta semana", exact: true })).toBeVisible();

  // Nothing was tracked in this one.
  await mavie.tap("Desfazer o último");
  await expect(mavie.button("Desfazer")).toBeEnabled();
  expect((await mavie.screen()).checked_in).toBe(true);

  const question = page.getByRole("dialog");
  const lose = "**/api/actions";
  for (const textSize of TEXT_SIZES) {
    await mavie.useSmallestPhone(textSize);
    await mavie.tap("Desfazer");
    await expect(question).toContainText("O que você marcou nele vai embora.");
    await expect(question.getByRole("button", { name: "Deixar como está" })).toBeFocused();
    await expect(question.getByRole("button", { name: "Desfazer treino" })).toBeInViewport({ ratio: 0.99 });
    await page.keyboard.press("Escape");
    await expect(question).toHaveCount(0);
    await expect(mavie.button("Desfazer")).toBeFocused();
  }
  expect((await mavie.screen()).checked_in).toBe(true);
  await page.route(lose, (route) => route.abort());
  await mavie.tap("Desfazer");
  await question.getByRole("button", { name: "Desfazer treino" }).tap();
  await mavie.says("Não consegui salvar.");
  await page.unroute(lose);
  await mavie.tap("Desfazer");
  await question.getByRole("button", { name: "Desfazer treino" }).tap();
  await mavie.says("Quando a gente se mexe hoje?");
  expect((await mavie.state()).workouts).toEqual([]);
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

test("a whole one goes by its Ficha, set by set, also over the home and a reload", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, workout_plan: PLAN });
  const page = await mavie.open();
  await mavie.tap("Começar");
  await mavie.says("Treino de hoje");
  await mavie.offers(["Começar Ficha A", "Ficha B", "Só me mexer, sem ficha", "Já me mexi"]);
  await mavie.tap("Ficha B");
  await mavie.says("Flexão de braço");
  await mavie.pageRests();
  const number = mavie.main.locator("output");
  await expect(number).toHaveText("1 repetição");
  // No less than one.
  await expect(mavie.button("Menos repetições")).toHaveAttribute("aria-disabled", "true");
  await mavie.tap("Mais repetições");
  await mavie.tap("Mais repetições");
  await expect(number).toHaveText("3 repetições");

  // What was changed is still there after a look at the home, and only for its set.
  await mavie.tap("Voltar ao início");
  await mavie.isHome();
  await expect(mavie.main.getByText("Ficha B. Está tudo guardado.", { exact: true })).toBeVisible();
  await mavie.tap("Continuar");
  await mavie.pageRests();
  await expect(number).toHaveText("3 repetições");
  await mavie.doSet("Série 1 feita");
  await expect(mavie.button("Série 2 feita")).toBeEnabled();
  await expect(number).toHaveText("1 repetição");

  await page.reload();
  await mavie.says("Flexão de braço");
  await mavie.pageRests();
  await mavie.doSet("Série 2 feita");
  await mavie.says("Esteira");
  await expect(number).toHaveText("10 minutos");
  await expect(mavie.button("Terminar")).toBeVisible();
  await mavie.doSet("Feito");
  await mavie.doSet("Terminar treino");
  await expect(page.locator("[data-celebration]")).toHaveCount(1);
  await mavie.isHome();
  expect(await mavie.screen()).toMatchObject({ checked_in: true, days_moved: 1 });
  const { workouts, workout_plan } = await mavie.state();
  expect(workouts[0].exercises.map((it) => it.sets.map(({ count }) => count))).toEqual([[3, 1], [10]]);
  expect(workout_plan).toEqual(PLAN);
});

test("a typed weight is what counts, holds for the sets that follow and is there next time", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, workout_plan: PLAN });
  const page = await mavie.open();
  await mavie.tap("Começar");
  await mavie.tap("Começar Ficha A");
  await mavie.says("Desenvolvimento na máquina");
  await expect(mavie.main.getByText("Primeira vez com este", { exact: true })).toBeVisible();
  await mavie.pageRests();
  const field = mavie.main.getByRole("textbox", { name: "Peso em kg" });
  await expect(field).toHaveValue("");
  await expect(mavie.button("Menos peso")).toHaveAttribute("aria-disabled", "true");

  await field.tap();
  for (const [typed, shown] of [["7", "7"], [".", "7."], ["5", "7.5"], ["x", "7,5"], [",", "7,5"]]) {
    await page.keyboard.type(typed);
    await expect(field).toHaveValue(shown);
  }
  await field.fill("20,");
  await mavie.tap("Mais peso");
  await expect(field).toHaveValue("22,5");
  await field.fill("");
  await mavie.tap("Mais repetições");
  await expect(field).toHaveValue("");
  await field.fill("17,");
  // Straight from typing, and what is halfway through is whole then.
  await mavie.doSet("Série 1 feita");
  await expect(mavie.button("Série 2 feita")).toBeEnabled();
  await expect(field).toHaveValue("17");
  await mavie.tap("Menos peso");
  await mavie.doSet("Série 2 feita");
  await mavie.says("Prancha");
  await expect(field).toHaveCount(0);
  await expect(mavie.button("Adicionar peso")).toHaveCount(0);
  await mavie.tap("Terminar");
  await mavie.isHome();
  const { workouts } = await mavie.state();
  expect(workouts[0].exercises[0].sets).toEqual([
    { count: 11, weight: 17000 },
    { count: 10, weight: 14500 },
  ]);

  await mavie.setUp(`${FRIDAY} 18:55`, { ...AFTER_WORK, workout_plan: PLAN, workouts });
  await page.goto(mavie.url);
  await mavie.tap("Começar agora");
  await mavie.tap("Ficha A");
  await expect(mavie.main.getByText("Última vez: 14,5 kg × 10", { exact: true })).toBeVisible();
  await expect(field).toHaveValue("14,5");
});

test("with body weight, one can be added", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, workout_plan: PLAN });
  await mavie.open();
  await mavie.tap("Começar");
  await mavie.tap("Ficha B");
  await mavie.says("Flexão de braço");
  await mavie.pageRests();
  const field = mavie.main.getByRole("textbox", { name: "Peso em kg" });
  await expect(field).toHaveCount(0);
  await mavie.tap("Adicionar peso");
  await expect(mavie.button("Mais peso")).toBeFocused();
  await expect(mavie.button("Adicionar peso")).toHaveCount(0);
  await field.fill("5");
  // Emptied to type another one, it stays.
  await field.fill("");
  await field.fill("4");
  await mavie.doSet("Série 1 feita");
  await expect(mavie.button("Série 2 feita")).toBeEnabled();
  await expect(field).toHaveValue("4");
  // It ends by itself while the owner is in the field.
  await field.tap();
  await mavie.passUntil(`${FRIDAY} 22:00`);
  await mavie.isHome();
});

test("the button for a set stays above the keyboard, and the weight in sight", async ({ mavie }) => {
  await mavie.fakeKeyboard();
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, workout_plan: PLAN });
  const page = await mavie.open();
  await mavie.tap("Começar");
  await mavie.tap("Começar Ficha A");
  await mavie.says("Desenvolvimento na máquina");
  await mavie.pageRests();
  const field = mavie.main.getByRole("textbox", { name: "Peso em kg" });
  const edges = async (it) => {
    const { y, height } = await it.boundingBox();
    return { top: y, bottom: y + height };
  };
  const button = () => mavie.main.getByRole("button", { name: /^Série . feita$/ });
  for (const textSize of TEXT_SIZES) {
    await mavie.useSmallestPhone(textSize);
    const before = await edges(button());
    for (const pushedUp of [0, 40]) {
      await field.tap();
      await page.evaluate((offset) => window.showKeyboard(300, offset), pushedUp);
      const seen = 667 - 300 + pushedUp;
      await expect.poll(async () => (await edges(button())).bottom, textSize).toBeLessThanOrEqual(seen);
      await expect.poll(async () => (await edges(field)).bottom, textSize).toBeLessThan((await edges(button())).top);
      const bar = await edges(mavie.button("Terminar"));
      expect(bar.top, textSize).toBeGreaterThanOrEqual(pushedUp);
      expect((await edges(field)).top, textSize).toBeGreaterThan(bar.bottom);
      await field.blur();
      // Also if the phone forgets to say that the keyboard is gone.
      await expect.poll(async () => (await edges(button())).top, textSize).toBe(before.top);
    }
  }
  await field.tap();
  await page.evaluate(() => window.showKeyboard(300));
  await expect.poll(async () => (await edges(button())).bottom).toBeLessThanOrEqual(367);
  await page.keyboard.type("60");
  await mavie.doSet("Série 1 feita");
  await expect(mavie.button("Série 2 feita")).toBeEnabled();
  const { workouts } = await mavie.state();
  expect(workouts[0].exercises[0].sets[0].weight).toBe(60000);
});

const NO_SIGNAL = "Sem sinal por aqui. Seu treino segue aberto e está tudo guardado. Quando o sinal voltar, é só terminar.";
const tracked = (state) => state.workouts[0].exercises[0].sets;

test("without a signal it goes on, and is finished once there is one", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, workout_plan: PLAN });
  const page = await mavie.open();
  await mavie.tap("Começar");
  await mavie.tap("Começar Ficha A");
  await mavie.says("Desenvolvimento na máquina");
  await mavie.pageRests();
  const trouble = mavie.main.getByRole("alert").filter({ hasText: /./ });

  // A request that hangs holds nothing up, and two quick taps are one set.
  const hanging = [];
  await page.route("**/api/actions", (route) => hanging.push(route));
  await mavie.tap("Mais repetições");
  await mavie.button("Série 1 feita").evaluate((it) => (it.click(), it.click()));
  await expect(mavie.button("Série 2 feita")).toBeEnabled();
  await expect.poll(() => hanging.length).toBe(1);
  await mavie.setOffline(true);
  await hanging[0].abort();
  await page.unroute("**/api/actions");
  await mavie.doSet("Série 2 feita");
  await mavie.says("Prancha");
  await mavie.tap("Exercício anterior: Desenvolvimento na máquina");
  await mavie.tap("Série 2, 10 repetições: corrigir");
  await mavie.tap("Mais repetições");
  await mavie.doSet("Salvar série 2");
  await expect(mavie.button("Série 2, 11 repetições: corrigir")).toBeVisible();
  await expect(trouble).toHaveCount(0);

  // The home still leads back to it.
  await mavie.tap("Voltar ao início");
  await mavie.isHome();
  await mavie.says("Treino rolando");
  await show(page, false);
  await show(page, true);
  await mavie.tap("Continuar");
  await mavie.pageRests();
  await mavie.tap("Terminar");
  await expect(trouble).toHaveText(NO_SIGNAL);
  await mavie.says("Desenvolvimento na máquina");
  expect(tracked(await mavie.state())).toEqual([null, null]);

  // What is tracked comes by itself, and the end when the owner says so.
  await mavie.setOffline(false);
  await expect.poll(async () => tracked(await mavie.state())).toEqual([{ count: 11 }, { count: 11 }]);
  await expect(trouble).toHaveCount(0);
  expect((await mavie.screen()).checked_in).toBe(false);
  await mavie.tap("Terminar");
  await expect(page.locator("[data-celebration]")).toHaveCount(1);
  await mavie.isHome();
  await expect(mavie.button("Desfazer")).toBeVisible();
});

test("a set is kept when its save fails, and goes along with the end", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, workout_plan: PLAN });
  const page = await mavie.open();
  await mavie.tap("Começar");
  await mavie.tap("Começar Ficha A");
  await mavie.says("Desenvolvimento na máquina");
  await mavie.pageRests();
  let failing = "_workout";
  let failed = 0;
  await page.route("**/api/actions", (route) => {
    if (!route.request().postData().includes(failing)) return route.continue();
    failed++;
    return route.fulfill({ status: 500 });
  });
  await mavie.doSet("Série 1 feita");
  await expect.poll(() => failed).toBeGreaterThan(0);
  failing = "finish_workout";
  await mavie.tap("Terminar");
  await expect(mavie.main.getByRole("alert").filter({ hasText: "Não consegui salvar." })).toBeVisible();
  await expect(mavie.button("Série 2 feita")).toBeEnabled();
  expect(await mavie.state()).toMatchObject({ workouts: [{ finished: null }] });
  expect(tracked(await mavie.state())).toEqual([{ count: 10 }, null]);
  await page.unroute("**/api/actions");
  // Going home early is as fine.
  await mavie.tap("Terminar");
  await mavie.isHome();
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect(tracked(await mavie.state())).toEqual([{ count: 10 }, null]);
});

test("nothing done while a set is being saved is lost, neither before nor after the answer", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, workout_plan: THREE });
  const page = await mavie.open();
  await mavie.tap("Começar");
  await mavie.tap("Começar Ficha A");
  await mavie.says("Desenvolvimento na máquina");
  await mavie.pageRests();
  const field = mavie.main.getByRole("textbox", { name: "Peso em kg" });
  const number = mavie.main.locator("output");
  await field.fill("20");
  // The backend has it at once, and the phone hears of it later.
  const hold = async () => {
    let count = 0;
    let release;
    const released = new Promise((done) => (release = done));
    await page.route("**/api/actions", async (route) => {
      const response = await route.fetch();
      count++;
      await released;
      await route.fulfill({ response });
    });
    return async () => {
      await expect.poll(() => count).toBeGreaterThan(0);
      const answered = page.waitForResponse("**/api/actions");
      release();
      await (await answered).finished();
      await page.unroute("**/api/actions");
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
    };
  };

  // Plus, minus and typing are about the next set at once.
  let answer = await hold();
  await mavie.doSet("Série 1 feita");
  await mavie.tap("Mais repetições");
  await mavie.tap("Mais repetições");
  await mavie.tap("Menos repetições");
  await field.fill("25,");
  for (const isAnswered of [false, true]) {
    if (isAnswered) await answer();
    await expect(number).toHaveText("11 repetições");
    await expect(field).toHaveValue("25,");
    await expect(mavie.button("Série 2 feita")).toBeEnabled();
  }

  // So are jumping, and a correction that is halfway through.
  answer = await hold();
  await mavie.doSet("Série 2 feita");
  await mavie.tap("Mais segundos");
  await mavie.tap("Exercício anterior: Desenvolvimento na máquina");
  await mavie.tap("Série 1, 20 kg × 10: corrigir");
  await field.fill("22");
  for (const isAnswered of [false, true]) {
    if (isAnswered) await answer();
    await expect(field).toHaveValue("22");
    await expect(mavie.button("Salvar série 1")).toBeEnabled();
  }
  answer = await hold();
  await mavie.doSet("Salvar série 1");
  await mavie.tap("Próximo exercício: Prancha");
  for (const isAnswered of [false, true]) {
    if (isAnswered) await answer();
    await mavie.says("Prancha");
    await expect(number).toHaveText("35 segundos");
  }
  await expect.poll(async () => tracked(await mavie.state())).toEqual([{ count: 10, weight: 22000 }, { count: 11, weight: 25000 }]);
});

test("a new build waits until every set is saved", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, workout_plan: PLAN });
  const update = await openBeforeUpdate(mavie);
  const { page } = mavie;
  await mavie.tap("Começar");
  await mavie.tap("Começar Ficha A");
  await mavie.says("Desenvolvimento na máquina");
  await mavie.pageRests();
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.doSet("Série 1 feita");
  await expect(mavie.button("Série 2 feita")).toBeEnabled();
  await update();
  await page.clock.runFor(1_000);
  expect(await page.evaluate(() => window.isOld)).toBe(true);
  await page.unroute("**/api/actions");
  await isUpdated(mavie);
  await expect(mavie.button("Série 1, 10 repetições: corrigir")).toBeVisible();
  expect(tracked(await mavie.state())).toEqual([{ count: 10 }, null]);
});

test.describe("closed without a signal", () => {
  test.use({ serviceWorkers: "allow" });

  test("it opens again as it was, and is saved once there is a signal", async ({ mavie }) => {
    await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, workout_plan: PLAN });
    await mavie.open();
    await mavie.page.evaluate(() => navigator.serviceWorker.ready);
    // Through the service worker, as from the Home Screen.
    const openAgain = async () => {
      await mavie.page.close();
      await mavie.open("/workout");
    };
    await mavie.tap("Começar");
    await mavie.tap("Começar Ficha A");
    await mavie.says("Desenvolvimento na máquina");
    await mavie.pageRests();
    await mavie.setOffline(true);
    await mavie.doSet("Série 1 feita");
    await mavie.main.getByRole("textbox", { name: "Peso em kg" }).fill("20");
    await openAgain();
    await mavie.says("Desenvolvimento na máquina");
    await mavie.pageRests();
    await expect(mavie.button("Série 1, 10 repetições: corrigir")).toBeVisible();
    // Neither is what was typed gone.
    await expect(mavie.main.getByRole("textbox", { name: "Peso em kg" })).toHaveValue("20");
    await mavie.doSet("Série 2 feita");
    await mavie.says("Prancha");
    await openAgain();
    await mavie.says("Prancha");
    // Chromium may let the first request of a new page through, so what is stored says nothing yet.
    expect(await mavie.page.evaluate(() => fetch("/api/screen").catch(() => "offline"))).toBe("offline");

    await mavie.setOffline(false);
    await expect.poll(async () => tracked(await mavie.state())).toEqual([{ count: 10 }, { count: 10, weight: 20000 }]);
    await expect.poll(() => mavie.page.evaluate(() => Object.keys(localStorage).filter((it) => it.startsWith("unsaved_")))).toEqual([]);
  });
});

test("one that ended before there was a signal counts for its day when the app opens", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, workout_plan: PLAN });
  const page = await mavie.open();
  await mavie.tap("Começar");
  await mavie.tap("Começar Ficha A");
  await mavie.says("Desenvolvimento na máquina");
  await mavie.pageRests();
  await page.route("**/api/**", (route) => route.abort());
  await mavie.doSet("Série 1 feita");
  await expect(mavie.button("Série 2 feita")).toBeVisible();
  await page.close();

  await mavie.setUp("2026-12-26 09:00");
  expect((await mavie.state()).workouts).toEqual([]);
  // The first screen is from before the set was saved, and arrives after it.
  let isLoaded, isSaved;
  const loaded = new Promise((done) => (isLoaded = done));
  const saved = new Promise((done) => (isSaved = done));
  await mavie.context.route("**/api/screen", async (route) => {
    const response = await route.fetch();
    isLoaded();
    await saved;
    await route.fulfill({ response });
  }, { times: 1 });
  await mavie.context.route("**/api/actions", async (route) => {
    await loaded;
    const response = await route.fetch();
    await route.fulfill({ response });
    setTimeout(isSaved, 300);
  });
  await mavie.open();
  await expect(mavie.main.getByRole("img", { name: "Uma flor aberta nesta semana", exact: true })).toBeVisible();
  expect(await mavie.state()).toMatchObject({ workouts: [{ day: FRIDAY, was_forgotten: true }] });
});

test("two devices with sets of their own make one Workout with all of them", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, workout_plan: PLAN });
  const page = await mavie.open();
  await mavie.tap("Começar");
  await mavie.tap("Começar Ficha A");
  await mavie.says("Desenvolvimento na máquina");
  await mavie.pageRests();
  // The other one has nothing of what this one keeps.
  const phone = await mavie.context.browser().newContext({ locale: "pt-BR", hasTouch: true });
  await phone.addCookies(mavie.cookies);
  const other = await phone.newPage();
  await other.clock.install({ time: mavie.now });
  await other.goto(new URL("/workout", mavie.url).href);
  await page.route("**/api/**", (route) => route.abort());
  await mavie.doSet("Série 1 feita");
  await other.getByRole("button", { name: /^Próximo exercício/ }).tap();
  await other.getByRole("button", { name: "Série 1 feita", exact: true }).tap();
  await expect.poll(async () => (await mavie.state()).workouts[0].exercises[1].sets[0]).toEqual({ count: 300 });
  await page.unroute("**/api/**");

  const both = async () => (await mavie.state()).workouts.map((it) => it.exercises.map(({ sets }) => sets.filter(Boolean).length));
  await expect.poll(both, { timeout: 10_000 }).toEqual([[1, 1]]);
  await phone.close();
});

const THREE = [
  {
    id: 1,
    name: "Ficha A",
    exercises: [
      { exercise: "machine_shoulder_press", amount: repetitions(2, 10) },
      { exercise: "plank", amount: seconds(2, 30) },
      { exercise: "treadmill", amount: { minutes: 10 } },
    ],
  },
];

test("any exercise is in reach, and the Workout goes on from there, also over a reload", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, workout_plan: THREE });
  const page = await mavie.open();
  await mavie.tap("Começar");
  await mavie.tap("Começar Ficha A");
  await mavie.says("Desenvolvimento na máquina");
  await mavie.pageRests();
  await expect(mavie.button(/^Exercício anterior/)).toHaveCount(0);
  await mavie.main.getByRole("textbox", { name: "Peso em kg" }).fill("20");

  // The machine is taken.
  await mavie.tap("1 de 3: ver a ficha toda");
  await mavie.says("Ficha A");
  await mavie.offers(["Desenvolvimento na máquina 0 de 2", "Prancha 0 de 2", "Esteira 0 de 1", "Descartar treino"]);
  await mavie.tap("Esteira 0 de 1");
  await mavie.says("Esteira");
  await expect(mavie.button("3 de 3: ver a ficha toda")).toBeFocused();
  await mavie.tap("Exercício anterior: Prancha");
  await mavie.doSet("Série 1 feita");
  await mavie.tap("Mais segundos");
  // Neither a jump nor what is changed in between loses what was typed for another.
  await mavie.tap("Exercício anterior: Desenvolvimento na máquina");
  await expect(mavie.button("Série 1 feita")).toBeFocused();
  await expect(mavie.main.getByRole("textbox", { name: "Peso em kg" })).toHaveValue("20");
  await mavie.tap("Próximo exercício: Prancha");
  await expect(mavie.main.locator("output")).toHaveText("35 segundos");

  await page.reload();
  await mavie.says("Prancha");
  await mavie.pageRests();
  await mavie.doSet("Série 2 feita");
  await mavie.says("Esteira");
  await mavie.doSet("Feito");
  // What was left before, in order.
  await mavie.says("Desenvolvimento na máquina");
  await mavie.tap("Próximo exercício: Prancha");
  await expect(mavie.main.getByText("Feito!", { exact: true })).toBeVisible();
  await mavie.doSet("Próximo");
  await mavie.says("Desenvolvimento na máquina");
  await mavie.doSet("Série 1 feita");
  await mavie.doSet("Série 2 feita");
  await expect(mavie.button("Terminar treino")).toBeVisible();

  await mavie.tap("1 de 3: ver a ficha toda");
  await mavie.offers(["Desenvolvimento na máquina 2 de 2", "Prancha 2 de 2", "Esteira 1 de 1", "Descartar treino"]);
  const question = page.getByRole("dialog").filter({ hasText: "Descartar este treino?" });
  await mavie.tap("Descartar treino");
  await question.getByRole("button", { name: "Continuar treinando" }).tap();
  await expect(question).toHaveCount(0);
  await expect(mavie.button("Descartar treino")).toBeFocused();
  await mavie.tap("Descartar treino");
  await question.getByRole("button", { name: "Descartar", exact: true }).tap();
  await mavie.isHome();
  expect((await mavie.state()).workouts).toEqual([]);
});

test("a set that is done can be corrected and taken back", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, workout_plan: THREE });
  const page = await mavie.open();
  await mavie.tap("Começar");
  await mavie.tap("Começar Ficha A");
  await mavie.says("Desenvolvimento na máquina");
  await mavie.pageRests();
  const field = mavie.main.getByRole("textbox", { name: "Peso em kg" });
  const sets = async () => (await mavie.state()).workouts[0].exercises[0].sets;
  await field.fill("20");
  await mavie.doSet("Série 1 feita");
  await expect(mavie.button("Série 2 feita")).toBeEnabled();
  // Another number for the next one leaves its weight following the one that is done.
  const count = mavie.main.locator("output");
  await mavie.tap("Menos repetições");
  const first = (done) => mavie.button(`Série 1, ${done}: corrigir`);
  await first("20 kg × 10").tap();
  await field.fill("21");
  await mavie.doSet("Salvar série 1");
  await expect(first("21 kg × 10")).toBeVisible();
  await expect(count).toHaveText("9 repetições");
  await expect(field).toHaveValue("21");
  await mavie.tap("Mais repetições");
  await first("21 kg × 10").tap();
  await field.fill("20");
  await mavie.doSet("Salvar série 1");
  // What is typed for the next one waits meanwhile.
  await field.fill("25");

  await first("20 kg × 10").tap();
  await expect(field).toHaveValue("20");
  await field.fill("22");
  await mavie.tap("Deixar como está");
  await expect(mavie.button("Série 2 feita")).toBeFocused();
  await expect(field).toHaveValue("25");
  await first("20 kg × 10").tap();
  await expect(field).toHaveValue("20");
  await field.fill("22");
  await mavie.tap("Menos repetições");
  await mavie.doSet("Salvar série 1");
  await expect(first("22 kg × 9")).toBeVisible();
  await expect(field).toHaveValue("25");
  await expect.poll(sets).toEqual([{ count: 9, weight: 22000 }, null]);

  // Marked too early.
  await mavie.doSet("Série 2 feita");
  await mavie.says("Prancha");
  await mavie.tap("Exercício anterior: Desenvolvimento na máquina");
  await mavie.tap("Série 2, 25 kg × 10: corrigir");
  await mavie.tap("Desmarcar");
  await expect(mavie.button("Série 2 feita")).toBeFocused();
  await expect(field).toHaveValue("25");
  await expect.poll(sets).toEqual([{ count: 9, weight: 22000 }, null]);
});

test("a Ficha fits the smallest iPhone with normal and large text", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, workout_plan: PLAN });
  await mavie.open();
  await mavie.tap("Começar");
  for (const textSize of TEXT_SIZES) {
    await mavie.useSmallestPhone(textSize);
    await mavie.fits();
  }
  await mavie.tap("Começar Ficha A");
  await mavie.says("Desenvolvimento na máquina");
  await mavie.pageRests();
  const goesOver = () =>
    mavie.main.evaluate((main) => [...main.querySelectorAll("*")].some((it) => it.scrollWidth > it.clientWidth + 1 && it.clientWidth > 1));
  const sweep = async (button) => {
    for (const textSize of TEXT_SIZES) {
      await mavie.useSmallestPhone(textSize);
      await mavie.fits();
      expect(await goesOver(), textSize).toBe(false);
      await expect(mavie.button("Terminar")).toBeInViewport({ ratio: 0.99 });
      await expect(mavie.button(button)).toBeInViewport({ ratio: 0.99 });
    }
  };
  await mavie.main.getByRole("textbox", { name: "Peso em kg" }).fill("112,5");
  await sweep("Série 1 feita");
  await mavie.main.getByRole("textbox", { name: "Peso em kg" }).fill("999,99");
  await sweep("Série 1 feita");
  await mavie.doSet("Série 1 feita");
  await mavie.tap("Série 1, 999,99 kg × 10: corrigir");
  await sweep("Salvar série 1");
  await mavie.tap("Deixar como está");
  await mavie.doSet("Série 2 feita");
  await mavie.says("Prancha");
  await sweep("Série 1 feita");
  // Its name comes into sight, however far down the way there was.
  await mavie.tap("Exercício anterior: Desenvolvimento na máquina");
  await mavie.says("Desenvolvimento na máquina");
  await expect.poll(() => mavie.main.locator("[data-scrolls]").evaluate((it) => it.scrollTop)).toBe(0);
  await mavie.tap("1 de 2: ver a ficha toda");
  await mavie.says("Ficha A");
  for (const textSize of TEXT_SIZES) {
    await mavie.useSmallestPhone(textSize);
    await mavie.fits();
  }
});
