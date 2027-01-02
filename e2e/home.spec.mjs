// What the home says and offers in each situation, from what is stored to the screen.
import { FRIDAY, LATER, TEXT_SIZES, THURSDAY, expect, movesAt, show, test } from "./mavie.mjs";
import { readFileSync } from "node:fs";

const running = { workouts: [{ id: 1, day: FRIDAY, started: "2026-12-25T16:00:00Z", day_ends: "2026-12-26T07:00:00Z" }] };
const moved = { check_ins: [{ habit: "movement", day: FRIDAY }] };

const SITUATIONS = [
  ["Movement Day before its time", `${FRIDAY} 09:00`, {}, "Combinado: às 19:00", ["Mudar hoje", "Começar agora"], ["Mudar hoje", "Já me mexi"]],
  ["time about to come", `${FRIDAY} 12:50`, movesAt("13:00"), "Está quase na hora!", ["Começar", "Não dá agora"], ["Começar", "Já me mexi"]],
  ["time come", `${FRIDAY} 14:00`, movesAt("13:00"), "Chegou a nossa hora!", ["Começar", "Não dá agora"]],
  ["Comeback", `${FRIDAY} 09:00`, { remembers_since: "2026-12-18" }, "Que bom te ver!", ["Começar", "Mudar hoje"], ["Mudar hoje", "Já me mexi"]],
  ["free day", `${THURSDAY} 14:00`, {}, "Hoje não tem nada marcado.", ["Quero me mexer hoje", "Começar agora"], ["Começar agora", "Já me mexi"]],
  ["free day without a time left", `${THURSDAY} 19:29`, { settings: { silence: { from: "19:30:00", until: "10:30:00" } } }, "Hoje não tem nada marcado.", ["Começar agora"], ["Começar agora", "Já me mexi"]],
  ["days still to say", `${FRIDAY} 14:00`, { knows_week: false }, "Em que dias a gente se mexe?", null, ["Começar agora", "Já me mexi"]],
  ["skipped", `${FRIDAY} 14:00`, { skips: { [FRIDAY]: true } }, "Tudo bem, hoje não.", ["Mudei de ideia", "Começar agora"], ["Começar agora", "Já me mexi"]],
  ["later", `${FRIDAY} 14:00`, { ...movesAt("13:00"), later: { day: FRIDAY, told_at: "2026-12-25T16:50:00Z", first_nudge: null } }, "Combinado!", ["Mudar hoje", "Começar agora"], ["Mudar hoje", "Já me mexi"]],
  ["night", `${FRIDAY} 21:00`, {}, "Boa noite!", ["Começar"], ["Começar", "Já me mexi"]],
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
      if (actions) await mavie.offers(actions);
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

test("changing today sends nothing by itself, and leads back or to an answer", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open();
  const planned = "Combinado: às 19:00";
  await mavie.says(planned);
  let sent = 0;
  await page.route("**/api/actions", (route) => ((sent += 1), route.continue()));
  await mavie.tap("Mudar hoje");
  await mavie.says("O que muda hoje?");
  await mavie.offers(["Usar assim", "Hoje não", "Já me mexi"]);
  await expect(mavie.button("Voltar")).toBeVisible();
  await expect(mavie.time).toHaveValue("19:00");
  for (const size of TEXT_SIZES) {
    await mavie.useSmallestPhone(size);
    await mavie.fits();
  }
  // What was typed and not used is gone.
  await mavie.time.fill("18:00");
  await mavie.tap("Voltar");
  await mavie.says(planned);
  await mavie.tap("Mudar hoje");
  await expect(mavie.time).toHaveValue("19:00");
  expect(sent).toBe(0);
  // The time it has already leads back, also with the field still open, and takes back a skip from
  // another device.
  await mavie.act("skip");
  await mavie.time.focus();
  await mavie.button("Usar assim").evaluate((it) => it.click());
  await mavie.says(planned);
  await expect.poll(async () => (await mavie.screen()).skipped).toBe(false);

  // A tapped push leads to the day itself.
  await mavie.tap("Mudar hoje");
  await mavie.tapPush("home");
  await mavie.says(planned);
  // So does another situation.
  await mavie.tap("Mudar hoje");
  await mavie.passUntil(`${FRIDAY} 18:46`);
  await mavie.says("Está quase na hora!");
});

