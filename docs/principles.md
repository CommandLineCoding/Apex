# Principles

These are the rules Apex is built by. When a feature conflicts with one of them, the principle wins.

## You are in control

Defaults are safe, every setting can be changed, and nothing happens out of sight. When Apex does something automatically, you can see it (`--dry-run --explain`, the privacy ledger), find out why (each setting remembers where its value came from), and turn it off (kill switches, profiles). Nobody else can lock your settings.

## Local first

Everything is stored on your machine. Collections are plain text files, and git is how you share them. There are no accounts, and no telemetry by default.

## Secrets stay out of plain files

Secrets live in the OS keychain or another provider you choose. Collections refer to them by name. Logs, history, exports and anything an agent sees are redacted by one shared mechanism.

## One engine, thin clients

The engine does the work. Clients show it and take input. If a client needs logic, the logic goes into the engine or the protocol so every other client gets it.

## The engine is embeddable

`apex-core` is a library first. The CLI can run it in-process without a daemon, and other programs can embed it.

## Show what really happened

An API tool should not hide the wire. Apex keeps header order and case, records timings, and can show the exact bytes sent and received.

## Write the format down

The file format has a written specification and a shared test corpus. Every parser, grammar and language server is checked against the same files.

## Build a thin slice first

Each layer is validated end to end before the next one is widened. The first milestone after the foundations is a request sent from a file, from the CLI and from one editor.

## Reuse before rebuilding

Use the Rust ecosystem for HTTP, TLS, async, serialization, RPC and WebSocket. Apex's own code goes into what no existing crate does.

## Quality gates from the start

Tests across operating systems, fuzzing of parsers, snapshot and differential tests, and performance budgets run in CI from the first milestones, not at 1.0.
