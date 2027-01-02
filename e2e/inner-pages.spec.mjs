// A page that was opened from another one slides in over it, and leads back to where it was left.
import { makeUpTouch, putFinger } from "./finger.mjs";
import { FRIDAY, LINE, expect, isUpdated, notes, test } from "./mavie.mjs";

const EDGE = [12, 500];
/** Of the page below, as a part of the width. */
const ALONG = 0.3;

const field = (mavie) => mavie.page.locator("#fuel");
const list = (mavie) => mavie.frame.locator("main").first().locator("> div").last();
const scrollTop = (mavie) => list(mavie).evaluate((it) => it.scrollTop);
/** How far each page is from its place, the lowest first, as a part of the width. */
const offsets = (mavie) =>
  mavie.frame.evaluate((frame) =>
    [...frame.children].map((page) =>
      // WebKit's are off by less than a millionth.
      Number((new DOMMatrix(getComputedStyle(page).transform).m41 / frame.offsetWidth).toFixed(6)),
    ),
  );
/** Taps something, and gives where the pages are in each frame until they rest. */
const offsetsAfter = (mavie, button) =>
  button.evaluate(async (button) => {
    const frame = document.querySelector("#pages");
    const offsets = [];
    button.click();
    do {
      await new Promise(requestAnimationFrame);
      const of = (page) => Number((new DOMMatrix(getComputedStyle(page).transform).m41 / frame.offsetWidth).toFixed(6));
      offsets.push([...frame.children].map(of));
    } while (frame.getAnimations({ subtree: true }).length || (frame.children.length > 1 && offsets.length < 10));
    return offsets;
  });

/** The list, scrolled somewhere, and over it the editor with a new note. */
const openEditor = async (mavie, { text = "", ...state } = {}) => {
  await mavie.openNotes(notes(20), state);
  await list(mavie).evaluate((it) => it.scrollTo(0, 333));
  await mavie.tap("Escrever uma nota");
  await mavie.says("Uma nota para você");
  await field(mavie).fill(text);
  await mavie.pageRests();
};
const isEditor = async (mavie) => {
  await mavie.pageRests();
  await mavie.says("Uma nota para você");
};
const isList = async (mavie) => {
  await mavie.pageRests();
  await mavie.says("Suas notas");
  await expect(mavie.frame.locator("main")).toHaveCount(1);
  await expect(mavie.page).toHaveURL(`${mavie.url}/fuel`);
};

test("swiped from the edge, a page follows the finger back to where the one below was left", async ({ mavie }) => {
  await openEditor(mavie, { text: LINE });
  const steps = await mavie.steps();
  let finger = await putFinger(mavie.page, ...EDGE);
  await finger.move(150, 10, 300);
  const [below, upper] = await offsets(mavie);
  const { width } = mavie.page.viewportSize();
  expect(upper * width).toBeGreaterThan(120);
  expect(upper * width).toBeLessThanOrEqual(150);
  expect(below).toBeCloseTo(-ALONG * (1 - upper), 3);
  await finger.move(-20, 0, 100);
  expect((await offsets(mavie))[1] * width).toBeCloseTo(upper * width - 20, 0);
  // Not past its place, and not down.
  await finger.move(-130, 100, 100);
  expect(await offsets(mavie)).toEqual([-ALONG, 0]);
  expect(await mavie.frame.evaluate((it) => getComputedStyle(it).transform)).toBe("none");
  await finger.move(100, 0, 1000);
  await finger.rest(200);
  await finger.lift();
  await isEditor(mavie);
  // And with it the keyboard.
  await expect(field(mavie)).toBeFocused();

  finger = await putFinger(mavie.page, ...EDGE);
  await finger.move(280, 0, 1000);
  await finger.rest(200);
  await finger.lift();
  await isList(mavie);
  expect(await scrollTop(mavie)).toBe(333);
  expect(await mavie.steps()).toBe(steps);
  expect(await mavie.page.evaluate(() => document.activeElement.tagName)).toBe("BODY");
  await mavie.tap("Escrever uma nota");
  await expect(field(mavie)).toHaveValue(LINE);
  await expect(field(mavie)).toBeFocused();
});

