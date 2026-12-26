// The strip behind the phone's clock. On an iPhone it takes the colour of an element at the very top
// that nobody sees, and only when that is a new one (docs/iphone.md). What iOS then makes of it can't
// be checked here.
import { makeUpTouch } from "./finger.mjs";
import { FRIDAY, LINE, expect, movingAt, notes, test } from "./mavie.mjs";

const SKIES = ["08:00", "14:00", "18:30", "22:00"];
/** As on an iPhone that draws the app behind its clock, which is one that got it before December 2026. */
const BEHIND_CLOCK = { top: 62, bottom: 34 };

const drawBehindClock = async (mavie) => {
  const browser = await mavie.context.newCDPSession(mavie.page);
  await browser.send("Emulation.setSafeAreaInsetsOverride", { insets: BEHIND_CLOCK });
};

/** What WebKit looks for: what lies above everything else in the middle, 4 pixels from the top. */
const strip = (page) =>
  page.evaluate(() => {
    const all = document.createElement("style");
    all.textContent = "* { pointer-events: auto !important }";
    document.head.append(all);
    const it = document.elementFromPoint(innerWidth / 2, 4);
    all.remove();
    const { position, backgroundColor, opacity, visibility } = getComputedStyle(it);
    const { top, width, height } = it.getBoundingClientRect();
    const barsColor = document.querySelector("meta[name=theme-color]").content;
    return { position, backgroundColor, opacity, visibility, top, height, isWide: width >= innerWidth, barsColor };
  });

/** Red, green and blue of a colour as styles have it, or of what is really drawn below the clock. */
const inNumbers = (page, color) =>
  page.evaluate((color) => {
    const canvas = document.createElement("canvas").getContext("2d");
    canvas.fillStyle = color;
    canvas.fillRect(0, 0, 1, 1);
    return [...canvas.getImageData(0, 0, 1, 1).data];
  }, color);
const drawn = async (mavie) => {
  const { width } = mavie.page.viewportSize();
  const clip = { x: 0, y: 0, width, height: 2 };
  const picture = (await mavie.page.screenshot({ clip })).toString("base64");
  // The app's own page may load no such picture.
  mavie.canvas ??= await mavie.context.newPage();
  return mavie.canvas.evaluate(async (picture) => {
    const image = new Image();
    image.src = `data:image/png;base64,${picture}`;
    await image.decode();
    const canvas = new OffscreenCanvas(image.width, 1).getContext("2d");
    canvas.drawImage(image, 0, 0);
    // What most of the edge has, such as between two stars.
    const { data } = canvas.getImageData(0, 0, image.width, 1);
    const seen = new Map();
    for (let i = 0; i < data.length; i += 4) {
      const color = data.slice(i, i + 4).join();
      seen.set(color, (seen.get(color) ?? 0) + 1);
    }
    const [[most]] = [...seen].sort(([, a], [, b]) => b - a);
    return most.split(",").map(Number);
  }, picture);
};

/** The strip has the colour of what is drawn right below it, and iOS can take it from there. */
const stripFits = async (mavie, where) => {
  const { page } = mavie;
  const { backgroundColor, barsColor, height, ...rest } = await strip(page);
  expect(rest, where).toEqual({ position: "fixed", opacity: "1", visibility: "visible", top: 0, isWide: true });
  // WebKit takes what is thinner for a line.
  expect(height, where).toBeGreaterThan(10);
  const [below, color, bars] = [
    await drawn(mavie),
    await inNumbers(page, backgroundColor),
    await inNumbers(page, barsColor),
  ];
  // The sky begins to change right away.
  const difference = Math.max(...color.map((part, i) => Math.abs(part - below[i])));
  expect(difference, `${where}: ${color} above ${below}`).toBeLessThanOrEqual(2);
  expect(bars, where).toEqual(color);
};

