// What every browser check uses. `mavie` is one owner with data and a clock of their own.
import { test as base, expect } from "@playwright/test";
import { randomUUID } from "node:crypto";
import http from "node:http";
import { PushService } from "./push-service.mjs";

export { expect };

/** How many times slower everything moves, only in Chromium (docs/agents/browser-checks.md). */
const SLOWER = Number(process.env.E2E_SLOWER ?? 1);

/** A Movement Day at 19:00, like Tuesdays, Saturdays and Sundays. The day before it, a Thursday, is free. */
export const FRIDAY = "2026-12-25";
export const THURSDAY = "2026-12-24";

export const LINE = "Subir a serra sem parar.";
/** As the backend keeps them. */
export const notes = (count) =>
  Array.from({ length: count }, (_, id) => ({ id: id + 1, text: `${LINE} ${id + 1}` }));

const SEVEN = { at: "19:00:00" };
const FREE = { free: null };
const WEEK = [FREE, SEVEN, FREE, FREE, SEVEN, SEVEN, SEVEN];

/** Friday has another time, such as "13:00". */
export const movesAt = (time) => ({ exceptions: { [FRIDAY]: `${time}:00` } });

/** The ways out once it is time, where no phone gets pushes and where one does. */
export const LATER = "Mais tarde sem pressa";
export const LATER_CALLED = "Mais tarde em 30 min";
export const SKIP = "Hoje não tudo bem";

/** What an owner is told whose data was erased, but not by themselves on this phone. */
export const ERASED = "O que você guardou comigo foi apagado.";

/** The name of the owner's object that a session leads to, such as `mavie.cookies[0].value`. */
export const objectIn = (session) => session.split(".")[0];

/** From then on, pages think that they are the app on the Home Screen, unless they set `window.isComputer`. */
export const install = (context) =>
  context.addInitScript(() => {
    const { matchMedia } = window;
    window.matchMedia = (query) =>
      query === "(display-mode: standalone)" && !window.isComputer ? { matches: true } : matchMedia.call(window, query);
  });

/** What a Comeback suggests without a tiny Routine. */
export const TINY = "10 minutos bastam. Do jeito que for mais fácil.";

/** A Workout that began on Friday at this time, such as "18:30": without a Routine, or with one for this place. */
export const runningSince = (time, place) => ({
  workouts: [{ id: 1, routine: place && { id: 9, name: "Ficha A", place }, day: FRIDAY, started: new Date(`${FRIDAY}T${time}:00-03:00`), day_ends: "2026-12-26T07:00:00Z", finished: null }],
});

/** The usual one, and the largest that the app is made for. */
export const TEXT_SIZES = ["100%", "150%"];

export const test = base.extend({
  mavie: async ({ context, baseURL, browserName }, use) => {
    const mavie = new Mavie(context, baseURL);
    await mavie.signIn();
    if (browserName === "webkit") await mavie.goThroughDoor();
    await use(mavie);
    mavie.door?.close();
    mavie.door?.closeAllConnections();
    expect(mavie.pageErrors).toEqual([]);
  },
  pushService: async ({}, use) => {
    const service = await PushService.start();
    await use(service);
    service.stop();
  },
});

/** The app of before, for which a new build takes over when the function given back is called. */
export const openBeforeUpdate = async (mavie, path) => {
  await mavie.context.addInitScript(() => {
    const registration = Object.assign(new EventTarget(), { active: {}, update: async () => {} });
    navigator.serviceWorker.register = async () => registration;
    window.update = () => {
      registration.installing = Object.assign(new EventTarget(), { state: "activated" });
      registration.dispatchEvent(new Event("updatefound"));
    };
  });
  const page = await mavie.open(path);
  await page.evaluate(() => (window.isOld = true));
  return () => page.evaluate(() => window.update());
};
/** Unlike a look at `isOld`, this may be under way while the app reloads. */
export const isUpdated = (mavie) => mavie.page.waitForFunction(() => window.isOld !== true);

