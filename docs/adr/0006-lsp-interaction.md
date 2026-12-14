# 0006. Choose how editors trigger requests and show responses over LSP

Status: Proposed
Date: 2026-12-14
Issue: [#227](https://github.com/CommandLineCoding/Apex/issues/227)

## Context

LSP has no 'send HTTP request' concept, and editors like Helix cannot render custom UI.

## Proposal

Proposal: code lens / code action 'Send' + `workspace/executeCommand`, response opened as a document via `window/showDocument` (works everywhere), plus optional custom `apex/*` notifications for rich clients (VS Code, Neovim, Emacs). Also decide whether the LSP server is a mode of `apexd` or a separate `apex-lsp` binary on `apex-client`.

## Done when

- [ ] Options compared across Neovim, Helix, Emacs, Zed, JetBrains, VS Code
- [ ] Decision section filled in

## Decision

Not decided yet. Fill this in when the decision is made, and change the status to Accepted or Rejected.
