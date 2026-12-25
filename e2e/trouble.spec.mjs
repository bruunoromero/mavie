// What the app does without a connection, and when an answer gets lost.
import { FRIDAY, expect, test } from "./mavie.mjs";

const OFFLINE = "Você está sem internet.";

test("a start that isn't saved is not shown as one", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 21:00`);
  const page = await mavie.open();
  await page.route("**/api/actions", (route) => route.abort());
  await mavie.tap("Comecei");
  await mavie.says("Não consegui salvar.");
  await page.unroute("**/api/actions");
  await mavie.tap("Comecei");
  await expect(mavie.button("Desfazer")).toBeVisible();
});

test("a start whose answer gets lost is shown once it is known", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 21:00`);
  const page = await mavie.open();
  await page.route("**/api/actions", async (route) => {
    await route.fetch();
    await route.abort();
  });
  await mavie.tap("Comecei");
  await expect(mavie.button("Desfazer")).toBeVisible();
  expect((await mavie.state()).check_ins).toHaveLength(1);
});

test("retries rebuild nothing on an offline page", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`);
  let requests = 0;
  await mavie.context.route("**/api/screen", (route) => {
    requests += 1;
    return route.abort();
  });
  const page = await mavie.open("/fuel");
  await expect(mavie.main.getByText(OFFLINE)).toBeVisible();
  await page.clock.fastForward(2_000);
  await mavie.button("Tentar de novo").focus();
  await page.evaluate(() => {
    window.rebuilt = 0;
    const count = (changes) =>
      changes
        .flatMap(({ addedNodes, removedNodes }) => [...addedNodes, ...removedNodes])
        .filter((node) => node.nodeType === Node.ELEMENT_NODE).length;
    new MutationObserver((changes) => (window.rebuilt += count(changes))).observe(
      document.querySelector("main:not([inert])"),
      { childList: true, subtree: true },
    );
  });
  const before = requests;
  await expect
    .poll(async () => {
      await page.clock.fastForward(5_100);
      return requests - before;
    })
    .toBeGreaterThanOrEqual(2);
  expect(await page.evaluate(() => window.rebuilt)).toBe(0);
  await expect(mavie.button("Tentar de novo")).toBeFocused();
});

test.describe("installed", () => {
  test.use({ serviceWorkers: "allow" });

  test("opens offline, and goes on once the connection is back", async ({ mavie, context }) => {
    await mavie.setUp(`${FRIDAY} 21:00`);
    const page = await mavie.open();
    await mavie.says("Boa noite!");
    await page.evaluate(() => navigator.serviceWorker.ready);
    await context.setOffline(true);
    await mavie.says(OFFLINE);
    const answer = await page.goto("/");
    expect(answer.fromServiceWorker()).toBe(true);
    await mavie.says(OFFLINE);
    await context.setOffline(false);
    await page.clock.fastForward(5_100);
    await mavie.says("Boa noite!");
  });
});
