// A page follows the finger down, and closes or springs back. It never costs the owner a word.
import { putFinger } from "./finger.mjs";
import { FRIDAY, expect, test } from "./mavie.mjs";

const HOME = "Quando a gente se mexe hoje?";
const LINE = "Subir a serra sem parar.";
const notes = (count) =>
  Array.from({ length: count }, (_, id) => ({ id: id + 1, text: `${LINE} ${id + 1}`, strong: false }));

const HEADER = [120, 80];
const CONTENT = [200, 300];

/** How far down the page is, at this moment. */
const offset = (mavie) =>
  mavie.frame.evaluate((frame) => new DOMMatrix(getComputedStyle(frame).transform).m42);
const scrolled = (mavie) => mavie.main.locator("> div").last().evaluate((body) => body.scrollTop);

/** As the service worker tells the open app. */
const tapPush = (mavie, open) =>
  mavie.page.evaluate((open) => {
    navigator.serviceWorker.dispatchEvent(new MessageEvent("message", { data: { open } }));
  }, open);

const openNotes = async (mavie, count = 20) => {
  await mavie.setUp(`${FRIDAY} 15:00`, { fuel: notes(count) });
  await mavie.open();
  await mavie.tap("Suas notas");
  await mavie.says("Suas notas");
  await mavie.pageRests();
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
    const finger = await putFinger(mavie.page, ...place);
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
    await finger.lift();
    await isHome(mavie);
    expect(await mavie.steps()).toBe(steps);
    await mavie.tap("Suas notas");
    await mavie.pageRests();
  });
}

test("let go early it springs back, and a flick closes it", async ({ mavie }) => {
  await openNotes(mavie);
  const letsGo = async (...moves) => {
    const finger = await putFinger(mavie.page, ...HEADER);
    for (const [down, ms] of moves) {
      if (down) await finger.move(0, down, ms);
      else await finger.rest(ms);
    }
    await finger.lift();
  };
  const stays = async () => {
    await mavie.pageRests();
    await mavie.says("Suas notas");
    await expect(mavie.main.locator("h1")).toHaveCount(1);
  };
  await letsGo([200, 100], [0, 200]);
  await stays();
  await letsGo([200, 1000]);
  await stays();
  // Too short for a flick.
  await letsGo([20, 20]);
  await stays();
  // It was far enough, but wants back.
  await letsGo([500, 400], [-40, 100]);
  await stays();
  // It can be caught on its way back.
  await letsGo([250, 250], [0, 200]);
  const finger = await putFinger(mavie.page, ...HEADER);
  await finger.move(0, 40, 100);
  await finger.lift();
  await stays();
  await letsGo([120, 100]);
  await isHome(mavie);
});

test("what isn't a pull never closes the page", async ({ mavie }) => {
  await openNotes(mavie);
  const isScrolledAt = (at) => expect.poll(() => scrolled(mavie)).toBe(at);
  const does = async (place, ...moves) => {
    const finger = await putFinger(mavie.page, ...place);
    for (const [across, down] of moves) await finger.move(across, down, 300);
    expect(await offset(mavie)).toBe(0);
    await finger.rest(200);
    await finger.lift();
    await mavie.says("Suas notas");
  };
  // Reading on, and then back to the top and beyond, which begins as a scroll.
  await does([200, 600], [0, -400]);
  await expect.poll(() => scrolled(mavie)).toBeGreaterThan(300);
  // At rest again, or the browser takes the next finger for it anyway.
  await mavie.page.waitForTimeout(500);
  await does([200, 200], [0, 600]);
  await isScrolledAt(0);
  // The same without lifting the finger.
  await does([200, 400], [0, -100], [0, 500]);
  await isScrolledAt(0);
  await does(CONTENT, [200, 30], [0, 400]);
  await does(HEADER, [150, 30], [0, 400]);

  for (const place of [HEADER, CONTENT]) {
    for (const ending of ["interrupt", "addSecond"]) {
      const finger = await putFinger(mavie.page, ...place);
      await finger.move(0, 400, 200);
      await finger[ending](50, 300);
      await mavie.pageRests();
      if (ending === "addSecond") await finger.lift();
      await mavie.says("Suas notas");
    }
  }
  // None of them left anything behind that keeps the next one from closing it.
  const finger = await putFinger(mavie.page, ...CONTENT);
  await finger.move(0, 400, 200);
  await finger.lift();
  await isHome(mavie);
});

