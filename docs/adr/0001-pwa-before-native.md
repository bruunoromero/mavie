# PWA before native iOS

Mavie ships as an iPhone Home Screen web app rather than a native app, because it keeps the whole product in Rust and avoids App Store tooling for a single user. We accept that nudges are expected to have no action buttons (every check-in means opening the app) and that Apple Health is out of reach without a bridge.

## Consequences

- Once the smallest installable app works, and before any other feature, comes a push test on the real iPhone. If, after a week, pushes regularly arrive late or not at all, or opening the app from one feels bad, we go native and keep the backend and rules.
- Whether notification buttons work on the iPhone remains untested. The first push test leaves them out, and no milestone relies on them: every nudge must work with only a tap.

## Outcome

On 2026-12-27 the owner ended the push test and decided that Mavie stays a PWA, with declarative pushes: the iPhone shows them by itself, without waking the app (`docs/pushes.md`). The test week, its log and the test push are gone.
