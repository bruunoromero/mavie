// The Tiny Versions: something smaller in place of the way there, and the anime for the treadmill.
import { FRIDAY, expect, test } from "./mavie.mjs";

const afterWork = { answers: { [FRIDAY]: { slot: "after_work" } } };
const FRIEREN = { name: "Frieren", next_episode: 5 };

const shrink = async (mavie, choice) => {
  await mavie.tap("Não dá agora");
  await mavie.tap("Hoje só algo menor Vale igualzinho");
  await mavie.says("Vamos de pouquinho?");
  if (choice) await mavie.tap(choice);
};

test("an episode is chosen, counted on and checked in", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...afterWork, anime: FRIEREN });
  const page = await mavie.open();
  await shrink(mavie);
  await mavie.offers([
    "Um episódio na esteira Frieren, episódio 5",
    "10 minutos em casa Sem sair, sem trocar de roupa",
    "Voltar",
  ]);
  // Looking at the offer changes nothing.
  await mavie.tap("Voltar");
  await mavie.says("Está quase na hora!");
  expect((await mavie.state()).set_off).toBeNull();

  await shrink(mavie, "Um episódio na esteira Frieren, episódio 5");
  await mavie.says("Frieren, episódio 5");
  // iPhones may close the app on the way down.
  await page.reload();
  await mavie.says("Frieren, episódio 5");

  // The button stays, for whoever needs it more than once.
  const next = mavie.button("Próximo episódio");
  await next.focus();
  await mavie.tap("Próximo episódio");
  await mavie.says("Frieren, episódio 6");
  await expect(next).toBeFocused();
  await expect(next).toHaveAttribute("aria-disabled", "false");
  await mavie.tap("Próximo episódio");
  await mavie.says("Frieren, episódio 7");

  await mavie.tap("Comecei");
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect(await mavie.screen()).toMatchObject({ checked_in: true, days_moved: 1, anime: { ...FRIEREN, next_episode: 7 } });
  await expect(mavie.main.getByText("Frieren")).toBeHidden();
  // Without the celebration, whose end takes the next tap.
  await page.reload();
  await mavie.tap("Desfazer");
  await mavie.says("Frieren, episódio 7");
});

test("ten minutes at home can be switched to and from", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, afterWork);
  await mavie.open();
  // From the second step too.
  await mavie.tap("Tô indo");
  await shrink(mavie, "10 minutos em casa Sem sair, sem trocar de roupa");
  await mavie.says("10 minutos, aqui mesmo.");
  // The one that stands already leads back to it.
  await shrink(mavie, "10 minutos em casa Sem sair, sem trocar de roupa");
  await mavie.says("10 minutos, aqui mesmo.");

  await shrink(mavie, "Um episódio na esteira É só andar e assistir");
  await mavie.says("Um episódio na esteira.");
  await shrink(mavie, "10 minutos em casa Sem sair, sem trocar de roupa");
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
  await mavie.tap("10 minutos em casa Sem sair, sem trocar de roupa");
  await mavie.says("Não consegui salvar.");
  await page.unroute("**/api/actions");
  await mavie.tap("10 minutos em casa Sem sair, sem trocar de roupa");
  await mavie.says("10 minutos, aqui mesmo.");
});

test("the anime is said at the step, and a failed save keeps what was typed", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, afterWork);
  const page = await mavie.open();
  await shrink(mavie, "Um episódio na esteira É só andar e assistir");
  await mavie.tap("Escolher o anime");
  await mavie.says("Seu anime");
  const name = page.getByLabel("Nome");
  const episode = page.getByLabel("Próximo episódio");
  const save = mavie.button("Salvar");
  await expect(save).toBeDisabled();
  await name.fill("Frieren");
  await expect(save).toBeEnabled();
  await episode.fill("0");
  await expect(save).toBeDisabled();
  await episode.fill("12");

  await page.route("**/api/actions", (route) => route.abort());
  await save.tap();
  await expect(mavie.main.getByText("Não consegui salvar.")).toBeVisible();
  await expect(name).toHaveValue("Frieren");
  await expect(episode).toHaveValue("12");
  await page.unroute("**/api/actions");
  // The keyboard's own key saves too.
  await episode.press("Enter");
  await mavie.says("Frieren, episódio 12");
  expect(new URL(page.url()).pathname + new URL(page.url()).search).toBe("/");
});

test("the anime can be changed in the settings, and closing changes nothing", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`, { anime: FRIEREN });
  const page = await mavie.open();
  await mavie.tap("Ajustes");
  await mavie.tap("Frieren episódio 5");
  await mavie.says("Seu anime");
  await expect(page.getByLabel("Próximo episódio")).toHaveValue("5");
  await page.getByLabel("Nome").fill("Haikyu");
  await mavie.tap("Fechar");
  await mavie.says("Ajustes");
  await mavie.tap("Frieren episódio 5");
  await expect(page.getByLabel("Nome")).toHaveValue("Frieren");
  await page.getByLabel("Nome").fill("Haikyu");
  await page.getByLabel("Próximo episódio").fill("");
  await mavie.tap("Salvar");
  await mavie.says("Ajustes");
  await expect(mavie.button("Haikyu episódio 1")).toBeVisible();
  await mavie.tap("Fechar");
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
});

test("the anime's page closes also after going back to it, and after a reload", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...afterWork, set_off: { day: FRIDAY, at: `${FRIDAY}T21:45:00Z`, tiny: "treadmill_episode" } });
  const page = await mavie.open();
  const goBack = async () => {
    await page.goBack();
    await mavie.says("Seu anime");
  };
  // From the settings.
  await mavie.tap("Ajustes");
  await mavie.tap("Escolher o anime");
  await mavie.tap("Fechar");
  await mavie.says("Ajustes");
  await goBack();
  await mavie.tap("Fechar");
  await mavie.says("Ajustes");
  await goBack();
  await page.reload();
  await mavie.says("Seu anime");
  await mavie.tap("Fechar");
  await mavie.says("Ajustes");
  await goBack();
  await page.getByLabel("Nome").fill("Frieren");
  await mavie.tap("Salvar");
  await mavie.says("Ajustes");

  // From the step.
  await mavie.tap("Fechar");
  await mavie.says("Frieren, episódio 1");
  await mavie.tap("Trocar de anime");
  await mavie.tap("Fechar");
  await mavie.says("Frieren, episódio 1");
  await goBack();
  await mavie.tap("Fechar");
  await mavie.says("Frieren, episódio 1");
});
