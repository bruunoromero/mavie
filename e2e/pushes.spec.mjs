// Pushes, from the rules to the notification. Apple's part of the way isn't checked.
import { FRIDAY, THURSDAY, expect, test } from "./mavie.mjs";
import { shownByPhone } from "./push-service.mjs";

test.use({ serviceWorkers: "allow", permissions: ["notifications"] });

const QUESTION = { message: "question", opens: "home" };

/** Taps the one notification that is there. */
const tapNotification = (mavie) =>
  worker(mavie).evaluate(async () => {
    const [notification] = await registration.getNotifications();
    dispatchEvent(new NotificationEvent("notificationclick", { notification }));
  });

/** Opens the app on a phone that `pushService` can reach. */
async function openSubscribed(mavie, pushService) {
  await mavie.context.exposeFunction("subscription", () => pushService.subscribe());
  await mavie.context.addInitScript(() => {
    let current = null;
    PushManager.prototype.getSubscription = async () => current;
    PushManager.prototype.subscribe = async () => {
      if (!current) {
        const given = await window.subscription();
        current = Object.create(PushSubscription.prototype);
        current.toJSON = () => given;
        current.unsubscribe = async () => ((current = null), true);
      }
      return current;
    };
  });
  await mavie.open();
  await expect.poll(async () => (await mavie.state()).phone).toBeTruthy();
}

/** Hands a push to the service worker, as the phone does. */
async function deliver(mavie, push) {
  const { page, url } = mavie;
  const browser = await page.context().newCDPSession(page);
  const registered = new Promise((found) =>
    browser.on("ServiceWorker.workerRegistrationUpdated", ({ registrations }) => {
      const ours = registrations.find(({ scopeURL }) => scopeURL.startsWith(url));
      if (ours) found(ours.registrationId);
    }),
  );
  await browser.send("ServiceWorker.enable");
  const registrationId = await registered;
  const data = JSON.stringify(push);
  await browser.send("ServiceWorker.deliverPushMessage", { origin: url, registrationId, data });
  // Chromium loses a notification if it is asked for them before this one is on the screen.
  await new Promise((resolve) => setTimeout(resolve, 300));
}

/** Loads the address of a declarative push, as an iPhone does when it is tapped. */
const load = async ({ page }, text) => {
  await page.evaluate(() => navigator.serviceWorker.ready);
  // What a load that ends without content says here.
  await page.goto(shownByPhone(text).navigate).catch((error) => {
    if (!error.message.includes("ERR_ABORTED")) throw error;
  });
};

/** Taps a declarative push while the app is open, which opens the page itself. */
async function tapOnPhone(mavie, text) {
  const { page } = mavie;
  const steps = await mavie.steps();
  await page.evaluate(() => (window.isSame = true));
  await load(mavie, text);
  expect(await page.evaluate(() => window.isSame)).toBe(true);
  expect(await mavie.steps()).toBe(steps);
}

const worker = ({ context }) => context.serviceWorkers()[0];
const shown = (mavie) =>
  worker(mavie).evaluate(async () => (await registration.getNotifications()).map(({ title }) => title));
const shownBodies = (mavie) =>
  worker(mavie).evaluate(async () => (await registration.getNotifications()).map(({ body }) => body));

test("the question comes at 10:30, once, and only without an answer", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await openSubscribed(mavie, pushService);
  await mavie.setUp(`${FRIDAY} 10:29`);
  expect(pushService.pushes).toEqual([]);
  await mavie.setUp(`${FRIDAY} 10:30`);
  expect(pushService.pushes).toMatchObject([{ ...QUESTION, ttl: expect.any(Number) }]);
  // Until 18:45, when the Launch Sequence of the Usual Slot begins.
  expect(pushService.pushes[0].ttl).toBeGreaterThan(8.15 * 3600);
  expect(pushService.pushes[0].ttl).toBeLessThanOrEqual(8.25 * 3600);
  await mavie.setUp(`${FRIDAY} 10:31`);
  await mavie.setUp("2026-12-26 09:00");
  await mavie.act({ answer: { slot: "lunch" } });
  await mavie.setUp("2026-12-26 10:30");
  expect(pushService.pushes).toHaveLength(1);
});

