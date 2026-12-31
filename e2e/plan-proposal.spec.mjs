// On a calm day, Mavie proposes once to make a Workout Plan.
import { FRIDAY, TEXT_SIZES, expect, test } from "./mavie.mjs";

const TITLE = "Que tal montar uma ficha?";
const CALM = { plan_proposal: "to_come" };

test("one answer leads to the plan, and nothing proposes it again", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`, CALM);
  const page = await mavie.open();
  await expect(mavie.proposal).toContainText(TITLE);
  await mavie.tap("Bora montar");
  await expect(page).toHaveURL(`${mavie.url}/workout_plan`);
  await mavie.pageRests();
  await expect(mavie.button("Montar uma ficha")).toBeVisible();

  await mavie.tap("Fechar");
  await expect(mavie.proposal).toContainText("Combinado! O plano fica no halter, lá em cima.");
  await expect(mavie.proposal.getByRole("button")).toHaveCount(0);
  await page.reload();
  await expect(mavie.foot).toBeVisible();
  await expect(mavie.proposal).toHaveCount(0);
});

test("the other is as fine, is only said once it is saved, and moves nothing", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`, CALM);
  const page = await mavie.open();
  await expect(mavie.proposal).toContainText(TITLE);
  for (const size of TEXT_SIZES) {
    await mavie.useSmallestPhone(size);
    await mavie.fits();
  }
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Tô bem assim");
  await mavie.says("Não consegui salvar.");
  await expect(mavie.main.getByText(TITLE, { exact: true })).toBeVisible();
  await page.unroute("**/api/actions");
  // Without the words about the trouble, which would make room for others.
  await page.reload();
  await expect(mavie.proposal).toContainText(TITLE);
  await mavie.answersInPlace("Tô bem assim", "Combinado! Se der vontade, é no halter, lá em cima.");

  await mavie.setUp("2026-12-28 09:00");
  await page.reload();
  await expect(mavie.foot).toBeVisible();
  await expect(mavie.proposal).toHaveCount(0);
});
