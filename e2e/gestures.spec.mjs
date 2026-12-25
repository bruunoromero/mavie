// A page follows the finger down, and closes or springs back. It never costs the owner a word.
import { FRIDAY, expect, test } from "./mavie.mjs";

const HOME = "Quando a gente se mexe hoje?";
const LINE = "Subir a serra sem parar.";
const notes = (count) =>
  Array.from({ length: count }, (_, id) => ({ id: id + 1, text: `${LINE} ${id + 1}`, strong: false }));

const HEADER = [120, 80];
const CONTENT = [200, 300];

/** Counts only once the page is there: its entrance is over, and nothing else moves it. */
const isInPlace = (mavie) =>
  expect
    .poll(() =>
      mavie.main.evaluate((page) => {
        const { position, transform } = getComputedStyle(page);
        return position === "fixed" && transform === "none" && !page.getAnimations().length;
      }),
    )
    .toBe(true);
/** How far down the page is, at this moment. */
const offset = (mavie) =>
  mavie.main.evaluate((page) => new DOMMatrix(getComputedStyle(page).transform).m42);
const scrolled = (mavie) => mavie.main.locator("> div").last().evaluate((body) => body.scrollTop);

const openNotes = async (mavie, count = 20) => {
  await mavie.setUp(`${FRIDAY} 15:00`, { fuel: notes(count) });
  await mavie.open();
  await mavie.tap("Suas notas");
  await mavie.says("Suas notas");
  await isInPlace(mavie);
};
const isHome = async (mavie) => {
  await mavie.says(HOME);
  await expect(mavie.page).toHaveURL(`${mavie.url}/`);
  await expect(mavie.page.locator("main")).toHaveCount(1);
  await expect(mavie.button("Suas notas")).toBeVisible();
};

for (const [part, place] of [["header", HEADER], ["content", CONTENT]]) {
  test(`pulled from its ${part}, the page follows the finger, and closes when it is far down`, async ({ mavie }) => {
    await openNotes(mavie);
    const steps = await mavie.steps();
    const finger = await mavie.finger(...place);
    await finger.move(0, 100, 200);
    const before = await offset(mavie);
    expect(before).toBeGreaterThan(70);
    expect(before).toBeLessThanOrEqual(100);
    await finger.move(0, -60, 200);
    expect(await offset(mavie)).toBeCloseTo(before - 60, 0);
    // Not past its place.
    await finger.move(0, -90, 200);
    expect(await offset(mavie)).toBe(0);
    await finger.move(0, 400, 400);
    expect(await offset(mavie)).toBeCloseTo(before + 250, 0);
    await expect(mavie.page.locator("main").first()).toHaveAttribute("inert");
    await finger.rest(200);
    await finger.up();
    await isHome(mavie);
    expect(await mavie.steps()).toBe(steps);
    await mavie.tap("Suas notas");
    await isInPlace(mavie);
  });
}

test("let go early it springs back, and a flick closes it", async ({ mavie }) => {
  await openNotes(mavie);
  const letsGo = async (...moves) => {
    const finger = await mavie.finger(...HEADER);
    for (const [down, ms] of moves) {
      if (down) await finger.move(0, down, ms);
      else await finger.rest(ms);
    }
    await finger.up();
  };
  const stays = async () => {
    await isInPlace(mavie);
    await mavie.says("Suas notas");
    await expect(mavie.main).not.toHaveAttribute("inert");
  };
  await letsGo([200, 100], [0, 200]);
  await stays();
  await letsGo([200, 1000]);
  await stays();
  // Too short for a flick.
  await letsGo([20, 20]);
  await stays();
  // It was far enough, but wants back.
  await letsGo([500, 400], [-100, 100]);
  await stays();
  // It can be caught on its way back.
  await letsGo([250, 250], [0, 200]);
  const finger = await mavie.finger(...HEADER);
  await finger.move(0, 40, 100);
  await finger.up();
  await stays();
  await letsGo([120, 100]);
  await isHome(mavie);
});

test("what isn't a pull never closes the page", async ({ mavie }) => {
  await openNotes(mavie);
  const isScrolledAt = (at) => expect.poll(() => scrolled(mavie)).toBe(at);
  const does = async (place, ...moves) => {
    const finger = await mavie.finger(...place);
    for (const [across, down] of moves) await finger.move(across, down, 300);
    expect(await offset(mavie)).toBe(0);
    await finger.rest(200);
    await finger.up();
    await mavie.says("Suas notas");
  };
  // Reading on, and then back to the top and beyond, which begins as a scroll.
  await does([200, 600], [0, -400]);
  await expect.poll(() => scrolled(mavie)).toBeGreaterThan(300);
  await does([200, 200], [0, 600]);
  await isScrolledAt(0);
  // The same without lifting the finger.
  await does([200, 400], [0, -100], [0, 500]);
  await isScrolledAt(0);
  await does(CONTENT, [200, 30], [0, 400]);
  await does(HEADER, [150, 30], [0, 400]);

  for (const place of [HEADER, CONTENT]) {
    for (const ending of ["interrupt", "addSecond"]) {
      const finger = await mavie.finger(...place);
      await finger.move(0, 400, 200);
      await finger[ending]();
      await isInPlace(mavie);
      if (ending === "addSecond") await finger.up();
      await mavie.says("Suas notas");
    }
  }
  // None of them left anything behind that keeps the next one from closing it.
  const finger = await mavie.finger(...CONTENT);
  await finger.move(0, 400, 200);
  await finger.up();
  await isHome(mavie);
});