test("nudges follow up around the slot, until a check-in", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await openSubscribed(mavie, pushService);
  await mavie.tap("13:00 Almoço");
  await expect(mavie.main.getByText("Eu te chamo. Até lá, o dia é seu.")).toBeVisible();
  const sent = () => pushService.pushes.map(({ message }) => message);
  await mavie.setUp(`${FRIDAY} 12:44`);
  expect(sent()).toEqual([]);
  await mavie.setUp(`${FRIDAY} 12:45`);
  await mavie.setUp(`${FRIDAY} 12:46`);
  expect(sent()).toEqual(["nudge_first"]);
  await mavie.setUp(`${FRIDAY} 12:55`);
  await mavie.setUp(`${FRIDAY} 13:05`);
  await mavie.setUp(`${FRIDAY} 13:15`);
  expect(sent()).toEqual(["nudge_first", "nudge_before", "nudge_after", "nudge_last"]);
  // Another slot has a series of its own, and the check-in ends it.
  await mavie.act({ answer: { slot: "after_work" } });
  await mavie.setUp(`${FRIDAY} 18:45`);
  expect(sent()).toHaveLength(5);
  await mavie.act({ check_in: "movement" });
  for (const time of ["18:55", "19:05", "19:15"]) await mavie.setUp(`${FRIDAY} ${time}`);
  expect(sent()).toHaveLength(5);

  // Each has words of its own, and leads to the home.
  for (const [message, title] of [
    ["nudge_first", "Daqui a pouco, a gente vai."],
    ["nudge_before", "Está quase na hora!"],
    ["nudge_after", "Chegou a nossa hora!"],
    ["nudge_last", "Ainda dá tempo."],
    ["nudge_on_the_way", "E aí, chegou?"],
    ["nudge_tiny_version", "E aí, começou?"],
  ]) {
    await deliver(mavie, { message, opens: "home" });
    await expect.poll(() => shown(mavie)).toContain(title);
  }
});

test("some nudges carry a note, a long one shortened", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.act({ write_fuel: { id: 1, text: "Custa R$& nada: subir a serra" } });
  await mavie.act({ write_fuel: { id: 2, text: "Rir alto com eles\n".repeat(200).trim() } });
  await openSubscribed(mavie, pushService);
  await mavie.act({ answer: { slot: "lunch" } });
  for (const time of ["12:45", "12:55", "13:05", "13:15"]) await mavie.setUp(`${FRIDAY} ${time}`);
  const long = "Rir alto com eles ".repeat(4).trim() + " Rir…";
  expect(pushService.pushes).toMatchObject([
    { message: "nudge_first" },
    { message: "nudge_before", note: "Custa R$& nada: subir a serra" },
    { message: "nudge_after" },
    { message: "nudge_last", note: long },
  ]);
  for (const push of pushService.pushes) await deliver(mavie, push);
  await expect.poll(async () => (await shown(mavie)).sort()).toEqual(
    [
      "Daqui a pouco, a gente vai.",
      "“Custa R$& nada: subir a serra”",
      "Chegou a nossa hora!",
      `“${long}”`,
    ].sort(),
  );
  // A note that this service worker can't read leaves the message its own words.
  await deliver(mavie, { message: "nudge_before", note: { from: "a newer backend" } });
  await expect.poll(() => shown(mavie)).toContain("Está quase na hora!");
});

test("each push has other words than the last, also where the service worker chooses them", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await mavie.act({ write_fuel: { id: 1, text: "Subir a serra" } });
  await openSubscribed(mavie, pushService);
  for (const day of [FRIDAY, "2026-12-26"]) {
    await mavie.setUp(`${day} 09:00`);
    await mavie.act({ answer: { slot: "lunch" } });
    for (const time of ["12:45", "12:55"]) await mavie.setUp(`${day} ${time}`);
    await mavie.act({ check_in: "movement" });
  }
  const words = ({ title, body }) => `${title} ${body}`;
  const chosen = pushService.texts.map((text) => words(shownByPhone(text)));
  expect(chosen).toEqual([
    "Daqui a pouco, a gente vai. Vai salvando o que está fazendo.",
    "“Subir a serra” Bora? Eu já calcei o tênis.",
    "Já, já é a nossa vez. Termina essa parte com calma.",
    "“Subir a serra” Vem comigo?",
  ]);

  const all = () =>
    worker(mavie).evaluate(async () =>
      (await registration.getNotifications()).map(({ title, body }) => `${title} ${body}`).sort(),
    );
  for (const { message, wording, note } of pushService.pushes) await deliver(mavie, { message, wording, note });
  await expect.poll(all).toEqual([...chosen].sort());
  // One that only a newer version knows.
  await deliver(mavie, { message: "nudge_last", wording: 99 });
  const first = "Ainda dá tempo. Do jeito que der. Começar já vale.";
  await expect.poll(all).toEqual([...chosen, first].sort());
});

