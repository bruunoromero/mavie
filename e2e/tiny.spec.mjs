// The Tiny Version: one suggestion of something smaller, in place of the way there.
import { AFTER_WORK, ENOUGH, EPISODE_OR_AT_HOME, FRIDAY, SMALLER, expect, movingAt, test } from "./mavie.mjs";

/** What the home shows below the title. The tests of the rules have all choices of places. */
const SUGGESTIONS = [
  ["Na esteira com um episódio, ou em casa.", "gym", "treadmill", "home", "outside"],
  ["Na esteira com um episódio, ou na rua.", "treadmill", "outside"],
  ["Na esteira, com um episódio.", "treadmill"],
  ["Em casa ou na rua, no seu ritmo.", "home", "outside"],
  ["Em casa mesmo, do jeito que der.", "home"],
  ["Na rua, no seu passo.", "outside"],
  ["Na academia, só o que der vontade.", "gym"],
];

test("something smaller is one tap, saved at once, and ends in a check-in", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  const page = await mavie.open();
  await mavie.shrink();
  // iPhones may close the app on the way down.
  await page.reload();
  await mavie.suggests(EPISODE_OR_AT_HOME);
  await mavie.passUntil(`${FRIDAY} 22:00`);
  await mavie.suggests(EPISODE_OR_AT_HOME);
  await mavie.tap("Comecei");
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect(await mavie.screen()).toMatchObject({ checked_in: true, days_moved: 1 });
  // Without the celebration, whose end takes the next tap.
  await page.reload();
  await mavie.tap("Desfazer");
  await mavie.suggests(EPISODE_OR_AT_HOME);
});

test("it can be taken back to the step where the owner was", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  const page = await mavie.open();
  await mavie.shrink();
  await mavie.tap("Voltar");
  await mavie.says("Está quase na hora!");
  await mavie.offers(["Tô indo", "Não dá agora"]);
  await expect.poll(async () => (await mavie.state()).set_off).toBeNull();

  await mavie.tap("Tô indo");
  await mavie.shrink();
  await page.reload();
  await mavie.tap("Voltar");
  await mavie.says("Me avisa quando chegar.");
  await page.reload();
  await mavie.says("Me avisa quando chegar.");
  await mavie.tap("Cheguei");
  await expect(mavie.button("Desfazer")).toBeVisible();
});

test("neither way is shown as taken if it isn't saved", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  const page = await mavie.open();
  await mavie.tap("Não dá agora");
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap(SMALLER);
  await mavie.says("Não consegui salvar.");
  await page.unroute("**/api/actions");
  await mavie.tap(SMALLER);
  await mavie.suggests(EPISODE_OR_AT_HOME);

  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Voltar");
  await mavie.says("Não consegui salvar.");
  await mavie.offers(["Comecei", "Voltar"]);
  await page.unroute("**/api/actions");
  await mavie.tap("Voltar");
  await mavie.says("Está quase na hora!");
});

test("a way back tapped after a check-in on another device leaves that alone", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  await mavie.open();
  await mavie.shrink();
  await mavie.act({ check_in: "movement" });
  await mavie.tap("Voltar");
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect((await mavie.screen()).checked_in).toBe(true);
});

test("VoiceOver hears the suggestion, and the step that the way back leads to", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:50`, AFTER_WORK);
  const page = await mavie.open();
  await mavie.shrink();
  const spoken = page.getByRole("status").first();
  await expect(spoken).toHaveText(`${ENOUGH} ${EPISODE_OR_AT_HOME}`);
  await mavie.tap("Voltar");
  await expect(spoken).toHaveText("Está quase na hora! Levanta, calça o tênis e vem.");
});

test("the suggestion names only places that are ticked", async ({ mavie }) => {
  const small = { ...AFTER_WORK, set_off: { day: FRIDAY, at: "2026-12-25T21:50:00Z", tiny: "suggested" } };
  let page;
  for (const [words, ...places] of SUGGESTIONS) {
    await mavie.setUp(`${FRIDAY} 18:55`, { ...small, ...movingAt(...places) });
    if (page) await page.reload();
    else page = await mavie.open();
    await mavie.suggests(words);
  }
});

test("the address of the page that is gone leads to the home", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open("/anime");
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
  await expect(mavie.foot).toBeVisible();
});
