// How the home moves: the panel keeps its height wherever it can, and glides where it can't, with
// the picture. Everything is measured, also in the middle of a movement.
import { AFTER_WORK, FRIDAY, LATER, SKIP, SMALLER, TEXT_SIZES, expect, notes, test } from "./mavie.mjs";

const QUESTION = "Bom dia! Quando a gente se mexe hoje?";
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
  test(`the panel has one height at every step after the question, ${width}px wide`, async ({ mavie }) => {
    await mavie.setUp(`${FRIDAY} 09:00`, { fuel: notes(1) });
    const page = await mavie.open();
    await page.setViewportSize({ width, height: 852 });
    await mavie.says(QUESTION);
    await isStill(page);
    const { bottle, mavieWidth } = await measure(page);
    const heights = {};
    const look = async (name) => {
      await isStill(page);
      const it = await measure(page);
      heights[name] = it.height;
      expect(it.bottle, name).toBeCloseTo(bottle, 1);
      expect(it.mavieWidth, name).toBeCloseTo(mavieWidth, 1);
      expect(it.picture, name).toBeCloseTo(0, 1);
    };
    const steps = [
      ["Hoje é diferente", "Como é hoje?"],
      ["Voltar", QUESTION, "higher"],
      ["19:00 Depois", "Combinado: às 19:00"],
      ["Mudar o horário", "Qual horário fica melhor?", width < 400 && "higher"],
      ["19:00 Depois", "Combinado: às 19:00"],
      ["Já quero ir", "Me avisa quando chegar."],
      ["Não dá agora", "Sem problema."],
      [SMALLER, "10 minutos bastam."],
      ["Voltar", "Me avisa quando chegar."],
      ["Não dá agora", "Sem problema."],
      [LATER, "Combinado!"],
      ["Mudar o horário", "Qual horário fica melhor?", width < 400 && "higher"],
      ["Deixar como está", "Combinado!"],
      ["Já posso ir", "Me avisa quando chegar."],
      ["Não dá agora", "Sem problema."],
      [SKIP, "Tudo bem, hoje não."],
    ];
    for (const [tap, title, isHigher] of steps) {
      await mavie.tap(tap);
      await mavie.says(title);
      if (!isHigher) await look(title);
    }
    await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
    await mavie.passInApp(`${FRIDAY} 18:50`);
    await page.reload();
    await mavie.says("Está quase na hora!");
    await look("Está quase na hora!");
    expect(new Set(Object.values(heights)).size, JSON.stringify(heights)).toBe(1);
  });
}

test("a panel that must be higher glides there and back, with the picture", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  await mavie.says(QUESTION);
  await glides(mavie, () => mavie.tap("19:00 Depois"), "Combinado: às 19:00");
  // The step that takes a long note away.
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, fuel: [{ id: 1, text: LONG_NOTE, strong: false }] });
  await mavie.passInApp(`${FRIDAY} 18:50`);
  await mavie.page.reload();
  await expect(mavie.foot.getByText("Subir a serra")).toBeVisible();
  await glides(mavie, () => mavie.tap("Não dá agora"), "Sem problema.");
  await glides(mavie, () => mavie.tap("Voltar"), "Está quase na hora!");
});

test("the panel glides for a Comeback's note, and for a save that failed", async ({ mavie }) => {
  const fuel = [{ id: 2, text: LONG_NOTE, strong: true }];
  await mavie.setUp(`${FRIDAY} 09:00`, { remembers_since: "2026-12-18", fuel });
  const page = await mavie.open();
  await mavie.says("Que bom te ver!");
  await glides(mavie, () => mavie.tap("Hoje é diferente"), "Como é hoje?");
  await glides(mavie, () => mavie.tap("Voltar"), "Que bom te ver!");
  await page.route("**/api/actions", (route) => route.abort());
  await glides(mavie, () => mavie.tap("Comecei"), "Não consegui salvar.");
});

test("the panel glides for the question about meals", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 22:00`, { check_ins: [{ habit: "movement", day: FRIDAY }], fuel: notes(1) });
  await mavie.open();
  await expect(mavie.foot).toBeVisible();
  // It needs only two pixels more.
  await glides(mavie, () => mavie.tap("Como foi a comida hoje?"), "Você comeu de um jeito que te fez bem hoje?", 1);
  await glides(mavie, () => mavie.tap("Voltar"), /./, 1);
});

test("the panel glides for a Proposal", async ({ mavie }) => {
  // Four full weeks with one day of Movement in each. A Monday, and so an Office Day.
  const checkIns = ["2026-12-29", "2027-01-05", "2027-01-12", "2027-01-24"].map((day) => ({ habit: "movement", day }));
  await mavie.setUp("2027-01-25 09:00", {
    remembers_since: "2026-12-28",
    last_used: "2027-01-24",
    absences: { known_since: "2026-12-28" },
    check_ins: checkIns,
  });
  await mavie.open();
  await expect(mavie.proposal).toBeVisible();
  await glides(mavie, () => mavie.tap("Hoje estou em casa"), QUESTION);
});

test("another change in the middle of a glide goes on from there", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`, { answers: { [FRIDAY]: { slot: "after_work" } }, fuel: [] });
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
  await mavie.tap("Mudar o horário");
  await expect.poll(() => page.evaluate(() => window.held?.length)).toBe(3);
  const { panel } = await measure(page);
  expect(panel).toBeLessThan(before.panel);
  // What came can be tapped before it is there.
  const { x, y, width, height } = await mavie.button("19:00 Depois").boundingBox();
  const glide = await watchGlide(page);
  await page.touchscreen.tap(x + width / 2, y + height / 2);
  const seen = await glide();
  expect(seen[0].panel).toBeCloseTo(panel, 0);
  await mavie.says("Combinado: às 19:00");
  await isStill(page);
  expect((await measure(page)).panel).toBeCloseTo(before.panel, 1);
});

