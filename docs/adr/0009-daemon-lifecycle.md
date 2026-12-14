# 0009. Define daemon lifecycle, discovery and version-skew policy

Status: Proposed
Date: 2026-12-14
Issue: [#265](https://github.com/CommandLineCoding/Apex/issues/265)

## Context

Every editor will start apexd, so lifecycle bugs show up everywhere.

## Proposal

Unix sockets do not exist on Windows: use named pipes there and loopback TCP as a last resort. Use `XDG_RUNTIME_DIR` / macOS equivalent. Define behaviour when an editor extension is newer or older than the running daemon.

## Additional requirements

Users choose the runtime mode: embedded (no daemon), per-user daemon, or ephemeral (no persisted state). The mode and its storage locations must be configurable and visible.

## Done when

- [ ] One-per-user vs per-workspace decided
- [ ] Discovery via runtime dir / named pipe, lockfile, idle shutdown
- [ ] Client/daemon version handshake and upgrade story
- [ ] Decision section filled in

## Decision

Not decided yet. Fill this in when the decision is made, and change the status to Accepted or Rejected.
