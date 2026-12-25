// The Target Review: after four full weeks, Mavie may propose two days a week, once.
import { TEXT_SIZES, expect, test } from "./mavie.mjs";

// Four full weeks with one day of Movement in each, and a last use on the Sunday. It is a Monday,
// and so an Office Day.
const MONDAY = "2027-01-25";
const checkIns = ["2026-12-29", "2027-01-05", "2027-01-12", "2027-01-24"];
const LIVED = {
  remembers_since: "2026-12-28",
  last_used: "2027-01-24",
  absences: { known_since: "2026-12-28" },
  check_ins: checkIns.map((day) => ({ habit: "movement", day })),
};
const TITLE = "Que tal dois dias por semana?";
const saved = (mavie) => mavie.screen().then(({ settings }) => settings.movement_target);

for (const { answer, reply, target } of [
  { answer: "Bora de dois", reply: "Combinado! Dois dias por semana.", target: 2 },
  { answer: "Fico com três", reply: "Combinado! Seguimos com três.", target: 3 },
]) {
  test(`"${answer}" is saved, and nothing asks again`, async ({ mavie }) => {
    await mavie.setUp(`${MONDAY} 09:00`, LIVED);
    let page = await mavie.open();
    await expect(mavie.proposal).toContainText(TITLE);
    // An answer that isn't saved is not shown as given.
    await page.route("**/api/actions", (route) => route.abort());
    await mavie.tap(answer);
    await mavie.says("Não consegui salvar.");
    await expect(mavie.main.getByText(TITLE)).toBeVisible();
    await page.unroute("**/api/actions");
    await mavie.tap(answer);
    await expect(mavie.proposal).toContainText(reply);
    expect(await saved(mavie)).toBe(target);

    // Calm days, which have a Theme at most.
    for (const day of [MONDAY, "2027-01-27", "2027-01-28"]) {
      await page.close();
      await mavie.setUp(`${day} 09:30`);
      page = await mavie.open();
      await expect(mavie.foot).toBeVisible();
      await expect(mavie.main.getByText(TITLE)).toHaveCount(0);
    }
  });
}

test("a target set in the settings answers it too", async ({ mavie }) => {
  await mavie.setUp(`${MONDAY} 09:00`, LIVED);
  await mavie.open();
  await expect(mavie.proposal).toContainText(TITLE);
  await mavie.tap("Ajustes");
  await mavie.main.getByLabel("Movimento", { exact: true }).selectOption({ label: "4 dias por semana" });
  await expect.poll(() => saved(mavie)).toBe(4);
  await mavie.tap("Fechar");
  await expect(mavie.foot).toBeVisible();
  await expect(mavie.proposal).toHaveCount(0);
});

for (const size of TEXT_SIZES) {
  test(`it fits, and nothing moves under the finger, with text at ${size}`, async ({ mavie }) => {
    await mavie.setUp(`${MONDAY} 09:00`, LIVED);
    const page = await mavie.open();
    await mavie.useSmallestPhone(size);
    await expect(mavie.proposal).toContainText(TITLE);
    await mavie.fits();
    // Without what still rises.
    await page.emulateMedia({ reducedMotion: "reduce" });
    const top = async (it) => (await it.boundingBox()).y;
    const places = () => Promise.all([mavie.actions.first(), mavie.foot].map(top));
    const before = await places();
    await mavie.button("Bora de dois").evaluate((it) => it.click());
    await expect(mavie.proposal).toContainText("Combinado!");
    expect(await places()).toEqual(before);
  });
}
