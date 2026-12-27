// Company: one line about something to enjoy along the way, another one each day.
import { FRIDAY, TEXT_SIZES, expect, movingAt, test } from "./mavie.mjs";

const ON_THE_WAY = "Me avisa quando chegar.";
const LINES = {
  [FRIDAY]: "Leva aquela música que te anima.",
  "2026-12-26": "Um podcast também é companhia.",
  "2026-12-27": "Vale até música das antigas.",
};
const EPISODE_DAY = "2027-01-03";
const EPISODE_LINE = "Um episódio na esteira cai bem.";

const setOff = async (mavie, day, state) => {
  await mavie.setUp(`${day} 18:50`, state);
  const page = await mavie.open();
  await mavie.tap("Tô indo");
  await mavie.says(ON_THE_WAY);
  return page;
};

test("the way has one line all day, and another one the next day", async ({ mavie }) => {
  const line = (text) => mavie.main.getByText(text, { exact: true });
  for (const [day, text] of Object.entries(LINES)) {
    const page = await setOff(mavie, day);
    await expect(line(text)).toBeVisible();
    // There is nothing to answer.
    await mavie.offers(["Cheguei", "Não dá agora"]);
    await expect(mavie.proposal).toHaveCount(0);

    // Getting up has none, and neither has whoever can't go.
    await mavie.tap("Não dá agora");
    await expect(line(text)).toHaveCount(0);
    await mavie.tap("Voltar");
    await mavie.passUntil(`${day} 19:05`);
    await page.reload();
    await mavie.says(ON_THE_WAY);
    await expect(line(text)).toBeVisible();
    await mavie.tap("Cheguei");
    await expect(line(text)).toHaveCount(0);
    await page.close();
  }
});

test("an app left open has another one on the next day", async ({ mavie }) => {
  await setOff(mavie, FRIDAY);
  await expect(mavie.main.getByText(LINES[FRIDAY], { exact: true })).toBeVisible();
  await mavie.passUntil("2026-12-26 18:50");
  await mavie.tap("Tô indo");
  await mavie.says(ON_THE_WAY);
  await expect(mavie.main.getByText(LINES["2026-12-26"], { exact: true })).toBeVisible();
  await expect(mavie.main.getByText(LINES[FRIDAY], { exact: true })).toHaveCount(0);
});

test("an episode goes when the treadmill does", async ({ mavie }) => {
  // The check-in keeps a Comeback away.
  await setOff(mavie, EPISODE_DAY, { check_ins: [{ habit: "movement", day: "2027-01-02" }] });
  const line = mavie.main.getByText(EPISODE_LINE, { exact: true });
  await expect(line).toBeVisible();
  await mavie.tap("Ajustes");
  await mavie.switch("Esteira").tap();
  await expect.poll(async () => (await mavie.settings()).movement_places.treadmill).toBe(false);
  await mavie.tap("Fechar");
  await mavie.says(ON_THE_WAY);
  await expect(line).toHaveCount(0);
  await expect(mavie.main.getByText("Um podcast engraçado vai bem.", { exact: true })).toBeVisible();
});

for (const size of TEXT_SIZES) {
  test(`it fits, with text at ${size}`, async ({ mavie }) => {
    for (const day of [FRIDAY, "2026-12-26"]) {
      const page = await setOff(mavie, day, movingAt("home"));
      await mavie.useSmallestPhone(size);
      await mavie.fits();
      await page.close();
    }
  });
}
