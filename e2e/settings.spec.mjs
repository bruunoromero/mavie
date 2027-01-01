// What the owner can set: when Mavie speaks, which weekdays are Home Days, and the targets.
import { FRIDAY, TEXT_SIZES, THURSDAY, expect, isUpdated, openBeforeUpdate, show, test } from "./mavie.mjs";

const field = (mavie, name) => mavie.main.getByLabel(name, { exact: true });

/** As on a phone: the time is saved when its field is left. */
const enter = async (mavie, name, value) => {
  await field(mavie, name).fill(value);
  await field(mavie, name).blur();
};

test("a moved slot is where the home and the settings say", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  await mavie.openTimes();
  await expect(field(mavie, "Almoço")).toHaveValue("13:00");
  await enter(mavie, "Almoço", "14:30");
  await expect.poll(async () => (await mavie.settings()).slot_times.lunch).toBe("14:30:00");
  await mavie.tap("Voltar");
  await expect(mavie.button("Para se mexer 11:00, 14:30, 19:00")).toBeVisible();
  await mavie.tap("Fechar");
  await expect(mavie.button("14:30 Almoço")).toBeVisible();
});

test("a time that can't be is said kindly, and one tap takes another", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  await mavie.openTimes();
  const before = await mavie.settings();

  // There is no earlier one, so nothing else is offered.
  await enter(mavie, "Antes do trabalho", "10:00");
  await expect(mavie.objection).toContainText("Às 10:00 eu ainda estou em silêncio. Do jeito que está, dá certo.");
  await expect(mavie.button("Pode ser")).toHaveCount(0);
  await mavie.tap("Deixar como está");
  await expect(mavie.objection).toHaveCount(0);
  await expect(field(mavie, "Antes do trabalho")).toHaveValue("11:00");
  expect(await mavie.settings()).toEqual(before);

  const saved = async () => (await mavie.settings()).slot_times.before_work;
  await enter(mavie, "Antes do trabalho", "11:30");
  await expect.poll(saved).toBe("11:30:00");
  await enter(mavie, "Antes do trabalho", "10:50");
  await expect(mavie.objection).toContainText("Antes disso, eu pergunto quando a gente se mexe. Que tal às 11:00?");
  await mavie.tap("Pode ser");
  await expect(mavie.objection).toHaveCount(0);
  await expect(field(mavie, "Antes do trabalho")).toHaveValue("11:00");
  await expect.poll(saved).toBe("11:00:00");
});

test("a time that can't be doesn't stay in its field", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  await mavie.openTimes();
  const way = mavie.button("Deixar como está");
  await enter(mavie, "Antes do trabalho", "10:00");
  await expect(way).toBeVisible();
  await enter(mavie, "Almoço", "14:00");
  await expect(way).toBeHidden();
  await expect(field(mavie, "Antes do trabalho")).toHaveValue("11:00");
  await expect.poll(async () => (await mavie.settings()).slot_times.lunch).toBe("14:00:00");
});

test("changes made faster than they are saved all get there", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open();
  await mavie.openTimes();
  await mavie.savesSlowly();
  await enter(mavie, "Almoço", "14:00");
  await enter(mavie, "Horário", "22:30");
  await field(mavie, "Primeiro aviso").selectOption({ label: "10 minutos antes" });
  await expect
    .poll(async () => {
      const { slot_times, meals_at, first_nudge } = await mavie.settings();
      return [slot_times.lunch, meals_at, first_nudge];
    })
    .toEqual(["14:00:00", "22:30:00", 10]);
});

test("a setting that isn't saved is not shown as one", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open();
  await mavie.openTimes();
  await page.route("**/api/actions", (route) => route.abort());
  await enter(mavie, "Almoço", "14:30");
  await expect(mavie.main.getByText("Não consegui salvar.")).toBeVisible();
  await expect(field(mavie, "Almoço")).toHaveValue("13:00");
  await page.unroute("**/api/actions");
  await enter(mavie, "Almoço", "14:30");
  await expect.poll(async () => (await mavie.settings()).slot_times.lunch).toBe("14:30:00");
});

test("a new build waits until nothing typed or said about a setting would get lost", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const update = await openBeforeUpdate(mavie);
  const { page } = mavie;
  await mavie.openTimes();
  const isOld = () => page.evaluate(() => window.isOld === true);

  await field(mavie, "Almoço").fill("11:30");
  await update();
  await page.clock.fastForward(1_000);
  expect(await isOld()).toBe(true);
  await field(mavie, "Almoço").blur();
  await expect(mavie.button("Pode ser")).toBeVisible();
  await page.clock.fastForward(1_000);
  expect(await isOld()).toBe(true);
  await mavie.tap("Pode ser");
  await isUpdated(mavie);
  expect((await mavie.settings()).slot_times.lunch).toBe("12:00:00");
});

test("a weekday becomes a Home Day from now on", async ({ mavie }) => {
  await mavie.setUp(`${THURSDAY} 12:00`);
  await mavie.open();
  await mavie.says("Hoje é dia de escritório.");
  await mavie.tap("Ajustes");
  const thursday = mavie.button("Quinta");
  await expect(thursday).toHaveAttribute("aria-pressed", "false");
  await expect(mavie.button("Sexta")).toHaveAttribute("aria-pressed", "true");
  await thursday.tap();
  await expect(thursday).toHaveAttribute("aria-pressed", "true");
  await mavie.tap("Fechar");
  await expect(mavie.button("13:00 Almoço")).toBeVisible();
});

test("the targets change what the home counts to", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 21:00`, { check_ins: [{ day: "2026-12-22", habit: "movement" }] });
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
  await field(mavie, "Movimento").selectOption({ label: "2 dias por semana" });
  await expect.poll(async () => (await mavie.settings()).movement_target).toBe(2);
  await mavie.main.getByRole("button", { name: /^Pergunta da comida/ }).tap();
  await mavie.pageRests();
  await expect(mavie.main.locator("#times-meals")).toBeInViewport();
  await mavie.tap("Voltar");
  await mavie.tap("Fechar");
  await expect(mavie.bottle("0 de 3")).toBeVisible();
  await mavie.checkIn();
  await expect(mavie.main.getByText("A segunda flor abriu. Semana feita!", { exact: true })).toBeVisible();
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

test("coming days changed faster than they are saved all get there", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  await mavie.tap("Ajustes");
  await mavie.savesSlowly();
  await field(mavie, "Hoje, 25/12").selectOption({ label: "No escritório" });
  await field(mavie, "Sábado, 26/12").selectOption({ label: "No escritório" });
  await expect
    .poll(async () => (await mavie.screen()).days.slice(0, 2).map((day) => day.kind))
    .toEqual(["office", "office"]);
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
    const pills = await Promise.all(
      ["Segunda", "Terça", "Quarta", "Quinta", "Sexta", "Sábado", "Domingo"].map((name) =>
        mavie.button(name).locator("span").boundingBox(),
      ),
    );
    for (let i = 1; i < pills.length; i += 1) {
      if (Math.abs(pills[i].y - pills[i - 1].y) < 4) {
        expect(pills[i].x).toBeGreaterThanOrEqual(pills[i - 1].x + pills[i - 1].width - 0.5);
      }
    }
  }
  await mavie.main.getByRole("button", { name: /^Para se mexer/ }).tap();
  await enter(mavie, "Almoço", "11:30");
  await expect(mavie.button("Pode ser")).toBeVisible();
  await mavie.pageRests();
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
