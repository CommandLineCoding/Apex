# Architecture

Nothing described here is built yet. This page is the plan. Where a choice is still open it links to the ADR that will settle it, and every ADR is currently a proposal (see [the index](adr/README.md)).

## The shape

Apex is one engine with a protocol in front of it. Every client talks to the engine through that protocol, and no client holds engine logic.

```
                 +- apex / apx CLI, terminal UI
                 +- desktop app, web app
   apex-core ----+- apex-lsp: any LSP editor
   (library)     +- VS Code extension, Emacs and Vim plugins
       |         +- apex-mcp: AI agents
     apexd       +- WASM plugins
       |
       +-- JSON-RPC 2.0 and an event stream
           (stdio, Unix socket, Windows named pipe, WebSocket)
```

## Crates

The layout below is proposed in [ADR 0001](adr/0001-workspace.md).

| Crate or directory | Role |
|---|---|
| `apex-proto` | Wire types, events and the generated JSON Schema. No I/O. |
| `apex-core` | The engine. Knows nothing about any UI. |
| `apex-daemon` | The `apexd` binary that serves the protocol. |
| `apex-client` | Rust client for the protocol, with an embedded mode that skips the daemon. |
| `apex-lsp` | Language server for the file format. |
| `apex-mcp` | MCP server for AI agents. |
| `apex-cmd` | The `apex` and `apx` command line client. |
| `apex-tui`, `apex-gui`, `apex-web` | Terminal, desktop and web clients. |
| `clients/` | Editor plugins that are not Rust: VS Code, Emacs, Vim and Neovim. |

Two rules hold the layout together. `apex-core` never depends on a UI crate, and clients reach the engine only through `apex-proto`.

## Life of a request

1. A client builds a request from a file or from its own UI.
2. Variables are substituted, and settings are resolved through the configuration layers.
3. Auth is applied. Secrets are looked up at this point and nowhere earlier.
4. Hooks and scripts run, if the workspace is trusted.
5. The transport sends the request over `hyper` and `rustls`. Timings, redirects and TLS details are recorded as events.
6. The response is read with size limits, decoded, and returned.
7. Everything above is published as events, so any attached client can show it.

## Running modes

There are three, and the user picks one. See [ADR 0009](adr/0009-daemon-lifecycle.md).

- Embedded: the client links `apex-core` and runs the engine in its own process. The CLI does this by default.
- Daemon: one `apexd` per user serves several clients at once, so a request started in the terminal can be watched in an editor.
- Ephemeral: nothing is written to disk. No history, cookies or cache.

## Protocol

The protocol is JSON-RPC 2.0 plus a stream of events from the daemon to its clients. Types are defined once in Rust and generated for TypeScript and other languages, so clients cannot drift from the engine. Every action a client can take is a named command in a registry that the protocol exposes. Keybindings, command palettes, macros and agents all use that list. See [ADR 0002](adr/0002-protocol.md).

## Editors

Editors are reached in three layers.

1. `apex-lsp` is a language server. Any editor with an LSP client gets diagnostics, completion, hover, and a "send" code lens, without a plugin written for that editor. Responses open as a read-only document, which works even in editors that cannot draw custom UI. See [ADR 0006](adr/0006-lsp-interaction.md).
2. Grammars and schemas make the file format pleasant to edit: a tree-sitter grammar, a TextMate grammar, a JSON Schema, and reading `.http` files from other tools.
3. Native plugins add only what LSP cannot: the VS Code response panel, an Emacs mode, Neovim commands.

The VS Code extension is published to both the Visual Studio Marketplace and Open VSX, because VSCodium does not use Microsoft's marketplace.

## Agents

`apex-mcp` exposes collections and requests as MCP tools. The model sees placeholders in place of secrets, and Apex fills them in when it sends the request. Writes need approval, hosts are checked against an allowlist, and every request an agent makes is tagged and shows up in every client's event log. Response bodies are treated as untrusted input, because an API could return text meant to steer the model. See [ADR 0011](adr/0011-agent-safety.md).

## Configuration

Settings resolve through six layers, lowest to highest: built-in defaults, user config, workspace config, environment variables, command line flags, and per-collection, per-folder or per-request overrides. No layer can lock another. Each resolved value remembers where it came from, so `apex config get --show-origin` and `apex config explain` can say why a value is what it is. All settings are declared once in a registry, and the JSON Schema, reference docs, CLI help and settings forms in the clients are generated from it. See [ADR 0014](adr/0014-configuration.md).

## Trust

A cloned repository must not run code or send requests just because you opened it. Workspaces start untrusted. In an untrusted workspace there are no scripts, no plugins, no secret lookups and no automatic sending. Scripts and plugins get only the capabilities you grant them. See [ADR 0008](adr/0008-trust.md).

## Inspecting traffic

The engine records per-phase timings (DNS, connect, TLS, first byte, download), the raw request and response as sent, TLS details, the redirect chain and cookie changes. They arrive as protocol events, so the terminal, the desktop app and the editors can all draw the same waterfall.

## Scripting and plugins

The scripting language is not chosen. The options are an embedded Lisp, Lua, JavaScript and WASM ([ADR 0004](adr/0004-scripting.md)). Plugins are planned as WASM components with declared permissions ([ADR 0012](adr/0012-plugins.md)).

## What is decided

Nothing yet. All of the ADRs are proposals. Each one links to its issue, where discussion happens.
