# Issue tracker: GitHub

Issues and specs for this repo live as GitHub issues. Use `gh api` (REST) for everything: it works on any computer, while `gh issue`, `gh pr`, `gh label` and `gh repo view` are refused in Claude Code cloud sessions. Where a skill names one of those, use the form below.

`R=repos/bruunoromero/mavie`. An issue's **database id**, which sub-issues and blocking need, is not its number: `gh api $R/issues/<n> --jq .id`.

## Operations

- **Create**: `gh api $R/issues -f title="..." -F body=@body.md -f 'labels[]=ready-for-agent'`
- **Read**: `gh api $R/issues/<n> --jq '.title, .body'` and `gh api $R/issues/<n>/comments --jq '.[].body'`
- **List**: `gh api -X GET $R/issues -f state=open -f labels=<label> -F per_page=100 --jq '.[] | select(.pull_request | not) | {number, title}'`, adding `-F page=N` for more (`--paginate` can stop early)
- **Edit**: `gh api -X PATCH $R/issues/<n> -F body=@body.md`
- **Comment**: `gh api $R/issues/<n>/comments -F body=@comment.md`
- **Add a label**: `gh api $R/issues/<n>/labels -f 'labels[]=<label>'`
- **Remove a label**: `gh api -X DELETE $R/issues/<n>/labels/<label>`
- **Assign**: `gh api $R/issues/<n>/assignees -f 'assignees[]=bruunoromero'`
- **Close**: comment with the explanation, then `gh api -X PATCH $R/issues/<n> -f state=closed`
- **List sub-issues**: `gh api $R/issues/<parent>/sub_issues --jq '.[] | {number, title, state}'`
- **Add a sub-issue**: `gh api $R/issues/<parent>/sub_issues -F sub_issue_id=<child's database id>`
- **Block an issue**: `gh api $R/issues/<blocked>/dependencies/blocked_by -F issue_id=<blocker's database id>`
- **What blocks it**: `gh api $R/issues/<n>/dependencies/blocked_by --jq '.[] | {number, state}'`. It can start once all of them are closed.

GitHub shares one number space across issues and pull requests: an answer with a `pull_request` field is a pull request.

## Pull requests as a triage surface

**PRs as a request surface: no.** _(`/triage` reads this flag.)_

## When a skill says…

- **"publish to the issue tracker"**: create an issue.
- **"fetch the relevant ticket"**: read the issue and its comments.

## Wayfinding

Used by `/wayfinder`. The **map** is one issue labelled `wayfinder:map`, with a Notes / Decisions-so-far / Fog body. Its tickets are sub-issues labelled `wayfinder:<type>` (`research`, `prototype`, `grilling` or `task`).

- **Frontier**: the map's open sub-issues without an assignee and without an open blocker, in map order: `gh api $R/issues/<map>/sub_issues --jq '.[] | select(.state == "open" and (.assignees | length) == 0 and .issue_dependencies_summary.blocked_by == 0) | {number, title}'`. The first wins.
- **Claim**: assign it, as the session's first write.
- **Resolve**: comment with the answer, close it, then add a line and a link under the map's `## Decisions so far`.
