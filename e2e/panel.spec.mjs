// How the home moves: the panel keeps its height wherever it can, and glides where it can't, with
// the picture. Everything is measured, also in the middle of a movement.
import { FRIDAY, LATER, SKIP, TEXT_SIZES, THURSDAY, expect, movesAt, notes, test } from "./mavie.mjs";

const PLANNED = "Combinado: às 19:00";
const WIDTHS = [375, 440];
const LONG_NOTE = "Subir a serra com eles sem parar no caminho, e chegar lá em cima com fôlego para rir. ".repeat(2);

/** Where things are, in pixels from the top of the screen, and how large. */
const measure = (page) =>
  page.evaluate(() => {
    const box = (it) => it.getBoundingClientRect();
    const [picture, panel, foot] = ["picture", "panel", "foot"].map((it) => box(document.querySelector(`[data-${it}]`)));
    const bottle = box(document.querySelector("[data-foot] button"));
    const mavie = box(document.querySelector("[data-mavie] ellipse"));
    return {
      panel: panel.top,
      panelEnd: panel.bottom,
      picture: picture.top,
      pictureEnd: picture.bottom,
      foot: foot.top,
      bottle: bottle.top,
      mavie: mavie.top,
      mavieWidth: mavie.width,
      // It goes on far below the screen.
      height: Math.round(innerHeight - panel.top),
      end: innerHeight,
    };
  });

/**
 * Stops the next glide at its first frame, measures all of it in small steps, and lets it go on.
 * `glide()` waits for that, and tells what was measured.
 */
const watchGlide = async (page) => {
  await page.evaluate((measure) => {
    window.glide = undefined;
    const look = ({ target }) => {
      if (!target.matches("[data-panel], [data-picture], [data-words]")) return;
      removeEventListener("transitionrun", look, true);
      const all = document.getAnimations().filter(({ effect }) => effect.target.matches("[data-panel], [data-picture], [data-words]"));
      const { duration } = all[0].effect.getComputedTiming();
      all.forEach((it) => it.pause());
      window.glide = [];
      for (let at = 0; at <= duration; at += duration / 40) {
        all.forEach((it) => (it.currentTime = Math.min(at, duration - 0.01)));
        window.glide.push(new Function(`return (${measure})()`)());
      }
      all.forEach((it) => ((it.currentTime = 0), it.play()));
    };
    addEventListener("transitionrun", look, true);
  }, measuring);
  return async () => {
    await expect.poll(() => page.evaluate(() => window.glide?.length ?? 0)).toBeGreaterThan(20);
    return page.evaluate(() => window.glide);
  };
};
/** The body of `measure`, for a page that is in the middle of something. */
const measuring = (() => {
  let source;
  measure({ evaluate: (it) => (source = it.toString()) });
  return source;
})();

const isStill = (page) =>
  expect
    .poll(() =>
      page.evaluate(() => {
        const moving = [...document.querySelectorAll("[data-panel], [data-picture], [data-words]")];
        // Words that are tapped away before they are all there don't leave from their full strength.
        const isThere = getComputedStyle(document.querySelector("[data-message]")).opacity === "1";
        return (
          isThere && !document.querySelector("[data-leaving]") && moving.every((it) => ["none", "matrix(1, 0, 0, 1, 0, 0)"].includes(getComputedStyle(it).transform))
        );
      }),
    )
    .toBe(true);

/** `act` changes the panel's height by more than `least`: it glides, and takes the picture along. */
const glides = async (mavie, act, title, least = 5) => {
  const { page } = mavie;
  await isStill(page);
  const before = await measure(page);
  const glide = await watchGlide(page);
  await act();
  const seen = await glide();
  await mavie.says(title);
  await isStill(page);
  const after = await measure(page);
  expect(Math.abs(after.panel - before.panel)).toBeGreaterThan(least);
  expect(seen[0].panel).toBeCloseTo(before.panel, 0);
  expect(seen.at(-1).panel).toBeCloseTo(after.panel, 0);
  const direction = Math.sign(after.panel - before.panel);
  seen.forEach((it, i) => {
    // One way only, and never past the end.
    if (i > 0) expect((it.panel - seen[i - 1].panel) * direction).toBeGreaterThanOrEqual(-0.1);
    expect((after.panel - it.panel) * direction).toBeGreaterThanOrEqual(-0.1);
    // They move as one, and leave no gap between them, above or below.
    expect(it.panel - it.picture).toBeCloseTo(before.panel - before.picture, 0);
    expect(it.mavie - it.panel).toBeCloseTo(before.mavie - before.panel, 0);
    expect(it.picture).toBeLessThanOrEqual(0.1);
    expect(it.pictureEnd).toBeGreaterThan(it.panel);
    expect(it.panelEnd).toBeGreaterThanOrEqual(it.end);
    expect(it.mavieWidth).toBeCloseTo(before.mavieWidth, 1);
    expect(it.bottle).toBeCloseTo(before.bottle, 1);
  });
  expect(after.mavieWidth).toBeCloseTo(before.mavieWidth, 1);
  expect(after.bottle).toBeCloseTo(before.bottle, 1);
  return { before, after };
};

