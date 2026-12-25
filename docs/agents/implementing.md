# Building a ticket

The parts of a brief that hold for every ticket. A milestone's own decisions come with its brief, and win over this file.

## Start

In a worktree of your own:

1. Check that it is based on the tip of the integration branch you were given. If not, reset your own branch onto it. Never edit files in the main checkout.
2. Copy `.tools/`, and `target/` if there is one, from the checkout you were pointed to. That saves about ten minutes. Then run `npm ci`.
3. Read your ticket and its parent (`docs/agents/issue-tracker.md`), then what `AGENTS.md` names for your area. Skim the sibling tickets, so that you leave their part to them.

## Build

- Test first, through the public functions of `rules/`. That is the seam the owner agreed to; everything else is checked in the browser.
- Where the ticket is silent, choose what fits `DESIGN.md` and the glossary, and say so in your report. If a decision you were given turns out wrong or impossible, report that instead of working around it.
- The look to match is the prototype on the branch `prototype/companion`, which is never merged. Take values, shapes, motion and tone from it, not code. `DESIGN.md` and the ticket win where they differ.

## Check

- Run the app as `docs/agents/browser-checks.md` says. A screen that is new or changed is looked at, not only asserted: in all four skies, at 375px, with text at 150%, with reduced motion, and offline where that matters.
- Add a check to `e2e/` for what a mistake would make the owner lose. Leave the rest as scripts of your own, outside the repository.
- To see whether a check is reliable, repeat only the new or changed ones: `npm run e2e -- meals --repeat-each 10`. All of them ten times take ten minutes.
- If the change is about when a push comes, compare with `npm run simulate` (`AGENTS.md`) and explain each difference in your report. A new kind of push, or a new rule for all of them, gets its check in `rules/examples/simulate.rs`.
- Real iPhones, VoiceOver and Apple's push service can't be checked here. Name what stays unverified.

## Finish

1. Merge the integration branch into yours.
2. Run what `AGENTS.md` lists under "Before finishing", on the merged code.
3. Stop the servers you started, by their process id: others may be running theirs.
4. Commit on your branch. Pushing, issues and pull requests are left to whoever gave you the ticket.
5. Report each acceptance criterion with how it was verified, what is unverified, and where your screenshots are. What the next developer must know goes into the document of its area, not only into the report.