/** The phone shows or hides the app. Shown again, it asks what is new. */
export const show = (page, visible) =>
  page.evaluate((visible) => {
    Object.defineProperty(document, "hidden", { configurable: true, value: !visible });
    document.dispatchEvent(new Event("visibilitychange", { bubbles: true }));
  }, visible);

/** "2026-12-25 09:00" on the phone, which is in São Paulo, or a time as the backend gives it. */
const at = (time) => new Date(time.endsWith("Z") ? time : `${time.replace(" ", "T")}-03:00`);

/** Holds back what waits for a frame, until the function given back is called. It tells how many. */
export const holdFrames = async (page) => {
  await page.evaluate(() => {
    const { requestAnimationFrame } = window;
    const late = [];
    window.requestAnimationFrame = (it) => late.push(it);
    window.letFramesCome = () => {
      window.requestAnimationFrame = requestAnimationFrame;
      for (const it of late) it(performance.now());
      return late.length;
    };
  });
  return () => page.evaluate(() => window.letFramesCome());
};

class Mavie {
  pageErrors = [];
  /** This check's own list of Invitations, and so its own Host and owners (backend/src/debug.rs). */
  list = `debug-list=${randomUUID()}`;

  constructor(context, url) {
    this.context = context;
    this.url = url;
    /** Stays, while `url` can become the door of the browser. */
    this.server = url;
  }

  /**
   * Without Google, as the Host or as whom `query` says, such as "as=ana@example.com&invited"
   * (backend/src/auth/local.rs). From then on, the browser and `ask` have that session.
   */
  async signIn(query) {
    this.isSetUp = false;
    const [session] = (await this.login(query)).headers.getSetCookie();
    this.cookies = [session.split(";")[0], this.list].map((it) => {
      const [name, value] = it.split(/=(.*)/);
      // Browsers send secure cookies to localhost, but only take them from an https address.
      return { name, value, url: "https://localhost", secure: true, httpOnly: true, sameSite: "Lax" };
    });
    await this.context.addCookies(this.cookies);
  }

  /** Gives the answer to a login, for `signIn` or to look at. */
  login = (query = "") =>
    fetch(`${this.server}/api/auth/login?${query}`, { redirect: "manual", headers: { Cookie: this.list } });

  /**
   * WebKit sends no secure cookies to http://localhost. So it gets an address of its own, from
   * which every request goes on to the server with the cookies that the browser holds.
   */
  async goThroughDoor() {
    const server = new URL(this.url);
    this.door = http.createServer(async (request, response) => {
      const lost = () => response.destroy();
      if (this.isOffline) return lost();
      try {
        const headers = { ...request.headers, host: server.host };
        if (request.url?.startsWith("/api/") && !headers.cookie) {
          const cookies = await this.context.cookies("https://localhost");
          headers.cookie = cookies.map(({ name, value }) => `${name}=${value}`).join("; ");
        }
        if (headers.origin) headers.origin = server.origin;
        const { method, url: path } = request;
        const onward = http.request({ host: server.hostname, port: server.port, method, path, headers }, (answer) => {
          response.writeHead(answer.statusCode, answer.headers);
          answer.pipe(response);
        });
        onward.on("error", lost);
        request.pipe(onward);
      } catch {
        // The browser is closed already.
        lost();
      }
    });
    // Omit host so Node binds dual-stack and accepts both 127.0.0.1 and ::1 for localhost.
    await new Promise((ready) => this.door.listen(0, ready));
    this.url = `http://localhost:${this.door.address().port}`;
  }

  /** Playwright's own way keeps WebKit's service worker from answering a load. */
  async setOffline(is) {
    if (!this.door) return this.context.setOffline(is);
    this.isOffline = is;
    if (is) this.door.closeAllConnections();
    await this.page.evaluate((is) => window.dispatchEvent(new Event(is ? "offline" : "online")), is);
  }

  async allowClipboard() {
    const names = ["clipboard-read", "clipboard-write"];
    // WebKit has only the first, and lets a tap write.
    await this.context.grantPermissions(this.door ? names.slice(0, 1) : names);
  }

