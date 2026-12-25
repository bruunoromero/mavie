// The bottle in the foot of the home: one tap that must never get in the way of anything else.
import { FRIDAY, TEXT_SIZES, THURSDAY, expect, test } from "./mavie.mjs";

const NOTE = "Quero subir a escada brincando.";
const onTheWay = {
  answers: { [FRIDAY]: { slot: "lunch" } },
  set_off: { day: FRIDAY, at: "2026-12-25T16:00:00Z" },
};
const response = (mavie) => mavie.foot.getByRole("status");
/** Where the layout puts it, also during its entrance. */
const top = (locator) =>
  locator.evaluate((it) => {
    let top = 0;
    for (; it; it = it.offsetParent) top += it.offsetTop;
    return top;
  });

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
  await mavie.says("Me avisa quando chegar.");
  for (const size of TEXT_SIZES) {
    await mavie.useSmallestPhone(size);
    await page.clock.fastForward(1_000);
    const [title, main] = [mavie.main.locator("h1").first(), mavie.button("Cheguei")];
    const before = [await top(title), await top(main)];
    await mark(mavie);
    for (let i = 0; i < 3; i += 1) {
      const last = await response(mavie).innerText();
      await mavie.foot.getByRole("button", { name: "+ garrafa" }).tap();
      await expect(response(mavie)).not.toHaveText(last);
      expect([await top(title), await top(main)]).toEqual(before);
    }
    // Before the jump: the clock runs on meanwhile, and only a second is left after it.
    await mavie.fits();
    await page.clock.fastForward(9_000);
    await expect(mavie.button("Desfazer a garrafa")).toBeVisible();
    await page.clock.fastForward(1_100);
    await expect(mavie.button("Desfazer a garrafa")).toBeHidden();
    expect([await top(title), await top(main)]).toEqual(before);
    await isMarked(mavie);
    if (size === "100%") await mavie.act({ undo_bottle: { day: FRIDAY, leaves: 0 } });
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