test("a flick is enough, but not for a finger that wants back, or that is interrupted", async ({ mavie }) => {
  await openEditor(mavie);
  const goes = async (...moves) => {
    const finger = await putFinger(mavie.page, ...EDGE);
    for (const [across, ms] of moves) await finger.move(across, 0, ms);
    return finger;
  };
  await (await goes([300, 300], [-40, 100])).lift();
  await isEditor(mavie);
  // Too short for a flick.
  await (await goes([22, 20])).lift();
  await isEditor(mavie);
  await (await goes([300, 300])).interrupt();
  await isEditor(mavie);
  const finger = await goes([300, 300]);
  await finger.addSecond(50, 300);
  await isEditor(mavie);
  await finger.rest(200);
  await finger.lift();
  await (await goes([90, 90])).lift();
  await isList(mavie);
});

test("what isn't a swipe from the edge goes back nowhere", async ({ mavie }) => {
  await openEditor(mavie);
  const does = async (place, ...moves) => {
    const finger = await putFinger(mavie.page, ...place);
    for (const [across, down] of moves) await finger.move(across, down, 300);
    expect(await offsets(mavie)).toEqual([-ALONG, 0]);
    await finger.rest(200);
    await finger.lift();
    await isEditor(mavie);
  };
  await does([60, 500], [300, 0]);
  await does([20, 600], [10, -100], [300, 0]);
  await does([300, 500], [-250, 0]);
  await mavie.tap("Cancelar");
  await isList(mavie);
  // Only an inner page goes back.
  const finger = await putFinger(mavie.page, ...EDGE);
  await finger.move(300, 0, 200);
  expect(await offsets(mavie)).toEqual([0]);
  await finger.rest(200);
  await finger.lift();
  await isList(mavie);
});

test("an inner page slides in, and what is typed meanwhile moves nothing", async ({ mavie }) => {
  await openEditor(mavie);
  const place = () => field(mavie).evaluate((it) => JSON.stringify(it.getBoundingClientRect()));
  const atRest = await place();
  await mavie.tap("Cancelar");
  await isList(mavie);
  await mavie.page.evaluate(() => {
    window.scrolls = [];
    window.addEventListener("scroll", ({ target }) => window.scrolls.push(target.id || target.nodeName), true);
  });
  const slide = await mavie.button("Escrever uma nota").evaluate(async (button) => {
    button.click();
    const frame = document.querySelector("#pages");
    const slide = [];
    for (const letter of "Subir a serra sem parar") {
      await new Promise(requestAnimationFrame);
      const { id, value } = document.activeElement;
      const of = (page) => Number((new DOMMatrix(getComputedStyle(page).transform).m41 / frame.offsetWidth).toFixed(6));
      slide.push({ id, value, offsets: [...frame.children].map(of) });
      // Scrolls to the cursor, as typing and dictating do.
      document.execCommand("insertText", false, letter);
    }
    return slide;
  });
  // The field had the focus from the first moment, and so has the keyboard.
  expect(slide.every(({ id }) => id === "fuel")).toBe(true);
  expect(slide.at(-1).value).toBe("Subir a serra sem para");
  const [below, upper] = [0, 1].map((page) => slide.map(({ offsets }) => offsets[page]));
  expect(upper[1]).toBeGreaterThan(0.3);
  expect(upper).toEqual(upper.toSorted((a, b) => b - a));
  expect(below[1]).toBeGreaterThan(-0.2);
  await isEditor(mavie);
  expect(await offsets(mavie)).toEqual([-ALONG, 0]);
  await expect(field(mavie)).toBeFocused();
  expect(await place()).toBe(atRest);
  expect(await mavie.page.evaluate(() => window.scrolls)).toEqual([]);
  expect(await mavie.page.locator("#keyboard").count()).toBe(0);
});

