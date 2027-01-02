// A page follows the finger down, and closes or springs back. It never costs the owner a word.
import { makeUpTouch, putFinger } from "./finger.mjs";
import { FRIDAY, LINE, expect, notes, test } from "./mavie.mjs";

const HEADER = [120, 30];
const CONTENT = [200, 300];
/** In the content, but on no note, which could count a finger there as held. */
const BESIDE = [385, 300];

/** How far down the page is, at this moment. */
const offset = (mavie) =>
  mavie.frame.evaluate((frame) => new DOMMatrix(getComputedStyle(frame).transform).m42);
const scrolled = (mavie) => mavie.main.locator("> div").last().evaluate((body) => body.scrollTop);
const bottleMl = async (mavie) => (await mavie.settings()).bottle_ml;

test("pulled from its header or content, the page follows the finger and closes when far down", async ({ mavie }) => {
  await mavie.openNotes(notes(20));
  const steps = await mavie.steps();
  for (const place of [HEADER, BESIDE]) {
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
    await mavie.isHome();
    expect(await mavie.steps()).toBe(steps);
    await mavie.tap("Suas notas");
    await mavie.pageRests();
  }
});

test("let go early it springs back, and a flick closes it", async ({ mavie }) => {
  await mavie.openNotes(notes(20));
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
  await mavie.isHome();
});

const staysFor = async (mavie, place, ...moves) => {
  const finger = await putFinger(mavie.page, ...place);
  for (const [across, down] of moves) await finger.move(across, down, 300);
  expect(await offset(mavie)).toBe(0);
  await finger.rest(200);
  await finger.lift();
  await mavie.says("Suas notas");
};

test("a finger that scrolls never closes the page", async ({ mavie, browserName }) => {
  test.skip(browserName === "webkit", "a made-up finger scrolls nothing");
  await mavie.openNotes(notes(20));
  const isScrolledAt = (at) => expect.poll(() => scrolled(mavie)).toBe(at);
  // Reading on, and then back to the top and beyond, which begins as a scroll.
  await staysFor(mavie, [200, 600], [0, -400]);
  await expect.poll(() => scrolled(mavie)).toBeGreaterThan(300);
  // At rest again, or the browser takes the next finger for it anyway.
  await mavie.page.waitForTimeout(500); // real time
  await staysFor(mavie, [200, 200], [0, 600]);
  await isScrolledAt(0);
  // The same without lifting the finger.
  await staysFor(mavie, [200, 400], [0, -100], [0, 500]);
  await isScrolledAt(0);
});