test("not feeling well stops the nudges, unless it is taken back", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await openSubscribed(mavie, pushService);
  await mavie.act({ answer: { slot: "lunch" } });
  await mavie.passUntil(`${FRIDAY} 12:45`);
  await mavie.page.reload();
  await mavie.tap("Não dá agora");
  await mavie.main.getByRole("button", { name: "Não estou me sentindo bem" }).tap();
  await mavie.says("Então hoje é descanso.");
  for (const time of ["12:55", "13:05"]) await mavie.passUntil(`${FRIDAY} ${time}`);
  expect(pushService.pushes).toHaveLength(1);
  await mavie.tap("Desfazer");
  await mavie.says("Chegou a nossa hora!");
  await mavie.passUntil(`${FRIDAY} 13:15`);
  expect(pushService.pushes.map(({ message }) => message)).toEqual(["nudge_first", "nudge_last"]);
});

test("a meeting moves the nudges, and a late one still leads to its step", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 19:04`, { answers: { [FRIDAY]: { slot: "after_work" } } });
  await openSubscribed(mavie, pushService);
  await mavie.setUp(`${FRIDAY} 19:05`);
  await mavie.passUntil(`${FRIDAY} 19:14`);
  // The screen from before the phone was saved offers no call yet.
  await mavie.page.reload();
  await mavie.tap("Não dá agora");
  await expect(mavie.main.getByText("Me chama em 30 minutos")).toBeVisible();
  await mavie.main.getByRole("button", { name: "Estou em reunião" }).tap();
  await mavie.says("Boa reunião!");
  await expect(mavie.main.getByText("Volto às 19:44.")).toBeVisible();
  const sent = () => pushService.pushes.map(({ message }) => message);
  await mavie.setUp(`${FRIDAY} 19:43`);
  expect(sent()).toEqual(["nudge_after"]);
  await mavie.passUntil(`${FRIDAY} 19:45`);
  expect(sent()).toEqual(["nudge_after", "nudge_after_meeting"]);
  await mavie.says("Chegou a nossa hora!");

  // Nothing was left this time, so one more comes.
  await mavie.tap("Não dá agora");
  await mavie.main.getByRole("button", { name: "Estou em reunião" }).tap();
  await expect(mavie.main.getByText("Volto às 20:15.")).toBeVisible();
  await mavie.passUntil(`${FRIDAY} 20:16`);
  expect(sent()).toHaveLength(3);
  await deliver(mavie, pushService.pushes[2]);
  await expect.poll(() => shown(mavie)).toEqual(["Reunião encerrada?"]);
  await tapNotification(mavie);
  await mavie.says("Chegou a nossa hora!");
  await mavie.tap("Tô indo");
  await mavie.says("Me avisa quando chegar.");
});

test("a meeting long before the slot brings one call, and the plan stands again", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 15:00`, { answers: { [FRIDAY]: { slot: "after_work" } } });
  await openSubscribed(mavie, pushService);
  await mavie.tap("Já quero ir");
  await mavie.tap("Não dá agora");
  await mavie.main.getByRole("button", { name: "Estou em reunião" }).tap();
  await expect(mavie.main.getByText("Volto às 15:30.")).toBeVisible();
  await mavie.passUntil(`${FRIDAY} 15:31`);
  const sent = () => pushService.pushes.map(({ message }) => message);
  expect(sent()).toEqual(["nudge_after_meeting"]);
  await mavie.says("Chegou a nossa hora!");
  await mavie.passInApp(`${FRIDAY} 16:02`);
  await mavie.says("Combinado: às 19:00");
  await expect(mavie.main.getByText("Eu te chamo. Até lá, o dia é seu.")).toBeVisible();
  for (const time of ["18:45", "18:55", "19:05", "19:15"]) await mavie.setUp(`${FRIDAY} ${time}`);
  expect(sent().slice(1)).toEqual(["nudge_before", "nudge_before", "nudge_after", "nudge_last"]);
});

test("Mavie promises to call only while pushes arrive", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await openSubscribed(mavie, pushService);
  await mavie.tap("13:00 Almoço");
  await expect(mavie.main.getByText("Eu te chamo. Até lá, o dia é seu.")).toBeVisible();
  pushService.drop();
  await mavie.tap("Ajustes");
  await mavie.tap("Enviar um teste");
  await expect(mavie.button("Consertar")).toBeVisible();
  await mavie.tap("Fechar");
  await mavie.says("Combinado: às 13:00");
  await expect(mavie.main.getByText("Até lá, o dia é seu.", { exact: true })).toBeVisible();
});

