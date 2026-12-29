// An iPhone's swipe from the edge goes back through the browser's history, so Mavie adds nothing
// to it. And holding a finger on Mavie's own words selects nothing.
import http from "node:http";
import { FRIDAY, LINE, expect, test } from "./mavie.mjs";

const HOME = "Boa tarde! Quando a gente se mexe?";

test("no page adds a step, and each leads back to where it was opened from", async ({ mavie }) => {
  await mavie.setUp(`${FRIDAY} 15:00`);
  const page = await mavie.open();
  const before = await mavie.steps();
  const isAt = async (path, title) => {
    await mavie.says(title);
    await expect(page).toHaveURL(mavie.url + path);
    expect(await mavie.steps()).toBe(before);
  };
  const reload = () => page.reload();

  await mavie.tap("Ajustes");
  await isAt("/settings", "Ajustes");
  await mavie.main.getByRole("button", { name: "Para se mexer" }).tap();
  await isAt("/times", "Horários");
  await reload();
  await isAt("/times", "Horários");
  await mavie.tap("Voltar");
  await isAt("/settings", "Ajustes");
  await reload();
  await isAt("/settings", "Ajustes");
  await mavie.tap("Fechar");
  await expect(mavie.button("Fechar")).toBeHidden();
  await expect(page).toHaveURL(`${mavie.url}/`);

  await mavie.tap("Suas notas");
  await isAt("/fuel", "Suas notas");
  await mavie.tap("Escrever uma nota");
  await isAt("/write_fuel", "Uma nota para você");
  await page.locator("#fuel").fill(LINE);
  await reload();
  await isAt("/write_fuel", "Uma nota para você");
  await mavie.tap("Cancelar");
  await page.getByRole("dialog").getByRole("button", { name: "Manter rascunho", exact: true }).tap();
  await isAt("/fuel", "Suas notas");
  await mavie.tap("Escrever uma nota");
  await mavie.tap("Salvar");
  await isAt("/fuel", "Suas notas");
  await mavie.tap("Fechar");
  await expect(mavie.button("Fechar")).toBeHidden();
  await expect(page).toHaveURL(`${mavie.url}/`);
  expect(await mavie.steps()).toBe(before);
});

test.describe("signing in", () => {
  let google;

  // Stands in for Google's pages: the account, then the password.
  test.beforeEach(async ({ mavie, context, browserName }) => {
    google = http.createServer((request, response) => {
      const [text, to] =
        request.url === "/account" ? ["Conta", "/password"] : ["Entrar", `${mavie.url}/api/auth/callback`];
      const failing = request.url === "/account" ? "" : `<a href="${mavie.url}/api/auth/callback?no">Falhar</a>`;
      response.setHeader("Content-Type", "text/html");
      response.end(`<a href="${to}">${text}</a> ${failing}`);
    });
    await new Promise((ready) => google.listen(0, "127.0.0.1", ready));
    // Playwright can't redirect a route in WebKit. Neither way adds a step.
    const redirect = (route, location) =>
      browserName === "webkit"
        ? route.fulfill({ contentType: "text/html", body: `<script>location.replace("${location}")</script>` })
        : route.fulfill({ status: 302, headers: { location } });
    await context.route("**/api/auth/login", (route) =>
      redirect(route, `http://127.0.0.1:${google.address().port}/account`),
    );
    await context.route("**/api/auth/callback*", async (route) => {
      if (route.request().url().endsWith("?no")) return redirect(route, "/?login=failed");
      await context.addCookies(mavie.cookies);
      return redirect(route, "/");
    });
    await mavie.setUp(`${FRIDAY} 15:00`);
    await context.clearCookies();
  });

  test.afterEach(() => {
    google.closeAllConnections();
    google.close();
  });

  const WELCOME = "Oi, eu sou Mavie!";
  /** Which step this is, counted from the first of Mavie's. */
  const step = (page) => page.evaluate(() => navigation.currentEntry.index);
  const leave = async (page) => {
    await page.getByRole("link").tap();
    await page.getByRole("link", { name: "Conta" }).tap();
    await expect(page.getByRole("link", { name: "Entrar" })).toBeVisible();
  };
  /** The set clock hides from the app how it was loaded. */
  const open = async (mavie) => {
    await mavie.context.addInitScript(() => (window.real ??= performance));
    const page = await mavie.open();
    await page.addInitScript(() => {
      performance.getEntriesByType = (type) => window.real.getEntriesByType(type);
    });
    await mavie.says(WELCOME);
    return page;
  };
  const isHomeAtFirstStep = async (mavie, page) => {
    await expect(mavie.button("Ajustes")).toBeVisible();
    expect(await step(page)).toBe(0);
    // Only the blank page that every new window here begins with.
    await page.goBack();
    expect(page.url()).toBe("about:blank");
  };

  test("leaves no step to go back to", async ({ mavie }) => {
    const page = await open(mavie);
    await leave(page);
    await page.getByRole("link", { name: "Entrar" }).tap();
    await isHomeAtFirstStep(mavie, page);
  });

  test("leaves none after one that failed, or once Google's pages are ahead", async ({ mavie, context }) => {
    const page = await open(mavie);
    await leave(page);
    await page.getByRole("link", { name: "Entrar" }).tap();
    await expect(mavie.button("Ajustes")).toBeVisible();
    // The session ended.
    await context.clearCookies();
    await page.reload();
    await mavie.says(WELCOME);
    await leave(page);
    await page.getByRole("link", { name: "Falhar" }).tap();
    await mavie.says("Não consegui concluir a entrada.");
    await leave(page);
    await page.getByRole("link", { name: "Entrar" }).tap();
    await isHomeAtFirstStep(mavie, page);
  });

  test("stays where it is without a count, or when the browser doesn't go back", async ({ mavie, context }) => {
    for (const broken of [
      () => (Storage.prototype.setItem = () => { throw new Error("full"); }),
      () => (History.prototype.go = () => {}),
    ]) {
      await context.clearCookies();
      const page = await open(mavie);
      await page.addInitScript(broken);
      await page.reload();
      await leave(page);
      await page.getByRole("link", { name: "Entrar" }).tap();
      await expect(mavie.button("Ajustes")).toBeVisible();
      await page.reload();
      await expect(mavie.button("Ajustes")).toBeVisible();
      expect(new URL(page.url()).origin).toBe(mavie.url);
    }
  });

  test("whoever goes back to Mavie instead is taken nowhere", async ({ mavie, context }) => {
    const page = await open(mavie);
    await leave(page);
    await page.goBack();
    await page.goBack();
    await mavie.says(WELCOME);
    await context.addCookies(mavie.cookies);
    await page.goto(mavie.url);
    await expect(mavie.button("Ajustes")).toBeVisible();
    expect(new URL(page.url()).origin).toBe(mavie.url);
  });

  test("an unfinished note comes back", async ({ mavie, context }) => {
    const page = await open(mavie);
    await context.addCookies(mavie.cookies);
    await page.reload();
    await mavie.tap("Suas notas");
    await mavie.tap("Escrever uma nota");
    await page.locator("#fuel").fill(LINE);
    await context.clearCookies();
    await page.reload();
    await mavie.says(WELCOME);
    await leave(page);
    await page.getByRole("link", { name: "Entrar" }).tap();
    await expect(page.locator("#fuel")).toHaveValue(LINE);
    expect(await step(page)).toBe(0);
  });
});