test("only the upper page is within reach", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`);
  await mavie.open();
  await mavie.tap("Ajustes");
  await mavie.main.getByLabel("Tamanho da garrafa").fill("750");
  // On an iPhone that takes no focus from the field.
  await mavie.main.getByRole("button", { name: /^Para se mexer/ }).evaluate((row) => row.click());
  await mavie.pageRests();
  await mavie.says("Horários");
  await expect.poll(async () => (await mavie.settings()).bottle_ml).toBe(750);
  await expect(mavie.page.locator("#page-title")).toHaveText("Horários");
  await expect(mavie.main.locator("header button").first()).toHaveAccessibleName("Voltar");
  for (let i = 0; i < 20; i += 1) {
    await mavie.page.keyboard.press("Tab");
    const isReached = () => document.querySelector("#pages > main:first-child").contains(document.activeElement);
    expect(await mavie.page.evaluate(isReached)).toBe(false);
  }
  await mavie.tap("Voltar");
  await mavie.pageRests();
  await expect(mavie.page.locator("#page-title")).toHaveText("Ajustes");
  await expect(mavie.main.locator("header button")).toHaveAccessibleName("Fechar");
});

test("saving and cancelling lead back the same way", async ({ mavie }) => {
  await openEditor(mavie);
  const goesBack = async (button) => {
    const slide = await offsetsAfter(mavie, mavie.button(button));
    const upper = slide.map((pages) => pages[1]).filter((at) => at > 0 && at < 1);
    expect(upper.length, button).toBeGreaterThan(3);
    expect(upper).toEqual(upper.toSorted((a, b) => a - b));
    await isList(mavie);
    expect(await scrollTop(mavie)).toBe(333);
  };
  await goesBack("Cancelar");
  await mavie.tap("Escrever uma nota");
  await field(mavie).fill("Mais uma.");
  await isEditor(mavie);
  // The answer takes a moment.
  const goes = mavie.frame.evaluate(async (frame) => {
    const seen = new Set();
    while (frame.children.length > 1) {
      const upper = frame.children[1];
      seen.add(new DOMMatrix(getComputedStyle(upper).transform).m41);
      seen.add(upper.querySelector("h1").textContent);
      await new Promise(requestAnimationFrame);
    }
    return [...seen];
  });
  await mavie.tap("Salvar");
  const seen = await goes;
  expect(seen.filter((it) => it > 0).length).toBeGreaterThan(3);
  // It keeps its title to the end.
  expect(seen.filter((it) => typeof it === "string")).toEqual(["Uma nota para você"]);
  await isList(mavie);
  // The new note is at the top, so the list goes there.
  await expect(mavie.main.getByText("Mais uma.")).toBeInViewport();
  expect(await scrollTop(mavie)).toBe(0);
});

test("an edited note leaves the list where it was, and a new one is shown, also if the answer got lost", async ({ mavie }) => {
  await mavie.openNotes(notes(20));
  const saves = async (text) => {
    await field(mavie).fill(text);
    await mavie.pageRests();
    await mavie.tap("Salvar");
    await isList(mavie);
    await expect(mavie.main.getByText(text)).toBeInViewport();
  };
  const edits = async (text) => {
    await list(mavie).evaluate((it) => it.scrollTo(0, 333));
    // One that is in view.
    await mavie.main.getByRole("button", { name: "Opções da nota" }).nth(5).tap();
    expect(await scrollTop(mavie)).toBe(333);
    await mavie.page.getByRole("menuitem", { name: "Editar" }).tap();
    await saves(text);
    expect(await scrollTop(mavie)).toBe(333);
  };
  const adds = async (text) => {
    await list(mavie).evaluate((it) => it.scrollTo(0, 333));
    await mavie.tap("Escrever uma nota");
    await saves(text);
    expect(await scrollTop(mavie)).toBe(0);
  };
  await edits("Com vento.");
  await adds("De manhã.");
  await mavie.page.route("**/api/actions", async (route) => {
    await route.fetch();
    await route.abort();
  });
  await edits("Com chuva.");
  await adds("De noite.");
});

test("a button goes straight home from an inner page, for VoiceOver and the keyboard", async ({ mavie }) => {
  await openEditor(mavie, { text: LINE });
  const [save, close] = [mavie.button("Salvar"), mavie.button("Fechar")];
  // Not seen, and nothing else looks different for it.
  const seen = await mavie.main.locator("header").boundingBox();
  expect((await close.boundingBox()).width).toBeLessThan(2);
  await save.focus();
  await mavie.page.keyboard.press("Tab");
  await expect(close).toBeFocused();
  const { x, width, height } = await close.boundingBox();
  expect(Math.min(width, height)).toBeGreaterThanOrEqual(44);
  expect(x + width).toBeLessThanOrEqual(mavie.page.viewportSize().width);
  expect(await mavie.main.locator("header").boundingBox()).toEqual(seen);
  await mavie.page.keyboard.press("Enter");
  await mavie.isHome();
  await mavie.tap("Suas notas");
  await mavie.tap("Escrever uma nota");
  await expect(field(mavie)).toHaveValue(LINE);
});

// What scrolls goes below the bar, so only the bar's own room keeps the words in sight.
test("nothing hides below a page's bar, which takes the title over once that has scrolled away", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`);
  await mavie.open();
  await mavie.tap("Ajustes");
  await mavie.pageRests();
  const bar = mavie.main.locator("header");
  const small = bar.getByText("Ajustes");
  const top = (part) => part.evaluate((it) => it.getBoundingClientRect().top);
  const barEnds = () => bar.evaluate((it) => it.getBoundingClientRect().bottom);
  await expect(small).toHaveCSS("opacity", "0");
  expect(await top(mavie.main.locator("h1"))).toBeGreaterThanOrEqual(await barEnds());
  await list(mavie).evaluate((it) => it.scrollTo(0, 200));
  await expect(small).toHaveCSS("opacity", "1");
  expect(await top(list(mavie))).toBeLessThanOrEqual(await top(bar));
  await list(mavie).evaluate((it) => it.scrollTo(0, 0));
  await expect(small).toHaveCSS("opacity", "0");

  // A row leads to its own section, which must not end up below the bar either.
  await mavie.main.getByRole("button", { name: /^Silêncio/ }).tap();
  await mavie.says("Horários");
  await mavie.pageRests();
  await expect.poll(() => mavie.frame.locator("main").last().locator("> div").last().evaluate((it) => it.scrollTop)).toBeGreaterThan(0);
  expect(await top(mavie.main.getByRole("heading", { name: "Silêncio" }))).toBeGreaterThanOrEqual(await barEnds());
});