test("iPhones can show every push by themselves, except those of a test week", async ({ mavie, pushService }) => {
  const running = { started: "2026-12-24T15:25:00Z", ends: "2026-12-31T15:25:00Z", next_push: "2026-12-25T13:30:00Z" };
  await mavie.setUp(`${FRIDAY} 09:00`, { test_weeks: { running, pushes: [] } });
  // The longest there can be, once as it is and once more in the notification.
  await mavie.act({ write_fuel: { id: 1, text: "\u0001".repeat(4_000) } });
  await openSubscribed(mavie, pushService);
  await mavie.act("send_test");
  await mavie.setUp(`${FRIDAY} 10:30`);
  await mavie.act({ answer: { slot: "lunch" } });
  await mavie.setUp(`${FRIDAY} 12:45`);
  await mavie.setUp(`${FRIDAY} 12:55`);

  const note = "\u0001".repeat(79) + "…";
  expect(pushService.texts.map(shownByPhone)).toEqual([
    {
      title: "Passei para dar um oi.",
      body: "É só um teste. Que bom que chegou!",
      navigate: `${mavie.url}/notifications?tapped`,
    },
    // The service worker must report this one.
    null,
    {
      title: "Quando a gente se mexe hoje?",
      body: "Escolhe um horário e eu te chamo.",
      navigate: `${mavie.url}/?tapped`,
    },
    {
      title: "Daqui a pouco, a gente vai.",
      body: "Vai salvando o que está fazendo.",
      navigate: `${mavie.url}/?tapped`,
    },
    {
      title: `“${note}”`,
      body: "Bora? Eu já calcei o tênis.",
      navigate: `${mavie.url}/?tapped`,
    },
  ]);
  expect(pushService.texts[1]).toBe('{"message":"test","opens":"notifications","test_push":1}');
  // What an older service worker reads.
  expect(pushService.pushes[0]).toMatchObject({ message: "test", opens: "notifications" });
  expect(pushService.pushes[4]).toMatchObject({ message: "nudge_before", opens: "home", note });
});

test("the question about meals comes at 22:00, once, and leads straight to it", async ({ mavie, pushService }) => {
  // With enough water, nothing else comes.
  const bottles = { [FRIDAY]: 2, "2026-12-26": 2 };
  await mavie.setUp(`${FRIDAY} 09:00`, { answers: { [FRIDAY]: "skip" }, bottles });
  await openSubscribed(mavie, pushService);
  await mavie.setUp(`${FRIDAY} 21:59`);
  expect(pushService.pushes).toEqual([]);
  await mavie.passUntil(`${FRIDAY} 22:00`);
  await mavie.passUntil(`${FRIDAY} 22:01`);
  expect(pushService.pushes).toMatchObject([{ message: "meals", opens: "meals" }]);
  const [push] = pushService.texts;
  const question = "Você comeu de um jeito que te fez bem hoje?";
  const { navigate } = shownByPhone(push);
  expect(shownByPhone(push)).toMatchObject({ title: question, body: "Me conta com um toque." });
  expect(navigate).toBe(`${mavie.url}/meals?tapped`);

  // From the home, on which Mavie sleeps, and from any page. An unfinished note stays.
  await mavie.page.reload();
  await mavie.says("Boa noite!");
  await tapOnPhone(mavie, push);
  await mavie.says(question);
  await expect(mavie.page).toHaveURL(`${mavie.url}/meals`);
  await mavie.tap("Voltar");
  await mavie.tap("Suas notas");
  await mavie.tap("Escrever uma nota");
  await mavie.page.locator("#fuel").fill("Quero subir a serra");
  await tapOnPhone(mavie, push);
  await mavie.says(question);

  // Where the service worker shows it.
  await mavie.tap("Voltar");
  await mavie.tap("Ajustes");
  await deliver(mavie, JSON.parse(push));
  await expect.poll(() => shown(mavie)).toEqual([question]);
  await tapNotification(mavie);
  await mavie.says(question);

  // With the app closed, and without a connection.
  await mavie.page.evaluate(() => navigator.serviceWorker.ready);
  await mavie.page.close();
  await mavie.context.setOffline(true);
  await mavie.open(navigate);
  await mavie.says("Você está sem internet.");
  await mavie.context.setOffline(false);
  await mavie.page.clock.fastForward(5_100);
  await mavie.says(question);
  await mavie.tap("Sim");
  await mavie.says("Boa! Conta para hoje.");

  // An old one leads to the home, and a day that has its answer gets none.
  await mavie.passUntil("2026-12-26 09:00");
  await tapOnPhone(mavie, push);
  await mavie.says("Bom dia! Quando a gente se mexe hoje?");
  await mavie.act({ answer: "skip" });
  await mavie.setUp("2026-12-26 21:00");
  await mavie.act({ answer_meals: { day: "2026-12-26", answer: "no" } });
  await mavie.setUp("2026-12-26 22:30");
  expect(pushService.pushes).toHaveLength(1);
});