test("a pull taps nothing, and a finger that is not quite still still taps", async ({ mavie }) => {
  await openNotes(mavie, 1);
  const { x, y } = await mavie.button("Forte").boundingBox();
  const mark = mavie.button("Forte");
  let finger = await putFinger(mavie.page, x + 20, y + 20);
  await finger.move(0, 60, 100);
  await finger.rest(200);
  await finger.lift();
  await mavie.pageRests();
  await expect(mark).toHaveAttribute("aria-pressed", "false");
  finger = await putFinger(mavie.page, x + 20, y + 20);
  await finger.move(1, 4, 60);
  await finger.lift();
  await expect(mark).toHaveAttribute("aria-pressed", "true");
});

// Chromium keeps the first pixels to itself, unlike an iPhone, so these touches are made up.
test("a finger may drift further on the header, where nothing scrolls, than on a list", async ({ mavie }) => {
  await openNotes(mavie, 1);
  const isTaken = (button, drift) =>
    button.evaluate((target, drift) => {
      const tell = (moment, down) => {
        const touch = new Touch({ identifier: 1, target, clientX: 100, clientY: 100 + down });
        const touches = moment === "end" ? [] : [touch];
        const event = new TouchEvent(`touch${moment}`, { bubbles: true, cancelable: true, touches });
        target.dispatchEvent(event);
        return event.defaultPrevented;
      };
      tell("start", 0);
      const isTaken = tell("move", drift);
      tell("end", 0);
      return isTaken;
    }, drift);
  expect(await isTaken(mavie.button("Fechar"), 9)).toBe(false);
  expect(await isTaken(mavie.button("Fechar"), 11)).toBe(true);
  // Later, an iPhone would have begun to scroll.
  expect(await isTaken(mavie.button("Forte"), 5)).toBe(false);
  expect(await isTaken(mavie.button("Forte"), 7)).toBe(true);
});

test("an unfinished note is kept when the page is pulled away, but not by a finger in its text", async ({ mavie }) => {
  await openNotes(mavie, 1);
  await mavie.tap("Escrever uma nota");
  const field = mavie.page.locator("#fuel");
  await field.fill(LINE);
  const { x, y } = await field.boundingBox();
  let finger = await putFinger(mavie.page, x + 50, y + 20);
  await finger.move(0, 500, 200);
  expect(await offset(mavie)).toBe(0);
  await finger.lift();
  await expect(field).toBeFocused();

  // Early, the field keeps the focus, and with it the keyboard.
  finger = await putFinger(mavie.page, ...HEADER);
  await finger.move(0, 100, 1000);
  await finger.lift();
  await mavie.pageRests();
  await expect(field).toBeFocused();
  // It was opened from another page, and leads home all the same.
  finger = await putFinger(mavie.page, ...HEADER);
  await finger.move(0, 400, 200);
  await finger.lift();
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
  await mavie.pageRests();
  const finger = await putFinger(mavie.page, ...HEADER);
  await finger.move(0, 400, 200);
  await finger.lift();
  await isHome(mavie);
  await expect.poll(async () => (await mavie.screen()).settings.bottle_ml).toBe(750);
});

// A finger on a button takes no focus from a field on an iPhone, and here neither does this click.
test("a value still in its field is saved when the X or the arrow closes the page", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  await mavie.tap("Ajustes");
  await mavie.main.getByRole("button", { name: /^Para se mexer/ }).tap();
  await mavie.main.getByLabel("Almoço").fill("14:30");
  const close = (label) => mavie.button(label).evaluate((it) => it.click());
  await close("Voltar");
  await mavie.says("Ajustes");
  await expect.poll(async () => (await mavie.screen()).settings.slot_times.lunch).toBe("14:30:00");
  await mavie.main.getByLabel("Tamanho da garrafa").fill("750");
  await close("Fechar");
  await expect.poll(async () => (await mavie.screen()).settings.bottle_ml).toBe(750);
});

test("a value still in its field is saved when a tapped push opens another page", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  await mavie.tap("Ajustes");
  await mavie.main.getByLabel("Tamanho da garrafa").fill("750");
  await tapPush(mavie, "fuel");
  await mavie.says("Suas notas");
  await expect.poll(async () => (await mavie.screen()).settings.bottle_ml).toBe(750);
});