for (const sky of SKIES) {
  test(`the strip behind the clock goes on with the picture and with a page, at ${sky}`, async ({ mavie }) => {
    const time = `${FRIDAY} ${sky}`;
    const set_off = { day: FRIDAY, at: new Date(`${FRIDAY}T${sky}:00-03:00`) };
    await mavie.setUp(time, { fuel: notes(3) });
    const page = await mavie.open();
    await expect(mavie.button("Suas notas")).toBeVisible();
    await stripFits(mavie, "hill");

    await mavie.tap("Suas notas");
    await mavie.pageRests();
    await stripFits(mavie, "page");
    await mavie.tap("Fechar");
    await mavie.isHome();

    for (const [place, seen] of [["gym", ".fill-treadmill"], ["home", ".fill-mat"], ["outside", ".fill-trail"]]) {
      await mavie.setUp(time, { answers: { [FRIDAY]: { slot: "lunch" } }, set_off, ...movingAt(place) });
      await page.reload();
      await mavie.says("Me avisa quando chegar.");
      await expect(page.locator(`main ${seen}`).first()).toBeVisible();
      await stripFits(mavie, place);
    }
  });
}

test("another colour comes with a new strip, or iOS keeps the old one", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 17:00`, { fuel: notes(1) });
  const page = await mavie.open();
  await expect(mavie.button("Suas notas")).toBeVisible();
  const mark = () => page.evaluate(() => (document.querySelector("[data-behind-clock]").old = true));
  const isNew = () => page.evaluate(() => !document.querySelector("[data-behind-clock]").old);
  await mark();
  await mavie.tap("Suas notas");
  await expect.poll(isNew).toBe(true);
  await mark();
  await mavie.tap("Fechar");
  await mavie.isHome();
  expect(await isNew()).toBe(true);
  await mark();
  await mavie.passUntil(`${FRIDAY} 18:30`);
  await expect.poll(isNew).toBe(true);
  await stripFits(mavie, "sunset");
});

test("while a page is pulled down, the strip is that of the picture above it", async ({ mavie }) => {
  await mavie.openNotes(notes(3));
  const finger = await makeUpTouch(mavie.page, 120, 30);
  await finger.moveTo(0, 40);
  await finger.moveTo(0, 200);
  await stripFits(mavie, "pulled");
  await finger.moveTo(0, 60);
  await finger.lift();
  await mavie.pageRests();
  await expect(async () => stripFits(mavie, "back in its place")).toPass();
});

test("the strip gets dark with the page below the menu of a note", async ({ mavie }) => {
  await mavie.openNotes(notes(1));
  await mavie.tap("Opções da nota");
  await expect(mavie.page.getByRole("menu")).toBeVisible();
  await expect(async () => stripFits(mavie, "menu")).toPass();
  await mavie.page.keyboard.press("Escape");
  await expect(async () => stripFits(mavie, "without")).toPass();
});

test("what is at the top keeps its distance, drawn behind the clock or not", async ({ mavie, browserName }) => {
  test.skip(browserName === "webkit", "it can't pretend to have a safe area");
  await mavie.setUp(`${FRIDAY} 15:00`, { fuel: notes(3) });
  const page = await mavie.open();
  await expect(mavie.button("Suas notas")).toBeVisible();
  const top = async (part) => (await part.boundingBox()).y;
  const icons = mavie.button("Suas notas");
  const measure = async () => {
    const iconsAt = await top(icons);
    const shade = await page.locator("[data-clock-shade]").evaluate((it) => it.offsetHeight);
    await mavie.tap("Suas notas");
    await mavie.pageRests();
    const pageAt = await top(mavie.frame);
    await expect(mavie.main.getByText(`${LINE} 1`)).toBeVisible();
    await mavie.tap("Fechar");
    await mavie.isHome();
    return { iconsAt, pageAt, shade };
  };
  // The page takes all the room there is, right below the strip of its own colour.
  expect(await measure()).toEqual({ iconsAt: 10, pageAt: 0, shade: 0 });
  // As before: some sky stays above the page, and a shade behind the white clock.
  await drawBehindClock(mavie);
  expect(await measure()).toEqual({ iconsAt: 72, pageAt: 78, shade: 93 });
});

test("the app asks iOS for no place behind the clock", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`, {});
  const page = await mavie.open();
  await expect(page.locator('meta[name="apple-mobile-web-app-capable"]')).toHaveAttribute("content", "yes");
  await expect(page.locator('meta[name="apple-mobile-web-app-status-bar-style"]')).toHaveCount(0);
});