test("old and new words are never readable together, and only the new ones can be tapped", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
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
  await mavie.offers([LATER, SMALLER, SKIP, "Voltar"]);
});

test("Mavie stays in the place and sits down, and only another place fades in", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  const page = await mavie.open();
  const places = page.locator("main [data-place]");
  const mark = () => places.evaluateAll((all) => all.forEach((it) => (it.marked = true)));
  const isMarked = () => places.evaluateAll((all) => all.map((it) => !!it.marked));
  const head = () => page.evaluate(() => document.querySelector("[data-mavie] circle").getBoundingClientRect().top);
  await mavie.says("Está quase na hora!");
  for (const [tap, title] of [[null, "Está quase na hora!"], ["Tô indo", "Me avisa quando chegar."]]) {
    if (tap) await mavie.tap(tap);
    await mavie.says(title);
    // The old place is gone once the new one is there.
    await expect(places).toHaveCount(1);
    if (tap) expect(await isMarked()).toEqual([false]);
    await mark();
    await page.waitForTimeout(700);
    const stood = await head();
    await mavie.tap("Não dá agora");
    await mavie.says("Sem problema.");
    await expect.poll(async () => (await head()) - stood).toBeGreaterThan(10);
    expect(await isMarked()).toEqual([true]);
    await mavie.tap("Voltar");
    await mavie.says(title);
    expect(await isMarked()).toEqual([true]);
  }
});

test("with reduced motion everything is in its new place at once", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open();
  await page.emulateMedia({ reducedMotion: "reduce" });
  await mavie.says(QUESTION);
  await page.evaluate(() => {
    window.moves = 0;
    for (const it of ["transitionrun", "animationstart"]) addEventListener(it, () => (window.moves += 1), true);
    // Right after each change, before anything is drawn.
    new ResizeObserver(() => {
      const moved = [...document.querySelectorAll("[data-panel], [data-picture], [data-words]")].map((it) => getComputedStyle(it).transform);
      if (moved.some((it) => it !== "none") || document.querySelector("[data-leaving]")) window.moves += 1;
    }).observe(document.querySelector("[data-panel]").parentElement);
  });
  await mavie.tap("19:00 Depois");
  await mavie.says("Combinado: às 19:00");
  await mavie.tap("Já quero ir");
  await mavie.says("Me avisa quando chegar.");
  await expect(page.locator("main [data-place]")).toHaveCount(1);
  expect(await page.evaluate(() => window.moves)).toBe(0);
});

test("all of it can be read and reached while the page scrolls, with normal and large text", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`, { remembers_since: "2026-12-18", fuel: [{ id: 2, text: LONG_NOTE, strong: true }] });
  const page = await mavie.open();
  for (const size of TEXT_SIZES) {
    await mavie.useSmallestPhone(size);
    for (const [tap, title] of [[null, "Que bom te ver!"], ["Hoje é diferente", "Como é hoje?"], ["Hoje não", "Tudo bem, hoje não."]]) {
      if (tap) await mavie.tap(tap);
      await mavie.says(title);
      await isStill(page);
      await mavie.fits();
      for (const button of await mavie.main.locator("button").all()) {
        await button.scrollIntoViewIfNeeded();
        const isReached = await button.evaluate((it) => {
          const { left, top, width, height } = it.getBoundingClientRect();
          return it.contains(document.elementFromPoint(left + width / 2, top + height / 2));
        });
        expect(isReached, await button.innerText()).toBe(true);
      }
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
  await mavie.says(QUESTION);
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

  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  await mavie.passInApp(`${FRIDAY} 18:50`);
  await page.reload();
  await mavie.tap("Tô indo");
  await mavie.says("Me avisa quando chegar.");
  await isStill(page);
  const onTheWay = await measure(page);
  await mavie.tap("Cheguei");
  await expect(mavie.button("Desfazer")).toBeVisible();
  await isAsBefore(onTheWay);
  await mavie.page.touchscreen.tap(200, 200);
  await mavie.tap("Desfazer");
  await mavie.says("Me avisa quando chegar.");
  await isAsBefore(onTheWay);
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
