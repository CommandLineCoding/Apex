# Project standards

How issues, pull requests and commits are named and organized. GitHub is the source of truth for the current state. This page describes the rules.

## Titles

Issues, pull requests and commits share one format:

```
type(scope): imperative summary
```

Write the summary as a command: `add retry layer`, not `retry layer` or `added a retry layer`.

| Type | Use for |
|---|---|
| `feat` | New behaviour |
| `fix` | A bug fix |
| `docs` | Documentation only |
| `chore` | Build, CI, tooling, packaging |
| `test` | Tests and benchmarks only |
| `adr` | An architecture decision |
| `epic` | An umbrella issue that groups sub-issues |

The scope is the crate or area the work touches:

`core`, `proto`, `daemon`, `client`, `cli`, `tui`, `gui`, `web`, `vscode`, `emacs`, `vim`, `lsp`, `mcp`, `plugins`, `scripting`, `collections`, `config`, `network`, `inspect`, `security`, `interop`, `bindings`, `editors`, `docs`, `infra`, `test`, `project`.

## Labels

Every issue has a type label, an area label and a priority label.

| Label | Meaning |
|---|---|
| `type:feature`, `type:bug`, `type:docs`, `type:chore`, `type:test`, `type:adr`, `type:epic`, `type:question` | What kind of issue it is |
| `area:<scope>` | Matches the scope in the title |
| `priority:P0` | Blocks the next release |
| `priority:P1` | Important |
| `priority:P2` | Normal |
| `priority:P3` | Nice to have, or later |
| `status:needs-decision` | Waiting on a decision |
| `status:blocked` | Blocked by another issue |
| `slice:tracer` | Part of the end-to-end tracer bullet |
| `good first issue`, `help wanted` | Standard GitHub labels |

## Epics and sub-issues

Large work is an epic with sub-issues, using GitHub's native sub-issue feature. An epic has a goal and exit criteria. Its sub-issues are the work. Each issue has one parent at most.

## Milestones

Milestones are release targets named with a version: `v0.1 Tracer bullet`, `v0.2 Core engine`, and so on up to `v1.0 Stable release`. A `Future` milestone holds ideas that are parked on purpose. An idea moves out of it only when it earns a milestone.

## Issue bodies

A feature issue has a summary and acceptance criteria as a checklist, then optional notes. The last line records the parent, milestone and priority.

An ADR issue has context, a proposal, a done-when checklist, and a decision section that stays empty until the decision is made.

An epic has a goal, exit criteria and its list of sub-issues.

Issue forms in `.github/ISSUE_TEMPLATE` set these up.

## Architecture decisions

Decisions that change the design are recorded in `docs/adr`. See the [ADR index](adr/README.md) for the process.

## Commits

Commits use the same `type(scope): summary` format. The body says why, when the reason is not obvious from the change.
