// What the home says and offers in each situation, from what is stored to the screen.
import { FRIDAY, LATER, TEXT_SIZES, THURSDAY, expect, test } from "./mavie.mjs";

const slot = (slot) => ({ answers: { [FRIDAY]: { slot } } });
const tiny = { ...slot("lunch"), tiny: { day: FRIDAY, at: "2026-12-25T16:00:00Z" } };
const running = { workouts: [{ id: 1, day: FRIDAY, started: "2026-12-25T16:00:00Z", day_ends: "2026-12-26T07:00:00Z" }] };
const moved = { check_ins: [{ habit: "movement", day: FRIDAY }] };

const SITUATIONS = [
  ["question in the morning", `${FRIDAY} 09:00`, {}, "Bom dia! Quando a gente se mexe hoje?", ["11:00 Antes", "13:00 Almoço", "19:00 Depois", "Hoje é diferente"], ["Hoje é diferente", "Já me mexi"]],
  ["question with a slot gone", `${FRIDAY} 12:00`, {}, "Quando a gente se mexe hoje?", ["13:00 Almoço", "19:00 Depois", "Hoje é diferente"]],
  ["slot ahead", `${FRIDAY} 09:00`, slot("lunch"), "Combinado: às 13:00", ["Mudar o horário", "Começar agora"], ["Começar agora", "Já me mexi"]],
  ["slot about to come", `${FRIDAY} 12:50`, slot("lunch"), "Está quase na hora!", ["Começar", "Não dá agora"], ["Começar", "Já me mexi"]],
  ["slot come", `${FRIDAY} 14:00`, slot("lunch"), "Chegou a nossa hora!", ["Começar", "Não dá agora"]],
  ["something smaller", `${FRIDAY} 14:00`, tiny, "10 minutos bastam.", ["Começar"], ["Começar", "Já me mexi"]],
  ["Comeback", `${FRIDAY} 09:00`, { remembers_since: "2026-12-18" }, "Que bom te ver!", ["Começar", "Hoje é diferente"], ["Começar", "Já me mexi"]],
  ["Home Day without a slot", `${THURSDAY} 19:20`, { days: { [THURSDAY]: "home" }, home_since: `${THURSDAY}T19:10:00` }, "Bora se mexer hoje?", ["Começar", "Vou ao escritório"], ["Começar", "Já me mexi"]],
  ["skipped", `${FRIDAY} 14:00`, { answers: { [FRIDAY]: "skip" } }, "Tudo bem, hoje não.", ["Mudei de ideia", "Começar agora"], ["Começar agora", "Já me mexi"]],
  ["Office Day", `${THURSDAY} 14:00`, {}, "Hoje é dia de escritório.", ["Hoje estou em casa", "Começar agora"], ["Começar agora", "Já me mexi"]],
  ["later", `${FRIDAY} 14:00`, { ...slot("lunch"), later: { day: FRIDAY, slot: "lunch", told_at: "2026-12-25T16:50:00Z" } }, "Combinado!", ["Mudar o horário", "Começar agora"], ["Começar agora", "Já me mexi"]],
  ["night", `${FRIDAY} 21:00`, slot("lunch"), "Boa noite!", ["Começar"], ["Começar", "Já me mexi"]],
  ["Workout", `${FRIDAY} 14:00`, running, "Treino rolando", ["Continuar"]],
  ["moved", `${FRIDAY} 14:00`, moved, "Você se mexeu!", ["Desfazer", "Começar agora"]],
];

const half = Math.ceil(SITUATIONS.length / 2);
for (const [part, group] of [["first", SITUATIONS.slice(0, half)], ["rest", SITUATIONS.slice(half)]]) {
  test(`every situation fits and a check-in is at most two taps away (${part})`, async ({ mavie }) => {
    let page;
    for (const [name, time, state, title, actions, taps] of group) {
      await mavie.setUp(time, state);
      if (!page) {
        page = await mavie.open();
      } else {
        await page.clock.setSystemTime(mavie.now);
        await page.reload();
      }
      await mavie.says(title);
      await mavie.offers(actions);
      await expect(mavie.bottle("0 de 2"), name).toBeVisible();

      for (const size of TEXT_SIZES) {
        await mavie.useSmallestPhone(size);
        await mavie.fits();
        const [action, bottle] = await Promise.all([mavie.actions.last(), mavie.foot].map((it) => it.boundingBox()));
        expect(bottle.y, `${name} at ${size}`).toBeGreaterThanOrEqual(action.y + action.height);
      }

      await page.setViewportSize({ width: 393, height: 852 });
      if (taps) {
        expect(taps.length, name).toBeLessThanOrEqual(2);
        await page.evaluate(() => (document.documentElement.style.fontSize = "100%"));
        for (const tap of taps) await mavie.tap(tap);
        await expect(mavie.button("Desfazer"), name).toBeVisible();
        expect((await mavie.screen()).checked_in, name).toBe(true);
      }
    }
  });
}

