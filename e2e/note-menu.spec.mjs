// The menu of a note: opened by holding it or with its button, and never by accident.
import { putFinger } from "./finger.mjs";
import { TEXT_SIZES, expect, test } from "./mavie.mjs";

const NOTE = "Subir a serra  sem parar.\n\n— Com vento. 💚 ";
const written = (mavie) => mavie.page.locator("main ul li > p");
const menu = (mavie) => mavie.page.getByRole("menu", { name: "Opções da nota" });
const item = (mavie, name) => mavie.page.getByRole("menuitem", { name, exact: true });
const button = (mavie) => mavie.button("Opções da nota");

const MANY = Array.from({ length: 12 }, (_, i) => `Nota ${i}\n\nCom mais linhas.`);
const scrolled = (mavie) => written(mavie).first().evaluate((it) => it.closest("main > div").scrollTop);

const openNotes = async (mavie, texts = [NOTE]) => {
  await mavie.openNotes(texts.map((text, id) => ({ id, text })));
  await expect(written(mavie)).toHaveCount(texts.length);
};

const middleOf = async (part) => {
  const { x, y, width, height } = await part.boundingBox();
  return [x + width / 2, y + height / 2];
};

const hold = async (mavie, part) => {
  const [x, y] = await middleOf(part);
  const finger = await putFinger(mavie.page, x, y);
  await mavie.page.clock.fastForward(500);
  await expect(menu(mavie)).toBeVisible();
  return { ...finger, x, y };
};

test("holding a note opens the menu, and that finger does nothing else", async ({ mavie }) => {
  await openNotes(mavie, MANY);
  const page = await mavie.main.boundingBox();
  const finger = await hold(mavie, written(mavie).nth(2));
  await expect(item(mavie, "Copiar")).toBeFocused();
  expect(await item(mavie, "Copiar").evaluate((it) => getComputedStyle(it).outlineStyle)).toBe("none");
  await mavie.page.evaluate(() => {
    window.moves = 0;
    document.querySelector("main:has(li)").addEventListener("touchmove", () => (window.moves += 1));
  });
  // Up, which must not scroll the list, and down over the menu, which must choose nothing. No
  // gesture of the page may hear of it either.
  for (let i = 1; i <= 5; i += 1) await finger.moveTo(finger.x, finger.y - i * 20);
  const [x, y] = await middleOf(item(mavie, "Apagar"));
  for (let i = 1; i <= 5; i += 1) {
    await finger.moveTo(finger.x + ((x - finger.x) * i) / 5, finger.y + ((y - finger.y) * i) / 5);
  }
  expect(await mavie.frame.locator("main").boundingBox()).toEqual(page);
  expect(await scrolled(mavie)).toBe(0);
  expect(await mavie.page.evaluate(() => window.moves)).toBe(0);
  await finger.lift();
  await mavie.page.clock.fastForward(1_000);
  await expect(menu(mavie)).toBeVisible();
  await expect(item(mavie, "Apagar")).toBeVisible();

  // A tap elsewhere only closes it, also where something else would be tapped.
  const [across, down] = await middleOf(mavie.page.getByText("Escrever uma nota"));
  await mavie.page.touchscreen.tap(across, down);
  await expect(menu(mavie)).toHaveCount(0);
  await mavie.says("Suas notas");
  await expect(written(mavie)).toHaveCount(MANY.length);
  await mavie.tap("Escrever uma nota");
  await expect(mavie.page.locator("#fuel")).toBeFocused();
});

test("scrolling, a tap and a second finger never open the menu", async ({ mavie, browserName }) => {
  test.skip(browserName === "webkit", "a made-up finger scrolls and taps nothing");
  await openNotes(mavie, MANY);
  const { page } = mavie;
  let [x, y] = await middleOf(written(mavie).nth(4));
  const stays = async () => {
    await page.clock.fastForward(1_000);
    await expect(menu(mavie)).toHaveCount(0);
  };

  let finger = await putFinger(page, x, y);
  await page.clock.fastForward(300);
  for (let i = 1; i <= 10; i += 1) await finger.moveTo(x, y - i * 12);
  await stays();
  await finger.lift();
  await expect.poll(() => scrolled(mavie)).toBeGreaterThan(50);
  // It may still move a little.
  await page.waitForTimeout(500); // real time
  [x, y] = await middleOf(written(mavie).nth(4));

  finger = await putFinger(page, x, y);
  await finger.lift();
  await stays();

  // While the page takes the finger for a gesture of its own, the browser doesn't cancel it.
  await mavie.main.evaluate((it) =>
    it.addEventListener("touchmove", (event) => event.preventDefault(), { passive: false }),
  );
  finger = await putFinger(page, x, y);
  await finger.moveTo(x, y + 15);
  await stays();
  await finger.lift();

  finger = await putFinger(page, x, y);
  await finger.addSecond(x, 90);
  await stays();
  await finger.lift();

  // The place was right: a still finger there does open it.
  await (await hold(mavie, written(mavie).nth(4))).lift();
});

