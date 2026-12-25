// A finger that stays down, which Playwright's `tap` can't do.

/** Puts one finger on the screen. `moveTo` and `lift` go on with the same one. */
export const putFinger = async (page, x, y) => {
  const browser = await page.context().newCDPSession(page);
  const send = (type, touchPoints) => browser.send("Input.dispatchTouchEvent", { type, touchPoints });
  await send("touchStart", [{ x, y }]);
  return {
    moveTo: (x, y) => send("touchMove", [{ x, y }]),
    /** On another place, while the first one stays. */
    addSecond: (x2, y2) => send("touchStart", [{ x, y, id: 0 }, { x: x2, y: y2, id: 1 }]),
    lift: () => send("touchEnd", []),
  };
};