test("water is nudged about only while the owner is behind, and leads to the bottle", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 12:00`, { answers: { [FRIDAY]: "skip" } });
  await openSubscribed(mavie, pushService);
  const sent = () => pushService.pushes.map(({ message }) => message);
  await mavie.setUp(`${FRIDAY} 12:59`);
  expect(sent()).toEqual([]);
  for (const time of ["13:00", "13:01", "13:30"]) await mavie.passUntil(`${FRIDAY} ${time}`);
  expect(sent()).toEqual(["water_midday"]);
  const [push] = pushService.texts;
  expect(shownByPhone(push)).toEqual({
    title: "Bora encher a garrafa?",
    body: "Um golinho agora, outro daqui a pouco.",
    navigate: `${mavie.url}/?tapped`,
  });

  await mavie.tap("Ajustes");
  await tapOnPhone(mavie, push);
  await mavie.bottle("0 de 2").tap();
  await expect(mavie.bottle("1 de 2")).toBeVisible();
  // One is enough until the evening, and two for the whole day.
  await mavie.passUntil(`${FRIDAY} 17:00`);
  expect(sent()).toHaveLength(1);
  await mavie.passUntil(`${FRIDAY} 21:00`);
  expect(sent()).toEqual(["water_midday", "water_evening"]);
  await mavie.setUp("2026-12-26 11:00");
  await mavie.act({ answer: "skip" });
  await mavie.act({ add_bottle: { day: "2026-12-26", makes: 2 } });
  const before = sent().length;
  for (const time of ["13:00", "17:00", "21:00"]) await mavie.setUp(`2026-12-26 ${time}`);
  expect(sent()).toHaveLength(before);
});

test("nudges about water give way to Movement, a meeting and rest", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 12:00`, { answers: { [FRIDAY]: { slot: "lunch" } } });
  await openSubscribed(mavie, pushService);
  const sent = () => pushService.pushes.map(({ message }) => message);
  for (const time of ["12:45", "12:55", "13:00", "13:05", "13:15"]) await mavie.setUp(`${FRIDAY} ${time}`);
  expect(sent()).toEqual(["nudge_first", "nudge_before", "nudge_after", "nudge_last"]);
  await mavie.setUp(`${FRIDAY} 16:50`);
  await mavie.act("in_meeting");
  await mavie.act({ set_day: { day: FRIDAY, kind: "office" } });
  await mavie.setUp(`${FRIDAY} 17:00`);
  expect(sent()).toHaveLength(4);
  await mavie.setUp(`${FRIDAY} 17:21`);
  expect(sent().slice(4)).toEqual(["water_afternoon"]);
  await mavie.act("rest");
  await mavie.setUp(`${FRIDAY} 21:00`);
  expect(sent()).toHaveLength(5);
});

test("a Comeback's push has the note of the home, and its nudges offer something small", async ({ mavie, pushService }) => {
  const fuel = [
    { id: 1, text: "Dormir bem", strong: false },
    { id: 2, text: "Subir a serra", strong: true },
  ];
  await mavie.setUp(`${FRIDAY} 09:00`, { remembers_since: "2026-12-18", fuel });
  await openSubscribed(mavie, pushService);
  for (const time of ["10:30", "18:45", "18:55"]) await mavie.setUp(`${FRIDAY} ${time}`);
  const small = { title: "Vamos de pouquinho?", body: "Um episódio ou 10 minutos. Vale igual." };
  expect(pushService.texts.map(shownByPhone)).toMatchObject([
    { title: "“Subir a serra”", body: "Vamos de pouquinho?" },
    small,
    { title: "“Dormir bem”", body: "Bora só dez minutos?" },
  ]);
  await tapOnPhone(mavie, pushService.texts[0]);
  await mavie.says("Que bom te ver!");
  await expect(mavie.main.getByText("“Subir a serra”")).toBeVisible();
  // Where only the service worker can choose the words, it chooses the same.
  await deliver(mavie, { message: "comeback", opens: "home", note: "Subir a serra" });
  await expect.poll(() => shownBodies(mavie)).toEqual(["Vamos de pouquinho?"]);

  // Without a note it has words of its own.
  await mavie.act({ delete_fuel: 1 });
  await mavie.act({ delete_fuel: 2 });
  await mavie.setUp("2026-12-26 10:30");
  expect(shownByPhone(pushService.texts.at(-1))).toMatchObject({
    title: "Que tal um episódio hoje?",
    body: "Na esteira, andando e assistindo.",
  });
});

