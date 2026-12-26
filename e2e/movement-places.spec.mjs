// Where the owner moves: the switches in the settings, and what the home offers by them.
import { FRIDAY, TEXT_SIZES, expect, test } from "./mavie.mjs";
import { shownByPhone } from "./push-service.mjs";

const PLACES = ["Academia", "Esteira", "Em casa", "Na rua"];
const EPISODE = "Um episódio na esteira É só andar e assistir";
const AT_HOME = "10 minutos em casa Sem sair, sem trocar de roupa";
const WALK = "10 minutos na rua É só sair e andar";
const AT_GYM = "10 minutos na academia Só o que der vontade";

const LAST_ONE = "Um lugar precisa ficar, para a gente ter onde se mexer.";
const afterWork = { answers: { [FRIDAY]: { slot: "after_work" } } };
const only = (...places) => ({
  settings: {
    movement_places: Object.fromEntries(
      ["gym", "treadmill", "home", "outside"].map((place) => [place, places.includes(place)]),
    ),
  },
});

const place = (mavie, name) => mavie.main.getByRole("switch", { name, exact: true });
const areOn = (mavie, names) =>
  expect
    .poll(async () => {
      const on = PLACES.map(async (name) => (await place(mavie, name).getAttribute("aria-checked")) === "true");
      const isOn = await Promise.all(on);
      return PLACES.filter((_, index) => isOn[index]);
    })
    .toEqual(names);
const storedPlaces = async (mavie) => (await mavie.settings()).movement_places;
const said = (mavie) => mavie.main.getByRole("alert").filter({ hasText: /./ });

const shrink = async (mavie) => {
  await mavie.tap("Não dá agora");
  await mavie.tap("Hoje só algo menor Vale igualzinho");
  await mavie.says("Vamos de pouquinho?");
};

test("the switches say where, and the home offers what fits", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, afterWork);
  const page = await mavie.open();
  await shrink(mavie);
  await mavie.offers([EPISODE, AT_HOME, "Voltar"]);
  await mavie.tap("Ajustes");
  await areOn(mavie, ["Academia", "Esteira", "Em casa"]);
  // Faster than they are saved.
  await page.route("**/api/actions", async (route) => {
    await new Promise((done) => setTimeout(done, 300));
    await route.continue();
  });
  await place(mavie, "Na rua").tap();
  await place(mavie, "Esteira").tap();
  await areOn(mavie, ["Academia", "Em casa", "Na rua"]);
  await expect(said(mavie)).toHaveCount(0);
  await page.unroute("**/api/actions");

  await page.reload();
  await areOn(mavie, ["Academia", "Em casa", "Na rua"]);
  await mavie.tap("Fechar");
  await shrink(mavie);
  await mavie.offers([AT_HOME, WALK, "Voltar"]);
});

test("the last place stays on, and Mavie says why", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open("/notifications");
  // All at once: the last of them finds none beside it.
  for (const name of ["Academia", "Esteira", "Em casa"]) await place(mavie, name).tap();
  await expect(said(mavie)).toHaveText(LAST_ONE);
  await areOn(mavie, ["Em casa"]);
  expect(await storedPlaces(mavie)).toEqual({ gym: false, treadmill: false, home: true, outside: false });

  await place(mavie, "Na rua").tap();
  await expect(said(mavie)).toHaveCount(0);
  await place(mavie, "Em casa").tap();
  await areOn(mavie, ["Na rua"]);
  await expect(said(mavie)).toHaveCount(0);
});

test("a place that isn't saved is not shown as on", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open("/notifications");
  await areOn(mavie, ["Academia", "Esteira", "Em casa"]);
  await page.route("**/api/actions", (route) => route.abort());
  await place(mavie, "Na rua").tap();
  await expect(mavie.main.getByText("Não consegui salvar.")).toBeVisible();
  await areOn(mavie, ["Academia", "Esteira", "Em casa"]);
});

