# Coding standards

For whoever reviews a change. `AGENTS.md` and the documents it names hold the conventions; report what breaks them. The points below are what reviews of this repository kept finding, so look for each one on purpose.

## Is every sentence still true?

Every review so far found documents that the change had made untrue.

- For each behaviour the diff changes, search all Markdown files, code comments and `docs/setup.md` for its words, old names and button labels, not only the files in the diff.
- `docs/setup.md` is followed step by step by the owner, on any day and at any hour. What it promises to show must hold on all of them.
- Behaviour is described once, by the tests in `rules/`. A document that retells it is a finding: keep only what the code can't say, such as a reason or a limit.
- `AGENTS.md` grows only by what every task needs. The rest belongs to the document of its area.

## Does `frontend/` or `backend/` decide something?

A condition there that chooses what the owner is told, what is kept or dropped, or when something happens is a product decision. It belongs in `rules/`, with a test, as a field or method of `Screen`. Typical signs: a raw flag of the `Screen` combined with something else, a comparison of times, a trimming or matching rule that `rules/` has too.

## Does each word mean one thing?

- One name for one concept, in code, documents and glossary. "Silent" once meant both the quiet hours and a day without an answer.
- A term of `GLOSSARY.md` means only what it says there. The Meal Question's push is not a Nudge.
- A new concept of the domain without an entry there is a finding.

## Is it checked where it can break?

- A rule has a test in `rules/tests/` that would fail without it.
- What only shows in a browser, such as focus, movement around an open editor, a lost answer or being offline, has a check in `e2e/`, not skipped in WebKit without need, if a mistake there would cost the owner words, a check-in or a push.
- For each new condition in `handle` that ignores an action, ask which screen could still offer it, and what the app says after that tap. "Combinado!" once followed an offer that had just been dropped.
- Helpers that tests repeat go to `rules/tests/common/` or `e2e/mavie.mjs`.

## Does it look and behave like an iPhone?

The audit in #85 found the settings far from the iPhone's own, and the reviews of #86 found more after it. For any change to what the owner sees, check the Controls section of `DESIGN.md` on purpose:

- Is the control the one `DESIGN.md` names for its kind of value? Is a field that depends on a switch gone while the switch is off?
- Does a label repeat in its card, or does VoiceOver read it twice?
- Do a control's track, thumb, chevron or outline reach 3 to 1 in all four skies, sunset included?
- Is every focus ring seen whole, and does nothing move when focus lands?
- Does a sheet start on its safe choice, keep Tab inside, close on Escape and give the focus back?
- Are the words in a navigation bar short?
- Does a control dim at once when the text rules it out, and only after a delay while it waits?
- Do quick taps queue through `Changes`, or are they dropped while the backend is busy? Does a tap that would repeat a side effect meet a real `disabled`?
- Are the new facts about WebKit in `docs/iphone.md`, with how sure each is?

## Does it keep checks fast?

- A new check in `e2e/` guards something only a browser can break, not a rule permutation already covered by `rules/tests/`.
- Variants such as `TEXT_SIZES`, phone widths or skies loop inside one `test(...)` rather than launching a fresh browser per variant (`docs/agents/browser-checks.md`).
- No `waitForTimeout` or real-time polling where `page.clock` works, and no per-element IPC loops where one `evaluate()` can measure everything at once.
- Multi-day loops in `rules/tests/` use `event_at` / `screen_at` instead of repeatedly formatting and parsing timestamp strings, and any new file in `rules/tests/` is registered in `rules/tests/main.rs`.
- CI changes build WebAssembly once in `build-frontend` / `build-backend`, keep browser shards Rust-free, and keep `.github/workflows/ci.yml` and `scripts/earlier-run.sh` in sync (`docs/building.md`).
