# Checking the app in a browser

```sh
npm run e2e                            # all of it, for which there is `npm run finish`
npm run e2e -- home.spec -g "skipped"  # one file, one check
npm run e2e:webkit                     # in the engine of iPhones
```

Name a file with its `.spec`: the name is looked for in the whole path, and `home` is in that of every file here. A run ends after ten failures, which mostly mean that the server serves something else.

It starts its own `wrangler dev` on port 8790, or uses the one already there. The first build takes minutes, so leave a server running while you work:

```sh
npx wrangler dev --port 8790 --inspector-port 0 --persist-to .wrangler/e2e
```

`npm run built` waits until that server has what you saved last, which takes seconds, and fails if the build did. It takes another port as `npm run built -- 8803`.

`npm run finish` runs all of it when a change is done, together with `npm run check`. While you work, run the files your change can touch. `E2E_SLOWER=4 npm run e2e -- panel.spec` makes everything move four times slower in Chromium, which shows a check that acts before a movement is over. Without it, that may only fail in CI.

`npm run check` fills the folders that the server reads with a release build, in which no browser check can sign in, and puts the server's own build back at the end. So never run the two at once.

`npm run setup:webkit` installs WebKit, in half a minute and in `.tools/webkit-browsers`, so a worktree that gets a copy of `.tools/` has it too. It needs administrator privileges for the system packages, except on Debian 13, where it needs Docker instead. Pass filters after `--`, for example `npm run e2e:webkit -- fuel.spec`.

WebKit is the engine of iPhones without what iOS adds, so it knows their fields, focus, history and service worker, but not their gestures, keyboard or pushes: `pushes.spec.mjs` runs only in Chromium. What it can't do in a check is skipped there with `test.skip(browserName === "webkit", "why")`. What else is known about iPhones is in `docs/iphone.md`.

When others work on the same computer, take another port, for the server and as `E2E_PORT`. Otherwise you would check their build.

A push that is missing for no reason may be the fault of `wrangler dev`: once in CI, its own connection broke, with "RPC connection broken" and "Push not sent: Error: Network connection lost" right before the failure. Only then, run the failed job again.

## Writing one

`mavie` in `e2e/mavie.mjs` is an owner with data and a clock of their own, so checks run side by side.

```js
test("another time comes", async ({ mavie }) => {
  await mavie.setUp("2026-12-25 17:44", { exceptions: { "2026-12-25": "18:00:00" } });
  await mavie.open();
  await mavie.says("Combinado: às 18:00");
  await mavie.passUntil("2026-12-25 18:00");
  await mavie.says("Chegou a nossa hora!");
});
```