test("a pull taps nothing, and a finger that is not quite still still taps", async ({ mavie }) => {
  await openNotes(mavie, 1);
  const { x, y } = await mavie.button("Forte").boundingBox();
  const mark = mavie.button("Forte");
  let finger = await mavie.finger(x + 20, y + 20);
  await finger.move(0, 60, 100);
  await finger.rest(200);
  await finger.up();
  await isInPlace(mavie);
  await expect(mark).toHaveAttribute("aria-pressed", "false");
  finger = await mavie.finger(x + 20, y + 20);
  await finger.move(1, 4, 60);
  await finger.up();
  await expect(mark).toHaveAttribute("aria-pressed", "true");
});

test("an unfinished note is kept when the page is pulled away, but not by a finger in its text", async ({ mavie }) => {
  await openNotes(mavie, 1);
  await mavie.tap("Escrever uma nota");
  const field = mavie.page.locator("#fuel");
  await field.fill(LINE);
  const { x, y } = await field.boundingBox();
  let finger = await mavie.finger(x + 50, y + 20);
  await finger.move(0, 500, 200);
  expect(await offset(mavie)).toBe(0);
  await finger.up();
  await expect(field).toBeFocused();

  // Early, the field keeps the focus, and with it the keyboard.
  finger = await mavie.finger(...HEADER);
  await finger.move(0, 100, 1000);
  await finger.up();
  await isInPlace(mavie);
  await expect(field).toBeFocused();
  // It was opened from another page, and leads home all the same.
  finger = await mavie.finger(...HEADER);
  await finger.move(0, 400, 200);
  await finger.up();
  await isHome(mavie);
  await mavie.tap("Suas notas");
  await mavie.tap("Escrever uma nota");
  await expect(field).toHaveValue(LINE);
  await expect(field).toBeFocused();
});

test("a value still in its field is saved when the page is pulled away", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`);
  await mavie.open();
  await mavie.tap("Ajustes");
  await mavie.main.getByLabel("Tamanho da garrafa").fill("750");
  await isInPlace(mavie);
  const finger = await mavie.finger(...HEADER);
  await finger.move(0, 400, 200);
  await finger.up();
  await isHome(mavie);
  await expect.poll(async () => (await mavie.screen()).settings.bottle_ml).toBe(750);
});

test("the X slides the page away, and nothing can be tapped twice", async ({ mavie }) => {
  await openNotes(mavie);
  await mavie.button("Fechar").evaluate((close) => {
    window.page = close.closest("main");
    close.click();
  });
  await expect(mavie.main).toHaveCount(0);
  await expect.poll(() => mavie.page.evaluate(() => new DOMMatrix(getComputedStyle(page).transform).m42)).toBeGreaterThan(0);
  await isHome(mavie);
});

test("a push tapped while the page leaves opens its own", async ({ mavie }) => {
  await openNotes(mavie);
  await mavie.button("Fechar").evaluate((close) => {
    close.click();
    const data = { open: "fuel" };
    navigator.serviceWorker.dispatchEvent(new MessageEvent("message", { data }));
  });
  await isInPlace(mavie);
  // Longer than the page would have taken to leave.
  await mavie.page.waitForTimeout(500);
  await mavie.says("Suas notas");
  await expect(mavie.page).toHaveURL(`${mavie.url}/fuel`);
});

test("with reduced motion the page follows the finger, but never moves by itself", async ({ mavie }) => {
  await openNotes(mavie);
  await mavie.page.emulateMedia({ reducedMotion: "reduce" });
  let finger = await mavie.finger(...HEADER);
  await finger.move(0, 200, 1000);
  expect(await offset(mavie)).toBeGreaterThan(170);
  await finger.up();
  expect(await offset(mavie)).toBe(0);
  finger = await mavie.finger(...HEADER);
  await finger.move(0, 400, 200);
  await finger.up();
  await isHome(mavie);
  await mavie.tap("Suas notas");
  const left = await mavie.button("Fechar").evaluate(async (close) => {
    const page = close.closest("main");
    close.click();
    const at = [];
    while (page.isConnected) {
      at.push(new DOMMatrix(getComputedStyle(page).transform).m42 / page.offsetHeight);
      await new Promise(requestAnimationFrame);
    }
    return at;
  });
  expect(left.filter((at) => at < 1)).toEqual([]);
  await isHome(mavie);
});
