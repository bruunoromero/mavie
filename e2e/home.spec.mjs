// What the home says and offers in each situation, from what is stored to the screen.
import { FRIDAY, THURSDAY, expect, test } from "./mavie.mjs";

const slot = (slot) => ({ answers: { [FRIDAY]: { slot } } });
const tiny = (tiny) => ({ ...slot("lunch"), set_off: { day: FRIDAY, at: "2026-12-25T16:00:00Z", tiny } });
/** As long as a name can be, and with nowhere to break it. */
const LONG = "Pneumoultramicroscopicossilicovulcanoconiotico".padEnd(60, "o");
const start = { check_ins: [{ habit: "movement", day: FRIDAY }] };

const SITUATIONS = [
  ["question in the morning", `${FRIDAY} 09:00`, {}, "Bom dia! Quando a gente se mexe hoje?", ["11:00 Antes", "13:00 Almoço", "19:00 Depois", "Hoje não", "Vou ao escritório", "Já comecei"]],
  ["question with a slot gone", `${FRIDAY} 12:00`, {}, "Quando a gente se mexe hoje?", ["13:00 Almoço", "19:00 Depois", "Hoje não", "Vou ao escritório", "Já comecei"]],
  ["slot ahead", `${FRIDAY} 09:00`, slot("lunch"), "Combinado: às 13:00", ["Mudar o horário", "Já quero ir"]],
  ["slot about to come", `${FRIDAY} 12:50`, slot("lunch"), "Está quase na hora!", ["Tô indo", "Não dá agora"]],
  ["slot come", `${FRIDAY} 14:00`, slot("lunch"), "Chegou a nossa hora!", ["Tô indo", "Não dá agora"]],
  ["on the way", `${FRIDAY} 14:00`, { ...slot("lunch"), set_off: { day: FRIDAY, at: "2026-12-25T16:00:00Z" } }, "Me avisa quando chegar.", ["Cheguei", "Não dá agora"]],
  ["episode", `${FRIDAY} 14:00`, { ...tiny("treadmill_episode"), anime: { name: LONG, next_episode: 1234 } }, `${LONG}, episódio 1234`, ["Comecei", "Próximo episódio", "Trocar de anime", "Não dá agora"]],
  ["episode of an unknown anime", `${FRIDAY} 14:00`, tiny("treadmill_episode"), "Um episódio na esteira.", ["Comecei", "Escolher o anime", "Não dá agora"]],
  ["ten minutes at home", `${FRIDAY} 22:00`, tiny("at_home"), "10 minutos, aqui mesmo.", ["Comecei", "Não dá agora"]],
  ["Home Day without a slot", `${THURSDAY} 19:20`, { days: { [THURSDAY]: "home" }, home_since: `${THURSDAY}T19:10:00` }, "Bora se mexer hoje?", ["Comecei", "Vou ao escritório"]],
  ["skipped", `${FRIDAY} 14:00`, { answers: { [FRIDAY]: "skip" } }, "Tudo bem, hoje não.", ["Mudei de ideia", "Já comecei"]],
  ["Office Day", `${THURSDAY} 14:00`, {}, "Hoje é dia de escritório.", ["Hoje estou em casa", "Já comecei"]],
  ["in a meeting", `${FRIDAY} 14:00`, { ...slot("lunch"), meeting: { day: FRIDAY, slot: "lunch", told_at: "2026-12-25T16:50:00Z" } }, "Boa reunião!", ["Já terminou", "Já comecei"]],
  ["night", `${FRIDAY} 21:00`, slot("lunch"), "Boa noite!", ["Comecei"]],
  ["started", `${FRIDAY} 14:00`, start, "Você começou!", ["Desfazer"]],
];

for (const [name, time, state, title, actions] of SITUATIONS) {
  test(name, async ({ mavie }) => {
    await mavie.setUp(time, state);
    const page = await mavie.open();
    await mavie.says(title);
    await mavie.offers(actions);
    await expect(mavie.bottle("0 de 2")).toBeVisible();

    // On the smallest iPhone, and with the largest text it is made for.
    await page.setViewportSize({ width: 375, height: 667 });
    for (const size of ["100%", "150%"]) {
      await page.evaluate((size) => (document.documentElement.style.fontSize = size), size);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(375);
      for (const button of [...(await mavie.actions.all()), mavie.bottle("0 de 2")]) {
        // Layout size: an entrance or a press may scale it for a moment.
        const [width, height] = await button.evaluate((it) => [it.offsetWidth, it.offsetHeight]);
        expect(Math.min(width, height), await button.innerText()).toBeGreaterThanOrEqual(44);
      }
      const [action, bottle] = await Promise.all([mavie.actions.last(), mavie.foot].map((it) => it.boundingBox()));
      expect(bottle.y).toBeGreaterThanOrEqual(action.y + action.height);
    }
  });
}