- An owner moves on Tuesdays, Fridays, Saturdays and Sundays at 19:00, unless the state given to `setUp` says something else. `FRIDAY` is such a day, and `THURSDAY` is a free one.
- An owner is through the welcome after the first `setUp`, unless `mavie.isNew` was set before (`e2e/welcome.spec.mjs`).
- The app shows a set before it is saved. So read what such a tap stored with `await mavie.stored((state) => ...).toEqual(...)`, which waits. `mavie.state()` is for what Mavie says only once it is saved, and to prove that nothing was stored.
- `mavie.fits()` also fails for a button that something covers, which a check of its size never shows.
- Set the time with `setUp`; never look for a time zone where the hour fits. The state is any part of the rules' `State` as JSON, and `mavie.state()` gives what is stored now. Setting the time fires the alarm, so what is due by then happens, but only once: to see several pushes, go from one to the next.
- On the home, old words stay for a moment while they fade (`data-leaving`). `mavie.says` waits until they are gone, so call it before you look for anything else there. To check something during a movement, stop its animations and set their time, as `e2e/panel.spec.mjs` does.
- On the home, look for a text below the title with `{ exact: true }`: once an answer was tapped, title and text also stand together where only VoiceOver finds them.
- The rules plan pushes anew at every event, so a planned time in a state you set up may not stay. Read it back from `mavie.state()`.
- Each check has a list of Invitations of its own, and starts signed in as its Host. `mavie.signIn("as=ana@example.com&invited")` goes on as somebody else, for the browser and for `ask`, and `mavie.login(...)` only gives the answer (`backend/src/auth/local.rs` has all that can be asked for). In a browser, open `/api/auth/login?as=ana@example.com`.
- `mavie.offers` leaves out the answers to a Proposal (`mavie.proposal`), as it does the foot. The one to make a Workout Plan comes only if the state has `plan_proposal: "to_come"`, or it would stand on almost every home.
- `pushService` stands in for Apple's. It gives subscriptions, decrypts what arrives and can drop a subscription. See `e2e/pushes.spec.mjs`, also for handing a push to the service worker. `shownByPhone` gives what an iPhone shows without one.
- `putFinger` in `e2e/finger.mjs` is a finger that stays down, to scroll, hold or pull with. Chromium keeps its first 15 pixels or so to itself, unlike an iPhone. For those there is `makeUpTouch`, which tells only the app of a touch: nothing scrolls or taps by itself. In WebKit every finger is one of those.
- An open page is in `mavie.frame`, and below an inner one lies the page it was opened from. `mavie.main` is only ever what is within reach. Wait for `mavie.pageRests()` before measuring where something is.
- In WebKit, each owner has an address of their own (`goThroughDoor`), because it sends no secure cookies to http://localhost. So load `mavie.url + path`, never just a path, and go offline with `mavie.setOffline`.
- Service workers are blocked unless a file or group allows them with `test.use({ serviceWorkers: "allow" })`.
- Only `Date` and timers of the page follow the set clock. The service worker, the login and push signatures keep the real time.
- `fill` focuses a field first and types only then. What takes the focus in between, such as a frame that comes late, can lose the text without a word, which failed only in WebKit in CI. Chromium hides it, unless real keys type (`page.keyboard.type`).
- Prove a new check: break what it guards, and see it fail.
- Look at a movement from inside the page: start to record it in the `evaluate` that begins it, as "the X slides the page away" in `e2e/gestures.spec.mjs` does. A look from outside can come after it is over, which has failed only in CI. Prove it with a wait of a second before the look.

## Keeping checks fast

Every `test(...)` opens a fresh browser context, signs in and loads WebAssembly, in both Chromium and WebKit. Keep the suite small and direct:

- Don't re-test pure rules in a browser. Scheduling, validation, counts and state transitions belong in `rules/tests/` (which runs hundreds of checks in seconds). Add a browser check only where layout, focus, gestures, offline caching, push wiring or lost requests can break.
- Sweep variants inside one `test(...)` rather than `for (...) test(...)`. Text sizes (`TEXT_SIZES`), phone widths, skies and screen states can share one open page.
- Set up state directly instead of driving unrelated UI in `beforeEach` (use `mavie.setUp(...)`, or build declarative push payloads directly instead of subscribing and firing alarms for every check).
- Drive timers with `page.clock` (`passUntil`, `passInApp`, `page.clock.runFor`) rather than `waitForTimeout`; use real waits only when observing real scroll inertia or native gesture timing.
- Batch repeated DOM measurements into one `evaluate()` call (as `mavie.fits()` does) instead of looping Playwright IPC calls per element, and call `mavie.pageRests()` before measuring `boundingBox()` after a page opens.

## Looking at a screen

`npm run shots` puts each main screen on one sheet in `target/shots/`: all four skies, each at 375 px with text at 150% and at 440 px. Look only at the sheets of what you changed. A new screen gets its line in `e2e/shots.mjs`. Take them again after merging: a cut word was once found only at the very end, because everyone had looked before the last merge.

For anything else, use the same `mavie` in a check of your own and `mavie.page.screenshot(...)`, in a file you don't commit. The sky follows the time you set: 08:00, 14:00, 18:30 and 22:00 show all four.
