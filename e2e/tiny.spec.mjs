// The Tiny Versions: something smaller in place of the way there.
import { AFTER_WORK, AT_HOME, EPISODE, FRIDAY, expect, test } from "./mavie.mjs";

test("an episode is chosen and checked in, and nobody asks which one", async ({ mavie }) => {
  // What an older version knew stays unsaid.
  await mavie.setUp(`${FRIDAY} 18:50`, { ...AFTER_WORK, anime: { name: "Frieren", next_episode: 5 } });
  const page = await mavie.open();
  await mavie.shrink();
  await mavie.offers([EPISODE, AT_HOME, "Voltar"]);
  // Looking at the offer changes nothing.
  await mavie.tap("Voltar");
  await mavie.says("Está quase na hora!");
  expect((await mavie.state()).set_off).toBeNull();

  await mavie.shrink(EPISODE);
  await mavie.says("Um episódio na esteira.");
  // iPhones may close the app on the way down.
  await page.reload();
  await mavie.says("Um episódio na esteira.");
  await mavie.offers(["Comecei", "Não dá agora"]);
  await mavie.tap("Comecei");
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect(await mavie.screen()).toMatchObject({ checked_in: true, days_moved: 1 });
  // Without the celebration, whose end takes the next tap.
  await page.reload();
  await mavie.tap("Desfazer");
  await mavie.says("Um episódio na esteira.");
});

test("ten minutes at home can be switched to and from", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  await mavie.open();
  // From the second step too.
  await mavie.tap("Tô indo");
  await mavie.shrink(AT_HOME);
  await mavie.says("10 minutos, aqui mesmo.");
  // The one that stands already leads back to it.
  await mavie.shrink(AT_HOME);
  await mavie.says("10 minutos, aqui mesmo.");

  await mavie.shrink(EPISODE);
  await mavie.says("Um episódio na esteira.");
  await mavie.shrink(AT_HOME);
  await mavie.says("10 minutos, aqui mesmo.");
  await mavie.passUntil(`${FRIDAY} 22:00`);
  await mavie.says("10 minutos, aqui mesmo.");
  await mavie.tap("Comecei");
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect(await mavie.screen()).toMatchObject({ checked_in: true, days_moved: 1 });
});

test("a choice that isn't saved is not shown as made", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  const page = await mavie.open();
  await mavie.shrink();
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap(AT_HOME);
  await mavie.says("Não consegui salvar.");
  await page.unroute("**/api/actions");
  await mavie.tap(AT_HOME);
  await mavie.says("10 minutos, aqui mesmo.");
});

test("the address of the page that is gone leads to the home", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open("/anime");
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
  await expect(mavie.foot).toBeVisible();
});
