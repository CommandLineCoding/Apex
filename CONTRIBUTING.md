# Contributing

Apex has no code yet. Right now the most useful work is reading the plan, answering the open decisions, and helping set up the project. When code lands, this file will get the build and test commands.

## Where to start

1. Read the [README](README.md) and [docs/architecture.md](docs/architecture.md).
2. Look at the [roadmap](https://github.com/CommandLineCoding/Apex/issues/59). Work is grouped into epics, and each epic lists its sub-issues.
3. Pick an issue labeled `good first issue`, or comment on an architecture decision (`type:adr`) with your view. Decisions are proposals until they are accepted, so disagreement is welcome.
4. Say in the issue that you are working on it, so two people do not do the same thing.

## Naming

Issues, pull requests and commits all use the same format:

```
type(scope): imperative summary
```

For example `feat(core): add Request type and builder` or `fix(cli): exit non-zero when the request fails`.

The types are `feat`, `fix`, `docs`, `chore`, `test`, `adr` and `epic`. The scope is the crate or area, such as `core`, `proto`, `daemon`, `cli`, `lsp`, `vscode`, `emacs`, `vim`, `mcp`. The full list, the labels and the priorities are in [docs/standards.md](docs/standards.md).

## Pull requests

- Link the issue it closes.
- Keep a pull request to one change. A refactor and a feature go in separate ones.
- Update the docs when behaviour changes.
- Once the Rust workspace exists, CI runs formatting, clippy and tests on Linux, macOS and Windows. A pull request needs those green.

## Architecture decisions

A change that affects the design (a new crate, a protocol change, a default that users will notice) starts as an ADR in [docs/adr](docs/adr). Copy [docs/adr/0000-template.md](docs/adr/0000-template.md), write the context and a proposal, and open an issue of type `adr`. The decision is recorded in the file when it is made, and the issue is closed.

## Reporting a security problem

Do not open a public issue. See [SECURITY.md](SECURITY.md).
