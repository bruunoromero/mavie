// The Theme that Mavie offers once a fortnight, quietly on the home.
import { FRIDAY, TEXT_SIZES, expect, test } from "./mavie.mjs";

const OFFER = "Quer variar um pouco?";

test("an accepted one goes along when it is time, until the owner ends it", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open();
  await expect(mavie.proposal).toContainText("Playlist nova");
  // Something the owner asked for comes first.
  await mavie.tap("13:00 Almoço");
  await mavie.says("Combinado: às 13:00");
  await mavie.tap("Mudar o horário");
  await expect(mavie.proposal).toBeHidden();
  await mavie.tap("Deixar como está");
  await mavie.tap("Quero");
  await expect(mavie.main.getByText(OFFER)).toBeHidden();
  await expect(mavie.proposal).toContainText("Combinado!");
  await page.reload();
  await mavie.says("Combinado: às 13:00");
  await expect(mavie.proposal).toHaveCount(0);

  const line = mavie.main.getByText("Hoje tem playlist nova.");
  await expect(line).toBeHidden();
  await mavie.passUntil(`${FRIDAY} 12:50`);
  await mavie.says("Está quase na hora!");
  await expect(line).toBeVisible();
  await mavie.tap("Tô indo");
  await mavie.says("Me avisa quando chegar.");
  await expect(line).toBeVisible();
  await mavie.tap("Não dá agora");
  await expect(line).toBeHidden();
  await mavie.tap("Voltar");

  await mavie.tap("Ajustes");
  await mavie.tap("Encerrar o tema");
  await expect(mavie.main.getByText("Playlist nova")).toBeHidden();
  await mavie.tap("Fechar");
  await mavie.says("Me avisa quando chegar.");
  await expect(line).toBeHidden();
});

test("a declined one doesn't come back, but another does in the next fortnight", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  let page = await mavie.open();
  // An answer that isn't saved is not shown as given.
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Prefiro não");
  await mavie.says("Não consegui salvar.");
  await expect(mavie.main.getByText(OFFER)).toBeVisible();
  await page.unroute("**/api/actions");
  await mavie.tap("Prefiro não");
  await expect(mavie.proposal).toContainText("Tudo bem!");

  // Both are calm.
  for (const day of ["2026-12-26", "2027-01-07"]) {
    await page.close();
    await mavie.setUp(`${day} 09:00`);
    page = await mavie.open();
    await expect(mavie.foot).toBeVisible();
    await expect(mavie.proposal).toHaveCount(0);
  }
  await page.close();
  await mavie.setUp("2027-01-11 09:00");
  await mavie.open();
  await expect(mavie.proposal).toContainText("Episódio reservado");
});

test("one that waits for an answer goes when its place does, and an accepted one stays", async ({ mavie }) => {
  const themes = { count_from: FRIDAY, had: ["new_playlist", "saved_episode"] };
  const switchGym = async () => {
    await mavie.tap("Ajustes");
    await mavie.switch("Academia").tap();
    await expect.poll(async () => (await mavie.settings()).movement_places.gym).toBe(false);
  };
  for (const isAccepted of [false, true]) {
    const settings = { movement_places: { gym: true } };
    await mavie.setUp(`${FRIDAY} 09:00`, { themes, settings });
    const page = await mavie.open();
    await expect(mavie.proposal).toContainText("Das antigas");
    if (isAccepted) {
      await mavie.tap("Quero");
      await expect(mavie.proposal).toContainText("Combinado!");
    }
    await switchGym();
    await expect(mavie.main.getByText("Das antigas")).toHaveCount(isAccepted ? 1 : 0);
    await mavie.tap("Fechar");
    await mavie.says("Bom dia! Quando a gente se mexe hoje?");
    await page.reload();
    await mavie.says("Bom dia! Quando a gente se mexe hoje?");
    await expect(mavie.proposal).toHaveCount(0);
    expect((await mavie.screen()).theme).toBe(isAccepted ? "old_favorite" : null);
    await page.close();
  }
});

test("a tapped one counts also if its place was switched off on another device", async ({ mavie }) => {
  const themes = { count_from: FRIDAY, had: ["new_playlist", "saved_episode"] };
  await mavie.setUp(`${FRIDAY} 09:00`, { themes });
  const page = await mavie.open();
  await expect(mavie.proposal).toContainText("Das antigas");
  await mavie.act({ set: { movement_place: { place: "gym", is_on: false } } });
  await mavie.tap("Quero");
  await expect(mavie.proposal).toContainText("Combinado!");
  await mavie.tap("Ajustes");
  await expect(mavie.main.getByText("Das antigas")).toBeVisible();
  await page.reload();
  await expect(mavie.main.getByText("Das antigas")).toBeVisible();
});

for (const size of TEXT_SIZES) {
  test(`nothing moves under the finger that answers, with text at ${size}`, async ({ mavie }) => {
    await mavie.setUp(`${FRIDAY} 09:00`);
    await mavie.open();
    await mavie.useSmallestPhone(size);
    await expect(mavie.proposal).toBeVisible();
    await mavie.fits();
    await mavie.answersInPlace("Prefiro não", "Tudo bem!");
  });
}
