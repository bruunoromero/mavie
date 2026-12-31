// The Comeback: after three Home Days without a check-in, a note of the owner and one tiny suggestion.
import { FRIDAY, TEXT_SIZES, TINY, expect, movingAt, test } from "./mavie.mjs";

const note = (id, text) => ({ id, text });
let lastId = 0;
/** Ten minutes of one exercise. */
const routine = (name, is_tiny, exercise = "treadmill") => ({
  id: (lastId += 1),
  name,
  is_tiny,
  exercises: [{ exercise, amount: { minutes: 10 } }],
});
/** Friday is the fifth Home Day in a row without a check-in. */
const lapse = {
  remembers_since: "2026-12-18",
  fuel: [note(1, "Subir a serra com eles"), note(2, "Dormir bem")],
};

test("it leads with a Fuel note, suggests something tiny, and ends with a check-in", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`, lapse);
  const page = await mavie.open();
  await mavie.says("Que bom te ver!");
  await expect(mavie.main.getByText("“Subir a serra com eles”")).toBeVisible();
  await expect(mavie.main.getByText(`Foi você quem escreveu isso. ${TINY}`, { exact: true })).toBeVisible();
  // Not beside it.
  await expect(mavie.main.getByText("Dormir bem", { exact: true })).toHaveCount(0);
  const offered = ["Começar", "Hoje é diferente"];
  await mavie.offers(offered);
  await mavie.tap("Hoje é diferente");
  await mavie.says("Como é hoje?");
  await expect(mavie.main.getByText("“Subir a serra com eles”")).toHaveCount(0);
  await mavie.tap("Voltar");
  await mavie.offers(offered);

  // A check-in that isn't saved is not shown as made, and nothing is lost.
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.checkIn();
  await mavie.says("Não consegui salvar.");
  await mavie.offers(offered);
  await page.unroute("**/api/actions");

  await mavie.checkIn();
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect(await mavie.screen()).toMatchObject({ checked_in: true, days_moved: 1 });

  await page.close();
  await mavie.setUp("2026-12-26 09:00");
  await mavie.open();
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
});

test("a tiny Ficha leads from the Comeback to its flower, and leaves the turn alone", async ({ mavie }) => {
  const plan = [routine("Ficha A", false), routine("Uma volta", true, "walk"), routine("Só esteira", true)];
  await mavie.setUp(`${FRIDAY} 09:00`, { remembers_since: "2026-12-18", workout_plan: plan });
  const page = await mavie.open();
  await mavie.suggests("Pouquinho já vale: Uma volta.");
  await mavie.tap("Começar");
  await mavie.says("Treino de hoje");
  await mavie.offers(["Começar Uma volta", "Ficha A", "Só esteira", "Só me mexer, sem ficha", "Já me mexi"]);
  for (const textSize of TEXT_SIZES) {
    await mavie.useSmallestPhone(textSize);
    await mavie.fits();
  }
  await mavie.tap("Começar Uma volta");
  await mavie.says("Caminhada");
  await mavie.pageRests();
  // With nothing tracked.
  await mavie.tap("Terminar");
  await expect(page.locator("[data-celebration]")).toHaveCount(1);
  await mavie.isHome();
  await expect(page.getByRole("img", { name: "Uma flor aberta nesta semana", exact: true })).toBeVisible();
  const { checked_in, next_routine } = await mavie.screen();
  expect([checked_in, next_routine]).toEqual([true, plan[0].id]);
});

test("without one that fits, ten minutes begin without a Ficha", async ({ mavie }) => {
  const plan = [routine("Só esteira", true), routine("Ficha A", false)];
  await mavie.setUp(`${FRIDAY} 09:00`, { remembers_since: "2026-12-18", workout_plan: plan, ...movingAt("outside") });
  await mavie.open();
  await mavie.suggests("10 minutos bastam. Na rua, no seu passo.");
  await mavie.tap("Começar");
  await mavie.says("Treino de hoje");
  await mavie.offers(["Começar", "Ficha A", "Só esteira", "Já me mexi"]);
  await mavie.tap("Começar");
  await mavie.says("Vai no seu ritmo");
  await mavie.pageRests();
  await mavie.tap("Terminar");
  await expect(mavie.button("Desfazer")).toBeVisible();
});

test("it waits through the slot, and a skip can be taken back", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:44`, { ...lapse, fuel: [] });
  await mavie.open();
  await mavie.suggests(TINY);
  await mavie.passUntil(`${FRIDAY} 19:01`);
  await mavie.says("Que bom te ver!");
  await mavie.tap("Hoje é diferente");
  await mavie.offers(["Hoje não", "Escritório", "Já me mexi", "Começar agora"]);
  await expect(mavie.button("Voltar")).toBeVisible();
  await mavie.tap("Voltar");
  await mavie.says("Que bom te ver!");
  await mavie.tap("Hoje é diferente");
  await mavie.tap("Hoje não");
  await mavie.says("Tudo bem, hoje não.");
  await mavie.tap("Mudei de ideia");
  await mavie.says("Que bom te ver!");
  await mavie.tap("Hoje é diferente");
  await mavie.tap("Escritório");
  await mavie.says("Hoje é dia de escritório.");
  await mavie.tap("Hoje estou em casa");
  await mavie.says("Que bom te ver!");
  await mavie.passUntil(`${FRIDAY} 20:00`);
  await mavie.says("Boa noite!");
});

