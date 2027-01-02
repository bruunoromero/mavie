// What the owner can set: when the owner moves, when Mavie speaks, and the target for water.
import { FRIDAY, TEXT_SIZES, expect, isUpdated, openBeforeUpdate, show, test } from "./mavie.mjs";

/** Not the switch of a day, which has the same name. */
const field = (mavie, name) => mavie.main.locator("input, select").and(mavie.main.getByLabel(name, { exact: true }));

/** The row below the circles of the week. */
const card = (mavie) => mavie.main.locator(".list-row").first();

/** As on a phone: the time is saved when its field is left. */
const enter = async (mavie, name, value) => {
  await field(mavie, name).fill(value);
  await field(mavie, name).blur();
};

const weekOf = async (mavie) => (await mavie.settings()).week.map((it) => it.at?.slice(0, 5) ?? "-").join(" ");

test("the week is changed on its card, and the home and the settings follow", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  await mavie.openTimes();
  await expect(mavie.main.getByText("4 dias por semana.")).toBeVisible();
  // The selected day and a Movement Day are two things, and VoiceOver hears both.
  await expect(mavie.button("Segunda, Livre")).toHaveAttribute("aria-pressed", "true");
  await mavie.tap("Sexta, 19:00");
  await expect(mavie.button("Sexta, 19:00")).toHaveAttribute("aria-pressed", "true");
  await expect(mavie.button("Segunda, Livre")).toHaveAttribute("aria-pressed", "false");
  await card(mavie).locator("input").fill("17:30");
  // Another day is tapped with the field still open.
  await mavie.button("Domingo, 19:00").evaluate((it) => it.click());
  await expect(mavie.button("Sexta, 17:30")).toBeVisible();
  const sunday = card(mavie).getByRole("switch", { name: "Domingo" });
  await sunday.tap();
  await expect(mavie.button("Domingo, Livre")).toBeVisible();
  await expect(sunday).toBeFocused();
  await expect.poll(() => weekOf(mavie)).toBe("- 19:00 - - 17:30 19:00 -");
  await expect(mavie.main.getByText("3 dias por semana.")).toBeVisible();

  // The last one stays.
  await mavie.act({ set: { weekday: { weekday: "tuesday", at: null } } });
  await mavie.act({ set: { weekday: { weekday: "saturday", at: null } } });
  await mavie.page.reload();
  await mavie.tap("Sexta, 17:30");
  await card(mavie).getByRole("switch", { name: "Sexta" }).tap();
  await expect(mavie.objection).toContainText("Preciso de pelo menos um dia por semana.");
  await expect(mavie.button("Sexta, 17:30")).toBeVisible();
  await mavie.tap("Deixar como está");
  await mavie.tap("Voltar");
  await expect(mavie.button("Para se mexer Sex")).toBeVisible();
  await mavie.tap("Fechar");
  await mavie.says("Combinado: às 17:30");
});

test("the coming days change one by one, faster than they are saved, and back to normal", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open("/times");
  await mavie.pageRests();
  const coming = async () => (await mavie.screen()).days.slice(1).map(({ time }) => time?.slice(0, 5) ?? "-").join(" ");
  expect(await coming()).toBe("19:00 19:00 - 19:00 - - 19:00");
  const undo = (day) => mavie.button(`${day}: Voltar ao normal`);
  await mavie.savesSlowly();
  await enter(mavie, "Sábado, 26/12", "11:00");
  await mavie.switch("Domingo, 27/12").tap();
  await mavie.switch("Segunda, 28/12").tap();
  await expect.poll(coming).toBe("11:00 - 19:00 19:00 - - 19:00");
  await expect(mavie.main.getByRole("group", { name: "Domingo, 27/12, Livre", exact: true })).toBeVisible();
  for (const day of ["Sábado, 26/12", "Domingo, 27/12", "Segunda, 28/12"]) await expect(undo(day)).toBeVisible();
  await expect(undo("Terça, 29/12")).toHaveCount(0);

  // One that can't be is said there, and one tap takes another.
  await enter(mavie, "Terça, 29/12", "10:00");
  await expect(mavie.objection).toContainText("Às 10:00 eu ainda estou em silêncio. Que tal às 11:00?");
  await mavie.tap("Pode ser");
  await expect(field(mavie, "Terça, 29/12")).toHaveValue("11:00");

  await undo("Sábado, 26/12").tap();
  await expect(field(mavie, "Sábado, 26/12")).toHaveValue("19:00");
  await undo("Domingo, 27/12").tap();
  await undo("Segunda, 28/12").tap();
  await undo("Terça, 29/12").tap();
  await expect.poll(coming).toBe("19:00 19:00 - 19:00 - - 19:00");
  await expect(mavie.main.getByText("Voltar ao normal")).toHaveCount(0);
});