for (const width of WIDTHS) {
  test(`the bottle and Mavie keep their size at every step of a day, ${width}px wide`, async ({ mavie }) => {
    await mavie.setUp(`${FRIDAY} 09:00`, { fuel: notes(1) });
    const page = await mavie.open();
    await page.setViewportSize({ width, height: 852 });
    await mavie.says(PLANNED);
    await isStill(page);
    const { bottle, mavieWidth } = await measure(page);
    const look = async (name) => {
      await isStill(page);
      const it = await measure(page);
      expect(it.bottle, name).toBeCloseTo(bottle, 1);
      expect(it.mavieWidth, name).toBeCloseTo(mavieWidth, 1);
      expect(it.picture, name).toBeLessThanOrEqual(0.5);
    };
    const steps = [
      ["Mudar hoje", "O que muda hoje?"],
      ["Voltar", PLANNED],
    ];
    const stepsOnceItIsTime = [
      ["Não dá agora", "Sem problema."],
      [LATER, "Combinado!"],
      ["Mudar hoje", "O que muda hoje?"],
      ["Voltar", "Combinado!"],
    ];
    const take = async (steps) => {
      for (const [tap, title] of steps) {
        await mavie.tap(tap);
        await mavie.says(title);
        await look(title);
      }
    };
    await take(steps);
    await mavie.setUp(`${FRIDAY} 12:50`, movesAt("13:00"));
    await mavie.passInApp(`${FRIDAY} 12:50`);
    await page.reload();
    await mavie.says("Está quase na hora!");
    await look("Está quase na hora!");
    await take(stepsOnceItIsTime);
    // The Later is over, and it is time again.
    await mavie.passInApp(`${FRIDAY} 13:21`);
    await take([["Não dá agora", "Sem problema."], [SKIP, "Tudo bem, hoje não."]]);
  });
}

test("a panel that must be higher glides there and back, with the picture", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  await mavie.says(PLANNED);
  await glides(mavie, () => mavie.tap("Mudar hoje"), "O que muda hoje?");
  await glides(mavie, () => mavie.tap("Voltar"), PLANNED);
});

test("the panel glides for a Comeback's note, and for a save that failed", async ({ mavie }) => {
  const fuel = [{ id: 2, text: LONG_NOTE }];
  await mavie.setUp(`${FRIDAY} 09:00`, { remembers_since: "2026-12-18", fuel });
  const page = await mavie.open();
  await mavie.says("Que bom te ver!");
  await glides(mavie, () => mavie.tap("Mudar hoje"), "O que muda hoje?");
  await glides(mavie, () => mavie.tap("Voltar"), "Que bom te ver!");
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Começar");
  await glides(mavie, () => mavie.tap("Já me mexi"), "Não consegui salvar.");
});

