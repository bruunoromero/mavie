# Mavie

## Read first

Before you change something, read what covers it. Each says what the code can't tell you, such as what must never happen.

- What the owner sees or reads: `DESIGN.md`
- Adding or changing a component, or building a screen from them: its row in `docs/patterns.md`
- What the home shows, days, the question, when it is time, check-ins, celebrations, flowers, the note of the day, what the owner can set, Proposals, Vacations: `docs/home.md`
- Pushes, notifications, alarms, the phone's subscription: `docs/pushes.md`
- Fingers, focus, the keyboard, selecting, or going back on an iPhone: `docs/iphone.md`
- What the Host learns about how Mavie is used, or anything else that is sent for them: `docs/measuring.md`
- A field, name or type in `State`, or anything in it: `docs/stored.md`
- Fuel notes, their editor, drafts: `docs/fuel.md`
- A Workout, from its start to its end: `docs/workout.md`
- The Workout Plan, its Routines, the list of exercises: `docs/workout-plan.md`
- The build, tools, service worker, updates, addresses and the browser's history, login, a new endpoint, a setting of the build (not one of the owner's), secrets, CI, deployment: `docs/building.md`
- A new feature or habit, or a fact about the owner's life in code or text: `docs/later.md`
- Names, in code and text: `GLOSSARY.md`; past decisions: `docs/adr/`. How to use both: `docs/agents/domain.md`

And for a kind of work:

- Building a ticket: `docs/agents/implementing.md`
- Reviewing a change: `CODING_STANDARDS.md`
- Checking the app in a browser, or setting its time or data: `docs/agents/browser-checks.md`

## Agent skills

### Issue tracker

Issues and specs live in GitHub Issues. Use only `gh api`: `gh issue` and `gh pr` are refused in cloud sessions. The commands are in `docs/agents/issue-tracker.md`.

### Triage labels

The five default triage labels, unchanged. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: `GLOSSARY.md` and `docs/adr/` at the root. See `docs/agents/domain.md`.

## Commands

- Setup, once per checkout or worktree: `npm ci && npm run setup`. The second part takes several minutes; copying `.tools/` from another checkout replaces it.
- Run: `npm run dev`, then http://localhost:8787
- Fast tests: `cargo test -p mavie-rules -p mavie-push`
- Browser checks: `npm run e2e -- home.spec`, and `npm run e2e:webkit` in the engine of iPhones
- Pictures of the main screens in all four skies, one sheet per screen: `npm run shots`, or `npm run shots -- -g workout`
- Wait until the running server has what you saved: `npm run built`
- Rules about when pushes come: `npm run simulate -- 2000 origin/main` lives through weeks with the old and the new version and shows what differs
- After a push or a merge: `npm run ci`, in the background. It waits for the CI of the commit you are on, or of the one you name, and ends with what failed, or with whether the app is live.
- Before finishing: `npm run finish`, once and in the background. It runs all that CI checks and all of Chromium, of which CI runs only the pushes, takes about seven minutes, and ends with what failed. Merge only after both have passed. Without a change to the app, the backend or `e2e/`, `npm run check` is enough.

## Conventions

These hold for every change. A new one goes into the document of its area above, and only here if every task needs it.

- Test only through the public functions of `rules/`, in `rules/tests/` (registered in `rules/tests/main.rs`). The one exception is `push/tests/`, which checks the encryption against the example published in RFC 8291. Keep product decisions out of `backend/` and `frontend/`: only the browser checks in `e2e/` cover those.
- Types shared by backend and frontend live in `rules/`. `npm run check` fails if `rules/` depends on platform crates, or on `push/`.
- Visible text goes in `frontend/locales/pt-BR.json` under English keys and is read with `t!` or `t_string!`. The backend sends data, never text to display. The exceptions, on purpose, are a declarative push, which iPhones show without the app (`docs/pushes.md`), and the public pages in `frontend/public/` (`docs/building.md`). The words of all pushes are there too, under `push`: `backend/src/declarative.rs` builds them into the backend, and `scripts/service-worker.mjs` copies the first wording of each into the service worker.
- Styles are Tailwind classes in the components, with only the theme in `frontend/style/theme.css`. `scripts/build.sh` makes the stylesheet before Trunk runs, and it only finds class names that are written out whole in `frontend/src/`. What every button shares is `pressable` in `frontend/style/main.css`.
- The rules have one entry point, `handle(state, now, event)`, and one read-only view, `screen(state, now)`. Only what the app must know without a screen, or what only the phone knows, is asked for apart: `sky`, `next_moment`, `mood` and `PushInvitation::is_due`. A new owner's state comes from `State::of_new_owner`. The Invitations are beside all that, because they belong to no owner's state: `address_to_invite`, `is_same_address` and `HostAction::is_done_in`. The frontend asks a `Screen` itself whether it is still about today or proves that an action was lost, and when to look at it again, and so keeps no rule of its own. Every new behaviour is another `Action`, `Event` or `Message`, or another field of `Screen`; the backend only passes them through. Tests drive both through `Mavie` in `rules/tests/common/`.
- "Today" is always `day_of(now)` in `rules/`: a day ends at 04:00 in the phone's time zone. The app then drops its screen and loads a new one, also if it is open all that time (`look_again` in `app.rs`). The phone names its zone in the `Time-Zone` header of every `/api` request.
- After a failed save nobody knows what was saved, so the frontend drops the old screen and loads a new one before showing a check-in or "couldn't save" (`Backend` in `app.rs`). A running Workout is the exception, because gyms often have no signal: it stays on the screen, and what was tracked is kept on the phone until it is saved (`docs/workout.md`, "Without a signal"). A new `Action` needs its case in `Screen::lacks`, so every one must change something that a screen shows.
- Backend and app are built for each other alone, and an app that is open takes a new version by itself. So there is no backwards compatibility. What a change makes useless goes in the same change: fields, actions, names and tests. Keep no `newer_…` beside an old field, no action that only an older app sends, and no words such as "older app". But Mavie has several owners, whom the Host invited and who have better things to do than install it again: that takes the permission for pushes away until they allow them again. So a change that makes people install again, or open the app twice, is rare and announced. Say so in your report, with the steps for the Host to pass on (`docs/setup.md`, "Add Mavie again").
- What the owner stored is another matter: it must always still load, all of it (`docs/stored.md`).
- Handling an event twice must be harmless: requests are retried and alarms repeat.
- `handle` must return the next wake time for every event, not only for alarms: the backend replaces the alarm each time. Only opening the app leaves it alone if the state stays the same (`opened` in `object.rs`), so the wake time must follow from the stored state alone, never from the event.
