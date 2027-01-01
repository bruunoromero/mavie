// Deleting one's account: all or nothing, at the backend and on the phone.
import { FRIDAY, TEXT_SIZES, expect, notes, test } from "./mavie.mjs";

const ANA = "ana@example.com";
const DELETED = "Pronto, apaguei tudo.";

/** From the settings to the question, which stays open. */
async function askToDelete(mavie) {
  await mavie.tap("Apagar minha conta");
  await mavie.pageRests();
  await mavie.tap("Apagar tudo");
  const question = mavie.page.getByRole("dialog");
  await expect(question.getByRole("button", { name: "Deixar como está" })).toBeFocused();
  return question;
}
const confirm = async (mavie) => (await askToDelete(mavie)).getByRole("button", { name: "Apagar para sempre" }).tap();
/** What the phone keeps, apart from the empty values that the app writes whenever it starts. */
const kept = (page) =>
  page.evaluate(() => {
    const all = [...Object.entries(localStorage), ...Object.entries(sessionStorage)];
    return all.filter(([, value]) => /[1-9a-z]/i.test(value.replace(/"\w+":|null|false/g, ""))).map(([key]) => key);
  });

test("an owner deletes their account, and the phone keeps nothing", async ({ mavie, browserName }) => {
  const host = mavie.cookies;
  await mavie.signIn(`as=${ANA}&invited`);
  const ana = mavie.cookies;
  await mavie.setUp(`${FRIDAY} 15:00`, { fuel: notes(1) });
  await mavie.open("/fuel");
  await mavie.tap("Escrever uma nota");
  await mavie.main.getByRole("textbox").fill("Só para mim");
  await mavie.page.evaluate(() => {
    localStorage.setItem("unsaved_workout_5", "5");
  });
  await mavie.page.goto(`${mavie.url}/settings`);
  expect(await kept(mavie.page)).toEqual(expect.arrayContaining(["fuel_open", "unsaved_workout_5"]));

  const question = await askToDelete(mavie);
  await question.getByRole("button", { name: "Deixar como está" }).tap();
  await expect(question).toHaveCount(0);
  expect((await mavie.state()).fuel).toHaveLength(1);
  await expect(mavie.main).toContainText("precisar de um convite novo");
  for (const size of TEXT_SIZES) {
    await mavie.useSmallestPhone(size);
    await mavie.fits();
  }
  await mavie.tap("Apagar tudo");
  let goOn;
  await mavie.page.route("**/api/account", async (route) => {
    await new Promise((resolve) => (goOn = resolve));
    await route.continue();
  });
  await question.getByRole("button", { name: "Apagar para sempre" }).tap();
  await expect(mavie.main.getByRole("status")).toHaveText("Só um instante, estou apagando tudo…");
  goOn();
  await mavie.says(DELETED);
  await expect(mavie.main.getByRole("link", { name: "Entrar com o Google" })).toBeVisible();
  expect(await kept(mavie.page)).toEqual([]);
  // WebKit's cookies are kept for it by the check itself.
  if (browserName !== "webkit") {
    const names = (await mavie.context.cookies("https://localhost")).map(({ name }) => name);
    expect(names).not.toContain("__Host-mavie-session");
  }

  mavie.cookies = ana;
  await expect(mavie.screen()).rejects.toThrow(": 410");
  expect((await mavie.login(`as=${ANA}`)).headers.get("location")).toBe("/?login=refused");
  mavie.cookies = host;
  expect(await mavie.ask("/api/invitations")).toEqual([]);
});