  get headers() {
    return {
      Cookie: this.cookies.map(({ name, value }) => `${name}=${value}`).join("; "),
      Origin: this.server,
      "Time-Zone": "America/Sao_Paulo",
      "Content-Type": "application/json",
    };
  }

  /** Asks the backend directly, without the app and also while that is offline. */
  async ask(path, body) {
    const answer = await fetch(this.server + path, {
      method: body === undefined ? "GET" : "POST",
      headers: this.headers,
      body: JSON.stringify(body),
    });
    if (!answer.ok) throw new Error(`${path}: ${answer.status} ${await answer.text()}`);
    return answer.json();
  }

  screen = () => this.ask("/api/screen");
  settings = async () => (await this.screen()).settings;
  state = () => this.ask("/api/debug/state");
  /**
   * Waits for what is stored: `await mavie.stored((state) => state.fuel).toEqual([])`. For whatever
   * the app saves while it already shows it, such as a set.
   */
  stored = (pick) => expect.poll(async () => pick(await this.state()));
  act = (action) => this.ask("/api/actions", action);

  /**
   * Sets the backend's time, and what is stored if `state` is given: any part of the rules'
   * `State`, as JSON. What is due by then happens, such as a push. Mavie proposes no Workout Plan
   * unless `plan_proposal` is "to_come", or that would stand on almost every home. The owner said
   * when they move (see `FRIDAY`), unless `state` says something else. Whoever has no state yet gets
   * an empty one, which is through the welcome. For a new owner, set `isNew`.
   */
  async setUp(time, state) {
    this.now = at(time);
    const isFirst = !this.isNew && !this.isSetUp;
    const own = state && { plan_proposal: "over", ...state };
    const given = own ?? (isFirst ? {} : undefined);
    const stored = given && { knows_week: true, ...given, settings: { week: WEEK, ...given.settings } };
    this.isSetUp = true;
    return this.ask("/api/debug/setup", { now: this.now, state: stored });
  }

  /** Opens the app at the time last set up. `path` may be a whole address. */
  async open(path = "/") {
    this.page = await this.context.newPage();
    this.page.on("pageerror", ({ message }) => {
      // Service workers are blocked in most checks. In the words of Chromium and of WebKit.
      if (!/reading 'active'|evaluating 'arg0\.active'/.test(message)) this.pageErrors.push(message);
    });
    await this.page.clock.install({ time: this.now });
    if (SLOWER > 1) {
      const browser = await this.context.newCDPSession(this.page);
      await browser.send("Animation.enable");
      await browser.send("Animation.setPlaybackRate", { playbackRate: 1 / SLOWER });
    }
    await this.page.goto(new URL(path, this.url).href);
    return this.page;
  }

  /** Opens the list of these notes, on a Movement Day at 15:00. */
  async openNotes(fuel, state) {
    await this.setUp(`${FRIDAY} 15:00`, { fuel, ...state });
    await this.open();
    await this.tap("Suas notas");
    await this.says("Suas notas");
    await this.pageRests();
  }

  /** From the home. */
  async openTimes() {
    await this.tap("Ajustes");
    await this.main.getByRole("button", { name: /^Para se mexer/ }).tap();
    await this.says("Horários");
  }

  /** The home is at a Comeback that suggests this, without a note. */
  async suggests(suggestion) {
    await this.says("Que bom te ver!");
    await expect(this.main.getByText(suggestion, { exact: true })).toBeVisible();
  }

  /** From a home that offers `start` to the check-in of whoever moved without the app. */
  async checkIn(start = "Começar") {
    await this.tap(start);
    await this.says("Treino de hoje");
    await this.tap("Já me mexi");
  }

  /** From the home into a Workout. */
  async startWorkout(start = "Começar") {
    await this.tap(start);
    await this.says("Treino de hoje");
    await this.tap("Começar");
    await this.says("Vai no seu ritmo");
    await this.pageRests();
  }

