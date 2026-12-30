// The owner's own words must never get lost.
import { FRIDAY, LINE, TEXT_SIZES, expect, test } from "./mavie.mjs";

const written = (mavie) => mavie.main.locator("ul li > p");
const field = (mavie) => mavie.page.locator("#fuel");

test.beforeEach(async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`);
  await mavie.open();
  await mavie.tap("Suas notas");
  await mavie.tap("Escrever uma nota");
  await expect(field(mavie)).toBeFocused();
  await field(mavie).fill(LINE);
});

test("a note is saved, edited, deleted and brought back from toast or archive", async ({ mavie }) => {
  await mavie.tap("Salvar");
  await expect(written(mavie)).toHaveText([LINE]);
  await expect(mavie.button("Forte")).toHaveCount(0);
  await mavie.pickForNote("Editar");
  await field(mavie).fill(`${LINE} Com vento. 💚`);
  await mavie.tap("Salvar");
  await expect(written(mavie)).toHaveText([`${LINE} Com vento. 💚`]);

  // Deleting removes it immediately and offers an ephemeral undo toast above the dock.
  await mavie.pickForNote("Apagar");
  await expect(written(mavie)).toHaveCount(0);
  await expect(mavie.main.getByText("Nota apagada.")).toBeVisible();
  await mavie.tap("Desfazer");
  await expect(written(mavie)).toHaveText([`${LINE} Com vento. 💚`]);

  // After a reload, no tombstone remains inline: restoring lives in Apagadas recentemente.
  await mavie.pickForNote("Apagar");
  await expect(written(mavie)).toHaveCount(0);
  await mavie.page.reload();
  await expect(mavie.main.getByText("Nota apagada.")).toHaveCount(0);
  await mavie.tap("Apagadas recentemente 1");
  await mavie.says("Apagadas recentemente");
  // A word for each line, also with large text.
  for (const textSize of TEXT_SIZES) {
    await mavie.useSmallestPhone(textSize);
    const lines = await mavie.main.locator("h1").evaluate((it) => it.offsetHeight / parseFloat(getComputedStyle(it).lineHeight));
    expect(Math.round(lines), textSize).toBeLessThanOrEqual(2);
  }
  await expect(mavie.main.getByText(`${LINE} Com vento. 💚`)).toBeVisible();
  await mavie.tap("Restaurar");
  await expect(mavie.main.getByText("Nenhuma nota apagada por aqui.")).toBeVisible();
  await mavie.tap("Voltar");
  await expect(written(mavie)).toHaveText([`${LINE} Com vento. 💚`]);
});

test("a draft survives closing the app", async ({ mavie }) => {
  await mavie.page.close();
  await mavie.open();
  await expect(field(mavie)).toHaveValue(LINE);
});

test("a failed save keeps the text, and a lost answer adds no second note", async ({ mavie }) => {
  await mavie.page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Salvar");
  await expect(mavie.main.getByText("Não consegui salvar.")).toBeVisible();
  await expect(field(mavie)).toHaveValue(LINE);
  await mavie.page.unroute("**/api/actions");
  await mavie.page.route("**/api/actions", async (route) => {
    await route.fetch();
    await route.abort();
  });
  await mavie.tap("Salvar");
  await expect(written(mavie)).toHaveText([LINE]);
});

test("a note changed elsewhere is not overwritten unasked", async ({ mavie }) => {
  await mavie.tap("Salvar");
  await mavie.pickForNote("Editar");
  const { fuel } = await mavie.screen();
  const { id } = fuel[0];
  await mavie.act({ write_fuel: { id, text: "De outro aparelho.", original: LINE } });
  await field(mavie).fill("Daqui.");
  await mavie.tap("Salvar");
  await expect(mavie.main.getByText("Esta nota mudou enquanto você escrevia.")).toBeVisible();
  await expect(field(mavie)).toHaveValue("Daqui.");
  expect((await mavie.screen()).fuel[0].text).toBe("De outro aparelho.");
  for (const textSize of TEXT_SIZES) {
    await mavie.useSmallestPhone(textSize);
    await mavie.fits();
  }
  await mavie.tap("Salvar mesmo assim");
  await expect(written(mavie)).toHaveText(["Daqui."]);
});

// Else an iPhone's keyboard would go down, and dictation stop.
test("a new day or a failed save leaves the cursor in the note", async ({ mavie }) => {
  await expect(field(mavie)).toBeFocused();
  await mavie.page.evaluate(() => {
    window.left = 0;
    document.querySelector("#fuel").addEventListener("blur", () => (window.left += 1));
  });
  await mavie.page.keyboard.type(" Quero ");
  const newScreen = mavie.page.waitForResponse("**/api/screen");
  await mavie.passUntil("2026-12-26 04:00:10");
  await newScreen;
  await mavie.page.keyboard.type("subir.");
  await mavie.page.route("**/api/actions", (route) => route.abort());
  await mavie.button("Salvar").evaluate((save) => save.click());
  await expect(mavie.main.getByText("Não consegui salvar.")).toBeVisible();
  await expect(field(mavie)).toBeFocused();
  await expect(field(mavie)).toHaveValue(`${LINE} Quero subir.`);
  expect(await mavie.page.evaluate(() => window.left)).toBe(0);
});

test("cancelling an edited note offers discarding, keeping the draft, or staying", async ({ mavie }) => {
  const sheet = mavie.page.getByRole("dialog");
  const choice = (name) => sheet.getByRole("button", { name, exact: true });
  const choose = (name) => choice(name).tap();

  await mavie.tap("Cancelar");
  await expect(sheet).toBeVisible();
  // Focus lands on the safe cancel choice, and Tab cycles within the sheet.
  await expect(choice("Continuar editando")).toBeFocused();
  await mavie.page.keyboard.press("Tab");
  await expect(choice("Descartar")).toBeFocused();
  await mavie.page.keyboard.press("Tab");
  await expect(choice("Manter rascunho")).toBeFocused();
  await mavie.page.keyboard.press("Tab");
  await expect(choice("Continuar editando")).toBeFocused();
  await mavie.page.keyboard.press("Shift+Tab");
  await expect(choice("Manter rascunho")).toBeFocused();
  await mavie.page.keyboard.press("Escape");
  await expect(sheet).toHaveCount(0);
  await expect(field(mavie)).toBeFocused();

  // So does a tap elsewhere, which does nothing else.
  await mavie.tap("Cancelar");
  await expect(sheet.getByRole("button")).toHaveText(["Descartar", "Manter rascunho", "Continuar editando"]);
  await mavie.page.touchscreen.tap(200, 700);
  await expect(sheet).toHaveCount(0);
  await expect(field(mavie)).toBeFocused();
  await expect(field(mavie)).toHaveValue(LINE);

  await mavie.tap("Cancelar");
  await choose("Continuar editando");
  await expect(sheet).toHaveCount(0);
  await expect(field(mavie)).toBeFocused();
  await expect(field(mavie)).toHaveValue(LINE);

  await mavie.tap("Cancelar");
  await choose("Manter rascunho");
  await expect(sheet).toHaveCount(0);
  await mavie.tap("Escrever uma nota");
  await expect(field(mavie)).toHaveValue(LINE);

  await mavie.tap("Cancelar");
  await expect(sheet).toBeVisible();
  await mavie.tapPush("settings");
  await expect(sheet).toHaveCount(0);
  await expect(mavie.frame).not.toHaveAttribute("inert", "");
  await mavie.says("Ajustes");

  await mavie.tap("Fechar");
  await mavie.tap("Suas notas");
  await mavie.tap("Escrever uma nota");
  await expect(field(mavie)).toHaveValue(LINE);
  await mavie.tap("Cancelar");
  await choose("Descartar");
  await expect(sheet).toHaveCount(0);
  await mavie.tap("Escrever uma nota");
  await expect(field(mavie)).toHaveValue("");
});

test("the note editor fits the smallest iPhone with normal and large text", async ({ mavie }) => {
  await mavie.pageRests();
  const dialog = mavie.page.getByRole("dialog");
  const boxOf = (part) => part.boundingBox();
  for (const textSize of TEXT_SIZES) {
    await mavie.useSmallestPhone(textSize);
    await mavie.fits();

    // The way home for the keyboard comes into view without moving or covering anything.
    const parts = [mavie.main.locator("header"), mavie.button("Cancelar"), mavie.button("Salvar")];
    const before = await Promise.all(parts.map(boxOf));
    await mavie.button("Cancelar").focus();
    for (let i = 0; i < 3 && !(await mavie.button("Fechar").evaluate((it) => it === document.activeElement)); i += 1) {
      await mavie.page.keyboard.press("Tab");
    }
    await expect(mavie.button("Fechar")).toBeFocused();
    const way = await boxOf(mavie.button("Fechar"));
    expect(way.width, textSize).toBeGreaterThanOrEqual(44);
    expect(way.x + way.width, textSize).toBeLessThanOrEqual(375);
    const [header, cancel, save] = await Promise.all(parts.map(boxOf));
    expect(header.height, textSize).toBe(before[0].height);
    for (const { x, y, width, height } of [cancel, save]) {
      const isApart = way.x >= x + width || way.x + way.width <= x || way.y >= y + height || way.y + way.height <= y;
      expect(isApart, textSize).toBe(true);
    }

    // The question about discarding comes out of the button that asks it, and all of it is in view.
    await mavie.tap("Cancelar");
    await expect(dialog).toBeVisible();
    await dialog.evaluate((it) => Promise.all(it.getAnimations().map((animation) => animation.finished)));
    const asked = await boxOf(dialog);
    expect(asked.y, textSize).toBeGreaterThanOrEqual(cancel.y + cancel.height);
    expect(asked.y, textSize).toBeLessThan(cancel.y + cancel.height + 20);
    expect(asked.x, textSize).toBeGreaterThanOrEqual(8);
    expect(asked.x + asked.width, textSize).toBeLessThanOrEqual(375 - 8);
    expect(asked.y + asked.height, textSize).toBeLessThanOrEqual(667 - 8);
    expect(await dialog.evaluate((it) => it.scrollHeight - it.clientHeight), textSize).toBe(0);
    await mavie.page.keyboard.press("Escape");
    await expect(dialog).toHaveCount(0);
  }
});
