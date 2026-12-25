// What every browser check uses. `mavie` is one owner with data and a clock of their own.
import { test as base, expect } from "@playwright/test";
import { randomUUID } from "node:crypto";
import { PushService } from "./push-service.mjs";

export { expect };

/** A Home Day. The day before it, a Thursday, is an Office Day. */
export const FRIDAY = "2026-12-25";
export const THURSDAY = "2026-12-24";

/** The usual one, and the largest that the app is made for. */
export const TEXT_SIZES = ["100%", "150%"];

export const test = base.extend({
  mavie: async ({ context, baseURL }, use) => {
    const mavie = new Mavie(context, baseURL);
    await mavie.signIn();
    await use(mavie);
    expect(mavie.pageErrors).toEqual([]);
  },
  pushService: async ({}, use) => {
    const service = await PushService.start();
    await use(service);
    service.stop();
  },
});

/** "2026-12-25 09:00" on the phone, which is in São Paulo, or a time as the backend gives it. */
const at = (time) => new Date(time.endsWith("Z") ? time : `${time.replace(" ", "T")}-03:00`);

class Mavie {
  pageErrors = [];

  constructor(context, url) {
    this.context = context;
    this.url = url;
  }

  async signIn() {
    const answer = await fetch(`${this.url}/api/auth/login`, { redirect: "manual" });
    const [name, value] = answer.headers.getSetCookie()[0].split(";")[0].split(/=(.*)/);
    // Browsers send secure cookies to localhost, but only take them from an https address.
    const cookie = { url: "https://localhost", secure: true, httpOnly: true, sameSite: "Lax" };
    // The second one gives this check its own Durable Object (backend/src/debug.rs).
    this.cookies = [
      { name, value, ...cookie },
      { name: "debug-object", value: randomUUID(), ...cookie },
    ];
    await this.context.addCookies(this.cookies);
  }

  /** Asks the backend directly, without the app. */
  async ask(path, body) {
    const answer = await fetch(this.url + path, {
      method: body === undefined ? "GET" : "POST",
      headers: {
        Cookie: this.cookies.map(({ name, value }) => `${name}=${value}`).join("; "),
        Origin: this.url,
        "Time-Zone": "America/Sao_Paulo",
        "Content-Type": "application/json",
      },
      body: JSON.stringify(body),
    });
    if (!answer.ok) throw new Error(`${path}: ${answer.status} ${await answer.text()}`);
    return answer.json();
  }

  screen = () => this.ask("/api/screen");
  state = () => this.ask("/api/debug/state");
  act = (action) => this.ask("/api/actions", action);

  /**
   * Sets the backend's time, and what is stored if `state` is given: any part of the rules'
   * `State`, as JSON. What is due by then happens, such as a push.
   */
  async setUp(time, state) {
    this.now = at(time);
    return this.ask("/api/debug/setup", { now: this.now, state });
  }

  /** Opens the app at the time last set up. */
  async open(path = "/") {
    this.page = await this.context.newPage();
    this.page.on("pageerror", ({ message }) => {
      // Service workers are blocked in most checks.
      if (!message.includes("reading 'active'")) this.pageErrors.push(message);
    });
    await this.page.clock.install({ time: this.now });
    await this.page.goto(path);
    return this.page;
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

  /** The home, or the page over it. */
  get main() {
    return this.page.locator("main:not([inert])");
  }

  /** What the home offers now, without the icons over the picture, a proposal and the foot below. */
  get actions() {
    return this.main.locator("button:not(nav button, [data-proposal] button, [data-foot] button)");
  }

  /** What Mavie proposes by themselves on a calm home, such as a Theme. */
  get proposal() {
    return this.main.locator("[data-proposal]");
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

  /** Nothing goes over the side, and everything to tap is large enough. */
  async fits() {
    const { width: room } = this.page.viewportSize();
    expect(await this.page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(room);
    for (const button of await this.main.getByRole("button").all()) {
      // The home cuts off what is too wide, so the page stays as wide as the phone.
      const { x, width: across } = await button.boundingBox();
      expect(x, await button.innerText()).toBeGreaterThanOrEqual(0);
      expect(x + across, await button.innerText()).toBeLessThanOrEqual(room);
      // Layout size: an entrance or a press may scale it for a moment.
      const [width, height] = await button.evaluate((it) => [it.offsetWidth, it.offsetHeight]);
      expect(Math.min(width, height), await button.innerText()).toBeGreaterThanOrEqual(44);
    }
  }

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

  /**
   * Puts a finger down, which scrolls, taps and pulls as a real one does. How long it takes is
   * only what the app is told, so that a busy computer doesn't make it slower.
   */
  async finger(x, y) {
    this.touches ??= await this.context.newCDPSession(this.page);
    const tell = (type, touchPoints) => this.touches.send("Input.dispatchTouchEvent", { type, touchPoints });
    /** Its next touches are this fast, in pixels per millisecond. */
    const go = (speed) => this.page.evaluate((speed) => (window.finger.speed = speed), speed);
    const rest = (ms) => this.page.evaluate((ms) => (window.finger.now += ms), ms);
    await this.page.evaluate(() => {
      if (window.finger) return;
      window.finger = { now: 0, speed: 1 };
      const time = (event) => {
        const [touch] = event.touches;
        if (touch) {
          const { x, y, speed } = window.finger;
          const [across, down] = [touch.clientX, touch.clientY];
          if (event.type === "touchmove") window.finger.now += Math.hypot(across - x, down - y) / speed;
          Object.assign(window.finger, { x: across, y: down });
        }
        Object.defineProperty(event, "timeStamp", { value: window.finger.now });
      };
      for (const type of ["touchstart", "touchmove", "touchend"]) {
        window.addEventListener(type, time, { capture: true, passive: true });
      }
    });
    await tell("touchStart", [{ x, y }]);
    return {
      move: async (across, down, ms) => {
        await go(Math.hypot(across, down) / ms);
        const steps = 8;
        for (let step = 1; step <= steps; step++) {
          await tell("touchMove", [{ x: x + (across * step) / steps, y: y + (down * step) / steps }]);
        }
        [x, y] = [x + across, y + down];
      },
      rest,
      up: () => tell("touchEnd", []),
      /** As by a call, or a gesture of the phone's own. */
      interrupt: () => tell("touchCancel", []),
      addSecond: () => tell("touchStart", [{ x, y, id: 0 }, { x: x - 100, y, id: 1 }]),
    };
  }

  button = (name) => this.main.getByRole("button", { name, exact: true });
  tap = (name) => this.button(name).tap();
  says = (title) => expect(this.main.locator("h1").first()).toHaveText(title);
}