  /** Taps the button for a set. Two taps at once would count as one. */
  async doSet(name) {
    await this.page.clock.fastForward(500);
    await this.tap(name);
  }

  /** What the owner does from now on takes a moment to be saved. */
  savesSlowly = () =>
    this.page.route("**/api/actions", async (route) => {
      await new Promise((done) => setTimeout(done, 300));
      await route.continue();
    });

  /** A push asks for `page`, as the service worker tells the open app. */
  tapPush = (page) =>
    this.page.evaluate((open) => {
      navigator.serviceWorker.dispatchEvent(new MessageEvent("message", { data: { open } }));
    }, page);

  /** No page is left over the home, which is within reach. */
  async isHome() {
    await expect(this.frame).toHaveCount(0);
    await expect(this.button("Suas notas")).toBeVisible();
    await expect(this.page).toHaveURL(`${this.url}/`);
  }

  /** Time passes for the backend and for the open app, whose timers go off. */
  async passUntil(time) {
    await this.setUp(time);
    await this.passInApp(time);
  }

  /** Time passes only in the app, as when the backend is out of reach. */
  async passInApp(time) {
    const now = await this.page.evaluate(() => Date.now());
    await this.page.clock.fastForward(at(time) - now);
  }

  /** How many steps the browser's history has, with those ahead. */
  steps = () => this.page.evaluate(() => history.length);

  /** The home, the upper page over it, or an open half sheet. */
  get main() {
    return this.page.locator("main:not([inert], [inert] *), [data-sheet]");
  }

  /** What all pages over the home are in. */
  get frame() {
    return this.page.locator("#pages");
  }

  /** Waits until pages are there: their entrance is over, and nothing else moves them. */
  pageRests = () =>
    expect
      .poll(() =>
        this.frame.evaluate((frame) => {
          const upper = frame.lastElementChild;
          const isStill = (it) => getComputedStyle(it).transform === "none";
          return isStill(frame) && isStill(upper) && !upper.inert && !frame.getAnimations({ subtree: true }).length;
        }),
      )
      .toBe(true);

  /** What the home offers now, without chrome over the picture, header dismiss, a proposal and the foot below. */
  get actions() {
    return this.main.locator(
      "button:not(nav button, [data-sky-note], [data-dismiss], [data-proposal] button, [data-foot] button, [data-leaving] button)",
    );
  }

  /** The Note of the Day pill over the sky. */
  get skyNote() {
    return this.main.locator("[data-sky-note]");
  }

  /** What Mavie proposes by themselves on a calm home. */
  get proposal() {
    return this.main.locator("[data-proposal]:not([data-leaving] *)");
  }

  /** What stays the same in every situation: the bottle, and what is beside it. */
  get foot() {
    return this.main.locator("[data-foot]");
  }

  /** The bottle, with today's count, such as "1 de 2". */
  bottle = (count) => this.button(`${count} + garrafa de água`);

  /** Waits until the home offers just that, in this order. */
  offers = (names) =>
    expect
      .poll(async () => (await this.actions.allInnerTexts()).map((text) => text.replace(/\s+/g, " ").trim()))
      .toEqual(names);

  /** The smallest iPhone, with text of one of the `TEXT_SIZES`. */
  async useSmallestPhone(textSize) {
    await this.page.setViewportSize({ width: 375, height: 667 });
    await this.page.evaluate((size) => (document.documentElement.style.fontSize = size), textSize);
  }

  /**
   * Call it before the app is opened, and then `window.showKeyboard(height)` in the page. An iPhone
   * lays its keyboard over the app, and only says how much of it is still seen.
   */
  async fakeKeyboard() {
    await this.context.addInitScript(() => {
      const seen = Object.assign(new EventTarget(), { offsetTop: 0, height: innerHeight, width: innerWidth });
      Object.defineProperty(window, "visualViewport", { configurable: true, value: seen });
      window.showKeyboard = (height, offsetTop = 0) => {
        Object.assign(seen, { offsetTop, height: document.documentElement.clientHeight - height });
        seen.dispatchEvent(new Event("resize"));
      };
    });
  }

