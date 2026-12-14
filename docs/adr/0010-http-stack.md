# 0010. Define wire-fidelity requirements and HTTP stack

Status: Proposed
Date: 2026-12-14
Issue: [#266](https://github.com/CommandLineCoding/Apex/issues/266)

## Context

An API client needs more control than an app HTTP client: header order and case, raw capture, per-phase timing, redirect control.

## Proposal

Proposal: build directly on `hyper` and `rustls`. `reqwest` normalises headers and hides connect/TLS timing, which are the details this tool must show.

## Done when

- [ ] Requirements list (header order/case, raw capture, timings, TLS details, lenient parsing)
- [ ] `hyper` + `rustls` directly vs `reqwest` decided
- [ ] Decision section filled in

## Decision

Not decided yet. Fill this in when the decision is made, and change the status to Accepted or Rejected.