test("after two weeks one message a week comes, until the app is opened", async ({ mavie, pushService }) => {
  const fuel = [1, 2].map((id) => ({ id, text: `Serra ${id}`, strong: true }));
  await mavie.setUp(`${FRIDAY} 09:00`, { fuel });
  await openSubscribed(mavie, pushService);
  await expect.poll(async () => (await mavie.state()).last_used).toBe(FRIDAY);
  await mavie.page.close();

  await mavie.setUp("2027-01-08 10:29");
  expect(pushService.pushes).toEqual([]);
  const quiet = ["01-08 10:30", "01-08 18:45", "01-09 10:30", "01-12 10:30", "01-15 10:29", "01-15 10:30"];
  for (const time of quiet) await mavie.setUp(`2027-${time}`);
  const shownThen = pushService.texts.map(shownByPhone);
  const body = "Estou por aqui. Quando quiser, a gente vai de pouquinho.";
  expect(shownThen).toMatchObject([{ body }, { body: "Quando der vontade, estou por aqui." }]);
  expect(shownThen.map(({ title }) => title).sort()).toEqual(["“Serra 1”", "“Serra 2”"]);

  await mavie.setUp("2027-01-15 12:00");
  await mavie.open(shownThen[1].navigate);
  await mavie.says("Que bom te ver!");
  await expect(mavie.main.getByText(shownThen[1].title)).toBeVisible();
  await mavie.setUp("2027-01-15 18:45");
  expect(pushService.pushes.slice(2)).toMatchObject([{ message: "nudge_comeback" }]);
  // Where only the service worker can choose the words, it chooses the same.
  await deliver(mavie, { message: "weekly", opens: "home", note: "Serra" });
  await expect.poll(() => shownBodies(mavie)).toEqual([body]);

  // Without a note it has words of its own.
  await mavie.act({ delete_fuel: 1 });
  await mavie.act({ delete_fuel: 2 });
  await mavie.page.close();
  await mavie.setUp("2027-01-29 10:30");
  expect(shownByPhone(pushService.texts.at(-1))).toMatchObject({
    title: "Guardei seu lugar.",
    body: "É só abrir quando quiser.",
  });
});

test("a service worker shows a declarative push once, with the same words", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 10:29`);
  await openSubscribed(mavie, pushService);
  await mavie.setUp(`${FRIDAY} 10:30`);
  await deliver(mavie, JSON.parse(pushService.texts[0]));
  // Words from a newer backend, and a notification that can't be read.
  const navigate = `${mavie.url}/?tapped`;
  const words = { title: "Novo", body: "Outras palavras", navigate };
  await deliver(mavie, { web_push: 8030, notification: words, message: "newer", opens: "home" });
  await deliver(mavie, { web_push: 8030, notification: { title: 1 }, message: "test", opens: "home" });
  const all = () =>
    worker(mavie).evaluate(async () =>
      (await registration.getNotifications()).map(({ title, body }) => `${title} ${body}`).sort(),
    );
  const { title, body } = shownByPhone(pushService.texts[0]);
  await expect.poll(all).toEqual(
    [`${title} ${body}`, "Novo Outras palavras", "Passei para dar um oi. É só um teste. Que bom que chegou!"].sort(),
  );
});

test("a push tapped on an iPhone opens its page, and keeps a draft", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 18:44`, { answers: { [FRIDAY]: { slot: "after_work" } } });
  await openSubscribed(mavie, pushService);
  await mavie.act("send_test");
  await mavie.passUntil(`${FRIDAY} 18:45`);
  const [test, nudge] = pushService.texts;

  // The first step, also from its way out and from changing the slot there.
  await mavie.tap("Não dá agora");
  await mavie.says("Sem problema. O que houve?");
  await tapOnPhone(mavie, nudge);
  await mavie.says("Está quase na hora!");
  await mavie.tap("Não dá agora");
  await mavie.tap("Mudar o horário");
  await expect(mavie.button("Tô indo")).toBeHidden();
  await tapOnPhone(mavie, nudge);
  await mavie.says("Está quase na hora!");
  await expect(mavie.button("Tô indo")).toBeVisible();
  await expect(mavie.page).toHaveURL(`${mavie.url}/`);

  await tapOnPhone(mavie, test);
  await expect(mavie.button("Enviar um teste")).toBeVisible();
  await expect(mavie.page).toHaveURL(`${mavie.url}/notifications`);

  // From the editor too, which would otherwise come back with the note.
  await mavie.tap("Fechar");
  await mavie.tap("Suas notas");
  await mavie.tap("Escrever uma nota");
  await mavie.page.locator("#fuel").fill("Quero subir a serra");
  await tapOnPhone(mavie, nudge);
  await mavie.says("Está quase na hora!");
  await mavie.page.reload();
  await mavie.says("Está quase na hora!");
  await mavie.tap("Suas notas");
  await mavie.tap("Escrever uma nota");
  await expect(mavie.page.locator("#fuel")).toHaveValue("Quero subir a serra");

  // The app was closed meanwhile.
  await mavie.page.close();
  await mavie.open(shownByPhone(nudge).navigate);
  await mavie.says("Está quase na hora!");
});

