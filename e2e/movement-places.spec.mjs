// Where the owner moves: the switches in the settings, and what the home suggests by them.
import { FRIDAY, TEXT_SIZES, TINY, expect, movingAt, test } from "./mavie.mjs";
import { shownByPhone } from "./push-service.mjs";

const PLACES = ["Academia", "Esteira", "Em casa", "Na rua"];
const LAST_ONE = "Um lugar precisa ficar, para a gente ter onde se mexer.";

const areOn = (mavie, names) =>
  expect
    .poll(async () => {
      const on = PLACES.map(async (name) => (await mavie.switch(name).getAttribute("aria-checked")) === "true");
      const isOn = await Promise.all(on);
      return PLACES.filter((_, index) => isOn[index]);
    })
    .toEqual(names);
const storedPlaces = async (mavie) => (await mavie.settings()).movement_places;

test("the switches say where, and the home suggests what fits", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, { remembers_since: "2026-12-18" });
  const page = await mavie.open();
  await mavie.suggests(TINY);
  await mavie.tap("Ajustes");
  await areOn(mavie, ["Academia", "Esteira", "Em casa"]);
  // Faster than they are saved.
  await mavie.savesSlowly();
  await mavie.switch("Na rua").tap();
  await mavie.switch("Esteira").tap();
  await areOn(mavie, ["Academia", "Em casa", "Na rua"]);
  await expect(mavie.objection).toHaveCount(0);
  await page.unroute("**/api/actions");

  await page.reload();
  await areOn(mavie, ["Academia", "Em casa", "Na rua"]);
  await mavie.tap("Fechar");
  // It names no place that is off.
  await mavie.suggests("10 minutos bastam. Em casa ou na rua, no seu ritmo.");
});

test("the last place stays on, and Mavie says why", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open("/settings");
  // All at once: the last of them finds none beside it.
  for (const name of ["Academia", "Esteira", "Em casa"]) await mavie.switch(name).tap();
  await expect(mavie.objection).toHaveText(LAST_ONE);
  await areOn(mavie, ["Em casa"]);
  expect(await storedPlaces(mavie)).toEqual({ gym: false, treadmill: false, home: true, outside: false });

  await mavie.switch("Na rua").tap();
  await expect(mavie.objection).toHaveCount(0);
  await mavie.switch("Em casa").tap();
  await areOn(mavie, ["Na rua"]);
  await expect(mavie.objection).toHaveCount(0);
});

test("a place that isn't saved is not shown as on", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open("/settings");
  await areOn(mavie, ["Academia", "Esteira", "Em casa"]);
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.switch("Na rua").tap();
  await expect(mavie.main.getByText("Não consegui salvar.")).toBeVisible();
  await areOn(mavie, ["Academia", "Esteira", "Em casa"]);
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

test("pushes speak only of ticked places", async ({ mavie, pushService, browserName }) => {
  test.skip(browserName === "webkit", "push delivery is checked in Chromium");
  // The next ones are about the street and the treadmill.
  const wordings = { own: { nudge_after: 7, nudge_last: 2 } };
  const state = { answers: { [FRIDAY]: { slot: "lunch" } }, wordings };
  await mavie.setUp(`${FRIDAY} 09:00`, state);
  await mavie.open("/settings");
  await subscribe(mavie, pushService);
  for (const switched of ["Na rua", "Academia", "Esteira", "Em casa"]) await mavie.switch(switched).tap();
  await areOn(mavie, ["Na rua"]);
  await expect.poll(async () => (await storedPlaces(mavie)).home).toBe(false);
  expect(pushService.pushes).toEqual([]);

  for (const time of ["12:45", "12:55", "13:05", "13:15"]) await mavie.setUp(`${FRIDAY} ${time}`);
  const shown = pushService.texts.map(shownByPhone).map(({ title, body }) => `${title} ${body}`);
  expect(shown).toHaveLength(4);
  expect(shown.slice(2)).toEqual([
    "Vamos dar uma volta? É só abrir a porta e andar.",
    "Dá para ir pequeno hoje. O mais fácil já conta. Vem?",
  ]);
});

test("the switches fit the smallest iPhone with normal and large text", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, movingAt("treadmill", "home", "outside"));
  await mavie.open("/settings");
  for (const name of ["Esteira", "Em casa", "Na rua"]) await mavie.switch(name).tap();
  await expect(mavie.objection).toHaveText(LAST_ONE);
  await mavie.pageRests();
  for (const textSize of TEXT_SIZES) {
    await mavie.useSmallestPhone(textSize);
    await mavie.fits();
  }
});
