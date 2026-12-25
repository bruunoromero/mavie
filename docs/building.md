# Building, updating and deploying

What binds changes to the build, the service worker's files, the login, settings, secrets and CI.

- Everything loads from our own address, also fonts, and works offline because `scripts/service-worker.mjs` lists every file of the build.
- The Worker only receives `/api/*` (`run_worker_first` in `wrangler.toml`). Any other path gets a frontend file, or `index.html`.
- `auth::protect` in `backend/src/auth/` refuses every `/api` request without the owner's session, so a new endpoint needs nothing extra. It also refuses any method but `GET` and `HEAD` from another origin, so a `GET` must never change anything. That is why opening the app loads its screen with a `POST`, which writes only if something changed.
- The local login and the setup of the browser checks (`backend/src/debug.rs`) exist only in debug builds of the backend (`#[cfg(debug_assertions)]`), and only `wrangler dev` makes those. `scripts/build.sh` checks both kinds of build for them. Never enable debug assertions for a release.
- Only the last step of the `deploy` job in `.github/workflows/ci.yml` gets secrets, and it runs only for the newest commit on the default branch, after both other jobs passed. It uploads the files the `check` job built and checked, through `scripts/deploy.sh`. Never give a secret to another step, print one or put one on a command line.
- A new setting of the build, which is none of the owner's (`docs/home.md`), goes in `scripts/deploy.sh`, that step's `env`, `backend/src/auth/settings.rs` (or where it is read), README.md and `docs/setup.md`. Until the owner adds it, deployments are skipped.
- The app adds nothing to the browser's history, because an iPhone's swipe from the edge goes back through it. So pages open only through `Pages` (`frontend/src/pages.rs`), never by `pushState` or a link. An empty history is also what keeps the swipe itself from starting; calling `preventDefault` at the edge would only break taps and scrolling there.
- Each of Google's pages adds a step, so after a login the app goes back to the step the owner left (`frontend/src/sign_in.rs`). Browsers tell how many steps there are, never which one is current: going back by a count that isn't exact would leave Mavie. The pages stay ahead until the app is closed, where only a swipe from the right edge leads to them.
- `wrangler.toml` is at the root because its build command and watch paths resolve from where Wrangler starts.
- A new tool version goes in `package.json` (`setup`); `frontend/Trunk.toml` must name the same Trunk version.
- `frontend/service-worker.js` serves every page and file from one saved build and must leave `/api/*` alone: the login is a page navigation there, with redirects and cookies. The one load that it may end without a page is that of a tapped push (`docs/pushes.md`). The build adds the file list (`scripts/service-worker.mjs`).
- The app reloads itself when a new build arrives, unless a request is running (`outdated` in `app.rs`). An open note editor, what is typed about the anime, and a setting that is typed, not saved yet or in conflict hold it off too, and so must anything else a reload would lose.
- A new file that the build reads, outside the folders already in `watch_dir` (`wrangler.toml`), must be added there, or `npm run dev` won't rebuild. What comes from `node_modules/`, such as the font, isn't there: it changes only with `npm ci`, so start `npm run dev` again after that.
- Messages between the app and the service worker go through `frontend/src/service_worker.rs`.
- `@playwright/test` is pinned to the version whose Chromium is already in Claude's cloud sessions (`playwright --version` there). Another one finds no browser.
