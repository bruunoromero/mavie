// "O que ficou chato?", which Mavie asks on a calm home once their calls got no response for a while.
import { TEXT_SIZES, THURSDAY, expect, test } from "./mavie.mjs";

const ASK = "O que ficou chato?";
const OFFICE = "Hoje é dia de escritório.";
const CHOICES = ["O horário", "As mensagens", "A atividade", "Agora não"];
const bored = {
  boredom: { unanswered: ["2026-12-18", "2026-12-19", "2026-12-20", "2026-12-22"] },
};
const NOTE = { write_fuel: { id: 1, text: "Quero subir a escada brincando." } };

const openAsked = async (mavie, ...before) => {
  await mavie.setUp(`${THURSDAY} 09:00`, bored);
  for (const action of before) await mavie.act(action);
  const page = await mavie.open();
  await mavie.says(ASK);
  await mavie.offers(CHOICES);
  return page;
};

/** Whether the question is over, also for whoever opens the app again. */
const isOver = async (mavie) => {
  await mavie.page.reload();
  await mavie.says(OFFICE);
  await expect(mavie.proposal).toHaveCount(0);
};

test("it can be closed, and is over then", async ({ mavie }) => {
  const page = await openAsked(mavie);
  // An answer that isn't saved is not shown as given.
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Agora não");
  await mavie.says("Não consegui salvar.");
  await mavie.offers(CHOICES);
  await page.unroute("**/api/actions");
  await mavie.tap("Agora não");
  await mavie.says(OFFICE);
  await expect(mavie.proposal).toHaveCount(0);
  await isOver(mavie);
});

test("the time leads straight to where it is changed", async ({ mavie }) => {
  await openAsked(mavie);
  await mavie.tap("O horário");
  await mavie.says("Horários");
  await expect(mavie.main.getByLabel("Antes do trabalho", { exact: true })).toHaveValue("11:00");
  await mavie.tap("Fechar");
  await mavie.says(OFFICE);
  await isOver(mavie);
});

test("the messages bring the owner's notes, or let them write one", async ({ mavie }) => {
  await openAsked(mavie);
  await mavie.tap("As mensagens");
  await mavie.says("Uma nota para você");
  await mavie.main.getByRole("textbox").fill("Quero dormir bem.");
  await mavie.tap("Salvar");
  await expect(mavie.main.getByText("Quero dormir bem.")).toBeVisible();
  await mavie.tap("Fechar");
  await mavie.says(OFFICE);

  await mavie.setUp(`${THURSDAY} 09:00`, bored);
  await mavie.act(NOTE);
  await mavie.page.reload();
  await mavie.says(ASK);
  await mavie.tap("As mensagens");
  await mavie.says(OFFICE);
  await expect(mavie.proposal).toHaveText("Combinado! Agora suas notas vão em mais avisos.");
  await mavie.tap("Ajustes");
  const often = mavie.main.getByLabel("Nos avisos", { exact: true });
  await expect(often.locator("option:checked")).toHaveText("Sempre que der");
  await often.selectOption({ label: "Um sim, outro não" });
  await expect.poll(async () => (await mavie.screen()).settings.note_in_every_nudge).toBe(false);
});

test("the activity offers three Themes, and one goes along", async ({ mavie }) => {
  await openAsked(mavie);
  await mavie.tap("A atividade");
  await mavie.says("Bora variar?");
  await expect(mavie.actions).toHaveCount(4);
  await mavie.tap("Voltar");
  await mavie.says(ASK);
  await mavie.tap("A atividade");
  await mavie.main.getByRole("button", { name: /^Das antigas/ }).tap();
  await mavie.says(OFFICE);
  await expect(mavie.proposal).toContainText("Combinado!");
  expect((await mavie.screen()).theme).toBe("old_favorite");
  // The words go once the home says something else.
  await mavie.tap("Hoje estou em casa");
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
  await expect(mavie.proposal).toHaveCount(0);
});

test("without the gym, no Theme to choose is about it", async ({ mavie }) => {
  const off = { set: { movement_place: { place: "gym", is_on: false } } };
  await openAsked(mavie, off);
  await mavie.tap("A atividade");
  await mavie.says("Bora variar?");
  await mavie.offers([
    "Playlist nova Cinco músicas que dão vontade de mexer o corpo.",
    "Episódio reservado Um episódio bom que só passa na esteira.",
    "Vai e vem Um trecho mais animado, outro bem tranquilo.",
    "Voltar",
  ]);
  await mavie.main.getByRole("button", { name: /^Vai e vem/ }).tap();
  await expect(mavie.proposal).toContainText("Combinado!");
  expect((await mavie.screen()).theme).toBe("back_and_forth");
});

for (const size of TEXT_SIZES) {
  test(`it fits, with text at ${size}`, async ({ mavie }) => {
    await openAsked(mavie);
    await mavie.useSmallestPhone(size);
    await mavie.fits();
    await mavie.tap("A atividade");
    await mavie.says("Bora variar?");
    await mavie.fits();
  });
}