test("VoiceOver hears what takes the place of a tapped answer", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 12:46`, movesAt("13:00"));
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
  await mavie.tap("Mudar hoje");
  await hears("O que muda hoje? Eu me ajeito.");
  await mavie.time.fill("19:00");
  await mavie.tap("Usar assim");
  await hears("Combinado: às 19:00 Até lá, o dia é seu.");
  await mavie.tap("Mudar hoje");
  await mavie.tap("Hoje não");
  await hears("Tudo bem, hoje não. Amanhã é outro dia.");
});

test("a day gets another time, is skipped and taken back", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open();
  await mavie.tap("Mudar hoje");
  // Silence lasts until 10:30, and one tap takes what works.
  await mavie.time.fill("10:00");
  await mavie.tap("Usar assim");
  await expect(mavie.objection).toContainText("Às 10:00 eu ainda estou em silêncio. Que tal às 10:30?");
  await mavie.fits();
  await mavie.tap("Deixar como está");
  await expect(mavie.objection).toHaveCount(0);
  await expect(mavie.time).toHaveValue("19:00");
  await mavie.time.fill("10:00");
  await mavie.tap("Usar assim");

  // What was picked stays when it can't be saved.
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Pode ser");
  await mavie.says("Não consegui salvar.");
  await expect(mavie.time).toHaveValue("10:30");
  await page.unroute("**/api/actions");
  await mavie.tap("Usar assim");
  await mavie.says("Combinado: às 10:30");
  await page.reload();
  await mavie.says("Combinado: às 10:30");

  await mavie.tap("Mudar hoje");
  await mavie.tap("Hoje não");
  await mavie.says("Tudo bem, hoje não.");
  await mavie.checkIn("Começar agora");
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect((await mavie.screen()).checked_in).toBe(true);
  await page.reload();
  await mavie.tap("Desfazer");
  await mavie.says("Tudo bem, hoje não.");
  await mavie.tap("Mudei de ideia");
  await mavie.says("Combinado: às 10:30");
});

test("an answer about today's time waits for a screen that is still loading", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open();
  await mavie.tap("Mudar hoje");
  await mavie.time.fill("10:00");
  await mavie.tap("Usar assim");
  await expect(mavie.objection).toBeVisible();
  let load;
  await mavie.context.route("**/api/screen", (route) => (load = route), { times: 1 });
  await show(page, false);
  await show(page, true);
  await expect.poll(() => load).toBeTruthy();
  await mavie.tap("Pode ser");
  await expect(mavie.objection).toBeVisible();
  await load.continue();
  await expect(mavie.button("Usar assim")).toBeEnabled();
  await mavie.tap("Pode ser");
  await mavie.says("Combinado: às 10:30");
});

test("a free day gets a time", async ({ mavie }) => {
  await mavie.setUp(`${THURSDAY} 12:00`);
  await mavie.open();
  await mavie.says("Hoje não tem nada marcado.");
  await mavie.tap("Quero me mexer hoje");
  await mavie.says("Que horas a gente se mexe?");
  await mavie.offers(["Usar assim"]);
  await expect(mavie.time).toHaveValue("19:00");
  for (const size of TEXT_SIZES) {
    await mavie.useSmallestPhone(size);
    await mavie.fits();
  }
  await mavie.tap("Voltar");
  await mavie.says("Hoje não tem nada marcado.");
  await mavie.tap("Quero me mexer hoje");
  await mavie.time.fill("16:00");
  await mavie.tap("Usar assim");
  await mavie.says("Combinado: às 16:00");
});

const before = JSON.parse(readFileSync(new URL("../rules/tests/stored_before.json", import.meta.url)));

test("an owner from before is asked for their days once, and keeps everything else", async ({ mavie }) => {
  const { at, state } = before.planned;
  await mavie.setUp(at);
  await mavie.ask("/api/debug/setup", { state });
  const page = await mavie.open();
  await mavie.says("Em que dias a gente se mexe?");
  await expect(mavie.button("Segunda, 18:00")).toBeVisible();
  for (const size of TEXT_SIZES) {
    await mavie.useSmallestPhone(size);
    await mavie.fits();
  }
  await page.evaluate(() => (document.documentElement.style.fontSize = ""));
  // A change alone answers nothing.
  await mavie.tap("Sexta, 18:00");
  await mavie.main.locator("input[type=time]").fill("17:00");
  await mavie.tap("Sábado, Livre");
  await mavie.button("Sexta, 17:00").waitFor();
  await page.reload();
  await mavie.says("Em que dias a gente se mexe?");
  await mavie.tap("Usar assim");
  await mavie.says("Combinado: às 17:00");
  await page.reload();
  await mavie.says("Combinado: às 17:00");
  const { fuel, settings } = await mavie.screen();
  expect([fuel.length, settings.water_target, settings.note_in_every_nudge]).toEqual([2, 3, true]);
});

test("a check-in counts before the time, and opens a flower of the week", async ({ mavie }) => {
  // On Monday and Wednesday.
  const before = ["2026-12-21", "2026-12-23"].map((day) => ({ habit: "movement", day }));
  await mavie.setUp(`${FRIDAY} 09:00`, { check_ins: before });
  const page = await mavie.open();
  const flowers = (name) => expect(mavie.main.getByRole("img", { name, exact: true })).toBeVisible();
  await flowers("Duas flores abertas nesta semana");
  await mavie.tap("Mudar hoje");
  await mavie.tap("Já me mexi");
  await expect(mavie.main.getByText("A terceira flor da semana abriu.", { exact: true })).toBeVisible();
  await flowers("Três flores abertas nesta semana");
  expect((await mavie.screen()).checked_in).toBe(true);
  // No nudge comes any more that day.
  const { nudges } = await mavie.state();
  expect(JSON.stringify(nudges)).not.toContain("2026-12-25T");
  await page.reload();
  await mavie.tap("Desfazer");
  await mavie.says("Combinado: às 19:00");
  await flowers("Duas flores abertas nesta semana");
});

test("an open app moves on by itself, also with the backend out of reach", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:44`);
  const page = await mavie.open();
  await mavie.says("Combinado: às 19:00");
  await page.route("**/api/**", (route) => route.abort());
  await mavie.passInApp(`${FRIDAY} 18:46`);
  await mavie.says("Está quase na hora!");
  await mavie.passInApp(`${FRIDAY} 19:01`);
  await mavie.says("Chegou a nossa hora!");
  await mavie.passInApp(`${FRIDAY} 20:01`);
  await mavie.says("Boa noite!");
});
