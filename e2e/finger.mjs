// A finger that stays down, which Playwright's `tap` can't do.

/**
 * Puts one finger on the screen, which scrolls, taps and pulls as a real one does. How long it takes
 * is only what the app is told, so that a busy computer doesn't make it slower.
 */
export const putFinger = async (page, x, y) => {
  const browser = await page.context().newCDPSession(page);
  const send = (type, touchPoints) => browser.send("Input.dispatchTouchEvent", { type, touchPoints });
  await page.evaluate(() => {
    if (window.finger) return;
    // In pixels per millisecond.
    window.finger = { now: 0, speed: 1 };
    const tellTime = (event) => {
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
      window.addEventListener(type, tellTime, { capture: true, passive: true });
    }
  });
  const moveTo = async (toX, toY) => {
    [x, y] = [toX, toY];
    await send("touchMove", [{ x, y }]);
  };
  await send("touchStart", [{ x, y }]);
  return {
    moveTo,
    /** In a few steps, which take so many milliseconds together. */
    move: async (across, down, ms) => {
      const speed = Math.hypot(across, down) / ms;
      await page.evaluate((speed) => (window.finger.speed = speed), speed);
      const [fromX, fromY] = [x, y];
      const steps = 8;
      for (let step = 1; step <= steps; step += 1) {
        await moveTo(fromX + (across * step) / steps, fromY + (down * step) / steps);
      }
    },
    /** The browser, which goes by the real time, sees it rest too. Else a touch that is left to it
     * may go on as a fling, and that swallows the next tap. */
    rest: async (ms) => {
      await page.evaluate((ms) => (window.finger.now += ms), ms);
      await page.waitForTimeout(100);
    },
    /** On another place, while the first one stays. */
    addSecond: (x2, y2) => send("touchStart", [{ x, y, id: 0 }, { x: x2, y: y2, id: 1 }]),
    lift: () => send("touchEnd", []),
    /** As by a call, or a gesture of the phone's own. */
    interrupt: () => send("touchCancel", []),
  };
};
