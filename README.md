# Apex

Apex is an API client written in Rust. You write requests in plain text files, keep them in git, and send them from the terminal, your editor, a desktop app, a browser or an AI agent. All of these use the same engine and the same files.

Apex is at the planning stage. There is no code yet and nothing to install. The plan is public so you can follow it, argue with it, or help build it.

## Why build another one

Most API clients are a single app with their own storage format. If your requests live in that app, they are hard to use from anywhere else. Bruno and Hurl showed that plain text collections in git work well. Apex takes that idea further: one engine with a documented protocol, and every client is a thin layer on top of it. That is what lets the same collection work from a terminal, from Neovim, from VS Code and from an agent.

## What is planned

- A request engine on `hyper` and `rustls` that keeps header order and case, records time spent in DNS, connect, TLS and first byte, and can show the exact bytes it sent.
- A text file format with a written specification, plus `apex fmt`, `apex check`, `apex diff` and `apex migrate`.
- A command line client, installed as `apex` and `apx`.
- A language server, so any editor that speaks LSP can send requests. Neovim, Vim, Helix, Emacs, Zed, JetBrains, Sublime, VS Code and VSCodium are the targets. VS Code gets its own extension on top.
- An MCP server that lets AI agents call APIs while secrets stay out of the model's reach. Reads are the default, and writes need your approval.
- A terminal UI, a desktop app and a web app.
- Settings that resolve through layers (defaults, user, workspace, environment, flags, per request), where you can always ask why a value is what it is.

Everything above is a plan. Names, the `.apx` file extension and the crate names are proposals until [ADR 0007](docs/adr/0007-naming.md) is accepted.

## Status

The work is split into milestones. The first one to build is v0.1, a thin slice that sends a request from a file with the CLI and from one editor, before anything else gets wider.

| Milestone | What it delivers |
|---|---|
| v0.0 Foundations | Cargo workspace, CI, docs, and the architecture decisions |
| v0.1 Tracer bullet | Send a request from a file with the CLI and from one editor |
| v0.2 Core engine | The HTTP engine, request and response model, auth, errors |
| v0.3 Resilience and typed API | Retries, rate limits, cancellation, streaming, typed models |
| v0.4 Daemon, protocol and CLI | `apex-proto`, `apexd`, the event log, the full CLI |
| v0.5 Network, inspection and protocols | Proxy, TLS, HTTP/3, timings, WebSocket, SSE, GraphQL, gRPC |
| v0.6 Workspace | Format spec, collections, environments, secrets, scripting, runner |
| v0.7 Editor integration | Language server, grammars, VS Code, Emacs, Vim and Neovim, others |
| v0.8 Agents and clients | MCP server, terminal UI, desktop app, web app |
| v0.9 Ecosystem and release | Plugins, import and export, docs site, release pipeline |
| v1.0 Stable release | Stable API, format and protocol |

The current state is on GitHub: the [roadmap](https://github.com/CommandLineCoding/Apex/issues/59) and the [milestones](https://github.com/CommandLineCoding/Apex/milestones).

## How it fits together

```
                 +- apex / apx CLI, terminal UI
                 +- desktop app, web app
   apex-core ----+- apex-lsp: any LSP editor (Neovim, Helix, Emacs, Zed, ...)
   (library)     +- VS Code extension, Emacs and Vim plugins
       |         +- apex-mcp: AI agents
     apexd       +- WASM plugins
       |
       +-- JSON-RPC 2.0 and an event stream (stdio, Unix socket, named pipe, WebSocket)
```

The CLI can run the engine in-process without a daemon. [docs/architecture.md](docs/architecture.md) has the details.

## Principles

Apex stores everything locally, uses git as its sync layer, has no accounts and sends no telemetry by default. Every setting can be changed and every automatic behaviour can be inspected. The longer version is in [docs/principles.md](docs/principles.md), and what Apex will not do is in [docs/non-goals.md](docs/non-goals.md).

## Contributing

Code is not written yet, so the most useful help right now is on the architecture decisions in [docs/adr](docs/adr). Each one is an open question with a proposal. Look for issues labeled `good first issue` and read [CONTRIBUTING.md](CONTRIBUTING.md) for how issues, commits and pull requests are named.

## License

MIT. See [LICENSE](LICENSE).