// Chromium keeps the first pixels of a real touch to itself, unlike an iPhone.
test("at the edge nothing scrolls from the first pixel on, but the page waits for ten", async ({ mavie }) => {
  await openEditor(mavie);
  const { width } = mavie.page.viewportSize();
  const finger = await makeUpTouch(mavie.page, ...EDGE);
  expect(await finger.moveTo(1, 0)).toBe(true);
  await finger.moveTo(9, 0, { ms: 100, cancelable: false });
  expect(await offsets(mavie)).toEqual([-ALONG, 0]);
  await finger.moveTo(12, 0, { ms: 200, cancelable: false });
  await finger.moveTo(112, 0, { ms: 1_000, cancelable: false });
  expect((await offsets(mavie))[1] * width).toBeCloseTo(100, 0);
  await finger.lift({ ms: 2_000 });
  await isEditor(mavie);
  await mavie.tap("Cancelar");
  await isList(mavie);
  const other = await makeUpTouch(mavie.page, ...EDGE);
  expect(await other.moveTo(1, 0)).toBe(false);
});

test("the list stays where it was while a save fails and is found out about", async ({ mavie }) => {
  await openEditor(mavie, { text: "Mais uma." });
  await mavie.page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Salvar");
  await expect(mavie.main.getByText("Não consegui salvar.")).toBeVisible();
  await mavie.tap("Cancelar");
  await mavie.page.getByRole("dialog").getByRole("button", { name: "Manter rascunho", exact: true }).tap();
  await isList(mavie);
  expect(await scrollTop(mavie)).toBe(333);
});

