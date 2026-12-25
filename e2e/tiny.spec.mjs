// The Tiny Versions: something smaller in place of the way there.
import { FRIDAY, expect, test } from "./mavie.mjs";

const afterWork = { answers: { [FRIDAY]: { slot: "after_work" } } };
const EPISODE = "Um episódio na esteira É só andar e assistir";
const AT_HOME = "10 minutos em casa Sem sair, sem trocar de roupa";

const shrink = async (mavie, choice) => {
  await mavie.tap("Não dá agora");
  await mavie.tap("Hoje só algo menor Vale igualzinho");
  await mavie.says("Vamos de pouquinho?");
  if (choice) await mavie.tap(choice);
};

test("an episode is chosen and checked in, and nobody asks which one", async ({ mavie }) => {
  // What an older version knew stays unsaid.
  await mavie.setUp(`${FRIDAY} 18:50`, { ...afterWork, anime: { name: "Frieren", next_episode: 5 } });
  const page = await mavie.open();
  await shrink(mavie);
  await mavie.offers([EPISODE, AT_HOME, "Voltar"]);
  // Looking at the offer changes nothing.
  await mavie.tap("Voltar");
  await mavie.says("Está quase na hora!");
  expect((await mavie.state()).set_off).toBeNull();

  await shrink(mavie, EPISODE);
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
  await mavie.setUp(`${FRIDAY} 18:50`, afterWork);
  await mavie.open();
  // From the second step too.
  await mavie.tap("Tô indo");
  await shrink(mavie, AT_HOME);
  await mavie.says("10 minutos, aqui mesmo.");
  // The one that stands already leads back to it.
  await shrink(mavie, AT_HOME);
  await mavie.says("10 minutos, aqui mesmo.");

  await shrink(mavie, EPISODE);
  await mavie.says("Um episódio na esteira.");
  await shrink(mavie, AT_HOME);
  await mavie.says("10 minutos, aqui mesmo.");
  await mavie.passUntil(`${FRIDAY} 22:00`);
  await mavie.says("10 minutos, aqui mesmo.");
  await mavie.tap("Comecei");
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect(await mavie.screen()).toMatchObject({ checked_in: true, days_moved: 1 });
});

test("a choice that isn't saved is not shown as made", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, afterWork);
  const page = await mavie.open();
  await shrink(mavie);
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