test("the meals half sheet opens over the home without moving the panel beneath", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 22:00`, { check_ins: [{ habit: "movement", day: FRIDAY }], fuel: notes(1) });
  const page = await mavie.open();
  await expect(mavie.foot).toBeVisible();
  await isStill(page);
  const before = await measure(page);
  await mavie.tap("Comida hoje? Toca para contar");
  await mavie.says("Você comeu de um jeito que te fez bem hoje?");
  await mavie.tap("Fechar");
  await mavie.says("Você se mexeu!");
  await isStill(page);
  expect((await measure(page)).panel).toBeCloseTo(before.panel, 1);
});

test("the panel glides for a Proposal", async ({ mavie }) => {
  await mavie.setUp(`${THURSDAY} 09:00`, { plan_proposal: "to_come" });
  await mavie.open();
  await expect(mavie.proposal).toBeVisible();
  await glides(mavie, () => mavie.tap("Quero me mexer hoje"), "Que horas a gente se mexe?");
});

test("another change in the middle of a glide goes on from there", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`, { fuel: [] });
  const page = await mavie.open();
  await page.setViewportSize({ width: 375, height: 812 });
  await mavie.says("Combinado: às 19:00");
  await isStill(page);
  const before = await measure(page);
  // Holds the glide where it is.
  await page.evaluate(() =>
    addEventListener(
      "transitionrun",
      ({ target }) => {
        if (window.held || !target.matches("[data-panel]")) return;
        window.held = document.getAnimations().filter((it) => it.effect.target.matches("[data-panel], [data-picture], [data-words]"));
        for (const it of window.held) (it.pause(), (it.currentTime = 100));
      },
      true,
    ),
  );
  await mavie.tap("Mudar hoje");
  await expect.poll(() => page.evaluate(() => window.held?.length)).toBe(3);
  const { panel } = await measure(page);
  expect(panel).toBeLessThan(before.panel);
  // What came can be tapped before it is there.
  const { x, y, width, height } = await mavie.button("Usar assim").boundingBox();
  const glide = await watchGlide(page);
  await page.touchscreen.tap(x + width / 2, y + height / 2);
  const seen = await glide();
  expect(seen[0].panel).toBeCloseTo(panel, 0);
  await mavie.says("Combinado: às 19:00");
  await isStill(page);
  expect((await measure(page)).panel).toBeCloseTo(before.panel, 1);
});

test("old and new words are never readable together, and only the new ones can be tapped", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, {});
  const page = await mavie.open();
  await mavie.says("Está quase na hora!");
  await isStill(page);
  await page.evaluate(() =>
    addEventListener(
      "animationstart",
      () => {
        if (window.faded) return;
        const old = document.querySelector("[data-leaving]");
        if (!old) return;
        const words = document.querySelector("[data-message]");
        const all = [old, words].flatMap((it) => it.getAnimations());
        const opacity = (it) => Number(getComputedStyle(it).opacity);
        window.faded = { isInert: old.inert && getComputedStyle(old).pointerEvents === "none", steps: [] };
        all.forEach((it) => it.pause());
        for (let at = 0; at < 400; at += 10) {
          all.forEach((it) => (it.currentTime = at));
          window.faded.steps.push([opacity(old), opacity(words)]);
        }
        all.forEach((it) => ((it.currentTime = 0), it.play()));
      },
      true,
    ),
  );
  await mavie.tap("Não dá agora");
  await expect.poll(() => page.evaluate(() => window.faded)).toBeTruthy();
  const { isInert, steps } = await page.evaluate(() => window.faded);
  expect(isInert).toBe(true);
  expect(steps[0][0]).toBeGreaterThan(0.9);
  expect(steps[0][1]).toBe(0);
  expect(steps.at(-1)).toEqual([0, 1]);
  for (const step of steps) expect(Math.min(...step), String(step)).toBeLessThan(0.15);
  // Nothing of the old words is left.
  await isStill(page);
  await mavie.offers([LATER, SKIP]);
  await expect(mavie.button("Voltar")).toBeVisible();
});

test("Mavie stays in the place and sits down, and only another place fades in", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, {});
  const page = await mavie.open();
  const places = page.locator("main [data-place]");
  const mark = () => places.evaluateAll((all) => all.forEach((it) => (it.marked = true)));
  const isMarked = () => places.evaluateAll((all) => all.map((it) => !!it.marked));
  const head = () => page.evaluate(() => document.querySelector("[data-mavie] circle").getBoundingClientRect().top);
  await mavie.says("Está quase na hora!");
  await expect(places).toHaveCount(1);
  await mark();
  await page.waitForTimeout(700); // real time
  const stood = await head();
  await mavie.tap("Não dá agora");
  await mavie.says("Sem problema.");
  await expect.poll(async () => (await head()) - stood).toBeGreaterThan(10);
  expect(await isMarked()).toEqual([true]);
  await mavie.tap("Voltar");
  await mavie.says("Está quase na hora!");
  expect(await isMarked()).toEqual([true]);
  await mavie.startWorkout();
  await mavie.tap("Voltar ao início");
  await mavie.isHome();
  // The old place is gone once the new one is there.
  await expect(places).toHaveCount(1);
  expect(await isMarked()).toEqual([false]);
});

