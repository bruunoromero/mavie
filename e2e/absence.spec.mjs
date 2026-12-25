// What counts as using the app. After two weeks without it, Mavie only writes once a week, so
// what the app does by itself must not count, and coming back must.
import { FRIDAY, expect, test } from "./mavie.mjs";

const SATURDAY = "2026-12-26";
const lastUsed = async (mavie) => (await mavie.state()).last_used;
/** The phone shows or hides the app. */
const show = (page, visible) =>
  page.evaluate((visible) => {
    Object.defineProperty(document, "hidden", { configurable: true, value: !visible });
    document.dispatchEvent(new Event("visibilitychange", { bubbles: true }));
  }, visible);
/** Counts the screens that the app has got, by how it asked. */
function watchScreens(mavie) {
  const got = { GET: 0, POST: 0 };
  mavie.context.on("response", (answer) => {
    if (answer.ok() && answer.url().endsWith("/api/screen")) got[answer.request().method()] += 1;
  });
  return got;
}

test("opening the app counts as using it, but not what an open one loads by itself", async ({ mavie }) => {
  const got = watchScreens(mavie);
  await mavie.setUp(`${FRIDAY} 09:00`, { last_used: "2026-12-20" });
  const page = await mavie.open();
  await expect.poll(() => lastUsed(mavie)).toBe(FRIDAY);

  // The next day, nobody has touched it.
  await mavie.passUntil(`${SATURDAY} 09:00`);
  await expect.poll(() => got.GET).toBeGreaterThan(0);
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
  expect(await lastUsed(mavie)).toBe(FRIDAY);

  await show(page, false);
  await show(page, true);
  await expect.poll(() => lastUsed(mavie)).toBe(SATURDAY);
});

test("an app that starts unseen counts once it is shown", async ({ mavie }) => {
  const got = watchScreens(mavie);
  await mavie.setUp(`${FRIDAY} 09:00`, { last_used: "2026-12-20" });
  await mavie.context.addInitScript(() =>
    Object.defineProperty(document, "hidden", { configurable: true, value: true }),
  );
  const page = await mavie.open();
  await expect.poll(() => got.GET).toBe(1);
  expect(await lastUsed(mavie)).toBe("2026-12-20");
  await show(page, true);
  await expect.poll(() => lastUsed(mavie)).toBe(FRIDAY);
});

test("opening it without a connection counts once there is one", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 09:00`, { last_used: "2026-12-20" });
  await mavie.context.route("**/api/screen", (route) => route.abort());
  const page = await mavie.open();
  await mavie.says("Você está sem internet.");
  await mavie.context.unroute("**/api/screen");
  await page.clock.fastForward(5_100);
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
  expect(await lastUsed(mavie)).toBe(FRIDAY);
});
