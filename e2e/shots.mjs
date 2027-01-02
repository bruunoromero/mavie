// Pictures to look at, not checks: `npm run shots`. Each screen becomes one sheet in `target/shots/`
// with a column for each sky, at 375 px with text at 150% above and at 440 px below.
import { FRIDAY, THURSDAY, expect, notes, runningSince, test } from "./mavie.mjs";

const SKIES = ["08:00", "14:00", "18:30", "22:00"];
const PHONES = [
  { width: 375, height: 667, text: "150%" },
  { width: 440, height: 956, text: "100%" },
];

const sets = (sets, repetitions) => ({ repetitions: { sets, repetitions } });
const workout_plan = [
  {
    id: 1,
    name: "Pernas e glúteos",
    is_tiny: false,
    exercises: [
      { exercise: "machine_shoulder_press", amount: sets(3, 10) },
      { exercise: "plank", amount: { seconds: { sets: 3, seconds: 30 } } },
    ],
  },
  { id: 2, name: "Só um pouquinho", is_tiny: true, exercises: [{ exercise: "treadmill", amount: { minutes: 10 } }] },
];
const fuel = notes(3);

const IPHONE = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X) Version/27.0 Mobile/15E148 Safari/604.1";
const ANDROID = "Mozilla/5.0 (Linux; Android 10; K) Chrome/145.0.0.0 Mobile Safari/537.36";

const SCREENS = {
  install: { signedOutOn: IPHONE },
  "install elsewhere": { signedOutOn: IPHONE.replace("Version", "CriOS") },
  "only on iphone": { signedOutOn: ANDROID },
  "sign in": { signedOutOn: "Macintosh" },
  ...Object.fromEntries(
    ["about", "movement_days", "silent_hours", "bottle", "pushes"].map((at) => [`welcome ${at}`, { state: { welcome: { at } } }]),
  ),
  tour: { state: { tour: "to_come" } },
  home: { state: { fuel } },
  "changing today": { state: { remembers_since: FRIDAY }, tap: [/^Mudar hoje|^Não dá agora|^Começar/] },
  "free day": { day: THURSDAY },
  "asked for the days": { state: { knows_week: false } },
  "home after moving": { state: { fuel, check_ins: [{ habit: "movement", day: FRIDAY }] } },
  proposal: { state: { plan_proposal: "to_come" } },
  meals: { path: "/meals" },
  notes: { state: { fuel }, path: "/fuel" },
  settings: { path: "/settings" },
  "delete account": { path: "/delete_account" },
  invitations: { path: "/invitations", invited: ["ana@example.com", "um.endereco.bem.comprido.do.bruno+mavie@example.com"] },
  times: { path: "/times" },
  "workout plan": { state: { workout_plan }, path: "/workout_plan" },
  routine: { state: { workout_plan }, path: "/workout_plan", tap: /^Pernas e glúteos/ },
  "exercise list": { state: { workout_plan }, path: "/workout_plan", tap: "Nova ficha" },
  "workout without a routine": { state: (time) => runningSince(time), path: "/workout" },
  "workout start": {
    state: { workout_plan },
    tap: /^Começar/,
  },
  "workout with a routine": {
    state: { workout_plan },
    tap: [/^Começar/, "Começar Pernas e glúteos"],
  },
};

for (const [name, { state = {}, day = FRIDAY, path = "/", tap = [], signedOutOn, invited = [] }] of Object.entries(SCREENS))
  test(name, async ({ mavie }) => {
    test.setTimeout(90_000);
    const pictures = [];
    if (signedOutOn) {
      await mavie.context.clearCookies();
      await mavie.context.addInitScript((it) => Object.defineProperty(navigator, "userAgent", { value: it }), signedOutOn);
    }
    for (const invite of invited) await mavie.ask("/api/invitations", { invite });
    // The first has joined.
    if (invited.length) await mavie.login(`as=${invited[0]}`);
    for (const time of SKIES) {
      await mavie.setUp(`${day} ${time}`, typeof state === "function" ? state(time) : state);
      const page = await mavie.open(path);
      await expect(mavie.main.or(page.getByRole("dialog")).filter({ hasNotText: "Só um instante…" }).first()).toBeVisible();
      await page.emulateMedia({ reducedMotion: "reduce" });
      for (const button of [tap].flat()) await mavie.main.getByRole("button", { name: button }).first().tap();
      for (const { width, height, text } of PHONES) {
        await page.setViewportSize({ width, height });
        await page.evaluate((size) => (document.documentElement.style.fontSize = size), text);
        // Nothing here tells that all has come to rest, on the home, a page or a sheet.
        await page.waitForTimeout(600);
        pictures.push((await page.screenshot({ type: "jpeg" })).toString("base64"));
      }
      // Or an open sheet would be there already.
      await page.evaluate(() => localStorage.clear());
      await page.close();
    }
    const sheet = await mavie.context.newPage();
    await sheet.setViewportSize({ width: 1400, height: 1360 });
    const columns = SKIES.map((_, at) => pictures.slice(at * PHONES.length, (at + 1) * PHONES.length));
    await sheet.setContent(
      `<body style="margin:0;display:flex;gap:8px;background:#888">${columns
        .map((all) => `<div style="flex:1">${all.map((it) => `<img style="width:100%" src="data:image/jpeg;base64,${it}">`).join("")}</div>`)
        .join("")}`,
    );
    await sheet.screenshot({ path: `target/shots/${name.replaceAll(" ", "-")}.jpg`, type: "jpeg", fullPage: true });
  });
