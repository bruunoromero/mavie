# mavie

Helps its owners start, and keep returning to, healthy habits. Each has a Mavie of their own, and only those whom the Host invites can sign in. How it behaves is in `rules/`, whose tests read as a description of it. Terms are in [`GLOSSARY.md`](GLOSSARY.md) and decisions in [`docs/adr/`](docs/adr/).

## Parts

| Folder | What it is |
| --- | --- |
| `rules/` | Plain Rust library with every behaviour. Decides what each push says and when, but knows nothing about sending it, Cloudflare, HTTP or how a screen is drawn |
| `push/` | Plain Rust library that encrypts and signs pushes. Sending them is up to the backend |
| `backend/` | Rust Cloudflare Worker. Signs owners in, and passes `/api/*` to the Durable Object of each, which asks the rules, stores the state and sets the alarm. One more object holds the Invitations |
| `frontend/` | Leptos web app. Shows what the backend returns; Cloudflare serves its files next to the Worker |
| `e2e/` | Checks of the whole app in a browser |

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

You sign in there without Google: the button logs you in at once, as the Host. To be somebody else, open `/api/auth/login?as=ana@example.com&invited`. That shortcut is compiled only by `wrangler dev`; `wrangler deploy` always makes a build without it. Use Chrome or Firefox, because Safari may not keep secure cookies from `http://localhost`.

To try the real Google login locally, put the last four settings below in a `.dev.vars` file (git ignores it) and add `http://localhost:8787/api/auth/callback` to the Google client's redirect URIs.

## Deploy

Every push to `main` deploys, once all checks pass. A commit that passed them on another branch within the last week isn't checked again. [`docs/setup.md`](docs/setup.md) sets up the accounts this needs, step by step. Until all the secrets exist, the deployment is skipped and the run's page names the missing ones.

To deploy again without a new commit, use **Run workflow** on the **CI** page of the Actions tab. **Re-run jobs** on an old run doesn't bring that version back: only the newest commit on `main` is deployed. Nothing needs to be deployed from your computer.

## Settings

The deployment needs these as GitHub repository secrets (Settings → Secrets and variables → Actions). The last four go to the Worker in the same upload as the code, and replace what is there. Without them, every `/api` request gets a 500 and the Worker's log names the ones missing.

| Name | Value |
| --- | --- |
| `CLOUDFLARE_ACCOUNT_ID` | The account that has the Worker |
| `CLOUDFLARE_API_TOKEN` | An account API token with the Editor role on the Worker `mavie` only. It can't create Workers, so `mavie` has to exist first |
| `GOOGLE_CLIENT_ID` | From the Google OAuth client, of type "Web application" |
| `GOOGLE_CLIENT_SECRET` | From the same client |
| `HOST_EMAIL` | The Google address of the Host, who may sign in without an Invitation |
| `SESSION_SECRET` | At least 32 random characters, such as the output of `openssl rand -base64 32` |

The Google client needs one authorized redirect URI: `https://<worker address>/api/auth/callback`, for example `https://mavie.<your subdomain>.workers.dev/api/auth/callback`.

A session lasts a year from the last use. To sign out every device, for example after losing the phone, change `SESSION_SECRET` and deploy again.

## Pushes

Pushes use standard Web Push, with no account or setting to add: the backend makes its own signing key the first time a phone subscribes, and keeps it with the rest of its data. Deleting that data means a new key; the app then subscribes again the next time it is opened.

iPhones offer pushes only to the app on the Home Screen, so a development server can't push to one. Locally, Chrome and Firefox use their own push services over the internet. A debug build also accepts a subscription whose endpoint is on `http://localhost`, for a fake push service. When a push can't be sent, the Worker's log says why.

[`docs/setup.md`](docs/setup.md#see-that-pushes-arrive) says how to know that they arrive.

### CPU time

The Worker can't measure its own CPU time, so Cloudflare does: `wrangler.toml` turns on its logs, where each alarm that sends a push has a `cpuTimeMs`. [`docs/setup.md`](docs/setup.md#check-the-cpu-time) says where to look, and what a run stopped by the limit looks like. What applies to alarms on the free plan is still to be observed there.

Measured only on a development computer (release build, local `workerd`, the whole process, so rather too high): about 2.3 ms for a run that sends a push, 1.5 ms for one that only loads the screen, and 5 ms for the first one after a start. Cloudflare's own computers may differ.

## Updates on the phone

An installed app updates itself: it looks for a new version each time it is opened or resumed, and reloads once it is downloaded, but not while that would interrupt or lose something, such as a note that is being written or a set that isn't saved. What an iPhone reads only when the app is added stays as it was then: the name, the icon, and how the top of the screen looks behind the clock. For those, remove the app and add it again: [`docs/setup.md`](docs/setup.md#add-mavie-again) has the steps. It also loses the permission for notifications until they are allowed again.

The PNG icons in `frontend/icons/` are exported from `icon.svg` there.

## Check

```sh
npm run check
```

CI runs this on every push, and deploys nothing that fails it: formatting, linting, tests, a few hundred made-up owners living with the rules for weeks, the WebAssembly builds and the compressed Worker size, which must stay below 3 MB. For quick feedback while working on the rules, run `cargo test -p mavie-rules`. `push/` has one test, the example published in RFC 8291.

```sh
npm run e2e
```

This opens the app in Chromium and goes through what matters most, with a time and data of its own for each check. The first time, it needs `npx playwright install chromium`. CI runs the browser checks in WebKit, the engine of iPhones. To run them locally, use `npm run e2e:webkit` after `npm run setup:webkit`. [`docs/agents/browser-checks.md`](docs/agents/browser-checks.md) has setup and test-writing details.

`npm run finish` runs all of the above, for a change that is done.

`npm run simulate` lets more of those owners live with Mavie, and `npm run simulate -- 2000 origin/main` also shows which pushes a change moved ([`scripts/simulate.sh`](scripts/simulate.sh)).

`npm run build` runs only the builds and the size check.