test("with reduced motion everything is in its new place at once", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, {});
  const page = await mavie.open();
  await page.emulateMedia({ reducedMotion: "reduce" });
  await mavie.says("Está quase na hora!");
  await page.evaluate(() => {
    window.moves = 0;
    for (const it of ["transitionrun", "animationstart"]) addEventListener(it, () => (window.moves += 1), true);
    // Right after each change, before anything is drawn.
    new ResizeObserver(() => {
      const moved = [...document.querySelectorAll("[data-panel], [data-picture], [data-words]")].map((it) => getComputedStyle(it).transform);
      if (moved.some((it) => it !== "none") || document.querySelector("[data-leaving]")) window.moves += 1;
    }).observe(document.querySelector("[data-panel]").parentElement);
  });
  await mavie.tap("Não dá agora");
  await mavie.tap(SKIP);
  await mavie.says("Tudo bem, hoje não.");
  expect(await page.evaluate(() => window.moves)).toBe(0);
});

test("all of it can be read and reached while the page scrolls, with normal and large text", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`, { remembers_since: "2026-12-18", fuel: [{ id: 2, text: LONG_NOTE }] });
  const page = await mavie.open();
  for (const size of TEXT_SIZES) {
    await mavie.useSmallestPhone(size);
    for (const [tap, title] of [[null, "Que bom te ver!"], ["Mudar hoje", "O que muda hoje?"], ["Hoje não", "Tudo bem, hoje não."]]) {
      if (tap) await mavie.tap(tap);
      await mavie.says(title);
      await isStill(page);
      await mavie.fits();
      await mavie.actions.last().scrollIntoViewIfNeeded();
      const { foot } = await measure(page);
      const last = await mavie.actions.last().boundingBox();
      expect(last.y + last.height).toBeLessThanOrEqual(foot + 0.1);
    }
    if (size === "100%") {
      await mavie.tap("Mudei de ideia");
      await mavie.says("Que bom te ver!");
    }
  }
});

test("a check-in, a bottle, their undo and loading again move nothing else", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open();
  await mavie.says(PLANNED);
  await isStill(page);
  const before = await measure(page);
  const isAsBefore = async (it = before) => {
    const now = await measurePanel(page);
    for (const part of ["panel", "picture", "mavieWidth"]) expect(now[part], part).toBeCloseTo(it[part], 1);
  };
  await mavie.bottle("0 de 2").tap();
  await expect(mavie.button("Desfazer a garrafa")).toBeVisible();
  await isAsBefore();
  await mavie.tap("Desfazer a garrafa");
  await expect(mavie.bottle("0 de 2")).toBeVisible();
  await isAsBefore();

  // The screen is dropped, and a new one takes its time.
  let answer;
  await page.route("**/api/actions", (route) => route.abort());
  await page.route("**/api/screen", async (route) => {
    await new Promise((resolve) => (answer = resolve));
    await route.continue();
  });
  await mavie.bottle("0 de 2").tap();
  await expect(mavie.foot).toHaveCount(0);
  await isAsBefore();
  await expect.poll(() => answer).toBeDefined();
  answer();
  await mavie.says("Não consegui salvar.");
  await page.unroute("**/api/actions");
  await page.unroute("**/api/screen");

  await mavie.setUp(`${FRIDAY} 18:50`, {});
  await mavie.passInApp(`${FRIDAY} 18:50`);
  await page.reload();
  await mavie.says("Está quase na hora!");
  await isStill(page);
  const itIsTime = await measure(page);
  await mavie.checkIn();
  await expect(mavie.button("Desfazer")).toBeVisible();
  await isAsBefore(itIsTime);
  await mavie.page.touchscreen.tap(200, 200);
  await mavie.tap("Desfazer");
  await mavie.says("Está quase na hora!");
  await isAsBefore(itIsTime);
});

/** Without the foot, which is gone while there is no screen. The shadow may be in the middle of a hop to another place. */
const measurePanel = (page) =>
  page.evaluate(() => {
    const top = (it) => document.querySelector(`[data-${it}]`).getBoundingClientRect().top;
    const { width } = document.querySelector("[data-mavie] ellipse").getBoundingClientRect();
    // Where the layout puts it, which a glide only follows.
    const panel = document.querySelector("[data-panel]").parentElement.getBoundingClientRect().top;
    return { panel, picture: top("picture"), mavieWidth: width };
  });