test("who never said their days can confirm them in the settings", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`, { knows_week: false });
  await mavie.open();
  await mavie.tap("Ajustes");
  await mavie.main.getByRole("button", { name: "Para se mexer Me conta quais são os seus dias" }).tap();
  await mavie.says("Horários");
  await expect(mavie.main.getByText("Próximos 7 dias")).toHaveCount(0);
  await mavie.tap("Usar assim");
  await expect(mavie.main.getByText("Próximos 7 dias")).toBeVisible();
  await expect(mavie.button("Usar assim")).toHaveCount(0);
  await mavie.tap("Voltar");
  await mavie.tap("Fechar");
  await mavie.says("Combinado: às 19:00");
});

test("a time that can't be is said kindly, and one tap takes another", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  await mavie.openTimes();
  const before = await mavie.settings();

  await mavie.tap("Sexta, 19:00");
  await enter(mavie, "Sexta", "10:00");
  await expect(mavie.objection).toContainText("Às 10:00 eu ainda estou em silêncio. Que tal às 11:00?");
  await mavie.tap("Deixar como está");
  await expect(mavie.objection).toHaveCount(0);
  await expect(field(mavie, "Sexta")).toHaveValue("19:00");
  expect(await mavie.settings()).toEqual(before);

  await enter(mavie, "Sexta", "10:50");
  await expect(mavie.objection).toContainText("eu preciso de um tempinho antes de te chamar. Que tal às 11:00?");
  await mavie.tap("Pode ser");
  await expect(mavie.objection).toHaveCount(0);
  await expect(field(mavie, "Sexta")).toHaveValue("11:00");
  await expect.poll(() => weekOf(mavie)).toBe("- 19:00 - - 11:00 19:00 19:00");
});

test("a time that can't be doesn't stay in its field", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  await mavie.openTimes();
  const way = mavie.button("Deixar como está");
  await enter(mavie, "Terceiro", "12:00");
  await expect(way).toBeVisible();
  await enter(mavie, "Primeiro", "14:00");
  await expect(way).toBeHidden();
  await expect(field(mavie, "Terceiro")).toHaveValue("21:00");
  await expect.poll(async () => (await mavie.settings()).water_times.midday).toBe("14:00:00");
});

test("changes made faster than they are saved all get there", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open();
  await mavie.openTimes();
  await mavie.savesSlowly();
  await enter(mavie, "Primeiro", "14:00");
  await enter(mavie, "Horário", "22:30");
  await field(mavie, "Primeiro aviso").selectOption({ label: "10 minutos antes" });
  await expect
    .poll(async () => {
      const { water_times, meals_at, first_nudge } = await mavie.settings();
      return [water_times.midday, meals_at, first_nudge];
    })
    .toEqual(["14:00:00", "22:30:00", 10]);
});

test("what is typed for a weekday counts, whatever is still being saved", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  await mavie.openTimes();
  let saved = 0;
  mavie.page.on("requestfinished", (it) => (saved += it.url().endsWith("/api/actions")));
  const hasSaved = async (count, week) => {
    await expect.poll(() => saved).toBe(count);
    expect(await weekOf(mavie)).toBe(week);
  };
  await mavie.savesSlowly();
  const time = card(mavie).locator("input");
  const click = (button) => button.evaluate((it) => it.click());

  // Off and on again before the time is saved.
  await mavie.tap("Sexta, 19:00");
  await time.fill("17:30");
  const friday = card(mavie).getByRole("switch", { name: "Sexta" });
  await click(friday);
  await click(friday);
  await hasSaved(3, "- 19:00 - - 17:30 19:00 19:00");

  // Back to the saved time while another one is being saved.
  await expect(friday).toBeEnabled();
  await time.fill("18:00");
  await time.blur();
  await time.fill("17:30");
  await time.blur();
  await hasSaved(5, "- 19:00 - - 17:30 19:00 19:00");

  // Back to it after one that can't be.
  await time.fill("03:00");
  await time.blur();
  await expect(mavie.objection).toBeVisible();
  await time.fill("17:30");
  await time.blur();
  await expect(mavie.objection).toHaveCount(0);
  await hasSaved(6, "- 19:00 - - 17:30 19:00 19:00");

  // One that can't be is said while the next day is typed already, and neither gets lost.
  await mavie.tap("Terça, 19:00");
  await time.fill("18:00");
  await click(mavie.button("Sexta, 17:30"));
  await time.fill("03:00");
  await click(mavie.button("Sábado, 19:00"));
  await time.fill("16:00");
  await expect(mavie.objection).toContainText("Às 03:00");
  await expect(mavie.button("Sexta, 17:30")).toHaveAttribute("aria-pressed", "true");
  await hasSaved(8, "- 18:00 - - 17:30 16:00 19:00");
  await expect(mavie.objection).toContainText("Às 03:00");
});

test("a setting that isn't saved is not shown as one", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open();
  await mavie.openTimes();
  await page.route("**/api/actions", (route) => route.abort());
  await enter(mavie, "Primeiro", "14:30");
  await expect(mavie.main.getByText("Não consegui salvar.")).toBeVisible();
  await expect(field(mavie, "Primeiro")).toHaveValue("13:00");
  await page.unroute("**/api/actions");
  await enter(mavie, "Primeiro", "14:30");
  await expect.poll(async () => (await mavie.settings()).water_times.midday).toBe("14:30:00");
});

test("a new build waits until nothing typed or said about a setting would get lost", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const update = await openBeforeUpdate(mavie);
  const { page } = mavie;
  await mavie.openTimes();
  const isOld = () => page.evaluate(() => window.isOld === true);

  await field(mavie, "Terceiro").fill("16:00");
  await update();
  await page.clock.fastForward(1_000);
  expect(await isOld()).toBe(true);
  await field(mavie, "Terceiro").blur();
  await expect(mavie.button("Pode ser")).toBeVisible();
  await page.clock.fastForward(1_000);
  expect(await isOld()).toBe(true);
  await mavie.tap("Pode ser");
  await isUpdated(mavie);
  expect((await mavie.settings()).water_times.evening).toBe("17:05:00");
});

test("the target for water changes what the home counts to", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 21:00`);
  await mavie.open();
  await mavie.tap("Ajustes");
  await expect(mavie.main.getByText("2 garrafas, cerca de 1,8 litro")).toBeVisible();
  await field(mavie, "Água").selectOption({ label: "3 garrafas por dia" });
  const bottle = field(mavie, "Tamanho da garrafa");
  await bottle.focus();
  await expect(mavie.button("OK")).toBeVisible();
  await bottle.fill("750");
  await mavie.tap("OK");
  await expect(bottle).not.toBeFocused();
  await expect(mavie.button("OK")).toHaveCount(0);
  await expect(mavie.main.getByText("3 garrafas, cerca de 2,3 litros")).toBeVisible();
  await enter(mavie, "Tamanho da garrafa", "9000");
  await expect(mavie.main.getByText("Eu conto garrafas de 100 a 3000 ml.")).toBeVisible();
  await mavie.tap("Deixar como está");
  await expect(bottle).toHaveValue("750");
  await mavie.main.getByRole("button", { name: /^Pergunta da comida/ }).tap();
  await mavie.pageRests();
  await expect(mavie.main.locator("#times-meals")).toBeInViewport();
  await mavie.tap("Voltar");
  await mavie.tap("Fechar");
  await expect(mavie.bottle("0 de 3")).toBeVisible();
});