// Chromium selects nothing here for a finger that is held, so a mouse has to try.
test("only what the owner writes can be selected", async ({ mavie }) => {
  const fuel = [{ id: 1, text: LINE }];
  await mavie.setUp(`${FRIDAY} 15:00`, { fuel });
  const page = await mavie.open();
  const selected = () => page.evaluate(() => getSelection().toString().trim());
  /** All that could be selected, apart from the fields. */
  const selectable = () =>
    page.evaluate(() =>
      [...document.body.querySelectorAll("*")]
        .filter((it) => !it.matches("input, textarea, script, style"))
        .filter((it) => getComputedStyle(it).webkitUserSelect !== "none")
        .map((it) => it.outerHTML),
    );
  await expect(mavie.button("Ajustes")).toBeVisible();
  await mavie.main.locator("h1").first().dblclick();
  expect(await selected()).toBe("");
  expect(await selectable()).toEqual([]);

  await mavie.tap("Suas notas");
  await mavie.main.getByText(LINE).dblclick();
  expect(await selected()).toBe("");
  expect(await selectable()).toEqual([]);
  const noteDoubleTap = await mavie.main.getByText(LINE).evaluate((target) => {
    const fire = (type, list, ms) => {
      list.item = (i) => list[i] ?? null;
      const event = new TouchEvent(type, { bubbles: true, cancelable: true });
      Object.defineProperty(event, "touches", { value: list });
      Object.defineProperty(event, "timeStamp", { value: ms, configurable: true });
      target.dispatchEvent(event);
      return event.defaultPrevented;
    };
    const pt = { clientX: 120, clientY: 160 };
    fire("touchstart", [pt], 100);
    const first = fire("touchend", [], 140);
    fire("touchstart", [pt], 260);
    const second = fire("touchend", [], 300);
    return { first, second };
  });
  expect(noteDoubleTap).toEqual({ first: false, second: true });

  await mavie.pickForNote("Editar");
  const field = page.locator("#fuel");
  await expect(field).toHaveValue(LINE);
  await field.dblclick({ position: { x: 30, y: 28 } });
  expect(await selected()).toBe("Subir");
  await mavie.allowClipboard();
  await field.press("ControlOrMeta+a");
  await field.press("ControlOrMeta+c");
  await field.press("End");
  await field.press("ControlOrMeta+v");
  await expect(field).toHaveValue(LINE + LINE);

  // What only iPhones know: selection, viewport zoom lock, pinch/double-tap guards, and tint hue.
  const viewport = await page.locator("meta[name=viewport]").getAttribute("content");
  expect(viewport).toContain("maximum-scale=1");
  expect(viewport).toContain("user-scalable=no");
  const style = await page.locator("link[rel=stylesheet]").getAttribute("href");
  const rules = await (await page.request.get(style)).text();
  expect(rules).toMatch(/html\{[^}]*touch-action:pan-x pan-y/);
  expect(rules).toMatch(/body\{[^}]*touch-action:pan-x pan-y/);
  expect(rules).not.toContain("touch-action:manipulation");
  expect(rules).toMatch(/body\{[^}]*-webkit-touch-callout:none/);
  expect(rules).toMatch(/body\{[^}]*-webkit-user-select:none/);
  expect(rules).toMatch(/textarea\{[^}]*-webkit-user-select:text/);

  // Pinch-zoom and double-tap on non-interactive text are prevented; buttons and text fields keep
  // their rapid taps and double-tap word selection.
  const zoomGuards = await page.evaluate(() => {
    const fire = (target, event, ms) => {
      if (ms !== undefined) Object.defineProperty(event, "timeStamp", { value: ms, configurable: true });
      target.dispatchEvent(event);
      return event.defaultPrevented;
    };
    const touch = (type, list, ms) => {
      list.item = (i) => list[i] ?? null;
      const event = new TouchEvent(type, { bubbles: true, cancelable: true });
      Object.defineProperty(event, "touches", { value: list });
      return [event, ms];
    };
    const doubleTap = (target, x, y) => {
      const pt = { clientX: x, clientY: y };
      fire(target, ...touch("touchstart", [pt], 1000));
      const first = fire(target, ...touch("touchend", [], 1050));
      fire(target, ...touch("touchstart", [pt], 1200));
      const second = fire(target, ...touch("touchend", [], 1250));
      return { first, second };
    };
    const gestureStart = fire(document, new Event("gesturestart", { bubbles: true, cancelable: true }));
    const gestureChange = fire(document, new Event("gesturechange", { bubbles: true, cancelable: true }));
    const twoFingers = [{ clientX: 50, clientY: 50 }, { clientX: 150, clientY: 150 }];
    const pinchStart = fire(document.body, ...touch("touchstart", twoFingers, 500));
    const pinchMove = fire(document.body, ...touch("touchmove", twoFingers, 520));
    const fieldTap = doubleTap(document.querySelector("#fuel"), 80, 180);
    const buttonTap = doubleTap(document.querySelector("header button"), 30, 60);
    const headingTap = doubleTap(document.querySelector("h1"), 180, 60);
    return { gestureStart, gestureChange, pinchStart, pinchMove, fieldTap, buttonTap, headingTap };
  });
  expect(zoomGuards.gestureStart).toBe(true);
  expect(zoomGuards.gestureChange).toBe(true);
  expect(zoomGuards.pinchStart).toBe(true);
  expect(zoomGuards.pinchMove).toBe(true);
  expect(zoomGuards.fieldTap).toEqual({ first: false, second: false });
  expect(zoomGuards.buttonTap).toEqual({ first: false, second: false });
  expect(zoomGuards.headingTap).toEqual({ first: false, second: true });

  // Affirmative tint stays warm true orange (hue 24-35) while destructive stays cool crimson red
  // (hue 340-356), with at least 35 degrees of hue separation in every sky.
  const palette = await page.evaluate(() => {
    const root = document.documentElement;
    const before = root.getAttribute("data-sky");
    const hueOf = (prop) => {
      const hex = getComputedStyle(root).getPropertyValue(prop).trim().slice(1);
      const [r, g, b] = [0, 2, 4].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
      const max = Math.max(r, g, b);
      const delta = max - Math.min(r, g, b);
      if (delta === 0) return 0;
      const raw = max === r ? ((g - b) / delta) % 6 : max === g ? (b - r) / delta + 2 : (r - g) / delta + 4;
      return Math.round(((raw * 60) + 360) % 360);
    };
    const skies = ["morning", "afternoon", "sunset", "night"].map((sky) => {
      root.setAttribute("data-sky", sky);
      const tintHue = hueOf("--color-tint");
      const destructiveHue = hueOf("--color-destructive");
      const gap = Math.min((tintHue - destructiveHue + 360) % 360, (destructiveHue - tintHue + 360) % 360);
      return { sky, tintHue, destructiveHue, gap };
    });
    if (before) root.setAttribute("data-sky", before);
    return skies;
  });
  for (const { sky, tintHue, destructiveHue, gap } of palette) {
    expect(tintHue, `${sky} tint hue`).toBeGreaterThanOrEqual(24);
    expect(tintHue, `${sky} tint hue`).toBeLessThanOrEqual(35);
    expect(destructiveHue, `${sky} destructive hue`).toBeGreaterThanOrEqual(340);
    expect(destructiveHue, `${sky} destructive hue`).toBeLessThanOrEqual(356);
    expect(gap, `${sky} hue gap`).toBeGreaterThanOrEqual(35);
  }
});
