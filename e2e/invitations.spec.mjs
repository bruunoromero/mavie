// The Host's page: inviting people and taking their access away, which nobody else can.
import { ERASED, FRIDAY, TEXT_SIZES, expect, notes, objectIn, test } from "./mavie.mjs";

const ANA = "ana@example.com";
const waiting = (address) => ({ address, has_joined: false });
const joined = (address) => ({ address, has_joined: true });
const list = (mavie) => mavie.ask("/api/invitations");
const change = (mavie, action) => mavie.ask("/api/invitations", action);

test("only the Host may ask, and is told no more than addresses", async ({ mavie }) => {
  const host = mavie.cookies;
  expect(await list(mavie)).toEqual([]);
  expect(await change(mavie, { invite: `  ${ANA} ` })).toEqual([waiting(ANA)]);
  expect(await change(mavie, { invite: "ANA@Example.com" })).toEqual([waiting(ANA)]);
  expect(await change(mavie, { invite: "bia@example.com" })).toEqual([waiting("bia@example.com"), waiting(ANA)]);
  for (const wrong of [{ invite: "ana" }, { invite: `${"a".repeat(300)}@example.com` }, { end: joined("HOST@example.com") }, "no"])
    await expect(change(mavie, wrong)).rejects.toThrow(": 400");

  await mavie.signIn(`as=${ANA}`);
  const ana = mavie.cookies;
  for (const action of [undefined, { invite: "carla@example.com" }, { end: waiting("bia@example.com") }, { end: joined(ANA) }, "no"])
    await expect(change(mavie, action)).rejects.toThrow(": 403");

  // Ana joined since the Host saw the list, and so nothing of hers may go.
  mavie.cookies = host;
  expect(await change(mavie, { end: waiting(ANA) })).toEqual([waiting("bia@example.com"), joined(ANA)]);
  expect(await change(mavie, { invite: ANA })).toEqual([waiting("bia@example.com"), joined(ANA)]);
  mavie.cookies = ana;
  await mavie.screen();
});

test("the Host invites somebody, and takes their access away", async ({ mavie }) => {
  test.setTimeout(60_000);
  await mavie.allowClipboard();
  await mavie.setUp(`${FRIDAY} 15:00`);
  const host = mavie.cookies;
  const page = await mavie.open("/settings");
  await mavie.tap("Convites");
  await mavie.pageRests();
  const field = mavie.main.getByRole("textbox", { name: "Endereço do Google" });
  await expect(mavie.button("Convidar")).toBeDisabled();
  const unusable = mavie.main.getByRole("alert").filter({ hasText: "Falta alguma coisa nesse endereço." });
  await field.fill("ana@example");
  await expect(mavie.button("Convidar")).toBeDisabled();
  await expect(unusable).toHaveCount(0);
  await field.press("Enter");
  await expect(unusable).toBeVisible();
  for (const size of TEXT_SIZES) {
    await mavie.useSmallestPhone(size);
    await mavie.fits();
  }
  await field.fill(ANA);
  await expect(unusable).toHaveCount(0);
  await mavie.tap("Convidar");
  await expect(field).toHaveValue("");
  const row = mavie.main.getByRole("listitem").filter({ hasText: ANA });
  await expect(row).toContainText("Ainda não entrou");
  await mavie.tap(`Copiar convite de ${ANA}`);
  await expect(row).toContainText("Pronto, copiei o convite.");
  // The words about a second copy last as long as those about the first.
  await page.clock.runFor(3000);
  await mavie.tap(`Copiar convite de ${ANA}`);
  await page.clock.runFor(2500);
  await expect(row).toContainText("Pronto, copiei o convite.");
  await page.clock.runFor(5000);
  await expect(row).toContainText("Ainda não entrou");
  const copied = await page.evaluate(() => navigator.clipboard.readText());
  expect(copied).toContain(mavie.url);
  expect(copied).toContain(ANA);

  await mavie.tap(`Cancelar convite de ${ANA}`);
  await expect(row).toHaveCount(0);
  await expect(mavie.main.getByRole("heading", { name: "Convidar alguém" })).toBeFocused();
  expect(await list(mavie)).toEqual([]);
  await mavie.ask("/api/invitations", { invite: "bia@example.com" });

  // Ana joins, and something is due soon.
  await mavie.signIn(`as=${ANA}&invited`);
  await mavie.setUp(`${FRIDAY} 15:00`, { fuel: notes(1) });
  const ana = mavie.cookies;
  const phone = await mavie.context.newPage();
  await phone.goto(mavie.url);
  await expect(phone.getByRole("button", { name: "Suas notas", exact: true })).toBeVisible();
  mavie.cookies = host;
  await mavie.context.addCookies(host);
  await page.bringToFront();
  // The phone was Ana's meanwhile, and so the app starts anew.
  await page.reload();
  await expect(mavie.button("Suas notas")).toBeVisible();
  await page.goto(`${mavie.url}/invitations`);
  await expect(row).toContainText("Já entrou");
  for (const size of TEXT_SIZES) {
    await mavie.useSmallestPhone(size);
    await mavie.fits();
  }
  await mavie.tap(`Tirar o acesso de ${ANA}`);
  const question = page.getByRole("dialog", { name: `Tirar o acesso de ${ANA}?` });
  await expect(question.getByRole("button", { name: "Deixar como está" })).toBeFocused();
  await question.getByRole("button", { name: "Deixar como está" }).tap();
  await expect(question).toHaveCount(0);
  expect(await list(mavie)).toEqual([joined(ANA), waiting("bia@example.com")]);
  await mavie.tap(`Tirar o acesso de ${ANA}`);
  await question.getByRole("button", { name: "Tirar o acesso" }).tap();
  await expect(row).toHaveCount(0);
  await expect(mavie.main.getByRole("heading", { name: "Quem eu conheço" })).toBeFocused();

  mavie.cookies = ana;
  await expect(mavie.screen()).rejects.toThrow(": 410");
  await mavie.context.addCookies(ana);
  await phone.bringToFront();
  await phone.reload();
  await expect(phone.locator("h1").first()).toHaveText(ERASED);
  expect((await mavie.login(`as=${ANA}`)).headers.get("location")).toBe("/?login=refused");
  await mavie.signIn(`as=${ANA}&invited`);
  expect(objectIn(mavie.cookies[0].value)).not.toBe(objectIn(ana[0].value));
});