test("a walk outside goes from the offer to the check-in, with its own picture", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...afterWork, ...only("home", "outside") });
  const page = await mavie.open();
  const trail = page.locator("main .fill-trail");
  await mavie.tap("Tô indo");
  await mavie.says("Me avisa quando chegar.");
  await mavie.offers(["Cheguei", "Não dá agora"]);
  await expect(trail).toHaveCount(1);
  await shrink(mavie);
  await mavie.tap(WALK);
  await mavie.says("10 minutos lá fora.");
  await expect(trail).toHaveCount(1);

  // It stays when its place is switched off, also in a new app.
  await mavie.act({ set: { movement_place: { place: "outside", is_on: false } } });
  await page.reload();
  await mavie.says("10 minutos lá fora.");
  await expect(trail).toHaveCount(1);
  await mavie.offers(["Comecei", "Não dá agora"]);
  await mavie.tap("Comecei");
  await expect(mavie.button("Desfazer")).toBeVisible();
  // Back on the hill, with the flower.
  await expect(trail).toHaveCount(0);
  await expect(page.getByRole("img", { name: /flor/i })).toBeVisible();
  expect(await mavie.screen()).toMatchObject({ checked_in: true, days_moved: 1 });
});

test("ten minutes at the gym are there if nothing else is", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { ...afterWork, ...only("gym") });
  await mavie.open();
  await shrink(mavie);
  await mavie.offers([AT_GYM, "Voltar"]);
  await mavie.tap(AT_GYM);
  await mavie.says("10 minutos na academia.");
  await mavie.tap("Comecei");
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect((await mavie.screen()).checked_in).toBe(true);
});

/** As the app does, but also in WebKit, which can't subscribe here. */
const subscribe = async (mavie, pushService) => {
  const saved = mavie.page.evaluate(async (subscription) => {
    const headers = { "Content-Type": "application/json", "Time-Zone": "America/Sao_Paulo" };
    const body = JSON.stringify(subscription);
    return (await fetch("/api/push/subscription", { method: "POST", headers, body })).ok;
  }, pushService.subscribe());
  expect(await saved).toBe(true);
};

for (const [name, change, words] of [
  ["the usual places", [], ["Chegou a nossa hora! Levanta, calça o tênis e vem.", "Bora só um pouquinho? Um episódio na esteira já conta."]],
  [
    "only the street",
    ["Na rua", "Academia", "Esteira", "Em casa"],
    ["Vamos dar uma volta? É só abrir a porta e andar.", "Dá para ir pequeno hoje. Escolhe o mais fácil e vem."],
  ],
]) {
  test(`pushes speak of ${name}`, async ({ mavie, pushService }) => {
    // The next ones are about the street and the treadmill.
    const wordings = { own: { nudge_after: 7, nudge_last: 2 } };
    const state = { answers: { [FRIDAY]: { slot: "lunch" } }, wordings };
    await mavie.setUp(`${FRIDAY} 09:00`, state);
    await mavie.open("/notifications");
    await subscribe(mavie, pushService);
    for (const switched of change) await place(mavie, switched).tap();
    const chosen = change.length ? ["Na rua"] : ["Academia", "Esteira", "Em casa"];
    await areOn(mavie, chosen);
    await expect.poll(async () => (await storedPlaces(mavie)).home).toBe(!change.length);
    expect(pushService.pushes).toEqual([]);

    for (const time of ["12:45", "12:55", "13:05", "13:15"]) await mavie.setUp(`${FRIDAY} ${time}`);
    const shown = pushService.texts.map(shownByPhone).map(({ title, body }) => `${title} ${body}`);
    expect(shown).toHaveLength(4);
    expect(shown.slice(2)).toEqual(words);
  });
}

for (const textSize of TEXT_SIZES) {
  test(`three offers and the switches fit the smallest iPhone with text at ${textSize}`, async ({ mavie }) => {
    await mavie.setUp(`${FRIDAY} 18:50`, { ...afterWork, ...only("treadmill", "home", "outside") });
    await mavie.open();
    await mavie.useSmallestPhone(textSize);
    await shrink(mavie);
    await mavie.offers([EPISODE, AT_HOME, WALK, "Voltar"]);
    await mavie.fits();
    await mavie.tap("Ajustes");
    for (const name of ["Esteira", "Em casa", "Na rua"]) await place(mavie, name).tap();
    await expect(said(mavie)).toHaveText(LAST_ONE);
    await mavie.pageRests();
    await mavie.fits();
  });
}
