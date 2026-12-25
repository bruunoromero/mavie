## Agent skills

### Issue tracker

Issues and specs live in GitHub Issues. See `docs/agents/issue-tracker.md`.

### Triage labels

The five default triage labels, unchanged. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: `GLOSSARY.md` and `docs/adr/` at the root. See `docs/agents/domain.md`.

### Design

Read `DESIGN.md` before changing anything the owner sees or reads.

## Commands

- Setup, once per checkout or worktree: `npm ci && npm run setup`. The second part takes several minutes; copying `.tools/` from another checkout replaces it.
- Run: `npm run dev`, then http://localhost:8787
- Fast tests: `cargo test -p mavie-rules -p mavie-push`
- Before finishing: `npm run check` (all of CI)

## Conventions

- Test only through the public functions of `rules/`, in `rules/tests/`. The one exception is `push/tests/`, which checks the encryption against the example published in RFC 8291. `backend/` and `frontend/` have no tests, so keep product decisions out of them.
- Types shared by backend and frontend live in `rules/`. `npm run check` fails if `rules/` depends on platform crates, or on `push/`.
- Visible text goes in `frontend/locales/pt-BR.json` under English keys and is read with `t!` or `t_string!`. The backend sends data, never text to display. The words of a push are there too, under `push`: `scripts/service-worker.mjs` copies them into the service worker, which shows them.
- Styles are Tailwind classes in the components, with only the theme in `frontend/style/theme.css`. `scripts/build.sh` makes the stylesheet before Trunk runs, and it only finds class names that are written out whole in `frontend/src/`. What every button shares is `pressable` in `frontend/style/main.css`.
- `sky(now)` in `rules/` says which sky to show. It isn't in `Screen`, because the app shows one before it has any. `frontend/src/sky.rs` puts it on `<html>` as `data-sky`, which sets every colour that follows it.
- `mood(sky, checked_in)` in `rules/` says how Mavie is doing: happy from a check-in until the day ends, also at night, otherwise asleep at night. It isn't in `Screen` for the same reason as the sky. The home's own pose follows its `Situation`, which goes by the mood.
- What the home shows is `Screen::situation(now)` in `rules/src/situation.rs`, one enum for the one thing that matters now: a new thing to show is another `Situation`, not a condition in `home.rs`. It works on a kept screen, so the app moves on without a connection. So far only the sky changes it by itself, and `subject` in `home.rs` looks again only then.
- Which days are Home Days is `rules/src/days.rs`. Only what the owner said about a date is stored, never the default. `SetDay` names the date and the wanted kind, and does nothing for a day outside `Screen::days`, which are today and the next six.
- Everything loads from our own address, also fonts, and works offline because `scripts/service-worker.mjs` lists every file of the build.
- The home also stays below an open page (`PageFrame`), where `inert` keeps it out of reach.
- The home stays on the page while its screen is loaded again, and so does the picture above the sheet. Read only what a part needs from the `Screen`, through a `Memo`, or it is built anew and its entrance plays again.
- The Worker only receives `/api/*` (`run_worker_first` in `wrangler.toml`). Any other path gets a frontend file, or `index.html`.
- `auth::protect` in `backend/src/auth/` refuses every `/api` request without the owner's session, so a new endpoint needs nothing extra. It also refuses any method but `GET` and `HEAD` from another origin, so a `GET` must never change anything.
- The local login exists only in debug builds of the backend (`#[cfg(debug_assertions)]`), and only `wrangler dev` makes those. `scripts/build.sh` checks both kinds of build for it. Never enable debug assertions for a release.
- Only the last step of the `deploy` job in `.github/workflows/ci.yml` gets secrets, and it runs only for the newest commit on the default branch. It uploads the files the `check` job built and checked, through `scripts/deploy.sh`. Never give a secret to another step, print one or put one on a command line.
- A new setting goes in `scripts/deploy.sh`, that step's `env`, `backend/src/auth/settings.rs` (or where it is read), README.md and `docs/setup.md`. Until the owner adds it, deployments are skipped.
- `wrangler.toml` is at the root because its build command and watch paths resolve from where Wrangler starts.
- A new tool version goes in `package.json` (`setup`); `frontend/Trunk.toml` must name the same Trunk version.
- The rules have one entry point, `handle(state, now, event)`, and one read-only view, `screen(state, now)`. Only what the app must know without a screen, or what only the phone knows, is asked for apart: `sky`, `next_sky`, `mood` and `PushInvitation::is_due`. The frontend asks a `Screen` itself whether it is still about today or proves that an action was lost, and so keeps no rule of its own. Every new behaviour is another `Action`, `Event` or `Message`, or another field of `Screen`; the backend only passes them through. Tests drive both through `Mavie` in `rules/tests/common/`.
- "Today" is always `day_of(now)` in `rules/`: a day ends at 04:00 in the phone's time zone. The app then drops its screen and loads a new one, also if it is open all that time (`look_again` in `app.rs`). The phone names its zone in the `Time-Zone` header of every `/api` request.
- What went wrong with a request is a `Problem` (`frontend/src/problem.rs`), which also has its words. The home says it in place of its own message and keeps the action below; a page shows it as a card. Leaving a page for the home forgets it, because the home would seem to speak of a check-in. While nobody is signed in, there is only the welcome on the hill, whatever page the address names.
- After a failed save nobody knows what was saved, so the frontend drops the old screen and loads a new one before showing a check-in or "couldn't save" (`Backend` in `app.rs`). A new `Action` needs its case in `Screen::lacks`, or in `Screen::cannot_tell` if no screen shows it.
- `frontend/service-worker.js` serves every page and file from one saved build and must leave `/api/*` alone: the login is a page navigation there, with redirects and cookies. The build adds the file list (`scripts/service-worker.mjs`).
- The app reloads itself when a new build arrives, unless a request is running (`outdated` in `app.rs`). An open note editor holds it off too, and so must anything else a reload would lose.
- A new file that the build reads, outside the folders already in `watch_dir` (`wrangler.toml`), must be added there, or `npm run dev` won't rebuild. What comes from `node_modules/`, such as the font, isn't there: it changes only with `npm ci`, so start `npm run dev` again after that.
- Stored state outlives the code. Give every new field of `State`, or of anything inside it, a serde default, and never rename or remove a stored name.
- Handling an event twice must be harmless: requests are retried and alarms repeat. Only `SendTest` sends again each time, on purpose.
- `Push` in `rules/` is any push, also a test; a Nudge is only what `GLOSSARY.md` says. The rules choose its message, the page it opens and how long it is worth delivering. Every push the owner didn't just ask for goes through `Push::only_before_silence`, or a phone that was out of reach could get it at night. Its JSON is what the phone receives, so give a new field a `#[serde(skip)]` if the phone doesn't need it. A new `Message` needs its words in the locale file, and a new `Page` its address in `frontend/src/pages.rs`, equal to its JSON name.
- `apply` in `backend/src/object.rs` sends every push, for owner actions and alarms alike, after `record` has saved the state. After waiting for a push service, load the state again before changing it.
- A subscription that the push service reports as gone (`NotSent::Gone`) becomes `Event::PhoneGone`, and each one the phone gives becomes `Event::PhoneSaved`. The rules only know the fingerprint of a subscription (`SubscriptionFingerprint`), so saving the same dead subscription again repairs nothing, and late news about an old one breaks nothing. Any new way of sending must report `Gone` too.
- The backend makes the push key by itself and keeps it in the Durable Object. Never return, log or replace the private half: every subscription is tied to it. A subscription's endpoint is a secret too.
- Every `push` event in `frontend/service-worker.js` must show a notification, whatever the data, or iPhones withdraw the permission.
- Whether this phone allows pushes is known only to the phone: `Status` in `frontend/src/notifications.rs`. It is checked, and the subscription saved again, each time the app opens or resumes.
- `PushInvitation` in `rules/` says when the home asks a new phone for pushes, which is never while Mavie sleeps. "Agora não" is kept on that phone for good; the settings always offer it.
- What the app says when pushes stopped working is `Screen::push_trouble` in `rules/`, shown above every page, and what its button does is `Screen::push_repair`. What was said stays while a screen is loaded again, so that nothing moves above an open editor. iPhones may only ask for permission during a tap, so call `allow` and `repair` straight from one, before any `await`.
- A week of test pushes is `rules/src/test_week.rs`. Its times are worked out from its start, the day and the time zone, so only the next one is stored, and every event plans it again where the phone is now. Every push whose time came stays in `TestWeeks::pushes`, with a number that is never reused, also one that was dropped: a push over 15 minutes late or in silent hours isn't sent. The phone gets the number as `test_push`.
- The log of a test week (`Screen::test_logs`) decides whether the PWA stays, so its numbers must stay honest. Each push counts from its planned time, once its 2 minutes are over, also when it was never sent. `sent` is only set when the push service took the push, and `received` only by the phone's receipt. Each week has its own log.
- The service worker keeps each receipt in the `receipts` cache until the backend answers 200, and tries again at the next push and each time the app opens or resumes (`frontend/src/receipts.rs`). A receipt says how long ago the push arrived, worked out when it is reported, so a wrong clock on the phone changes nothing: never send the phone's own time. Never delete that cache. Showing the notification must not wait for a receipt, or for anything else from the network, such as an icon.
- A tapped notification's page waits in the service worker's `tapped` cache until the app takes it: when it starts, when it resumes and when it is told (`frontend/src/pages.rs`). A message alone reaches no window that is still loading. The page is given once and only within a minute, so that it never opens by surprise.
- Messages between the app and the service worker go through `frontend/src/service_worker.rs`.
- `handle` must return the next wake time for every event, not only for alarms: the backend replaces the alarm each time.
- Fuel notes are the owner's private words: never log one, and never put one, or its id, in an address. Their rules are in `rules/src/fuel.rs`. `WriteFuel` both adds and edits: the app picks the id when a note is begun, so a retry can't add a second one. It carries the text the draft started from, and changes nothing if the note has another one by now: `Screen::fuel_refusal` says so, and only `Screen::overrule_fuel` gets past it. Never save a text without that. An id must fit in 53 bits, or JavaScript changes it on the way.
- Whether a note is strong is set only by `MarkFuel`, to a stated value. It is in `FuelEntry::Note`, not in `Fuel`, which is what the editor sends, so saving an edit can never undo a mark. Phones can run an older build of the app than the backend, or a newer one, so a new field of a `Screen` needs a serde default and must be one that an older app can ignore.
- The home's note is decided in `rules/src/note_of_day.rs`. `screen` changes nothing, so it works out each day since the last event again from the one before, and `handle` remembers today's before it applies an event. So notes must never change outside `handle`, and changing how a note is drawn may change today's once.
- The rules draw each check-in's celebration in `rules/src/celebration.rs`, and `Screen::celebration` says whether an action gets one: only if a screen shows within 10 seconds that it was saved, which leaves time to ask again when the first answer is lost. After that there is only the happy state. `Celebrations` in `frontend/src/celebrations.rs` plays it once, on the home. An open page ends it, and so does leaving the app, also if that was before the answer came (`was_left` in `app.rs`). The tap that ends it does nothing else, because it often lands on the undo; with reduced motion nothing plays, but a tap right after the check-in is ignored for the same reason. `Screen::todays_celebration` picks the title for the rest of the day. A new `Celebration` can't be read by an older app, which would then have no screen at all: send it in a new field of `Screen` instead.
- `Screen::flowers` always has a bud for today until the owner moved, also after three flowers, so that undoing a check-in turns its flower back into a bud. A phone shows only the middle of the scene: a new place for a flower (`frontend/src/flowers.rs`) must be in view from 375 to 440px wide.
- All notes are stored as one value with everything else, and Cloudflare refuses values over 2 MB. The limits in `fuel.rs` keep them well below that, and the app must say why a note is refused (`Screen::fuel_refusal`), never cut it.
- What is being typed is kept in the phone's `localStorage` (`frontend/src/fuel_drafts.rs`) until a screen shows it saved, because signing in again leaves the page. Each draft has its own key, and a window writes or removes only what it changed itself, or two windows would wipe each other's drafts. That format outlives the code, like `State`. The editor stays on the page while the screen is dropped and loaded again, and its text is never set from outside while it is open, which would disturb dictation.
- iPhones bring up the keyboard only for a field that gets the focus during the tap itself: from a tap, open the editor only through `write_new` and `edit` in `frontend/src/fuel_editor.rs`. They focus without scrolling, or an iPhone would push the whole page up. The save button must stay above the keyboard, which leaves about 480px, also when a note is refused. Inputs need a font of at least 16px, or iPhones zoom in.