test("the X slides the page away, and nothing can be tapped twice", async ({ mavie }) => {
  await openNotes(mavie);
  await mavie.button("Fechar").evaluate((close) => {
    window.page = close.closest("#pages");
    close.click();
  });
  await expect(mavie.main).toHaveCount(0);
  await expect.poll(() => mavie.page.evaluate(() => new DOMMatrix(getComputedStyle(page).transform).m42)).toBeGreaterThan(0);
  await isHome(mavie);
});

test("a push tapped while the page leaves opens its own", async ({ mavie }) => {
  await openNotes(mavie);
  await mavie.button("Fechar").evaluate((close) => close.click());
  await expect(mavie.main).toHaveCount(0);
  await tapPush(mavie, "fuel");
  await mavie.pageRests();
  // Longer than the page would have taken to leave.
  await mavie.page.waitForTimeout(500);
  await mavie.says("Suas notas");
  await expect(mavie.page).toHaveURL(`${mavie.url}/fuel`);
});

test("with reduced motion the page follows the finger, but never moves by itself", async ({ mavie }) => {
  await openNotes(mavie);
  await mavie.page.emulateMedia({ reducedMotion: "reduce" });
  let finger = await putFinger(mavie.page, ...HEADER);
  await finger.move(0, 200, 1000);
  expect(await offset(mavie)).toBeGreaterThan(170);
  await finger.lift();
  expect(await offset(mavie)).toBe(0);
  finger = await putFinger(mavie.page, ...HEADER);
  await finger.move(0, 400, 200);
  await finger.lift();
  await isHome(mavie);
  await mavie.tap("Suas notas");
  const left = await mavie.button("Fechar").evaluate(async (close) => {
    const page = close.closest("#pages");
    close.click();
    const at = [];
    while (page.isConnected) {
      at.push(new DOMMatrix(getComputedStyle(page).transform).m42 / page.offsetHeight);
      await new Promise(requestAnimationFrame);
    }
    return at;
  });
  expect(left.filter((at) => at < 1)).toEqual([]);
  // At once, and not only out of sight.
  expect(left.length).toBeLessThan(10);
  await isHome(mavie);
});

test("a held note opens its menu and keeps the page still, and a pulled one opens none", async ({ mavie }) => {
  await openNotes(mavie);
  const menu = mavie.page.getByRole("menu");
  const page = mavie.frame;
  const isStill = async () => expect(await page.evaluate((page) => getComputedStyle(page).transform)).toBe("none");
  let finger = await putFinger(mavie.page, ...CONTENT);
  await mavie.page.clock.fastForward(600);
  await expect(menu).toBeVisible();
  await finger.move(0, 400, 200);
  await isStill();
  await finger.lift();
  await isStill();
  await expect(menu).toBeVisible();
  await mavie.page.keyboard.press("Escape");
  await expect(menu).toHaveCount(0);

  // The menu is done with the finger that opened it.
  await mavie.page.clock.fastForward(600);

  // Even one that has hardly moved, once the page follows it. Chromium keeps the first pixels to
  // itself, unlike an iPhone, so these touches are made up.
  await mavie.page.evaluate(([x, y]) => {
    const target = document.elementFromPoint(x, y);
    const tell = (moment, down) => {
      const at = { clientX: x, clientY: y + down };
      const touches = moment === "end" ? [] : [new Touch({ identifier: 1, target, ...at })];
      const kind = { start: "down", move: "move", end: "up" }[moment];
      const how = { bubbles: true, cancelable: true };
      target.dispatchEvent(new PointerEvent(`pointer${kind}`, { ...how, ...at, isPrimary: true, pointerType: "touch" }));
      target.dispatchEvent(new TouchEvent(`touch${moment}`, { ...how, touches }));
    };
    tell("start", 0);
    tell("move", 8);
    window.letGo = () => tell("end", 8);
  }, CONTENT);
  await mavie.page.clock.fastForward(600);
  await expect(menu).toHaveCount(0);
  await mavie.page.evaluate(() => window.letGo());

  finger = await putFinger(mavie.page, ...CONTENT);
  await finger.move(0, 100, 200);
  await mavie.page.clock.fastForward(600);
  await expect(menu).toHaveCount(0);
  expect(await offset(mavie)).toBeGreaterThan(70);
  await finger.move(0, 300, 200);
  await finger.lift();
  await isHome(mavie);
});