test("nothing that happens during a swipe or a slide leaves a page half open", async ({ mavie }) => {
  test.slow();
  await openEditor(mavie);
  const swipe = async () => {
    const finger = await putFinger(mavie.page, ...EDGE);
    await finger.move(150, 0, 300);
    expect((await offsets(mavie))[1]).toBeGreaterThan(0.2);
    return finger;
  };
  // A push for the page below, for this one, and for another.
  let finger = await swipe();
  await mavie.tapPush("fuel");
  await isList(mavie);
  await finger.move(100, 0, 100);
  await finger.rest(200);
  await finger.lift();
  await isList(mavie);

  await mavie.tap("Escrever uma nota");
  await isEditor(mavie);
  finger = await swipe();
  await mavie.tapPush("write_fuel");
  await isEditor(mavie);
  await finger.rest(200);
  await finger.lift();
  await isEditor(mavie);

  finger = await swipe();
  await mavie.tapPush("settings");
  await mavie.says("Ajustes");
  await mavie.pageRests();
  await finger.rest(200);
  await finger.lift();
  await mavie.pageRests();
  // It leads home, and not to what happened to be open.
  await mavie.tap("Fechar");
  await mavie.isHome();

  // While a page comes and while it goes.
  await mavie.tap("Ajustes");
  const open = mavie.main.getByRole("button", { name: /^Para se mexer/ });
  await open.evaluate((it) => it.click());
  await mavie.tapPush("settings");
  await mavie.pageRests();
  await mavie.says("Ajustes");
  await open.evaluate((it) => it.click());
  await mavie.says("Horários");
  await mavie.button("Voltar").evaluate((it) => it.click());
  await mavie.says("Ajustes");
  // Again before it is gone.
  await open.evaluate((it) => it.click());
  await mavie.pageRests();
  await mavie.says("Horários");
  await expect(mavie.frame.locator("main")).toHaveCount(2);
  await mavie.button("Voltar").evaluate((it) => it.click());
  await mavie.tapPush("home");
  await mavie.isHome();
});

test("a day that turns under the finger takes neither the swipe nor the pull along", async ({ mavie }) => {
  await mavie.setUp("2026-12-26 03:58");
  await mavie.open();
  await mavie.tap("Ajustes");
  const open = () => mavie.main.getByRole("button", { name: /^Para se mexer/ }).tap();
  await open();
  await mavie.pageRests();
  // On the content, which goes with the day.
  let finger = await putFinger(mavie.page, 25, 300);
  await finger.move(150, 0, 300);
  await mavie.passUntil("2026-12-26 04:00:10");
  await expect(mavie.main.getByLabel("Primeiro aviso")).toBeVisible();
  await finger.move(100, 0, 300);
  expect((await offsets(mavie))[1]).toBeGreaterThan(0.5);
  await finger.rest(200);
  await finger.lift();
  await mavie.pageRests();
  await mavie.says("Ajustes");

  finger = await putFinger(mavie.page, 200, 300);
  await finger.move(0, 100, 1000);
  await mavie.passUntil("2026-12-27 04:00:10");
  await expect(mavie.main.getByLabel("Tamanho da garrafa")).toBeVisible();
  await finger.rest(200);
  await finger.lift();
  await mavie.pageRests();
  await mavie.says("Ajustes");
});

test("a reload in the middle of a slide ends at the page that was asked for", async ({ mavie }) => {
  await openEditor(mavie, { text: LINE });
  await mavie.tap("Cancelar");
  await mavie.page
    .getByRole("dialog")
    .getByRole("button", { name: "Manter rascunho", exact: true })
    .evaluate((it) => {
      window.isOld = true;
      it.click();
      location.reload();
    });
  // Or the look at the page below could break off in the middle of the reload.
  await isUpdated(mavie);
  await isList(mavie);
  await mavie.tap("Escrever uma nota");
  await expect(field(mavie)).toHaveValue(LINE);
});

test("pulled down, an inner page and the one below leave together", async ({ mavie }) => {
  await openEditor(mavie, { text: LINE });
  const finger = await putFinger(mavie.page, 200, 30);
  await finger.move(0, 200, 400);
  expect(await offsets(mavie)).toEqual([-ALONG, 0]);
  const top = () => mavie.main.evaluate((it) => it.getBoundingClientRect().top);
  expect(await top()).toBeGreaterThan(150);
  await finger.move(0, 200, 400);
  await finger.lift();
  await mavie.isHome();
});

test("with reduced motion inner pages come and go at once, but follow a finger", async ({ mavie }) => {
  await openEditor(mavie);
  await mavie.page.emulateMedia({ reducedMotion: "reduce" });
  await mavie.button("Cancelar").evaluate((it) => it.click());
  await expect(mavie.frame.locator("main")).toHaveCount(1, { timeout: 50 });
  const slide = await offsetsAfter(mavie, mavie.button("Escrever uma nota"));
  expect(slide.at(0)).toEqual([-ALONG, 0]);
  const finger = await putFinger(mavie.page, ...EDGE);
  await finger.move(280, 0, 1000);
  expect((await offsets(mavie))[1]).toBeGreaterThan(0.6);
  await finger.lift();
  expect(await mavie.frame.locator("main").count()).toBe(1);
  await isList(mavie);
});
