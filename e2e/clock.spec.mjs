// The strip behind the phone's clock. On an iPhone it takes the colour of an element at the very top
// that nobody sees, and only when that is a new one (docs/iphone.md). What iOS then makes of it can't
// be checked here.
import { makeUpTouch } from "./finger.mjs";
import { FRIDAY, expect, movingAt, notes, test } from "./mavie.mjs";

const SKIES = ["08:00", "14:00", "18:30", "22:00"];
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

/** Red, green and blue of a colour as styles have it. `drawn` has what is really drawn at each point below the clock. */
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
    const { data } = canvas.getImageData(0, 0, image.width, 1);
    // Without the first one, which is dark in WebKit's pictures of any page that scrolls.
    return Array.from({ length: image.width - 1 }, (_, i) => [...data.slice(4 * i + 4, 4 * i + 8)]);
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
  // The sky begins to change right away. Whatever else reaches the edge would be cut off there.
  for (const point of below) {
    const difference = Math.max(...color.map((part, i) => Math.abs(part - point[i])));
    expect(difference, `${where}: ${color} above ${point}`).toBeLessThanOrEqual(2);
  }
  expect(bars, where).toEqual(color);
};

const settled = (page) =>
  expect
    .poll(() =>
      page.evaluate(() =>
        [...document.querySelectorAll("main [data-place]")].every((it) =>
          it.getAnimations().every((anim) => anim.playState !== "running"),
        ),
      ),
    )
    .toBe(true);

test("the strip behind the clock follows every sky", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 08:00`, { fuel: notes(1) });
  await mavie.open();
  await expect(mavie.button("Suas notas")).toBeVisible();
  await stripFits(mavie, "08:00");
  for (const sky of SKIES.slice(1)) {
    await mavie.passUntil(`${FRIDAY} ${sky}`);
    await expect(async () => stripFits(mavie, sky)).toPass();
  }
});

test("the strip behind the clock goes on with every place and with a page", async ({ mavie }) => {
  const time = `${FRIDAY} 18:30`;
  const set_off = { day: FRIDAY, at: new Date(`${FRIDAY}T18:30:00-03:00`) };
  await mavie.setUp(time, { fuel: notes(3) });
  const page = await mavie.open();
  await expect(mavie.button("Suas notas")).toBeVisible();
  await stripFits(mavie, "hill");
  const { backgroundColor: ofSky } = await strip(page);

  await mavie.tap("Suas notas");
  await mavie.pageRests();
  await stripFits(mavie, "page");
  await mavie.tap("Fechar");
  await mavie.isHome();

  for (const [place, seen] of [["gym", ".fill-treadmill"], ["home", ".fill-mat"], ["outside", ".fill-trail"]]) {
    await mavie.setUp(time, { answers: { [FRIDAY]: { slot: "after_work" } }, set_off, ...movingAt(place) });
    await page.reload();
    await mavie.says("Me avisa quando chegar.");
    await expect(page.locator(`main ${seen}`).first()).toBeVisible();
    await settled(page);
    await expect(async () => stripFits(mavie, place)).toPass();
  }

  await mavie.act({ go_on_vacation: { back: "2026-12-29" } });
  await page.reload();
  await expect(page.locator("main .fill-parasol")).toBeVisible();
  await settled(page);
  await expect(async () => stripFits(mavie, "beach")).toPass();
  // A place that is taken for a room has a wall there, in the strip and in the picture.
  expect((await strip(page)).backgroundColor).toBe(ofSky);
});

test("a tall panel moves the picture up, but nothing is cut off below the clock", async ({ mavie }) => {
  const fuel = [{ id: 1, text: "Subir a serra com eles sem parar no caminho, até lá em cima. ".repeat(8), strong: true }];
  await mavie.setUp(`${FRIDAY} 14:00`, { remembers_since: "2026-12-18", fuel });
  const page = await mavie.open();
  await expect(mavie.main.getByText("Subir a serra")).toBeVisible();
  await settled(page);
  await expect(async () => stripFits(mavie, "14:00")).toPass();
  // Mavie is still seen.
  const top = await page.evaluate(() => document.querySelector("[data-mavie] circle").getBoundingClientRect().top);
  expect(top).toBeGreaterThan(0);

  // A room, with a window that gets there first.
  const set_off = { day: FRIDAY, at: new Date(`${FRIDAY}T14:00:00-03:00`) };
  await mavie.setUp(`${FRIDAY} 14:00`, { answers: { [FRIDAY]: { slot: "lunch" } }, set_off });
  await page.reload();
  await mavie.says("Me avisa quando chegar.");
  await mavie.useSmallestPhone("150%");
  await settled(page);
  await expect(async () => stripFits(mavie, "gym with large text")).toPass();
});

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

test("a page begins right at the strip, and the icons keep clear of it", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`, { fuel: notes(3) });
  await mavie.open();
  const icon = mavie.button("Suas notas");
  await expect(icon).toBeVisible();
  expect((await icon.boundingBox()).y).toBe(10);
  await icon.tap();
  await mavie.pageRests();
  expect((await mavie.frame.boundingBox()).y).toBe(0);
});

test("the app asks iOS for no place behind the clock", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`, {});
  const page = await mavie.open();
  await expect(page.locator('meta[name="apple-mobile-web-app-capable"]')).toHaveAttribute("content", "yes");
  await expect(page.locator('meta[name="apple-mobile-web-app-status-bar-style"]')).toHaveCount(0);
});
