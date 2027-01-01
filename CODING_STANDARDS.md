# Coding standards

For whoever reviews a change. `AGENTS.md` and the documents it names hold the conventions; report what breaks them. The points below are what reviews of this repository kept finding, so look for each one on purpose.

## Is every sentence still true?

Every review so far found documents that the change had made untrue.

- For each behaviour the diff changes, search all Markdown files, code comments and `docs/setup.md` for its words, old names and button labels, not only the files in the diff.
- `docs/setup.md` is followed step by step by the Host, on any day and at any hour. What it promises to show must hold on all of them.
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

## Does it suit somebody who has never seen Mavie?

- Would each default and example suit a stranger, or is it the life of the first owner?
- Does a first screen say what it is for in a sentence or two? Each thing it explains beyond that needs a reason to be there and not in the settings.
- If you doubt what the owner decided, report it as a question for them. Whoever fixes the findings passes it on, and doesn't drop it because it was decided.

## Does it look and behave like an iPhone?

For any change to what the owner sees, check the Controls section of `DESIGN.md` on purpose:

- Is the control the one `DESIGN.md` names for its kind of value? Is a field that depends on a switch gone while the switch is off? Are group explanations in a `SettingsFooter` below the card, not inside `SettingsGroup`?
- Does a label repeat across its section (heading and rows), or does VoiceOver read it twice?
- Do a control's track, thumb, chevron, focus outline/border, or icon/text on translucent surfaces (`glass`, `sky-note`) reach 3 to 1 (controls) and 4.5 to 1 (text) in all four skies — including over the sun, clouds, and night moon? Never nest `opacity-*` on a parent and child icon, or their product can drop below 60%.
- Does `tint` stay in warm true orange (hue 25°–32°, never darkened coral/brick-red around hue 14°) and `destructive` in cool crimson red (hue 345°–355°), with at least 35° of hue separation across all four skies so saving, undoing, restoring and enabling match Mavie's orange theme without ever looking destructive?
- Are CSS focus rings gated on `html[data-keyboard]` (never bare `focus-visible:outline-*` utilities that flash on iOS touch programmatic focus), seen whole with matching rounded corners on first/last rows of a `SettingsGroup`, and does focusing a keyboard-only header button leave neighbours unoverlapped and the header's height unchanged?
- Are double-tap zoom and pinch zoom kept disabled like a native iOS app (viewport `maximum-scale=1, user-scalable=no`, `touch-action: pan-x pan-y` on `html`/`body`, and `frontend/src/input.rs` gesture/multi-touch guards without preventing `touchend` on buttons, links or inputs)?
- Does every half sheet and confirmation go through `Sheet` or `Confirmation`, and still use `<div role="dialog" aria-modal="true">`, put `touch-none` on its overlay so iOS backdrop drags don't scroll the page behind it, have no grabber pill, say `asks_first` if its X may ask (or a pull would lose what is in it), trap Tab only across fields and `button:not([disabled])`, close on Escape and return focus once `inert` clears, guard closing while a save is in flight, hide its backdrop from VoiceOver, unmount its `backdrop-filter` layer while closed, and close (removing `inert`) when a tapped push replaces the page?
- Are `role="alert"` and `role="status"` placed only on text containers (never wrapping interactive buttons like close or undo), and kept out of `visibility: hidden` (`invisible`) so VoiceOver can announce updates when text appears?
- Are reactive `<Portal>` modals gated on a `Memo<bool>` (`is_open`) rather than the inner view enum, so state transitions inside the sheet don't remount the dialog and drop animations or live announcements?
- Do ephemeral toasts wrap cleanly (`flex-wrap`) at large text sizes and clear pending async triggers when a menu opens or the page changes?
- Are the words in a navigation bar short, and do Mavie's imperatives stay informal Brazilian Portuguese ("Toca", "Levanta", "Aproveita")?
- Does a control dim at once when the text rules it out, only after a delay while it waits, and does its transition include `opacity`?
- In settings, do quick taps queue through `Changes` instead of being dropped while the backend is busy? Does a tap that would repeat an external side effect meet a real `disabled`?
- Are any new facts about WebKit in `docs/iphone.md`, with how sure each is?

## Does it keep checks fast?

- A new check in `e2e/` guards something only a browser can break, not a rule permutation already covered by `rules/tests/`.
- Variants such as `TEXT_SIZES`, phone widths or skies loop inside one `test(...)` rather than launching a fresh browser per variant (`docs/agents/browser-checks.md`).
- No real-time polling where `page.clock` works, and no per-element IPC loops where one `evaluate()` can measure everything at once.
- Multi-day loops in `rules/tests/` use `event_at` / `screen_at` instead of repeatedly formatting and parsing timestamp strings, and any new file in `rules/tests/` is registered in `rules/tests/main.rs`.
- CI changes build WebAssembly once in `build`, keep `webkit` Rust-free and unsharded (to save Actions minutes), and keep `.github/workflows/ci.yml` and `scripts/earlier-run.sh` in sync (`docs/building.md`).
