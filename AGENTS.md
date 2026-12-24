## Agent skills

### Issue tracker

Issues and specs live in GitHub Issues. See `docs/agents/issue-tracker.md`.

### Triage labels

The five default triage labels, unchanged. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: `GLOSSARY.md` and `docs/adr/` at the root. See `docs/agents/domain.md`.

## Commands

- Setup, once per checkout or worktree: `npm ci && npm run setup`. The second part takes several minutes; copying `.tools/` from another checkout replaces it.
- Run: `npm run dev`, then http://localhost:8787
- Fast tests: `cargo test -p mavie-rules`
- Before finishing: `npm run check` (all of CI)

## Conventions

- Test only through the public functions of `rules/`, in `rules/tests/`. `backend/` and `frontend/` have no tests, so keep product decisions out of them.
- Types shared by backend and frontend live in `rules/`. `npm run check` fails if `rules/` depends on platform crates.
- Visible text goes in `frontend/locales/pt-BR.json` under English keys and is read with `t!` or `t_string!`. The backend sends data, never text to display.
- The Worker only receives `/api/*` (`run_worker_first` in `wrangler.toml`). Any other path gets a frontend file, or `index.html`.
- `wrangler.toml` is at the root because its build command and watch paths resolve from where Wrangler starts.
- A new tool version goes in `package.json` (`setup`); `frontend/Trunk.toml` must name the same Trunk version.