test("a different day sends nothing by itself, and leads back or to an answer", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open();
  const question = "Bom dia! Quando a gente se mexe hoje?";
  await mavie.says(question);
  let sent = 0;
  await page.route("**/api/actions", (route) => ((sent += 1), route.continue()));
  await mavie.tap("Hoje é diferente");
  await mavie.says("Como é hoje?");
  await mavie.offers(["Hoje não", "Escritório", "Já me mexi", "Começar agora"]);
  await expect(mavie.button("Voltar")).toBeVisible();
  for (const size of TEXT_SIZES) {
    await mavie.useSmallestPhone(size);
    await mavie.fits();
  }
  await mavie.tap("Voltar");
  await mavie.says(question);
  expect(sent).toBe(0);

  // A tapped push leads to the question itself.
  await mavie.tap("Hoje é diferente");
  await mavie.tapPush("home");
  await mavie.says(question);
  // So does another situation.
  await mavie.tap("Hoje é diferente");
  await mavie.passUntil(`${FRIDAY} 18:46`);
  await mavie.says("Está quase na hora!");
});

test("VoiceOver hears what takes the place of a tapped answer", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 12:46`, slot("lunch"));
  const page = await mavie.open();
  const hears = (words) => expect(mavie.main.getByRole("status").first()).toHaveText(words);
  await mavie.says("Está quase na hora!");
  // That was there from the start.
  await hears("");
  await mavie.tap("Não dá agora");
  await hears("Sem problema. O que fica melhor?");
  await mavie.tap("Voltar");
  await hears("Está quase na hora! Levanta, calça o tênis e vem.");
  await mavie.tap("Não dá agora");
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap(LATER);
  await mavie.says("Não consegui salvar.");
  // As an alert, and only once.
  await expect(mavie.main.getByRole("alert")).toContainText("Não consegui salvar.");
  await hears("");
  await page.unroute("**/api/actions");
  await mavie.tap(LATER);
  await hears("Combinado! Quando der, me avisa aqui.");
  await mavie.tap("Mudar o horário");
  await hears("Qual horário fica melhor? Dá para mudar depois.");
  await mavie.tap("19:00 Depois");
  await hears("Combinado: às 19:00 Até lá, o dia é seu.");
  await mavie.tap("Mudar o horário");
  await mavie.tap("Hoje é diferente");
  await hears("Como é hoje? Eu me ajeito.");
  await mavie.tap("Hoje não");
  await hears("Tudo bem, hoje não. Amanhã é outro dia.");
});

test("a day is planned, changed, skipped and moved on", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open();
  await mavie.tap("13:00 Almoço");
  await mavie.says("Combinado: às 13:00");
  await page.reload();
  await mavie.says("Combinado: às 13:00");

  await mavie.tap("Mudar o horário");
  await mavie.says("Qual horário fica melhor?");
  const times = ["11:00 Antes", "13:00 Almoço", "19:00 Depois", "Hoje é diferente"];
  await mavie.offers(times);
  // The current one says so, not by its colour alone, and leads back.
  const current = mavie.main.locator("[aria-current]");
  await expect(current).toHaveAccessibleName("13:00 Almoço");
  await expect(current.locator("svg")).toBeVisible();
  await mavie.tap("Hoje é diferente");
  await mavie.says("Como é hoje?");
  await mavie.tap("Voltar");
  await mavie.offers(times);
  const before = await mavie.state();
  await mavie.tap("13:00 Almoço");
  await mavie.says("Combinado: às 13:00");
  expect(await mavie.state()).toEqual(before);
  await mavie.tap("Mudar o horário");
  await mavie.tap("19:00 Depois");
  await mavie.says("Combinado: às 19:00");

  await mavie.tap("Mudar o horário");
  await mavie.tap("Hoje é diferente");
  await mavie.tap("Escritório");
  await mavie.says("Hoje é dia de escritório.");
  await mavie.tap("Hoje estou em casa");
  await mavie.says("Combinado: às 19:00");

  await mavie.tap("Mudar o horário");
  await mavie.tap("Hoje é diferente");
  await mavie.tap("Hoje não");
  await mavie.says("Tudo bem, hoje não.");
  await mavie.checkIn("Começar agora");
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect((await mavie.screen()).checked_in).toBe(true);
  await page.reload();
  await mavie.tap("Desfazer");
  await mavie.says("Tudo bem, hoje não.");
  await mavie.tap("Mudei de ideia");
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
});

test("a check-in counts before the question has an answer, and opens a flower of the week", async ({ mavie }) => {
  // On Monday and Wednesday.
  const before = ["2026-12-21", "2026-12-23"].map((day) => ({ habit: "movement", day }));
  await mavie.setUp(`${FRIDAY} 09:00`, { check_ins: before });
  const page = await mavie.open();
  const flowers = (name) => expect(mavie.main.getByRole("img", { name, exact: true })).toBeVisible();
  await flowers("Duas flores abertas nesta semana");
  await mavie.tap("Hoje é diferente");
  await mavie.tap("Já me mexi");
  await expect(mavie.main.getByText("A terceira flor abriu. Semana feita!", { exact: true })).toBeVisible();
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
  const friday = mavie.main.getByLabel("Sexta, 25/12", { exact: true });
  await expect(friday).toHaveValue("home");
  await friday.selectOption({ label: "No escritório" });
  await expect(friday).toHaveValue("office");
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
