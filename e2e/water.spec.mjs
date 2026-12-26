// The bottle in the foot of the home: one tap that must never get in the way of anything else.
import { FRIDAY, TEXT_SIZES, THURSDAY, expect, test } from "./mavie.mjs";

const NOTE = "Quero subir a escada brincando.";
const onTheWay = {
  answers: { [FRIDAY]: { slot: "lunch" } },
  set_off: { day: FRIDAY, at: "2026-12-25T16:00:00Z" },
};
const response = (mavie) => mavie.foot.getByRole("status");
/** What tells whether anything above the foot was moved or built anew. */
const mark = (mavie) => mavie.main.locator("h1").first().evaluate((title) => (title.dataset.marked = "yes"));
const isMarked = (mavie) => expect(mavie.main.locator("h1").first()).toHaveAttribute("data-marked", "yes");

test("bottles are added and undone, and are gone the day after", async ({ mavie }) => {
  await mavie.setUp(`${THURSDAY} 14:00`);
  await mavie.act({ write_fuel: { id: 1, text: NOTE } });
  const page = await mavie.open();
  const note = mavie.foot.getByText(NOTE);
  await expect(note).toBeVisible();

  await mavie.bottle("0 de 2").tap();
  await expect(response(mavie)).toHaveText("Glub, glub. Boa!");
  await expect(note).toBeHidden();
  await mavie.bottle("1 de 2").tap();
  await expect(response(mavie)).toHaveText("Meta de água feita!");
  await mavie.bottle("2 de 2").tap();
  await expect(response(mavie)).toHaveText("Mais uma, que delícia!");
  await expect(mavie.bottle("3 hoje")).toBeVisible();

  await mavie.tap("Desfazer a garrafa");
  await expect(mavie.bottle("2 de 2")).toBeVisible();
  await expect(response(mavie)).toHaveText("");
  await expect(note).toBeVisible();
  expect((await mavie.screen()).bottles).toBe(2);

  await page.reload();
  await expect(mavie.bottle("2 de 2")).toBeVisible();
  await mavie.passUntil(`${FRIDAY} 03:59`);
  await expect(mavie.bottle("2 de 2")).toBeVisible();
  await mavie.passUntil(`${FRIDAY} 04:01`);
  await expect(mavie.bottle("0 de 2")).toBeVisible();
});

test("the undo stays for ten seconds, and moves nothing above it", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 14:00`, onTheWay);
  const page = await mavie.open();
  for (const size of TEXT_SIZES) {
    await mavie.says("Me avisa quando chegar.");
    await mavie.useSmallestPhone(size);
    // From here on only the check moves the clock: a slow computer mustn't use up the ten seconds.
    await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 1_000);
    const parts = [mavie.main.locator("h1").first(), mavie.button("Cheguei")];
    const before = await mavie.places(parts);
    await mark(mavie);
    for (let i = 0; i < 3; i += 1) {
      const last = await response(mavie).innerText();
      await mavie.foot.getByRole("button", { name: "+ garrafa" }).tap();
      await expect(response(mavie)).not.toHaveText(last);
      expect(await mavie.places(parts)).toEqual(before);
    }
    await mavie.fits();
    await page.clock.fastForward(9_900);
    await expect(mavie.button("Desfazer a garrafa")).toBeVisible();
    await page.clock.fastForward(200);
    await expect(mavie.button("Desfazer a garrafa")).toBeHidden();
    expect(await mavie.places(parts)).toEqual(before);
    await isMarked(mavie);
    if (size === "100%") await mavie.act({ undo_bottle: { day: FRIDAY, leaves: 0 } });
    await page.clock.resume();
    await page.reload();
  }
  expect((await mavie.screen()).checked_in).toBe(false);
});

test("a bottle leaves the owner where they are, also when it isn't saved", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 14:00`, onTheWay);
  const page = await mavie.open();
  await mavie.tap("Não dá agora");
  await mavie.says("Sem problema. O que houve?");
  await mavie.bottle("0 de 2").tap();
  await expect(mavie.bottle("1 de 2")).toBeVisible();
  await mavie.says("Sem problema. O que houve?");

  await page.route("**/api/actions", (route) => route.abort());
  await mavie.bottle("1 de 2").tap();
  await mavie.says("Não consegui salvar.");
  await expect(response(mavie)).toHaveText("");
  await expect(mavie.button("Voltar")).toBeVisible();
  await page.unroute("**/api/actions");
  await mavie.bottle("1 de 2").tap();
  await expect(mavie.bottle("2 de 2")).toBeVisible();
  await mavie.says("Sem problema. O que houve?");

  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Desfazer a garrafa");
  await mavie.says("Não consegui salvar.");
  await page.unroute("**/api/actions");
  await mavie.tap("Desfazer a garrafa");
  await expect(mavie.bottle("1 de 2")).toBeVisible();
  await mavie.says("Sem problema. O que houve?");
  expect((await mavie.screen()).bottles).toBe(1);
});

test("a bottle whose answer gets lost counts once", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 21:00`);
  const page = await mavie.open();
  await page.route("**/api/actions", async (route) => {
    await route.fetch();
    await route.abort();
  });
  await mavie.bottle("0 de 2").tap();
  await expect(mavie.bottle("1 de 2")).toBeVisible();
  await expect(response(mavie)).toHaveText("Glub, glub. Boa!");
  await mavie.says("Boa noite!");
});
