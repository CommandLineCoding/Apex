# Architecture decision records

Each file records one design decision: the context, what is proposed, and what was decided. Every decision here is currently a proposal.

## Process

1. Copy [0000-template.md](0000-template.md) to the next free number and write the context and a proposal.
2. Open an issue of type `adr` and link the file.
3. Discuss in the issue. Change the file if the proposal changes.
4. When the decision is made, fill in the Decision section, set the status to Accepted or Rejected, and close the issue.
5. A decision that is replaced later is not edited. Write a new ADR and mark the old one Superseded.

Number 0013 is unused. It was reserved for a licensing decision that was dropped.

## Index

| ADR | Title | Status | Issue |
|---|---|---|---|
| [0001](0001-workspace.md) | Choose Cargo workspace layout and crate boundaries | Proposed | [#88](https://github.com/CommandLineCoding/Apex/issues/88) |
| [0002](0002-protocol.md) | Choose wire protocol for clients | Proposed | [#89](https://github.com/CommandLineCoding/Apex/issues/89) |
| [0003](0003-collection-format.md) | Choose collection and environment storage format | Proposed | [#90](https://github.com/CommandLineCoding/Apex/issues/90) |
| [0004](0004-scripting.md) | Choose scripting and extension language | Proposed | [#91](https://github.com/CommandLineCoding/Apex/issues/91) |
| [0005](0005-gui-stack.md) | Choose GUI technology stack | Proposed | [#92](https://github.com/CommandLineCoding/Apex/issues/92) |
| [0006](0006-lsp-interaction.md) | Choose how editors trigger requests and show responses over LSP | Proposed | [#227](https://github.com/CommandLineCoding/Apex/issues/227) |
| [0007](0007-naming.md) | Choose product, binary and extension names and reserve identifiers | Proposed | [#263](https://github.com/CommandLineCoding/Apex/issues/263) |
| [0008](0008-trust.md) | Define workspace trust and permission model | Proposed | [#264](https://github.com/CommandLineCoding/Apex/issues/264) |
| [0009](0009-daemon-lifecycle.md) | Define daemon lifecycle, discovery and version-skew policy | Proposed | [#265](https://github.com/CommandLineCoding/Apex/issues/265) |
| [0010](0010-http-stack.md) | Define wire-fidelity requirements and HTTP stack | Proposed | [#266](https://github.com/CommandLineCoding/Apex/issues/266) |
| [0011](0011-agent-safety.md) | Choose agent safety model | Proposed | [#332](https://github.com/CommandLineCoding/Apex/issues/332) |
| [0012](0012-plugins.md) | Choose plugin architecture and permission model | Proposed | [#352](https://github.com/CommandLineCoding/Apex/issues/352) |
| [0014](0014-configuration.md) | Choose configuration architecture: layers, precedence, formats and provenance | Proposed | [#374](https://github.com/CommandLineCoding/Apex/issues/374) |
