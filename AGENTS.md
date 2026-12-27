# Mavie

## Read first

Before you change something, read what covers it. Each says what the code can't tell you, such as what must never happen.

- What the owner sees or reads: `DESIGN.md`
- What the home shows, days, the question, the Launch Sequence, check-ins, celebrations, flowers, the note of the day, what the owner can set, Proposals: `docs/home.md`
- Pushes, notifications, the test week, receipts, alarms, the phone's subscription: `docs/pushes.md`
- Fingers, focus, the keyboard, selecting, or going back on an iPhone: `docs/iphone.md`
- Fuel notes, their editor, drafts: `docs/fuel.md`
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
- Browser checks: `npm run e2e`, and `npm run e2e:webkit` in the engine of iPhones
- Wait until the running server has what you saved: `npm run built`
- Rules about when pushes come: `npm run simulate -- 2000 origin/main` lives through weeks with the old and the new version and shows what differs
- Before finishing: `npm run check`, and `npm run e2e` and `npm run e2e:webkit`, one after the other, if the app or the backend changed. CI runs all three.

## Conventions

These hold for every change. A new one goes into the document of its area above, and only here if every task needs it.

- Test only through the public functions of `rules/`, in `rules/tests/`. The one exception is `push/tests/`, which checks the encryption against the example published in RFC 8291. Keep product decisions out of `backend/` and `frontend/`: only the browser checks in `e2e/` cover those.
- Types shared by backend and frontend live in `rules/`. `npm run check` fails if `rules/` depends on platform crates, or on `push/`.
- Visible text goes in `frontend/locales/pt-BR.json` under English keys and is read with `t!` or `t_string!`. The backend sends data, never text to display. The one exception, on purpose, is a declarative push, which iPhones show without the app (`docs/pushes.md`). The words of all pushes are there too, under `push`: `backend/src/declarative.rs` builds them into the backend, and `scripts/service-worker.mjs` copies the first wording of each into the service worker.
- Styles are Tailwind classes in the components, with only the theme in `frontend/style/theme.css`. `scripts/build.sh` makes the stylesheet before Trunk runs, and it only finds class names that are written out whole in `frontend/src/`. What every button shares is `pressable` in `frontend/style/main.css`.
- The rules have one entry point, `handle(state, now, event)`, and one read-only view, `screen(state, now)`. Only what the app must know without a screen, or what only the phone knows, is asked for apart: `sky`, `next_moment`, `mood` and `PushInvitation::is_due`. The frontend asks a `Screen` itself whether it is still about today or proves that an action was lost, and when to look at it again, and so keeps no rule of its own. Every new behaviour is another `Action`, `Event` or `Message`, or another field of `Screen`; the backend only passes them through. Tests drive both through `Mavie` in `rules/tests/common/`.
- "Today" is always `day_of(now)` in `rules/`: a day ends at 04:00 in the phone's time zone. The app then drops its screen and loads a new one, also if it is open all that time (`look_again` in `app.rs`). The phone names its zone in the `Time-Zone` header of every `/api` request.
- After a failed save nobody knows what was saved, so the frontend drops the old screen and loads a new one before showing a check-in or "couldn't save" (`Backend` in `app.rs`). A new `Action` needs its case in `Screen::lacks`, or in `Screen::cannot_tell` if no screen shows it.
- Mavie has one user, who installs the app again when asked. So there is no backwards compatibility: backend and app are built for each other alone. What a change makes useless goes in the same change: fields, actions, names and tests. Keep no `newer_…` beside an old field, no action that only an older app sends, and no words such as "older app". If the owner must open the app twice or install it again, tell them. For the second, give them the steps (`docs/setup.md`, "Add Mavie again"). It takes the permission for pushes away until they allow them again, so while the push test runs, have them note both times in issue 14.
- What the owner stored is another matter, because it lives in the backend and installing again doesn't bring it back: their notes, days, check-ins, settings, and the log of the push test. After every change, the state that is stored now must still load with all of it. A field that nothing reads any more can simply go, because loading skips it. A new field of `State` needs a serde default. A stored name that changes, or goes from an enum, needs a step that moves what is stored: a small one, in `rules/src/stored_names.rs`, tested with a state that the version online really stored (`rules/tests/stored_before.rs`). Remove both once the state was surely stored anew: when the version with that step was online for two weeks (`stored_names.rs` says why). Drafts of notes on the phone must still load too (`docs/fuel.md`).
- Handling an event twice must be harmless: requests are retried and alarms repeat. Only `SendTest` sends again each time, on purpose.
- `handle` must return the next wake time for every event, not only for alarms: the backend replaces the alarm each time. Only opening the app leaves it alone if the state stays the same (`opened` in `object.rs`), so the wake time must follow from the stored state alone, never from the event.