test("what is typed stays when another device changes the same", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 10:00`);
  const page = await mavie.open("/settings");
  await mavie.pageRests();
  const bottle = field(mavie, "Tamanho da garrafa");
  const seesAnother = async (bottle_ml) => {
    await mavie.act({ set: { bottle_ml } });
    const loaded = page.waitForResponse("**/api/screen");
    await show(page, false);
    await show(page, true);
    await loaded;
  };
  await bottle.fill("750");
  await seesAnother(640);
  await expect(bottle).toHaveValue("750");
  await bottle.press("Enter");
  await expect.poll(async () => (await mavie.settings()).bottle_ml).toBe(750);
  // Nothing is typed any more, so it follows.
  await seesAnother(500);
  await expect(bottle).toHaveValue("500");
});

test("the settings fit the smallest iPhone with normal and large text", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  const fieldsFit = async () => {
    for (const input of await mavie.main.locator("input, select").all()) {
      const { x, width, height } = await input.boundingBox();
      const group = await input.locator("xpath=ancestor::section[1]").boundingBox();
      expect(x).toBeGreaterThan(group.x);
      expect(x + width).toBeLessThan(group.x + group.width);
      expect(height).toBeGreaterThanOrEqual(44);
    }
    // A field that is too narrow cuts off its choice without a sign.
    for (const select of await mavie.main.locator("select").all()) {
      const [room, longest] = await select.evaluate((it) => {
        const { fontSize, fontFamily, fontWeight, paddingLeft, paddingRight } = getComputedStyle(it);
        const context = document.createElement("canvas").getContext("2d");
        context.font = `${fontWeight} ${fontSize} ${fontFamily}`;
        const words = [...it.options].map((option) => context.measureText(option.text).width);
        return [it.clientWidth - parseFloat(paddingLeft) - parseFloat(paddingRight), Math.max(...words)];
      });
      expect(room).toBeGreaterThanOrEqual(longest);
    }
  };
  await mavie.tap("Ajustes");
  await mavie.switch("Em férias").tap();
  await expect(field(mavie, "Dia da volta")).toBeVisible();
  await mavie.pageRests();
  for (const textSize of TEXT_SIZES) {
    await mavie.useSmallestPhone(textSize);
    await mavie.fits();
    await fieldsFit();
  }
  await mavie.main.getByRole("button", { name: /^Para se mexer/ }).tap();
  await mavie.pageRests();
  await mavie.switch("Sábado, 26/12").tap();
  await expect(mavie.button("Sábado, 26/12: Voltar ao normal")).toBeVisible();
  await mavie.tap("Sexta, 19:00");
  await enter(mavie, "Sexta", "10:50");
  await expect(mavie.button("Pode ser")).toBeVisible();
  for (const textSize of TEXT_SIZES) {
    await mavie.useSmallestPhone(textSize);
    await mavie.fits();
    await fieldsFit();
  }
});

test("what is measured is switched off for good", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 12:00`);
  const page = await mavie.open("/settings");
  await expect(mavie.switch("Anotar o uso")).toBeChecked();
  await mavie.switch("Anotar o uso").tap();
  await expect(mavie.switch("Anotar o uso")).not.toBeChecked();
  expect((await mavie.settings()).measures_use).toBe(false);
  await page.reload();
  await expect(mavie.switch("Anotar o uso")).not.toBeChecked();
});
