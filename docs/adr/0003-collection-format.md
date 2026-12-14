# 0003. Choose collection and environment storage format

Status: Proposed
Date: 2026-12-14
Issue: [#90](https://github.com/CommandLineCoding/Apex/issues/90)

## Context

The biggest product decision and the hardest to change later.

## Proposal

Options: (1) plain files, one per request (git-friendly, like Bruno); (2) database (like Postman); (3) hybrid: files as source of truth, SQLite as index/history.
Leaning: option 3. Format candidates: TOML, YAML, or Lisp-style s-expressions. Secrets are never stored in plain files.

## Additional requirements

The format is what users edit all day, so it should be: line-oriented and diff-friendly; easy to describe with a tree-sitter grammar; describable by a JSON Schema (free completion in many editors if TOML/YAML); and compatible with, or convertible from, existing `.http`/`.rest` files (VS Code REST Client, JetBrains HTTP Client, kulala.nvim, restclient.el).

## Done when

- [ ] Options compared
- [ ] Secrets handling decided
- [ ] Decision section filled in

## Decision

Not decided yet. Fill this in when the decision is made, and change the status to Accepted or Rejected.
