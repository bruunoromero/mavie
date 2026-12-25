// What the owner can set: when Mavie speaks, which weekdays are Home Days, and the targets.
import { FRIDAY, TEXT_SIZES, THURSDAY, expect, test } from "./mavie.mjs";

const openTimes = async (mavie) => {
  await mavie.tap("Ajustes");
  await mavie.main.getByRole("button", { name: /^Para se mexer/ }).tap();
  await mavie.says("Horários");
};

const field = (mavie, name) => mavie.main.getByLabel(name, { exact: true });

/** As on a phone: the time is saved when its field is left. */
const enter = async (mavie, name, value) => {
  await field(mavie, name).fill(value);
  await field(mavie, name).blur();
};

const settings = async (mavie) => (await mavie.screen()).settings;

test("a moved slot is where the home and the settings say", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  await openTimes(mavie);
  await expect(field(mavie, "Almoço")).toHaveValue("13:00");
  await enter(mavie, "Almoço", "14:30");
  await expect.poll(async () => (await settings(mavie)).slot_times.lunch).toBe("14:30:00");
  await mavie.tap("Fechar");
  await expect(mavie.button("Para se mexer 11:00, 14:30, 19:00")).toBeVisible();
  await mavie.tap("Fechar");
  await expect(mavie.button("14:30 Almoço")).toBeVisible();
});

test("a time that can't be is said kindly, and one tap takes another", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  await openTimes(mavie);
  const before = await settings(mavie);
  const alert = mavie.main.getByRole("alert").filter({ hasText: /./ });

  await enter(mavie, "Antes do trabalho", "10:00");
  await expect(alert).toContainText("Às 10:00 eu ainda estou em silêncio. Que tal às 10:45?");
  await mavie.tap("Deixar como está");
  await expect(alert).toHaveCount(0);
  await expect(field(mavie, "Antes do trabalho")).toHaveValue("11:00");
  expect(await settings(mavie)).toEqual(before);

  await enter(mavie, "Antes do trabalho", "10:00");
  await mavie.tap("Pode ser");
  await expect(alert).toHaveCount(0);
  await expect(field(mavie, "Antes do trabalho")).toHaveValue("10:45");
  await expect.poll(async () => (await settings(mavie)).slot_times.before_work).toBe("10:45:00");
});

test("a time that can't be doesn't stay in its field", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.open();
  await openTimes(mavie);
  await enter(mavie, "Antes do trabalho", "10:00");
  await expect(mavie.button("Pode ser")).toBeVisible();
  await enter(mavie, "Almoço", "14:00");
  await expect(mavie.button("Pode ser")).toBeHidden();
  await expect(field(mavie, "Antes do trabalho")).toHaveValue("11:00");
  await expect.poll(async () => (await settings(mavie)).slot_times.lunch).toBe("14:00:00");
});

test("changes made faster than they are saved all get there", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open();
  await openTimes(mavie);
  await page.route("**/api/actions", async (route) => {
    await new Promise((done) => setTimeout(done, 300));
    await route.continue();
  });
  await enter(mavie, "Almoço", "14:00");
  await enter(mavie, "Horário", "22:30");
  await field(mavie, "Primeiro aviso").selectOption({ label: "20 minutos antes" });
  await expect
    .poll(async () => {
      const { slot_times, meals_at, first_nudge } = await settings(mavie);
      return [slot_times.lunch, meals_at, first_nudge];
    })
    .toEqual(["14:00:00", "22:30:00", 20]);
});

test("a setting that isn't saved is not shown as one", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  const page = await mavie.open();
  await openTimes(mavie);
  await page.route("**/api/actions", (route) => route.abort());
  await enter(mavie, "Almoço", "14:30");
  await expect(mavie.main.getByText("Não consegui salvar.")).toBeVisible();
  await expect(field(mavie, "Almoço")).toHaveValue("13:00");
  await page.unroute("**/api/actions");
  await enter(mavie, "Almoço", "14:30");
  await expect.poll(async () => (await settings(mavie)).slot_times.lunch).toBe("14:30:00");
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
  await enter(mavie, "Tamanho da garrafa", "750");
  await expect(mavie.main.getByText("3 garrafas, cerca de 2,3 litros")).toBeVisible();
  await enter(mavie, "Tamanho da garrafa", "9000");
  await expect(mavie.main.getByText("Eu conto garrafas de 100 a 3000 ml.")).toBeVisible();
  await mavie.tap("Deixar como está");
  await expect(field(mavie, "Tamanho da garrafa")).toHaveValue("750");
  await field(mavie, "Movimento").selectOption({ label: "2 dias por semana" });
  await expect.poll(async () => (await settings(mavie)).movement_target).toBe(2);
  await mavie.tap("Fechar");
  await expect(mavie.bottle("0 de 3")).toBeVisible();
  await mavie.tap("Comecei");
  await expect(mavie.main.getByText("A segunda flor abriu. Semana feita!")).toBeVisible();
});

for (const textSize of TEXT_SIZES) {
  test(`the settings fit the smallest iPhone with text at ${textSize}`, async ({ mavie }) => {
    await mavie.setUp(`${FRIDAY} 09:00`);
    const page = await mavie.open();
    await mavie.useSmallestPhone(textSize);
    const fieldsFit = async () => {
      for (const input of await mavie.main.locator("input, select").all()) {
        const { x, width, height } = await input.boundingBox();
        expect(x).toBeGreaterThanOrEqual(0);
        expect(x + width).toBeLessThanOrEqual(page.viewportSize().width);
        expect(height).toBeGreaterThanOrEqual(44);
      }
    };
    await mavie.tap("Ajustes");
    await mavie.fits();
    await fieldsFit();
    await mavie.main.getByRole("button", { name: /^Para se mexer/ }).tap();
    await enter(mavie, "Antes do trabalho", "10:00");
    await expect(mavie.button("Pode ser")).toBeVisible();
    await mavie.fits();
    await fieldsFit();
  });
}
