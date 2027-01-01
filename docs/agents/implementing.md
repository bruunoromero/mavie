# Building a ticket

The parts of a brief that hold for every ticket. A milestone's own decisions come with its brief, and win over this file.

A brief has only what this file can't know: the ticket, the integration branch, your worktree, a port, a folder for your scripts and screenshots, the lines that end a commit message, and the milestone's decisions. If one is missing, ask for it. Whoever writes a brief puts what holds for every ticket here instead.

## What always holds

- Mavie has no scores, streaks or history. They never show or hint at missed water or meals, and give no diet or medical advice.
- When pushes come, and which note they carry, changes only if the ticket says so.
- What the owner typed is never lost, whichever way they leave.
- What the owner taps counts, also on a screen that is out of date because something changed on another device or while Mavie was open. Where it can't count, Mavie says so, and never the opposite.
- New visible text is in Mavie's voice (`DESIGN.md`), and listed in your report.
- Nothing that is committed names an AI model, except the lines that end a commit message, or has a real email address or a secret.

## Spend few tokens

The owner pays for them, and a milestone once used up their limit twice. Every step sends all that you have read so far again, which is cheap only while it is cached, and an agent's cache lasts five minutes.

- **No command keeps you waiting for over four minutes.** Start it in the background, then repeat `timeout 240 tail --pid=<pid> -f /dev/null` until it is over. Waits of ten minutes in one command cost a third of all tokens of Milestone 13, because after each everything was stored anew at the full price.
- Read the part that you need (`grep -n`, then `sed -n`), not whole files, and never one again that you still have. Send long output to a file and look at its end.
- Do what belongs together in one call: several edits, or an edit and its test.

For whoever hands out the tickets:

- An agent starts at about 65,000 tokens before it has read a line of this repository. So give small tickets of one area to one agent together.
- A fix that comes long after an agent's last step goes to a new one with a short brief: waking the old one stores all it knew anew.
- Before you remove a worktree, stop the server that still runs in it, or it keeps its port: `pgrep -af "wrangler dev"` names them.
- With several at once on 4 cores, at most three, each with its own port and `CARGO_BUILD_JOBS=2`.

## Start

In a worktree of your own:

1. Check that it is based on the tip of the integration branch you were given. If not, reset your own branch onto it. Never edit files in the main checkout.
2. Copy `.tools/`, and `target/` if there is one, from the checkout you were pointed to. That saves about ten minutes. Then run `npm ci`, which also makes git check the form of every commit.
3. Read your ticket and its parent (`docs/agents/issue-tracker.md`), then what `AGENTS.md` names for your area. Skim the sibling tickets, so that you leave their part to them.

## Build

- Test first, through the public functions of `rules/`. That is the seam the owner agreed to; everything else is checked in the browser.
- Where the ticket is silent, choose what fits `DESIGN.md` and the glossary, and say so in your report. If a decision you were given turns out wrong or impossible, report that instead of working around it.
- A control is chosen and behaves as the Controls section of `DESIGN.md` says, the way the iPhone's own Settings do. When a change touches what the owner sees, answer the questions of "Does it look and behave like an iPhone?" in `CODING_STANDARDS.md` yourself before your report.

## Check

- Run the app as `docs/agents/browser-checks.md` says, on your own port. `npm run built -- <port>` waits until it has what you saved.
- Whatever depends on fingers, focus, fields, history or loading is checked in WebKit too: `npm run e2e:webkit -- <file>`. Chromium has let real faults of iPhones pass.
- Checks took nine tenths of the time of past tickets. While you build, run only the files and checks your change can touch. The full suites run once, in `npm run finish`.
- Start what takes over a minute in the background and go on with something else. With nothing else to do, wait as "Spend few tokens" says.
- Never run two browser suites at once: a busy computer makes them fail. `npm run finish` waits for its turn by itself.
- A screen that is new or changed is looked at, not only asserted: with `npm run shots`, and by hand with reduced motion, and offline where that matters.
- Add a check to `e2e/` only for what a browser mistake would make the owner lose; put rule permutations in `rules/tests/` (using `event_at`/`screen_at` in multi-day loops, and registering new test files in `rules/tests/main.rs`), and sweep browser layout variants in one test (`docs/agents/browser-checks.md`). Leave exploratory checks outside the repository.
- To see whether a check is reliable, repeat only the new or changed ones: `npm run e2e -- meals.spec -g "is offered" --repeat-each 10`. One that watches a movement, or taps during one, also runs with `E2E_SLOWER=4` before it: it makes everything move slower, which shows checks that act too early. Such ones have failed only in CI.
- If the change is about when a push comes, compare with `npm run simulate` (`AGENTS.md`) and explain each difference in your report. A new kind of push, or a new rule for all of them, gets its check in `rules/examples/simulate.rs`.
- Real iPhones, their gestures and keyboard, VoiceOver and Apple's push service can't be checked here. Name what stays unverified.

## Finish

1. Merge the integration branch into yours.
2. Run `npm run finish -- <port>` on the merged code. If something fails, fix it and run that part alone again; everything once more only if the fix reaches further. CI repeats it on the integration branch, apart from most of Chromium.
3. Stop the servers you started, by their process id: others may be running theirs.
4. Commit on your branch. Start no agents of your own. Pushing, issues and pull requests are left to whoever gave you the ticket.
5. Report in under 40 lines: each acceptance criterion with how it was verified, what is unverified, and where your screenshots are. What the next developer must know goes into the document of its area, not only into the report.
