// Who gets in, and that nobody ever reaches what another owner stored.
import { createHash, createHmac } from "node:crypto";
import { ERASED, FRIDAY, TEXT_SIZES, expect, notes, objectIn, test } from "./mavie.mjs";

const SIGN_IN = "Oi, eu sou Mavie!";
const ANA = "as=ana@example.com";

/** Where a login leads: the owner's object, or nothing for whoever is refused. */
const objectOf = (answer) => {
  const session = answer.headers.getSetCookie().find((it) => it.startsWith("__Host-mavie-session="));
  expect(answer.headers.get("location")).toBe(session ? "/" : "/?login=refused");
  return session && objectIn(session.split("=")[1]);
};

test("two owners never see each other's data", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`, { fuel: notes(1) });
  const host = mavie.cookies;

  await mavie.signIn(`${ANA}&invited`);
  await mavie.setUp(`${FRIDAY} 15:00`);
  expect((await mavie.state()).fuel).toEqual([]);
  await mavie.act({ write_fuel: { id: 7, text: "Dançar com a Bia", original: "" } });
  const page = await mavie.open("/fuel");
  await expect(mavie.main.getByText("Dançar com a Bia")).toBeVisible();
  await expect(mavie.main.getByText("Subir a serra")).toHaveCount(0);

  await mavie.context.addCookies(host);
  await page.reload();
  await expect(mavie.main.getByText("Subir a serra")).toBeVisible();
  await expect(mavie.main.getByText("Dançar com a Bia")).toHaveCount(0);
});

test("what an owner left on the phone never reaches the next one", async ({ mavie }) => {
  const host = mavie.cookies;
  const enter = async (query) => {
    await mavie.signIn(query);
    await mavie.setUp(`${FRIDAY} 15:00`);
  };
  /** A set that couldn't be saved, with a note that isn't finished, as the app keeps them. */
  const leave = (page) =>
    page.evaluate((day) => {
      const changed = [Date.parse(`${day}T17:30:00Z`)];
      const exercise = { exercise: "treadmill", amount: { minutes: 10 }, sets: [{ count: 10 }], changed };
      const workout = { id: 5, day, started: `${day}T17:00:00Z`, day_ends: "2026-12-26T07:00:00Z", exercises: [exercise] };
      localStorage.setItem("unsaved_workout_5", JSON.stringify(workout));
      localStorage.setItem("fuel_draft_7", "mine");
    }, FRIDAY);
  const isKept = (page) => page.evaluate(() => ["unsaved_workout_5", "fuel_draft_7"].map((key) => localStorage.getItem(key) !== null));
  const workouts = async () => (await mavie.state()).workouts;
  const signOut = async (page) => {
    await mavie.context.clearCookies({ name: "__Host-mavie-session" });
    await page.goto(mavie.url);
    await mavie.says(SIGN_IN);
  };

  // Ana's session is over, and Bia signs in.
  await enter(`${ANA}&invited`);
  const page = await mavie.open();
  await expect(mavie.button("Suas notas")).toBeVisible();
  await signOut(page);
  await leave(page);
  await enter("as=bia@example.com&invited");
  const bia = mavie.cookies;
  await page.reload();
  // Only once the phone is empty and the app has started anew.
  await expect(mavie.button("Suas notas")).toBeVisible();
  expect(await isKept(page)).toEqual([false, false]);
  expect(await workouts()).toEqual([]);

  // When it is Bia again, it is still there.
  await signOut(page);
  await leave(page);
  await page.reload();
  await mavie.says(SIGN_IN);
  expect(await isKept(page)).toEqual([true, true]);
  await mavie.signIn("as=bia@example.com");
  await page.reload();
  await expect.poll(async () => (await workouts()).length).toBe(1);
  expect((await isKept(page))[1]).toBe(true);

  // The Host takes the access away.
  await leave(page);
  mavie.cookies = host;
  await mavie.ask("/api/invitations", { end: { address: "bia@example.com", has_joined: true } });
  mavie.cookies = bia;
  await page.reload();
  await mavie.says(ERASED);
  expect(await isKept(page)).toEqual([false, false]);
  for (const size of TEXT_SIZES) {
    await mavie.useSmallestPhone(size);
    await mavie.fits();
  }
});

/** Signs in, as an owner who is through the welcome. */
const enter = async (mavie, query) => {
  await mavie.signIn(query);
  await mavie.setUp(`${FRIDAY} 15:00`);
};
const BIA = "as=bia@example.com&invited";

test("a page that waits to leave the phone sends nothing of the owner before", async ({ mavie }) => {
  // It never says what is subscribed.
  await mavie.context.addInitScript(() => {
    Object.defineProperty(ServiceWorkerContainer.prototype, "getRegistration", { value: () => new Promise(() => {}) });
  });
  await enter(mavie, `${ANA}&invited`);
  const page = await mavie.open();
  await expect(mavie.button("Suas notas")).toBeVisible();
  await page.evaluate((day) => {
    const workout = { id: 5, day, started: `${day}T17:00:00Z`, day_ends: "2026-12-26T07:00:00Z", exercises: [] };
    localStorage.setItem("unsaved_workout_5", JSON.stringify(workout));
  }, FRIDAY);
  await enter(mavie, BIA);
  await page.reload();
  await expect.poll(() => page.evaluate(() => localStorage.getItem("unsaved_workout_5"))).toBeNull();
  const sent = [];
  page.on("request", (it) => it.url().includes("/api/") && sent.push(it.url()));
  // The app looks again all that time.
  await page.clock.runFor(12_000);
  await page.evaluate(() => window.dispatchEvent(new Event("online")));
  await page.waitForTimeout(500); // real time
  expect(sent).toEqual([]);
  expect((await mavie.state()).workouts).toEqual([]);
  await page.clock.runFor(5000);
  await expect(mavie.button("Suas notas")).toBeVisible();
  expect((await mavie.state()).workouts).toEqual([]);
});

test("a window of the owner before gives the next one nothing, and takes nothing away", async ({ mavie }) => {
  await enter(mavie, `${ANA}&invited`);
  const old = await mavie.open("/fuel");
  await mavie.tap("Escrever uma nota");
  const field = mavie.main.getByRole("textbox");
  await field.fill("Segredo da Ana");
  await enter(mavie, BIA);
  const page = await mavie.context.newPage();
  await page.clock.install({ time: mavie.now });
  await page.goto(mavie.url);
  await expect(page.getByRole("button", { name: "Suas notas", exact: true })).toBeVisible();
  const kept = () => page.evaluate(() => JSON.stringify({ ...localStorage }));
  expect(await kept()).not.toContain("Segredo");
  await page.evaluate(() => localStorage.setItem("fuel_draft_7", "mine"));

  await field.fill("Segredo da Ana, e mais");
  expect(await kept()).not.toContain("Segredo");
  await mavie.tap("Salvar");
  await expect(mavie.button("Suas notas")).toBeVisible();
  await expect(old.getByText("Segredo")).toHaveCount(0);
  expect((await mavie.state()).fuel).toEqual([]);
  expect(await kept()).not.toContain("Segredo");
  expect(await page.evaluate(() => localStorage.getItem("fuel_draft_7"))).toBe("mine");
});

test("what tells whose data a phone keeps outlives a changed session secret", async ({ mavie }) => {
  const object = objectIn(mavie.cookies[0].value);
  const { headers } = await fetch(`${mavie.server}/api/screen`, { headers: mavie.headers });
  const hash = createHash("sha256").update(`mavie/owner-mark/v2\0${object}`).digest("base64url");
  expect(headers.get("owner-mark")).toBe(hash);
});

test("a session is renewed once a day, so a late answer hardly ever brings back the one before", async ({ mavie }) => {
  const [{ name, value }] = mavie.cookies;
  const renewed = async (session) => {
    const headers = { ...mavie.headers, Cookie: `${name}=${session}` };
    const answer = await fetch(`${mavie.server}/api/screen`, { headers });
    expect(answer.status).toBe(200);
    return answer.headers.getSetCookie().length > 0;
  };
  expect(await renewed(value)).toBe(false);
  // As it would be a day later, signed with the secret of backend/src/auth/local.rs.
  const message = `${objectIn(value)}.${Number(value.split(".")[1]) - 25 * 60 * 60}`;
  const signature = createHmac("sha256", "mavie-local-login").update(`mavie/session/v2\0${message}`).digest("base64url");
  expect(await renewed(`${message}.${signature}`)).toBe(true);
});

test("an Invitation lets one account in, and from then on its ID counts", async ({ mavie }) => {
  const enter = async (query) => objectOf(await mavie.login(query));
  expect(await enter(ANA)).toBeUndefined();
  expect(await enter(`${ANA}&invited&unverified`)).toBeUndefined();

  // Two first sign-ins at once lead to one object.
  const [ana, again] = await Promise.all([enter("as=Ana@Example.com&id=1"), enter(`${ANA}&id=1`)]);
  expect(ana).toBeTruthy();
  expect(again).toBe(ana);
  expect(await enter("as=ana.silva@example.com&id=1")).toBe(ana);
  expect(await enter(`${ANA}&id=2`)).toBeUndefined();
  expect(await enter(`as=ANA@example.com&invited&id=2`)).toBeUndefined();

  const hosts = await Promise.all([enter(), enter("as=HOST@example.com&id=host@example.com")]);
  expect(hosts[0]).toBeTruthy();
  expect(hosts[1]).toBe(hosts[0]);
  expect(hosts[0]).not.toBe(ana);
  expect(await enter("as=host@example.com&id=3&unverified")).toBeUndefined();
});

test("a session that isn't one of today's is refused", async ({ mavie }) => {
  const [{ name, value }] = mavie.cookies;
  const [object, expiry, signature] = value.split(".");
  const status = async (session) => {
    const headers = { Cookie: `${name}=${session}`, "Time-Zone": "America/Sao_Paulo" };
    return (await fetch(`${mavie.server}/api/screen`, { headers })).status;
  };
  expect(await status(value)).toBe(200);
  await mavie.signIn(`${ANA}&invited`);
  const other = objectIn(mavie.cookies[0].value);
  const wrong = [
    // From before there was more than one owner.
    `${expiry}.${signature}`,
    `${other}.${expiry}.${signature}`,
    `${object}.${Number(expiry) + 1}.${signature}`,
    `${object}.${expiry}.`,
    "",
  ];
  for (const session of wrong) expect(await status(session), session).toBe(401);
});

test("an owner who is gone is refused everywhere, and never comes back", async ({ mavie }) => {
  await mavie.signIn(`${ANA}&invited`);
  // Something is due soon, and the app is open.
  await mavie.setUp(`${FRIDAY} 10:29`, { fuel: notes(1) });
  const page = await mavie.open();
  await expect(mavie.button("Suas notas")).toBeVisible();

  // What was still on its way then is refused too, and doesn't write into what was erased.
  const sent = new TransformStream();
  const late = fetch(`${mavie.server}/api/actions`, {
    method: "POST",
    duplex: "half",
    headers: mavie.headers,
    body: sent.readable.pipeThrough(new TextEncoderStream()),
  });
  const writer = sent.writable.getWriter();
  await writer.write('{"write_fuel":');
  await mavie.ask("/api/debug/erase", {});
  await writer.write('{"id":7,"text":"Oi","original":""}}');
  await writer.close();
  expect((await late).status).toBe(410);

  const refused = async () => {
    const asked = [
      ["/api/screen"],
      ["/api/screen", {}],
      ["/api/actions", { write_fuel: { id: 7, text: "Oi", original: "" } }],
      ["/api/actions", "nonsense"],
      ["/api/push/key", {}],
      ["/api/push/subscription", {}],
      ["/api/debug/setup", { now: new Date(), state: {} }],
      ["/api/debug/state"],
    ];
    for (const [path, body] of asked) await expect(mavie.ask(path, body), path).rejects.toThrow(`${path}: 410`);
  };
  await refused();
  await refused();
  await page.reload();
  await mavie.says(ERASED);

  expect(objectOf(await mavie.login(ANA))).toBeUndefined();
  await refused();
  // A new Invitation begins anew.
  await mavie.signIn(`${ANA}&invited`);
  expect((await mavie.state()).fuel).toEqual([]);
});

test("the Host whose data is erased begins anew", async ({ mavie }) => {
  const [before] = mavie.cookies;
  await mavie.setUp(`${FRIDAY} 15:00`, { fuel: notes(1) });
  await mavie.ask("/api/debug/erase", {});
  await mavie.signIn();
  expect(objectIn(mavie.cookies[0].value)).not.toBe(objectIn(before.value));
  expect((await mavie.state()).fuel).toEqual([]);
});

test("a refused account is told which address it was", async ({ mavie, browserName }) => {
  test.skip(browserName === "webkit", "it takes no secure cookies from http://localhost");
  const address = "um.endereco.bem.comprido.da.ana+mavie@example.com";
  await mavie.context.clearCookies({ name: "__Host-mavie-session" });
  await mavie.setUp(`${FRIDAY} 15:00`);
  const page = await mavie.open(`/api/auth/login?as=${encodeURIComponent(address)}`);
  await mavie.says("Esta conta não tem acesso.");
  await expect(mavie.main.getByRole("alert")).toContainText(`Você escolheu ${address}.`);
  await expect(page).toHaveURL(`${mavie.url}/?login=refused`);
  for (const size of TEXT_SIZES) {
    await mavie.useSmallestPhone(size);
    await mavie.fits();
  }
});
