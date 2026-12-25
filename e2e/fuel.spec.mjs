// The owner's own words must never get lost.
import { FRIDAY, expect, test } from "./mavie.mjs";

const LINE = "Subir a serra sem parar.";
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

test("a note is saved, marked, edited, deleted and brought back", async ({ mavie }) => {
  await mavie.tap("Salvar");
  await expect(written(mavie)).toHaveText([LINE]);
  await mavie.tap("Forte");
  await expect(mavie.button("Forte")).toHaveAttribute("aria-pressed", "true");
  await mavie.pickForNote("Editar");
  await field(mavie).fill(`${LINE} Com vento. 💚`);
  await mavie.tap("Salvar");
  await expect(written(mavie)).toHaveText([`${LINE} Com vento. 💚`]);
  await expect(mavie.button("Forte")).toHaveAttribute("aria-pressed", "true");
  await mavie.pickForNote("Apagar");
  await expect(written(mavie)).toHaveCount(0);
  await mavie.page.reload();
  await mavie.tap("Desfazer");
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
  const { id } = fuel[0].note;
  await mavie.act({ write_fuel: { id, text: "De outro aparelho.", original: LINE } });
  await field(mavie).fill("Daqui.");
  await mavie.tap("Salvar");
  await expect(mavie.main.getByText("Esta nota mudou enquanto você escrevia.")).toBeVisible();
  await expect(field(mavie)).toHaveValue("Daqui.");
  expect((await mavie.screen()).fuel[0].note.text).toBe("De outro aparelho.");
  await mavie.tap("Salvar mesmo assim");
  await expect(written(mavie)).toHaveText(["Daqui."]);
});