  /** Nothing goes over the side, and everything to tap is large enough and can be reached. */
  async fits() {
    const { width: room } = this.page.viewportSize();
    const { scrollWidth, buttons } = await this.main.evaluate((main) => ({
      scrollWidth: document.documentElement.scrollWidth,
      // Without the one that nobody sees until the keyboard gets there.
      buttons: [...main.querySelectorAll("button:not([data-unseen], [data-leaving] button)")].map((it) => {
        const { x, width: across } = it.getBoundingClientRect();
        return { text: it.innerText, x, across, width: it.offsetWidth, height: it.offsetHeight };
      }),
    }));
    expect(scrollWidth).toBeLessThanOrEqual(room);
    for (const { text, x, across, width, height } of buttons) {
      // The home cuts off what is too wide, so the page stays as wide as the phone.
      expect(x, text).toBeGreaterThanOrEqual(0);
      expect(x + across, text).toBeLessThanOrEqual(room);
      // Layout size: an entrance or a press may scale it for a moment.
      expect(Math.min(width, height), text).toBeGreaterThanOrEqual(44);
    }
    await expect.poll(() => this.covered(), "buttons that something covers").toEqual([]);
  }

  /** The buttons that a finger can't hit, even after scrolling to them. */
  covered = () =>
    this.main.evaluate((main) => {
      const scrolled = [];
      for (let it = main; it; it = it.parentElement) scrolled.push([it, it.scrollTop]);
      for (const it of main.querySelectorAll("*")) if (it.scrollTop) scrolled.push([it, it.scrollTop]);
      const isCovered = (button) => {
        button.scrollIntoView({ block: "center", behavior: "instant" });
        const { left, right, top, bottom } = button.getBoundingClientRect();
        const points = [top + 2, (top + bottom) / 2, bottom - 2];
        return !points.every((y) => button.contains(document.elementFromPoint((left + right) / 2, y)));
      };
      const found = [...main.querySelectorAll("button:not([data-unseen], [data-leaving] button)")]
        .filter(isCovered)
        .map((it) => it.innerText || it.ariaLabel);
      for (const [it, top] of scrolled) it.scrollTo({ top, behavior: "instant" });
      return found;
    });

  /** How far down the layout puts each of `parts`, also during an entrance. */
  places = (parts) =>
    Promise.all(
      parts.map((part) =>
        part.evaluate((it) => {
          let top = 0;
          for (; it; it = it.offsetParent) top += it.offsetTop;
          return top;
        }),
      ),
    );

  /** Answers a proposal, whose room Mavie's `reply` takes, and nothing moves under the finger. */
  async answersInPlace(answer, reply) {
    const parts = [this.actions.first(), this.actions.last(), this.foot];
    const before = await this.places(parts);
    await this.button(answer).evaluate((it) => it.click());
    await expect(this.proposal).toContainText(reply);
    expect(await this.places(parts)).toEqual(before);
  }

  /** What Mavie says to a setting that can't be. */
  get objection() {
    return this.main.getByRole("alert").filter({ hasText: /./ });
  }

  /** Where the owner picks a time for today, on the home. */
  get time() {
    return this.main.getByLabel("Horário", { exact: true });
  }

  /** A setting that is on or off, such as a Vacation. */
  switch = (name) => this.main.getByRole("switch", { name, exact: true });
  button = (name) => this.main.getByRole("button", { name, exact: true });
  tap = (name) => this.button(name).tap();
  /** Picks something from the menu of the only note. */
  async pickForNote(name) {
    await this.tap("Opções da nota");
    await this.page.getByRole("menuitem", { name, exact: true }).tap();
  }

  /** The words before are gone by then. */
  async says(title) {
    await expect(this.main.locator("h1").first()).toHaveText(title);
    await expect(this.page.locator("[data-leaving]")).toHaveCount(0);
  }
}
