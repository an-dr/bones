# ADR-084: bones is built for AI-assisted product development

Supersedes [ADR-044](archived/ADR-044-bones-is-built-for-ai-assisted-product-development.md).

## Problem

Much of the code in products on **bones** is written by AI agents that have no engine source, no maintainer to ask, and often no view of the window. What serves them is spread over many components, and each can quietly regress when a change does not know it is part of a whole.

## Decision

Support for AI-assisted development is an architectural property, held to the standard of the sandbox and the bus. Every change keeps seven invariants:

1. **The contract is data.** Every core topic is specified in the wire format's JSON, rendered for people, and checked by conformance vectors.
2. **The running engine is observable from outside, as data and as pixels:** bus traffic, extension state, the log, and the frame, both as commands and as what the renderer drew, web panels included. The canvas needs no display.
3. **Behaviour is provable without a display, and repeatably.** A built extension runs in the test harness at a fixed rate, and the same steps give the same frames.
4. **Failures name their cause and their fix,** where they are detected, once. Nothing a guest does wrong is dropped silently.
5. **Context ships with the artifact.** What **bones** offers an agent is an Agent Plugins package, and AI-specific material lives only there. `bones-develop`, installed from crates.io, carries the product plugin and writes the files agents read into every new project, and its MCP server drives a running application.
6. **Untrusted code is bounded by the composition root** ([ADR-081](ADR-081-guest-hosts-are-opt-in-modules-and-the-application-limits-their-guests.md)).
7. **Progress is measured.** An agent benchmark runs against releases, and a change that makes agents do worse is a regression.

So a new topic arrives with its specification and vectors, a new failure path with a diagnostic, a new capability with a way to observe it, and a rule an agent would get wrong with an entry in the product plugin's rules.

## Rationale

- Effects are messages, extensions never render, and a guest's mistake is contained, so most of this was already true. Naming the property turns accidents into guarantees a reviewer can check.
- Pixels show what data cannot: a design judged by eye, or proof that the renderer drew what the commands said.

## Rejected alternatives

- **Agent support as tooling outside the architecture.** Unspecified topics, silent drops, and invisible state come from engine changes, so the engine's own rules must prevent them.
- **Optimising for one agent product.** The invariants are what any agent needs, and outlive one protocol.