test("a day is planned, changed, skipped and started", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open();
  await mavie.tap("13:00 Almoço");
  await mavie.says("Combinado: às 13:00");
  await page.reload();
  await mavie.says("Combinado: às 13:00");

  await mavie.tap("Mudar o horário");
  await mavie.says("Qual horário fica melhor?");
  expect((await mavie.screen()).answer).toEqual({ slot: "lunch" });
  await mavie.tap("19:00 Depois");
  await mavie.says("Combinado: às 19:00");

  await mavie.tap("Mudar o horário");
  await mavie.tap("Vou ao escritório");
  await mavie.says("Hoje é dia de escritório.");
  await mavie.tap("Hoje estou em casa");
  await mavie.says("Combinado: às 19:00");

  await mavie.tap("Mudar o horário");
  await mavie.tap("Hoje não");
  await mavie.says("Tudo bem, hoje não.");
  await mavie.tap("Já comecei");
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect((await mavie.screen()).checked_in).toBe(true);
  await page.reload();
  await mavie.tap("Desfazer");
  await mavie.says("Tudo bem, hoje não.");
  await mavie.tap("Mudei de ideia");
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
});

test("a start counts before the question has an answer, and opens a flower of the week", async ({ mavie }) => {
  // On Monday and Wednesday.
  const before = ["2026-12-21", "2026-12-23"].map((day) => ({ habit: "movement", day }));
  await mavie.setUp(`${FRIDAY} 09:00`, { check_ins: before });
  const page = await mavie.open();
  const flowers = (name) => expect(mavie.main.getByRole("img", { name, exact: true })).toBeVisible();
  await flowers("Duas flores abertas nesta semana");
  await mavie.tap("Já comecei");
  await expect(mavie.main.getByText("A terceira flor abriu. Semana feita!")).toBeVisible();
  await flowers("Três flores abertas nesta semana. Semana feita!");
  expect((await mavie.screen()).checked_in).toBe(true);
  // Neither the question nor a nudge comes any more that day.
  const { morning_push, nudges } = await mavie.state();
  expect(new Date(morning_push.planned).getTime()).toBeGreaterThan(Date.parse("2026-12-26T03:00:00Z"));
  expect(JSON.stringify(nudges)).not.toContain("2026-12-25T");
  await page.reload();
  await mavie.tap("Desfazer");
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
  await flowers("Duas flores abertas nesta semana");
});

test("a day is flipped in the settings", async ({ mavie }) => {
  await mavie.setUp(`${THURSDAY} 12:00`);
  await mavie.open();
  await mavie.tap("Ajustes");
  await mavie.main.getByRole("button", { name: "Sexta, 25/12 Em casa" }).tap();
  await expect(mavie.main.getByRole("button", { name: "Sexta, 25/12 No escritório" })).toBeVisible();
  await mavie.tap("Fechar");
  await mavie.says("Hoje é dia de escritório.");
  await mavie.passUntil(`${FRIDAY} 12:00`);
  await mavie.says("Hoje é dia de escritório.");
});

test("an open app moves on by itself, also with the backend out of reach", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 10:59`);
  const page = await mavie.open();
  await expect(mavie.button("11:00 Antes")).toBeVisible();
  await page.route("**/api/**", (route) => route.abort());
  await mavie.passInApp(`${FRIDAY} 11:01`);
  await expect(mavie.button("11:00 Antes")).toBeHidden();
  await expect(mavie.button("13:00 Almoço")).toBeVisible();
  await mavie.passInApp(`${FRIDAY} 19:01`);
  await mavie.says("Chegou a nossa hora!");
  await mavie.passInApp(`${FRIDAY} 20:01`);
  await mavie.says("Boa noite!");
});
