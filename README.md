# mavie

A single-person app that helps its owner start, and keep returning to, healthy habits. Terms are in [`GLOSSARY.md`](GLOSSARY.md) and decisions in [`docs/adr/`](docs/adr/).

## Parts

| Folder | What it is |
| --- | --- |
| `rules/` | Plain Rust library with every behaviour. Decides what each push says and when, but knows nothing about sending it, Cloudflare, HTTP or how a screen is drawn |
| `push/` | Plain Rust library that encrypts and signs pushes. Sending them is up to the backend |
| `backend/` | Rust Cloudflare Worker. Passes `/api/*` to one Durable Object, which asks the rules, stores the state and sets the alarm |
| `frontend/` | Leptos web app. Shows what the backend returns; Cloudflare serves its files next to the Worker |

## Setup

You need [rustup](https://rustup.rs) and Node.js 22.19 or newer. Then, once:

```sh
npm ci
npm run setup
```

`npm run setup` compiles the build tools into `.tools/`, which takes several minutes. The first build also downloads `wasm-bindgen`, `wasm-opt` and `esbuild`. No Cloudflare account is needed.

## Run locally

```sh
npm run dev
```

Open <http://localhost:8787>. Saving a file rebuilds; reload the page when the build is done, and it switches to the new version by itself a moment later. What you save stays in `.wrangler/state/`; delete that folder to start over.

You sign in there without Google: the button logs you in at once. That shortcut is compiled only by `wrangler dev`; `wrangler deploy` always makes a build without it. Use Chrome or Firefox, because Safari may not keep secure cookies from `http://localhost`.

To try the real Google login locally, put the last four settings below in a `.dev.vars` file (git ignores it) and add `http://localhost:8787/api/auth/callback` to the Google client's redirect URIs.

## Deploy

Every push to `main` deploys, once all checks pass. [`docs/setup.md`](docs/setup.md) sets up the accounts this needs, step by step. Until all the secrets exist, the deployment is skipped and the run's page names the missing ones.

To deploy again without a new commit, use **Run workflow** on the **CI** page of the Actions tab. **Re-run jobs** on an old run doesn't bring that version back: only the newest commit on `main` is deployed. Nothing needs to be deployed from your computer.

## Settings

The deployment needs these as GitHub repository secrets (Settings → Secrets and variables → Actions). The last four go to the Worker in the same upload as the code, and replace what is there. Without them, every `/api` request gets a 500 and the Worker's log names the ones missing.

| Name | Value |
| --- | --- |
| `CLOUDFLARE_ACCOUNT_ID` | The account that has the Worker |
| `CLOUDFLARE_API_TOKEN` | An account API token with the Editor role on the Worker `mavie` only. It can't create Workers, so `mavie` has to exist first |
| `GOOGLE_CLIENT_ID` | From the Google OAuth client, of type "Web application" |
| `GOOGLE_CLIENT_SECRET` | From the same client |
| `OWNER_EMAIL` | The one Google account that may sign in, written exactly as Google shows it |
| `SESSION_SECRET` | At least 32 random characters, such as the output of `openssl rand -base64 32` |

The Google client needs one authorized redirect URI: `https://<worker address>/api/auth/callback`, for example `https://mavie.<your subdomain>.workers.dev/api/auth/callback`.

A session lasts a year from the last use. To sign out every device, for example after losing the phone, change `SESSION_SECRET` and deploy again.

## Home Days and Office Days

Tuesday, Friday, Saturday and Sunday are Home Days, when the app asks for Movement. The others are Office Days. **Vou ao escritório** and **Hoje estou em casa** on the home flip today, and **Seus dias** under **Ajustes** flips today or one of the next six days. That never changes other weeks. A check-in is possible on any day.

On a Home Day the home asks when the owner will move: at 11:00, 13:00, 19:00, or **Hoje não**. **Mudar o horário** changes the slot while one is still ahead, so until 19:00. **Mudei de ideia** takes a **Hoje não** back until 20:00, when Mavie goes to sleep. No nudge follows yet.

The question also comes as a push at 10:30 on Home Days that have no answer or check-in yet, at most once a day. If the backend gets to it late, it still goes out until the slot that the day goes by without an answer. That is the Usual Slot: the one picked on most days, or 19:00 until there is one. If it was already past when the day became a Home Day, it is the next slot left. The question says which.

## Fuel notes

The left icon on the home opens **Suas notas**, which lists them all, and **Escrever uma nota** there opens an empty one. The home shows one of them each day; nothing sends them yet. **Forte** marks a note as one that hits hardest, or takes the mark off again.

A deleted note can be brought back from its place in the list until 04:00 two days after the day it was deleted, so for at least 24 hours. Only somebody who deletes a great many notes in that time loses the first ones earlier.

What is typed stays on the phone until it is saved or thrown away, also when the connection fails, the session expires or the note is deleted elsewhere. If the editor was still open when the app was closed or the login ran out, it opens again by itself the next time. After closing it with the **X** or a swipe back it doesn't: then the list says **Continuar editando** at that note, and **Escrever uma nota** goes on with an unfinished note that isn't in the list. **Cancelar** throws the text away, after asking.

If a note was changed or deleted elsewhere while it was being edited, saving changes nothing at first. The editor says so, and the owner can save theirs anyway.

## Pushes

Pushes use standard Web Push, with no account or setting to add: the backend makes its own signing key the first time a phone subscribes, and keeps it with the rest of its data. Deleting that data means a new key; the app then subscribes again the next time it is opened.

On a new phone, the home asks for them once the app is on the Home Screen, until the owner answers or taps **Agora não**. They can always be allowed under **Ajustes**, behind the right icon on the home. One device gets them: the one that last opened the app with notifications allowed.

iPhones offer pushes only to the app on the Home Screen, so a development server can't push to one. Locally, Chrome and Firefox use their own push services over the internet. A debug build also accepts a subscription whose endpoint is on `http://localhost`, for a fake push service. When a push can't be sent, the Worker's log says why.

When they stop working, the app says so on every page, with one button that repairs them, unless only the iPhone's own settings can. It notices when the push service reports the subscription as gone, which takes a push to find out, and when the permission was withdrawn, which it checks each time it is opened. The second is only noticed on a device that had notifications before.

The same page starts a week of test pushes, about 6 a day between 10:30 and midnight. They come while the app is closed, and the test can be stopped there at any time. A push is sent at most once: if the backend fails while sending one, or only gets to it more than 15 minutes late, that push is skipped. One sent late in the evening is no longer delivered once it is midnight.

Below that is the result: when each push was planned, sent and received, and the share that arrived within 2 minutes of the planned time. A push that was never sent counts against it. The service worker notes when a push reaches the device, without a tap, and keeps that until the backend has it. It reports how long ago the push arrived, not the time, so the device's clock may be wrong. Only setting that clock between the arrival and the report can falsify it, and a slow connection can make an arrival look a few seconds later than it was. [`docs/setup.md`](docs/setup.md#week-long-push-test) explains how to run the week.

### CPU time

The Worker can't measure its own CPU time, so Cloudflare does: `wrangler.toml` turns on its logs, where each alarm that sends a push has a `cpuTimeMs`. [`docs/setup.md`](docs/setup.md#check-the-cpu-time) says where to look, and what a run stopped by the limit looks like. What applies to alarms on the free plan is still to be observed there.

Measured only on a development computer (release build, local `workerd`, the whole process, so rather too high): about 2.3 ms for a request that sends a push, 1.5 ms for one that only loads the screen, and 5 ms for the first one after a start. Cloudflare's own computers may differ.

## Updates on the phone

An installed app updates itself: it looks for a new version each time it is opened or resumed, and reloads once it is downloaded, but not while the note editor is open. Only the name and icon stay as they were when it was added: an iPhone may keep the old icon until the app is removed and added again. That also loses the permission for notifications, so do it only after the test week.

The PNG icons in `frontend/icons/` are exported from `icon.svg` there.

## Check

```sh
npm run check
```

This is exactly what CI runs on every push: formatting, linting, tests, the WebAssembly builds and the compressed Worker size, which must stay below 3 MB. For quick feedback while working on the rules, run `cargo test -p mavie-rules`. `push/` has one test, the example published in RFC 8291.

`npm run build` runs only the builds and the size check.
