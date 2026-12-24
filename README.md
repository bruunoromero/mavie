# mavie

A single-person app that helps its owner start, and keep returning to, healthy habits. Terms are in [`GLOSSARY.md`](GLOSSARY.md) and decisions in [`docs/adr/`](docs/adr/).

## Parts

| Folder | What it is |
| --- | --- |
| `rules/` | Plain Rust library with every behaviour. Knows nothing about Cloudflare, HTTP, push or screens |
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

## Add to the Home Screen

On the iPhone, open the deployed address in Safari, then Share, then Add to Home Screen. New versions arrive by themselves: the app looks for one each time it is opened or resumed, and reloads once it is downloaded. Only the name and icon are fixed when it is added.

The PNG icons in `frontend/icons/` are exported from `icon.svg` there.

## Check

```sh
npm run check
```

This is exactly what CI runs on every push: formatting, linting, tests, the WebAssembly builds and the compressed Worker size, which must stay below 3 MB. For quick feedback while working on the rules, run `cargo test -p mavie-rules`.

`npm run build` runs only the builds and the size check.