test("the Host deletes their data, begins anew, and the Invitations of others stay", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`, { fuel: notes(1) });
  const invited = await mavie.ask("/api/invitations", { invite: ANA });
  await mavie.open("/settings");
  await expect(mavie.button("Convites")).toBeVisible();
  await mavie.tap("Apagar minha conta");
  await expect(mavie.main).toContainText("começar do zero");
  await expect(mavie.main).not.toContainText("precisar de um convite novo");
  await mavie.tap("Apagar tudo");
  await mavie.page.getByRole("button", { name: "Apagar para sempre" }).tap();
  await mavie.says(DELETED);
  await mavie.signIn();
  expect((await mavie.state()).fuel).toEqual([]);
  expect(await mavie.ask("/api/invitations")).toEqual(invited);
});

test("a deletion that fails is said, and one whose answer got lost is found out", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`, { fuel: notes(1) });
  const page = await mavie.open("/settings");
  await page.evaluate(() => localStorage.setItem("fuel_draft_7", "mine"));
  await page.route("**/api/account", (route) => route.fulfill({ status: 500 }));
  await confirm(mavie);
  await expect(mavie.main.getByRole("alert").filter({ hasText: "Não consegui apagar a sua conta." })).toBeVisible();
  expect(await kept(page)).toContain("fuel_draft_7");
  expect((await mavie.state()).fuel).toHaveLength(1);

  // Without a connection nobody knows, until the backend can be asked again.
  await page.unroute("**/api/account");
  await page.route("**/api/account", async (route) => {
    await route.fetch();
    // The browser never got that answer, and so is still signed in.
    await mavie.context.addCookies(mavie.cookies);
    await mavie.context.unroute("**/api/screen");
    await mavie.context.route("**/api/screen", (screen) => screen.abort());
    await route.abort();
  });
  await mavie.tap("Apagar tudo");
  await page.getByRole("button", { name: "Apagar para sempre" }).tap();
  await expect(mavie.main).toContainText("Você está sem internet.");
  expect(await kept(page)).toContain("fuel_draft_7");
  // Even if the app is closed meanwhile.
  await page.unroute("**/api/account");
  await mavie.context.unroute("**/api/screen");
  await page.goto(mavie.url);
  await mavie.says(DELETED);
  expect(await kept(page)).toEqual([]);
});

test("a deletion that never arrived isn't said to be done once the session is over", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`, { fuel: notes(1) });
  const page = await mavie.open("/settings");
  await page.evaluate(() => localStorage.setItem("fuel_draft_7", "mine"));
  await expect(mavie.button("Apagar minha conta")).toBeVisible();
  await page.route("**/api/**", (route) => route.abort());
  await confirm(mavie);
  await expect(mavie.main).toContainText("Você está sem internet.");
  await page.unroute("**/api/**");
  await mavie.context.clearCookies({ name: "__Host-mavie-session" });
  await page.goto(mavie.url);
  await mavie.says("Oi, eu sou Mavie!");
  expect(await kept(page)).toContain("fuel_draft_7");

  // Back again, they hear that it didn't work, and nothing goes unless they ask once more.
  await mavie.context.addCookies(mavie.cookies);
  await page.reload();
  await expect(mavie.main).toContainText("Não consegui apagar a sua conta.");
  expect((await mavie.state()).fuel).toHaveLength(1);
  expect(await kept(page)).toContain("fuel_draft_7");
  await page.reload();
  await expect(mavie.button("Suas notas")).toBeVisible();
  await expect(mavie.main).not.toContainText("Não consegui apagar a sua conta.");
});

test("a deletion that stops halfway is brought to its end", async ({ mavie }) => {
  const host = mavie.cookies;
  await mavie.signIn(`as=${ANA}&invited`);
  await mavie.setUp(`${FRIDAY} 15:00`);
  const page = await mavie.open("/settings");
  await page.route(
    "**/api/account",
    async (route) => {
      await mavie.ask("/api/debug/erase", {});
      await route.fulfill({ status: 500 });
    },
    { times: 1 },
  );
  await confirm(mavie);
  await mavie.says(DELETED);
  mavie.cookies = host;
  expect(await mavie.ask("/api/invitations")).toEqual([]);
  // So the next Invitation isn't lost, and it isn't either if nothing ended the first one.
  for (const _ of [1, 2]) {
    mavie.cookies = host;
    await mavie.ask("/api/invitations", { invite: ANA });
    await mavie.signIn(`as=${ANA}`);
    await mavie.screen();
    await mavie.ask("/api/debug/erase", {});
  }

  mavie.cookies = host;
  await mavie.ask("/api/debug/erase", {});
  await expect(mavie.ask("/api/invitations")).rejects.toThrow(": 410");
  await expect(mavie.ask("/api/invitations", { invite: ANA })).rejects.toThrow(": 410");
});