test.describe("a tapped push, whatever the open app does,", () => {
  const QUESTION_TITLE = "Você comeu de um jeito que te fez bem hoje?";
  let push;

  test.beforeEach(async ({ mavie, pushService }) => {
    await mavie.setUp(`${FRIDAY} 21:59`, { answers: { [FRIDAY]: "skip" } });
    await openSubscribed(mavie, pushService);
    await mavie.passUntil(`${FRIDAY} 22:00`);
    [push] = pushService.texts;
    await mavie.page.close();
    // Comes before the app's own listeners, and holds the service worker's question up for
    // `window.delay` milliseconds, or for good if it is null.
    await mavie.context.addInitScript(() => {
      window.asked = 0;
      navigator.serviceWorker.addEventListener("message", (message) => {
        if (!message.data.tapped || message.isAgain) return;
        window.asked += 1;
        if (window.delay === undefined) return;
        message.stopImmediatePropagation();
        if (window.delay === null) return;
        const { data, ports } = message;
        const again = Object.assign(new MessageEvent("message", { data, ports }), { isAgain: true });
        setTimeout(() => navigator.serviceWorker.dispatchEvent(again), window.delay);
      });
      Object.defineProperty(document, "hidden", { get: () => !!window.isAway });
    });
  });

  /** Opens the app at a page, set up by `prepare`. */
  const open = async (mavie, prepare = () => {}) => {
    await mavie.open();
    await mavie.tap("Suas notas");
    await mavie.page.evaluate(() => (window.isSame = true));
    await mavie.page.evaluate(prepare);
  };
  const showsQuestion = async (mavie, { isSame }) => {
    await mavie.says(QUESTION_TITLE);
    await expect(mavie.page).toHaveURL(`${mavie.url}/meals`);
    expect(await mavie.page.evaluate(() => !!window.isSame)).toBe(isSame);
  };

  for (const [name, prepare] of [
    // An older build doesn't answer either.
    ["loads if it doesn't answer", () => (window.delay = null)],
    ["loads if it answers too late", () => (window.delay = 1_500)],
    ["loads if it stays out of sight", () => (window.isAway = true)],
  ]) {
    test(name, async ({ mavie }) => {
      await open(mavie, prepare);
      await load(mavie, push);
      await showsQuestion(mavie, { isSame: false });
    });
  }

  test("is taken once it is back in sight", async ({ mavie }) => {
    await open(mavie, () => {
      window.isAway = true;
      setTimeout(() => {
        window.isAway = false;
        document.dispatchEvent(new Event("visibilitychange", { bubbles: true }));
      }, 300);
    });
    await load(mavie, push);
    await showsQuestion(mavie, { isSame: true });
  });

  test("is taken, and what Safari cuts off then is asked for again", async ({ mavie, context }) => {
    await open(mavie, () => {
      window.said = "";
      new MutationObserver(() => (window.said += document.body.innerText)).observe(document.body, {
        childList: true,
        characterData: true,
        subtree: true,
      });
    });
    let isCutOff = false;
    await context.route("**/api/screen", (route) => {
      if (isCutOff) return route.continue();
      isCutOff = true;
      return route.abort();
    });
    await tapOnPhone(mavie, push);
    await showsQuestion(mavie, { isSame: true });
    await expect(mavie.button("Sim")).toBeEnabled();
    expect(isCutOff).toBe(true);
    expect(await mavie.page.evaluate(() => window.said)).not.toContain("sem internet");
  });

  test("is taken without a connection", async ({ mavie, context }) => {
    await open(mavie);
    await context.setOffline(true);
    await tapOnPhone(mavie, push);
    await mavie.says("Você está sem internet.");
    await context.setOffline(false);
    await mavie.page.clock.fastForward(5_100);
    await showsQuestion(mavie, { isSame: true });
  });

  test("loads in its own window if there are two", async ({ mavie }) => {
    await open(mavie);
    const other = mavie.page;
    await open(mavie);
    await load(mavie, push);
    await showsQuestion(mavie, { isSame: false });
    await expect(other).toHaveURL(`${mavie.url}/fuel`);
    expect(await other.evaluate(() => window.asked)).toBe(0);
  });

  test("is taken while signed out, where the welcome stays", async ({ mavie, context }) => {
    await context.route("**/api/**", (route) => route.fulfill({ status: 401 }));
    await mavie.open();
    await mavie.says("Oi, eu sou Mavie!");
    await tapOnPhone(mavie, push);
    await expect(mavie.page).toHaveURL(`${mavie.url}/meals`);
    await mavie.says("Oi, eu sou Mavie!");
  });
});

