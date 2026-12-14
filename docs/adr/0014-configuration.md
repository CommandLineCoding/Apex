# 0014. Choose configuration architecture: layers, precedence, formats and provenance

Status: Proposed
Date: 2026-12-14
Issue: [#374](https://github.com/CommandLineCoding/Apex/issues/374)

## Context

Granular user control needs a predictable model for where a value comes from and who can override it.

## Proposal

Proposal, lowest to highest precedence:
1. built-in defaults
2. user config (`$XDG_CONFIG_HOME/apex/config.toml`)
3. workspace config (`.apex/config.toml`, committed to git)
4. environment variables (`APEX_*`)
5. CLI flags
6. collection / folder / request overrides (explicit `inherit`)

No layer can lock another and nothing is enforced from outside: you always have the final say. Every resolved value carries its origin. TOML with a published JSON Schema. Secrets are never stored in config; they are referenced (`{{secret.NAME}}`). Principle: safe defaults, everything changeable, nothing hidden.

## Done when

- [ ] Layer order decided
- [ ] Config format and schema approach decided
- [ ] Decision section filled in

## Decision

Not decided yet. Fill this in when the decision is made, and change the status to Accepted or Rejected.