test("it is all within reach on the smallest iPhone with normal and large text", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`, { ...lapse, workout_plan: [routine("M".repeat(40), true)] });
  await mavie.open();
  await mavie.says("Que bom te ver!");
  await mavie.offers(["Começar", "Hoje é diferente"]);
  for (const textSize of TEXT_SIZES) {
    await mavie.useSmallestPhone(textSize);
    await mavie.fits();
    for (const button of [...(await mavie.actions.all()), mavie.foot]) {
      await button.scrollIntoViewIfNeeded();
      // Browsers scroll to whole pixels, and leave out the last part of one.
      await expect(button).toBeInViewport({ ratio: 0.99 });
    }
  }
});

// Tightest and widest iPhone viewports between the clock and the line at the bottom.
const PHONES = [[375, 748], [440, 880]];

test("a long note leaves everything in its place across phone sizes", async ({ mavie }) => {
  const text = "Subir a serra com eles sem parar no caminho, e chegar lá em cima com fôlego para rir de tudo. ".repeat(5);
  // These come with the longest words of Mavie.
  await mavie.setUp(`${FRIDAY} 09:00`, { ...lapse, workout_plan: [], fuel: [note(1, text)] });
  const page = await mavie.open();
  await mavie.says("Que bom te ver!");
  await expect(mavie.main.getByText("Subir a serra")).toBeVisible();

  for (const [width, height] of PHONES) {
    await page.setViewportSize({ width, height });
    // The glide may still be under way.
    await expect.poll(() => page.evaluate(() => getComputedStyle(document.querySelector("[data-picture]")).transform)).toBe("none");
    expect(await page.evaluate(() => document.documentElement.scrollHeight - innerHeight)).toBeLessThanOrEqual(0);

    const waving = page.evaluate(seeWaving);
    await page.clock.runFor(1600);
    const waves = await waving;
    const icons = await Promise.all(["Suas notas", "Plano de treino", "Ajustes"].map((name) => mavie.button(name).boundingBox()));
    // Above that, the picture fades into the colour behind the clock.
    expect(Math.min(waves.head, waves.arm)).toBeGreaterThan(24);
    for (const icon of icons) {
      expect(waves.right < icon.x || Math.min(waves.head, waves.arm) > icon.y + icon.height, JSON.stringify([waves, icon])).toBe(true);
    }

    const bottle = async () => (await mavie.foot.getByRole("button").first().boundingBox()).y;
    const beside = await bottle();
    await mavie.tap("Hoje é diferente");
    await mavie.says("Como é hoje?");
    expect(await bottle()).toBeCloseTo(beside, 0);
    await mavie.tap("Voltar");
    await mavie.says("Que bom te ver!");
  }
});

/** How far up and to the right Mavie reaches while waving, with the thickness of their arm. */
const seeWaving = async () => {
  const seen = { head: Infinity, arm: Infinity, right: 0 };
  const from = performance.now();
  while (performance.now() - from < 1500) {
    await new Promise(requestAnimationFrame);
    const head = document.querySelector("[data-mavie] circle").getBoundingClientRect();
    const body = document.querySelector("[data-mavie] path");
    const { a: scale, e: left, f: top } = body.getScreenCTM();
    const { x, y, width } = body.getBBox();
    const half = (parseFloat(getComputedStyle(body).strokeWidth) / 2) * scale;
    seen.head = Math.min(seen.head, head.top);
    seen.arm = Math.min(seen.arm, top + y * scale - half);
    seen.right = Math.max(seen.right, head.right, left + (x + width) * scale + half);
  }
  return seen;
};
