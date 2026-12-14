# 0002. Choose wire protocol for clients

Status: Proposed
Date: 2026-12-14
Issue: [#89](https://github.com/CommandLineCoding/Apex/issues/89)

## Context

Every client (CLI, TUI, GUI, VS Code, Emacs, web) talks to the engine through one protocol.

## Proposal

Proposal: JSON-RPC 2.0 over stdio, Unix socket and WebSocket, plus a server-to-client event stream. Types defined once in Rust (`serde` + `schemars`/`specta`) and generated for TypeScript and others.

## Additional requirements

Editors speak LSP, so the protocol decision should consider LSP compatibility: same JSON-RPC 2.0 + `Content-Length` framing lets existing client libraries (vscode-jsonrpc, Emacs `jsonrpc.el`, vim-lsp, Neovim `vim.rpc`) be reused. Decide whether `apexd` exposes an LSP-shaped surface or `apex-lsp` stays a separate adapter (see the LSP interaction ADR). Vim 9 has native JSON channels but no LSP client, so a direct daemon connection must stay possible.

## Done when

- [ ] JSON-RPC vs gRPC vs custom framing compared
- [ ] Versioning, capability negotiation and event replay decided
- [ ] Decision section filled in

## Decision

Not decided yet. Fill this in when the decision is made, and change the status to Accepted or Rejected.
