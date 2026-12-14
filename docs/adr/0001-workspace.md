# 0001. Choose Cargo workspace layout and crate boundaries

Status: Proposed
Date: 2026-12-14
Issue: [#88](https://github.com/CommandLineCoding/Apex/issues/88)

## Context

Decide how the code is split so every client depends only on the protocol.

## Proposal

```
crates/apex-proto   types, events, JSON Schema (no I/O)
crates/apex-core    engine (transport-agnostic)
crates/apex-daemon  apexd
crates/apex-client  Rust client library for the protocol
crates/apex-cli  apex-tui  apex-gui  apex-web
clients/vscode  clients/emacs  clients/web
```
Rule: `apex-core` never depends on a UI crate; clients reach the engine only through `apex-proto`.

## Done when

- [ ] Crate list and dependency rules agreed
- [ ] Decision section filled in

## Decision

Not decided yet. Fill this in when the decision is made, and change the status to Accepted or Rejected.
