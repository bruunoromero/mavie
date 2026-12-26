// The Comeback: after three Home Days without a check-in, a note of the owner and something tiny.
import { AT_HOME, EPISODE, FRIDAY, LATER, TEXT_SIZES, WALK, expect, movingAt, test } from "./mavie.mjs";

const note = (id, text, strong) => ({ id, text, strong });
/** Friday is the fifth Home Day in a row without a check-in. */
const lapse = {
  remembers_since: "2026-12-18",
  fuel: [note(1, "Dormir bem", false), note(2, "Subir a serra com eles", true)],
};

test("it leads with a strong note, only offers something tiny, and ends with a check-in", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`, lapse);
  const page = await mavie.open();
  await mavie.says("Que bom te ver!");
  await expect(mavie.main.getByText("“Subir a serra com eles”")).toBeVisible();
  await expect(mavie.main.getByText("Foi você quem escreveu isso. Vamos de pouquinho?", { exact: true })).toBeVisible();
  // Not beside it.
  await expect(mavie.main.getByText("Dormir bem", { exact: true })).toHaveCount(0);
  const offered = [EPISODE, AT_HOME, "Hoje é diferente"];
  await mavie.offers(offered);
  await mavie.tap("Hoje é diferente");
  await mavie.says("Como é hoje?");
  await expect(mavie.main.getByText("“Subir a serra com eles”")).toHaveCount(0);
  await mavie.tap("Voltar");
  await mavie.offers(offered);

  // A choice that isn't saved is not shown as made, and nothing is lost.
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap(AT_HOME);
  await mavie.says("Não consegui salvar.");
  await mavie.offers(offered);
  await page.unroute("**/api/actions");

  await mavie.tap(AT_HOME);
  await mavie.says("10 minutos, aqui mesmo.");
  await mavie.tap("Não dá agora");
  await mavie.says("Sem problema.");
  await mavie.tap(LATER);
  await mavie.says("Combinado!");
  // It asks for no time.
  await mavie.offers(["Já posso ir"]);
  await mavie.tap("Já posso ir");
  await mavie.says("Me avisa quando chegar.");
  await mavie.tap("Cheguei");
  await expect(mavie.button("Desfazer")).toBeVisible();

  await page.close();
  await mavie.setUp("2026-12-26 09:00");
  await mavie.open();
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
});

test("it waits through the slot, and a skip can be taken back", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 18:44`, { ...lapse, fuel: [] });
  await mavie.open();
  await mavie.says("Que bom te ver!");
  await expect(mavie.main.getByText("Vamos de pouquinho? Conta igualzinho.", { exact: true })).toBeVisible();
  await mavie.passUntil(`${FRIDAY} 19:01`);
  await mavie.says("Que bom te ver!");
  await mavie.tap("Hoje é diferente");
  // How to start is what it already offers.
  await mavie.offers(["Hoje não", "Escritório", "Voltar"]);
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

for (const textSize of TEXT_SIZES) {
  test(`it can offer three, all within reach on the smallest iPhone with text at ${textSize}`, async ({ mavie }) => {
    await mavie.setUp(`${FRIDAY} 09:00`, { ...lapse, ...movingAt("treadmill", "home", "outside") });
    const page = await mavie.open();
    await mavie.useSmallestPhone(textSize);
    await mavie.says("Que bom te ver!");
    await mavie.offers([EPISODE, AT_HOME, WALK, "Hoje é diferente"]);
    await mavie.fits();
    for (const button of [...(await mavie.actions.all()), mavie.foot]) {
      await button.scrollIntoViewIfNeeded();
      // Browsers scroll to whole pixels, and leave out the last part of one.
      await expect(button).toBeInViewport({ ratio: 0.99 });
    }

    await mavie.tap(WALK);
    await mavie.says("10 minutos lá fora.");
    await expect(page.locator("main .fill-trail")).toHaveCount(1);
    await mavie.tap("Comecei");
    await expect(mavie.button("Desfazer")).toBeVisible();
    expect(await mavie.screen()).toMatchObject({ checked_in: true, days_moved: 1 });
  });
}