test("what isn't a pull never closes the page", async ({ mavie }) => {
  await mavie.openNotes(notes(20));
  await staysFor(mavie, BESIDE, [200, 30], [0, 400]);
  await staysFor(mavie, HEADER, [150, 30], [0, 400]);

  for (const place of [HEADER, BESIDE]) {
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
  const finger = await putFinger(mavie.page, ...BESIDE);
  await finger.move(0, 400, 200);
  await finger.lift();
  await mavie.isHome();
});

test("a pull taps nothing, and a finger that is not quite still still taps", async ({ mavie }) => {
  await mavie.openNotes(notes(1));
  const [x, y] = await middleOf(mavie.button("Opções da nota"));
  let finger = await putFinger(mavie.page, x, y);
  await finger.move(0, 60, 100);
  await finger.rest(200);
  await finger.lift();
  await mavie.pageRests();
  await expect(mavie.page.getByRole("menu")).toHaveCount(0);
  finger = await putFinger(mavie.page, x, y);
  await finger.move(1, 4, 60);
  await finger.lift();
  await expect(mavie.page.getByRole("menu")).toBeVisible();
});

const middleOf = async (part) => {
  const { x, y, width, height } = await part.boundingBox();
  return [x + width / 2, y + height / 2];
};

test("where a pull can begin nothing scrolls from the first pixel on, but the page waits for ten", async ({ mavie }) => {
  await mavie.openNotes(notes(20));
  let finger = await makeUpTouch(mavie.page, ...BESIDE);
  expect(await finger.moveTo(0, 1)).toBe(true);
  // From here on an iPhone may ask no more.
  await finger.moveTo(1, 9, { ms: 100, cancelable: false });
  expect(await offset(mavie)).toBe(0);
  await finger.moveTo(1, 12, { ms: 200, cancelable: false });
  // It doesn't jump.
  expect(await offset(mavie)).toBe(0);
  await finger.moveTo(1, 112, { ms: 1_000, cancelable: false });
  expect(await offset(mavie)).toBe(100);
  await finger.lift({ ms: 2_000 });
  await mavie.pageRests();

  const isTaken = async (place, across, down) => {
    const finger = await makeUpTouch(mavie.page, ...place);
    const isTaken = await finger.moveTo(across, down);
    await finger.lift({ ms: 1_000 });
    return isTaken;
  };
  expect(await isTaken(BESIDE, 0, -1)).toBe(false);
  expect(await isTaken(BESIDE, 2, 1)).toBe(false);
  // Nothing scrolls in the header, so nothing has to be held back.
  expect(await isTaken(HEADER, 0, 9)).toBe(false);
  expect(await isTaken(HEADER, 0, 11)).toBe(true);
  await mavie.pageRests();
  await mavie.main.locator("> div").last().evaluate((body) => body.scrollTo(0, 5));
  expect(await isTaken(BESIDE, 0, 1)).toBe(false);
  // The browser scrolls already.
  await mavie.main.locator("> div").last().evaluate((body) => body.scrollTo(0, 0));
  finger = await makeUpTouch(mavie.page, ...BESIDE);
  await finger.moveTo(0, 2, { cancelable: false });
  await finger.moveTo(0, 200, { ms: 500 });
  expect(await offset(mavie)).toBe(0);
});

test("a finger that drifts less than a pull still taps, once", async ({ mavie }) => {
  await mavie.openNotes(notes(1));
  const options = mavie.button("Opções da nota");
  await mavie.page.evaluate(() => {
    window.clicks = [];
    addEventListener("click", ({ target }) => window.clicks.push(target.closest("button")?.getAttribute("aria-label")), true);
  });
  const drift = async (part, moves, ms = 200) => {
    const finger = await makeUpTouch(mavie.page, ...(await middleOf(part)));
    for (const move of moves) await finger.moveTo(...move);
    // Then the browser has its own click, unless the app took the touch.
    await finger.lift({ ms });
  };
  await drift(options, [[0, 2], [1, 8]]);
  await expect(mavie.page.getByRole("menu")).toBeVisible();
  await mavie.page.keyboard.press("Escape");
  await expect(mavie.page.getByRole("menu")).toHaveCount(0);
  // Not one that rested too long for a tap, was a pull, or taps nothing.
  await drift(options, [[0, 2]], 1_000);
  await drift(options, [[0, 2], [0, 40], [0, 0]]);
  await drift(mavie.main.locator("ul li > p"), [[0, 2]]);
  // The browser's.
  await drift(options, [[2, 0]]);
  await drift(options, []);
  expect(await mavie.page.evaluate(() => window.clicks)).toEqual(["Opções da nota"]);
  // It is a tap in all else: iPhones bring up the keyboard for it.
  await mavie.pageRests();
  await drift(mavie.button("Escrever uma nota"), [[0, 3]]);
  await expect(mavie.page.locator("#fuel")).toBeFocused();
});

test("a field that drifts under the finger is left to the browser's tap, and can be pulled from", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`);
  await mavie.open();
  await mavie.openTimes();
  await mavie.pageRests();
  const place = await middleOf(mavie.main.getByText("Primeiro aviso", { exact: true }));
  const finger = await makeUpTouch(mavie.page, ...place);
  expect(await finger.moveTo(0, 5)).toBe(false);
  expect(await finger.moveTo(0, 7)).toBe(true);
  expect(await offset(mavie)).toBe(0);
  await finger.moveTo(0, 12);
  await finger.moveTo(0, 62, { ms: 1_000 });
  expect(await offset(mavie)).toBe(50);
  await finger.lift({ ms: 2_000 });
  await mavie.pageRests();
});

test("an unfinished note is kept when the page is pulled away, but not by a finger in its text", async ({ mavie }) => {
  await mavie.openNotes(notes(1));
  await mavie.tap("Escrever uma nota");
  const field = mavie.page.locator("#fuel");
  await field.fill(LINE);
  await mavie.pageRests();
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
  await mavie.isHome();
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
  await mavie.isHome();
  await expect.poll(() => bottleMl(mavie)).toBe(750);
});

// A finger on a button takes no focus from a field on an iPhone, and here neither does this click.
test("a value still in its field is saved when the X or the arrow closes the page", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  await mavie.tap("Ajustes");
  await mavie.main.getByRole("button", { name: /^Para se mexer/ }).tap();
  await mavie.main.getByLabel("Terceiro").fill("20:30");
  const close = (label) => mavie.button(label).evaluate((it) => it.click());
  await close("Voltar");
  await mavie.says("Ajustes");
  await expect.poll(async () => (await mavie.settings()).water_times.evening).toBe("20:30:00");
  await mavie.main.getByLabel("Tamanho da garrafa").fill("750");
  await close("Fechar");
  await expect.poll(() => bottleMl(mavie)).toBe(750);
});

test("a value still in its field is saved whatever takes the page away", async ({ mavie }) => {
  test.slow();
  // Chromium tells a field that it was left when it goes away, and an iPhone doesn't. So here a
  // field only hears of it if the app leaves it.
  await mavie.context.addInitScript(() => {
    const { blur } = HTMLElement.prototype;
    let isApp = false;
    HTMLElement.prototype.blur = function () {
      isApp = true;
      blur.call(this);
      isApp = false;
    };
    window.addEventListener("blur", (event) => isApp || event.stopImmediatePropagation(), true);
  });
  await mavie.setUp(`${FRIDAY} 15:00`);
  await mavie.open();
  const saves = async (ml, takeAway) => {
    const field = mavie.main.getByLabel("Tamanho da garrafa");
    await field.fill(String(ml));
    await expect(field).toBeFocused();
    await takeAway();
    await expect.poll(() => bottleMl(mavie)).toBe(ml);
  };
  await mavie.tap("Ajustes");
  await saves(750, () => mavie.tapPush("fuel"));
  await mavie.says("Suas notas");
  await mavie.tapPush("settings");
  await saves(760, () => mavie.tapPush("home"));
  await mavie.isHome();
  await mavie.tap("Ajustes");
  // The new day comes with a screen of its own, and the page stays.
  await saves(770, () => mavie.passUntil("2026-12-26 04:00:10"));
  await expect(mavie.main.getByLabel("Tamanho da garrafa")).toHaveValue("770");
  // In an inner page, for one that isn't below it.
  await mavie.main.getByRole("button", { name: /^Para se mexer/ }).tap();
  await mavie.says("Horários");
  await mavie.main.getByLabel("Terceiro").fill("20:30");
  // Safari cuts off what is asked while it loads the address of a push.
  let isCutOff = false;
  await mavie.page.route("**/api/actions", (route) => {
    if (isCutOff) return route.continue();
    isCutOff = true;
    return route.abort();
  });
  await mavie.tapPush("fuel");
  await expect.poll(async () => (await mavie.settings()).water_times.evening).toBe("20:30:00");
});

test("the X slides the page away, and nothing can be tapped twice", async ({ mavie }) => {
  await mavie.openNotes(notes(20));
  await mavie.button("Fechar").evaluate((close) => {
    const page = close.closest("#pages");
    // Kept from inside, because the slide can be over before a look from here arrives.
    window.slidTo = 0;
    const look = () => {
      window.slidTo = Math.max(window.slidTo, new DOMMatrix(getComputedStyle(page).transform).m42);
      if (page.isConnected) requestAnimationFrame(look);
    };
    close.click();
    look();
  });
  await expect(mavie.main).toHaveCount(0);
  await expect.poll(() => mavie.page.evaluate(() => window.slidTo)).toBeGreaterThan(0);
  await mavie.isHome();
});

test("a push tapped while the page leaves opens its own", async ({ mavie }) => {
  await mavie.openNotes(notes(20));
  await mavie.button("Fechar").evaluate((close) => close.click());
  await expect(mavie.main).toHaveCount(0);
  await mavie.tapPush("fuel");
  await mavie.pageRests();
  // Longer than the page would have taken to leave.
  await mavie.page.waitForTimeout(500); // real time
  await mavie.says("Suas notas");
  await expect(mavie.page).toHaveURL(`${mavie.url}/fuel`);
});

test("with reduced motion the page follows the finger, but never moves by itself", async ({ mavie }) => {
  await mavie.openNotes(notes(20));
  await mavie.page.emulateMedia({ reducedMotion: "reduce" });
  let finger = await putFinger(mavie.page, ...HEADER);
  await finger.move(0, 200, 1000);
  expect(await offset(mavie)).toBeGreaterThan(170);
  await finger.lift();
  expect(await offset(mavie)).toBe(0);
  finger = await putFinger(mavie.page, ...HEADER);
  await finger.move(0, 400, 200);
  await finger.lift();
  await mavie.isHome();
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
  await mavie.isHome();
});

test("a held note opens its menu and keeps the page still, and a pulled one opens none", async ({ mavie }) => {
  await mavie.openNotes(notes(20));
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

  // Nor does one that drifts stop it from being held.
  let touch = await makeUpTouch(mavie.page, ...CONTENT);
  await touch.moveTo(0, 4);
  await mavie.page.clock.fastForward(600);
  await expect(menu).toBeVisible();
  await touch.lift({ ms: 600 });
  await expect(menu).toBeVisible();
  await mavie.page.keyboard.press("Escape");
  await mavie.page.clock.fastForward(600);

  // But once the page follows it, it holds nothing, even if it has hardly moved.
  touch = await makeUpTouch(mavie.page, ...CONTENT);
  await touch.moveTo(0, 10);
  await mavie.page.clock.fastForward(600);
  await expect(menu).toHaveCount(0);
  await touch.lift({ ms: 600 });

  finger = await putFinger(mavie.page, ...CONTENT);
  await finger.move(0, 100, 200);
  await mavie.page.clock.fastForward(600);
  await expect(menu).toHaveCount(0);
  expect(await offset(mavie)).toBeGreaterThan(70);
  await finger.move(0, 300, 200);
  await finger.lift();
  await mavie.isHome();
});