test("a due push goes out by the backend's own alarm", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 09:00`);
  await openSubscribed(mavie, pushService);
  await mavie.setUp(`${FRIDAY} 10:29:57`);
  await expect.poll(() => pushService.pushes.length).toBe(1);
});

test("a running test week sends its push, and the phone reports it", async ({ mavie, pushService }) => {
  const week = { started: "2026-12-23T15:25:00Z", ends: "2026-12-30T15:25:00Z" };
  const running = { ...week, next_push: "2026-12-24T20:20:00Z" };
  await mavie.setUp(`${THURSDAY} 17:00`, { test_weeks: { running, pushes: [] } });
  await openSubscribed(mavie, pushService);
  // The rules plan the next push anew whenever something happens.
  const { next_push } = (await mavie.state()).test_weeks.running;
  await mavie.setUp(next_push);
  const [push] = pushService.pushes;
  expect(push).toEqual({ message: "test", opens: "notifications", test_push: 1, ttl: 3600 });
  await deliver(mavie, push);
  await expect.poll(() => shown(mavie)).toEqual(["Passei para dar um oi."]);
  const log = async () => (await mavie.state()).test_weeks;
  await expect.poll(async () => (await log()).pushes[0]).toMatchObject({
    number: 1,
    sent: expect.any(String),
    received: expect.any(String),
  });
  expect((await log()).running).toMatchObject(week);
});

test("a tapped question opens the home over any page, and keeps a draft", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 10:40`);
  await openSubscribed(mavie, pushService);
  await mavie.tap("Suas notas");
  await mavie.tap("Escrever uma nota");
  await mavie.page.locator("#fuel").fill("Quero subir a serra");
  await deliver(mavie, QUESTION);
  await expect.poll(() => shown(mavie)).toEqual(["Quando a gente se mexe hoje?"]);
  await tapNotification(mavie);
  await expect(mavie.button("13:00 Almoço")).toBeVisible();
  await mavie.tap("Suas notas");
  await mavie.tap("Escrever uma nota");
  await expect(mavie.page.locator("#fuel")).toHaveValue("Quero subir a serra");
});

test("a tapped nudge leads to the first step, also from its way out", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 18:44`, { answers: { [FRIDAY]: { slot: "after_work" } } });
  await openSubscribed(mavie, pushService);
  await mavie.passUntil(`${FRIDAY} 18:45`);
  await mavie.tap("Não dá agora");
  await mavie.says("Sem problema. O que houve?");
  const [nudge] = pushService.pushes;
  await deliver(mavie, nudge);
  await expect.poll(() => shown(mavie)).toEqual(["Daqui a pouco, a gente vai."]);
  await tapNotification(mavie);
  await mavie.says("Está quase na hora!");

  // Whoever set off is asked whether they arrived, and later.
  await mavie.tap("Tô indo");
  await mavie.says("Me avisa quando chegar.");
  await mavie.setUp(`${FRIDAY} 18:54`);
  expect(pushService.pushes).toHaveLength(1);
  await mavie.setUp(`${FRIDAY} 18:56`);
  expect(pushService.pushes[1]).toMatchObject({ message: "nudge_on_the_way", opens: "home" });
});

test("a push that can't be read still shows something", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 10:40`);
  await openSubscribed(mavie, pushService);
  await deliver(mavie, { message: "from a newer backend" });
  await expect.poll(() => shown(mavie)).toEqual(["Mavie"]);
});

test("a dead subscription is told above the editor, and one tap repairs it", async ({ mavie, pushService }) => {
  await mavie.setUp(`${FRIDAY} 15:00`);
  await openSubscribed(mavie, pushService);
  pushService.drop();
  await mavie.tap("Ajustes");
  await mavie.tap("Enviar um teste");
  const banner = mavie.main.getByText("As notificações pararam de chegar neste aparelho.").first();
  await expect(banner).toBeVisible();
  await mavie.tap("Fechar");
  await mavie.tap("Suas notas");
  await mavie.tap("Escrever uma nota");
  await expect(banner).toBeVisible();

  // A failed save adds its card above both. Nothing between the text and the banner moves.
  const field = mavie.page.locator("#fuel");
  const distance = async () => (await field.boundingBox()).y - (await banner.boundingBox()).y;
  const before = await distance();
  await banner.evaluate((it) => (window.banner = it));
  await mavie.page.route("**/api/actions", (route) => route.abort());
  await field.fill("Uma linha");
  await mavie.tap("Salvar");
  await expect(mavie.main.getByText("Não consegui salvar.")).toBeVisible();
  expect(await mavie.page.evaluate(() => window.banner.isConnected)).toBe(true);
  expect(await distance()).toBe(before);
  await mavie.page.unroute("**/api/actions");

  await mavie.tap("Consertar");
  await expect(banner).toBeHidden();
  await mavie.setUp("2026-12-26 10:30");
  expect(pushService.pushes).toMatchObject([QUESTION]);
});