test("a note is copied as it was written, or Mavie says that it didn't work", async ({ mavie }) => {
  await mavie.allowClipboard();
  await openNotes(mavie);
  const { text } = (await mavie.screen()).fuel[0];
  await button(mavie).tap();
  await item(mavie, "Copiar").tap();
  await expect(mavie.main.getByText("Pronto, copiei a nota.")).toBeVisible();
  expect(await mavie.page.evaluate(() => navigator.clipboard.readText())).toBe(text);
  expect(text).toContain("serra  sem parar.\n\n—");
  await mavie.page.clock.fastForward(5_000);
  await expect(mavie.main.getByText("Pronto, copiei a nota.")).toHaveCount(0);

  await mavie.page.evaluate(() => (navigator.clipboard.writeText = () => Promise.reject(new Error())));
  await button(mavie).tap();
  await item(mavie, "Copiar").tap();
  await expect(mavie.main.getByText("Não consegui copiar agora.")).toBeVisible();
  await mavie.page.evaluate(() => Object.defineProperty(navigator, "clipboard", { value: undefined }));
  await mavie.page.clock.fastForward(5_000);
  await button(mavie).tap();
  await item(mavie, "Copiar").tap();
  await expect(mavie.main.getByText("Não consegui copiar agora.")).toBeVisible();
});

test("the menu brings up the keyboard, and goes on with an unfinished edit", async ({ mavie }) => {
  await openNotes(mavie);
  // iPhones only bring it up for a focus during the tap.
  await mavie.page.evaluate(() => {
    addEventListener("click", () => (window.focusedByTap = document.activeElement?.tagName));
  });
  const finger = await hold(mavie, written(mavie));
  await finger.lift();
  await item(mavie, "Editar").tap();
  const field = mavie.page.locator("#fuel");
  await expect(field).toBeFocused();
  expect(await mavie.page.evaluate(() => window.focusedByTap)).toBe("TEXTAREA");
  await mavie.page.keyboard.type("E mais.");
  await mavie.tap("Cancelar");
  const keepEditing = mavie.page.getByRole("dialog").getByRole("button", { name: "Continuar editando", exact: true });
  await expect(keepEditing).toBeFocused();
  expect(await keepEditing.evaluate((it) => getComputedStyle(it).outlineStyle)).toBe("none");
  await mavie.page.getByRole("dialog").getByRole("button", { name: "Manter rascunho", exact: true }).tap();
  await button(mavie).tap();
  await item(mavie, "Continuar editando").tap();
  await expect(field).toHaveValue(/E mais\.$/);
});

test("the menu works with the keyboard alone, and the rest is out of reach", async ({ mavie }) => {
  await openNotes(mavie);
  const { keyboard } = mavie.page;
  await button(mavie).focus();
  await keyboard.press("Enter");
  await expect(item(mavie, "Copiar")).toBeFocused();
  expect(await item(mavie, "Copiar").evaluate((it) => getComputedStyle(it).outlineStyle)).toBe("solid");
  // Neither the page nor the home.
  await expect(mavie.main).toHaveCount(0);
  await keyboard.press("ArrowUp");
  await expect(item(mavie, "Apagar")).toBeFocused();
  await keyboard.press("ArrowDown");
  await keyboard.press("ArrowDown");
  await expect(item(mavie, "Editar")).toBeFocused();
  for (const key of ["Escape", "Tab"]) {
    await keyboard.press(key);
    await expect(menu(mavie)).toHaveCount(0);
    await expect(button(mavie)).toBeFocused();
    await keyboard.press("Enter");
  }
  await keyboard.press("End");
  await keyboard.press("Enter");
  await expect(mavie.button("Desfazer")).toBeVisible();
});

test("the menu fits the smallest iPhone with normal and large text", async ({ mavie }) => {
  const long = "Uma linha comprida sobre a serra.\n".repeat(60);
  await openNotes(mavie, ["Primeira.", long, "Última."]);
  for (const textSize of TEXT_SIZES) {
    await mavie.useSmallestPhone(textSize);
    const { width, height } = mavie.page.viewportSize();
    for (const button of await mavie.page.getByRole("button", { name: "Opções da nota" }).all()) {
      await button.tap();
      await mavie.page.clock.fastForward(1_000);
      await menu(mavie).evaluate((it) => Promise.all(it.getAnimations().map((animation) => animation.finished)));
      for (const name of ["Copiar", "Editar", "Apagar"]) {
        const place = await item(mavie, name).boundingBox();
        expect(place.x).toBeGreaterThanOrEqual(0);
        expect(place.x + place.width).toBeLessThanOrEqual(width);
        expect(place.y).toBeGreaterThanOrEqual(0);
        expect(place.y + place.height).toBeLessThanOrEqual(height);
        expect(place.height).toBeGreaterThanOrEqual(44);
      }
      await mavie.page.keyboard.press("Escape");
      await expect(menu(mavie)).toHaveCount(0);
    }
  }
});
