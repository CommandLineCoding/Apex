# 0011. Choose agent safety model

Status: Proposed
Date: 2026-12-14
Issue: [#332](https://github.com/CommandLineCoding/Apex/issues/332)

## Context

Agents must not exfiltrate secrets, hit internal hosts, or be hijacked by content returned from APIs.

## Proposal

Proposal: read-only by default; per-host allowlists; secrets injected by Apex at send time (the model sees placeholders only); human approval for writes; API responses treated as untrusted input; all agent requests tagged and logged.

## Additional requirements

Agent behaviour is governed by profiles you define: per-agent scopes, host allowlists, budgets and approval rules, all expressible in config. A global 'no agents' kill switch must exist and be visible.

## Done when

- [ ] Threat model for agent mode
- [ ] Approval, allowlist and audit rules decided
- [ ] Decision section filled in

## Decision

Not decided yet. Fill this in when the decision is made, and change the status to Accepted or Rejected.