test("the Host's own address needs no Invitation, and the button keeps the focus", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`);
  const page = await mavie.open("/invitations");
  await mavie.main.getByRole("textbox", { name: "Endereço do Google" }).fill("HOST@example.com");
  const invite = mavie.button("Convidar");
  await invite.focus();
  await page.keyboard.press("Enter");
  await expect(mavie.main.getByRole("alert").filter({ hasText: "Esse endereço é o seu." })).toBeVisible();
  await expect(invite).toBeFocused();
  for (const size of TEXT_SIZES) {
    await mavie.useSmallestPhone(size);
    await mavie.fits();
  }
});

test("whoever isn't the Host sees nothing of the Invitations", async ({ mavie }) => {
  await mavie.signIn(`as=${ANA}&invited`);
  await mavie.setUp(`${FRIDAY} 15:00`);
  const page = await mavie.open();
  const refused = () => page.waitForResponse((it) => it.url().endsWith("/api/invitations") && it.status() === 403);
  const asked = refused();
  await mavie.tap("Ajustes");
  await asked;
  await mavie.says("Ajustes");
  await expect(mavie.button("Convites")).toHaveCount(0);
  await page.goto(`${mavie.url}/invitations`);
  await mavie.says("Ajustes");
});

test("an Invitation that may not have been saved is looked for", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`);
  const page = await mavie.open("/invitations");
  const field = mavie.main.getByRole("textbox", { name: "Endereço do Google" });
  const lose = (arrives) =>
    page.route("**/api/invitations", async (route) => {
      if (route.request().method() === "GET") return route.continue();
      if (arrives) await route.fetch();
      await route.fulfill({ status: 500 });
    });
  await lose(false);
  await field.fill(ANA);
  await mavie.tap("Convidar");
  await expect(mavie.main.getByRole("alert").filter({ hasText: "Não consegui salvar." })).toBeVisible();
  await expect(field).toHaveValue(ANA);
  await page.unroute("**/api/invitations");
  await lose(true);
  await mavie.tap("Convidar");
  await expect(field).toHaveValue("");
  await expect(mavie.main.getByText(ANA)).toBeVisible();
  await expect(mavie.main.getByText("Não consegui salvar.")).toHaveCount(0);
});
