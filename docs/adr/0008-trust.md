# 0008. Define workspace trust and permission model

Status: Proposed
Date: 2026-12-14
Issue: [#264](https://github.com/CommandLineCoding/Apex/issues/264)

## Context

A cloned repo must not run scripts, read secrets or send requests on open. Decide this before scripting, plugins or MCP exist.

## Proposal

Proposal: like VS Code Workspace Trust. Untrusted workspaces are read-only: no scripts, no plugin activation, no secret resolution, no auto-send. Trust is per workspace, recorded outside the repo. Every capability (network hosts, filesystem, secrets) is granted explicitly to scripts and plugins.

## Additional requirements

Permissions must be granular and revocable: per workspace, collection, folder and request; capabilities for scripts and plugins individually; 'ask once and remember' vs 'always ask'; a permissions view (`apex permissions`) in every client; and global kill switches. All of it is set by you: nothing is enforced from outside, and everything allowed is explainable and auditable.

## Done when

- [ ] Untrusted-by-default behaviour specified
- [ ] Capability list defined (scripts, secrets, network, filesystem, auto-send, agents)
- [ ] Decision section filled in

## Decision

Not decided yet. Fill this in when the decision is made, and change the status to Accepted or Rejected.
