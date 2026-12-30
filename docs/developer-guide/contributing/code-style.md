# Code style

Precise, code-level conventions for Rust source in this repo: how to lay out files and modules, and what a crate's README should say. This is the one exception to the rule that a [page needs no change when code moves](documentation.md#rules): file layout is the subject here. The [bones-dev skill](../../../agent-plugins/bones-dev/skills/bones-dev/SKILL.md) directs engine changes here; keep these patterns in sync with what the codebase actually converged on.

## One type per file

Each `struct`/`enum`, its impls, and any private helpers that exist only to serve it get their own file, named after the type in `snake_case` (`DrawSprite` → `draw_sprite.rs`).

**Exception, stated inline**: two types stay in one file only when one is a private implementation detail of the other — never constructed or named outside that file, no independent identity of its own. State the reason as a comment above the private type. Real examples in this codebase:

```rust
// crates/bones-engine/src/modules/wasm/host.rs
// `State` and `Host` stay in one file rather than splitting further: `State`
// is purely `Host`'s internal store data (implements the WIT imports and
// `WasiView` only for `Host`'s own use), never meaningful on its own.
struct State { /* ... */ }
pub struct Host { /* ... */ }
```

```rust
// crates/bones-engine/src/modules/renderer/renderer_module.rs
// `State` stays in this file rather than splitting further: it's purely
// `Renderer`'s own internal store (the `SendWrapper` payload), never
// constructed or named outside this file, never meaningful on its own.
struct State { /* ... */ }
```

If the second type has any independent identity — constructed elsewhere, matched on elsewhere, re-exported and used standalone — it does not qualify for this exception and gets its own file, even if the two are closely related conceptually.

**Macro-generated type families** are the other stated exception: when a `macro_rules!` generates near-identical types (e.g. `KeyDown`/`KeyUp` from one `key_message!` macro), the macro definition and its invocations stay together in one file named after the concept, not the individual types:

```rust
// crates/bones-engine-messages/src/input/key.rs
macro_rules! key_message { /* ... */ }
key_message!(KeyDown, "input/key-down", "A keyboard key was pressed.");
key_message!(KeyUp, "input/key-up", "A keyboard key was released.");
```

## The submodule shape

When a file `foo.rs` needs to split (multiple types, or has grown past a size where one type per file makes sense), it becomes a directory module:

```text
src/
├── foo.rs           # mod declarations + pub use re-exports + crate-level //! doc
└── foo/
    ├── one_type.rs
    ├── another_type.rs
    ├── command.rs    # only if foo.rs has a dispatch enum (see below)
    └── tests.rs       # #[cfg(test)] mod tests; declared in foo.rs
```

`foo.rs` itself becomes pure plumbing — no logic, just:

```rust
//! One-line crate-level doc for what this module is.

mod another_type;
mod one_type;

pub use another_type::AnotherType;
pub use one_type::OneType;

#[cfg(test)]
mod tests;
```

Worked example — `crates/bones-engine-messages/src/gfx.rs`:

```rust
//! Typed `gfx/*` draw commands shared by extensions and the renderer.

mod clear;
mod command;
mod draw_circle;
mod draw_line;
mod draw_rect;
mod draw_sprite;
mod draw_text;
mod load_sprite;
mod set_camera;

pub use clear::Clear;
pub use command::Command;
pub use draw_circle::DrawCircle;
pub use draw_line::DrawLine;
pub use draw_rect::DrawRect;
pub use draw_sprite::DrawSprite;
pub use draw_text::DrawText;
pub use load_sprite::LoadSprite;
pub use set_camera::SetCamera;

#[cfg(test)]
mod tests;
```

Every `pub` item that existed on the flat file must still resolve at the same path after the split — the re-exports carry that, not the caller.

## The `command.rs` dispatcher file

When a module has a topic-dispatch enum matching over every message type it defines (the `gfx::Command` / `audio::Command` pattern: "decode by exact topic, `Ok(None)` for unknown"), that enum and its `decode` method get their own `command.rs`, importing every sibling type via `use super::{...}`:

```rust
// crates/bones-engine-messages/src/gfx/command.rs
use crate::{DecodeError, DecodeMessage, Message};
use super::{Clear, DrawCircle, DrawLine, DrawRect, DrawSprite, DrawText, LoadSprite, SetCamera};

pub enum Command<'a> { /* one variant per sibling type */ }
impl<'a> Command<'a> {
    pub fn decode(topic: &str, payload: &'a [u8]) -> Result<Option<Self>, DecodeError> { /* ... */ }
}
```

Not every module needs one — only add it when there's a real dispatch enum, not preemptively.

## Public API that can grow

A new variant or a new item must not break an application, so every library crate keeps two rules:

- **A public enum is `#[non_exhaustive]`,** which makes a `match` in another crate need a `_` arm. A closed enum, whose set is complete by its nature, such as left and right or allow and refuse, says so with `#[expect(clippy::exhaustive_enums)]`. The lint `clippy::exhaustive_enums` fails `cargo xtask lint` for an enum that says neither.
- **A public module lists what it exports.** `pub use module::*` would publish a helper by accident.

`bones-engine` can be built with a newer `bones-engine-messages`, because each has a version of its own. The `_` arm of a module that handles messages is that case: it answers or logs that it does not know the request, and draws unknown widgets as plainly as it can.

## Naming a document in code

Code, comments, scripts, and configuration name a document by its ID (`ADR-017`, `UC-DEV-01`) or by its title, written `Docs: <title>`. They never hold its path, file name, or a link, so moving, splitting, or archiving a document changes no code.

```rust
/// Registers a custom native module (Docs: Native modules design, ADR-017).
```

The number of an archived ADR stays in the code: the archived ADR names its successor. `cargo xtask lint` rejects the path or file name of a page in `docs/`, and of the wire format page. Code that reads or writes a document itself is the exception, listed with its reason in `xtask/src/document_names.rs`. READMEs are documents and link as usual.

## Tests: always out of line

`foo.rs`'s `#[cfg(test)] mod tests { ... }` moves to `foo/tests.rs`, included as a bare declaration:

```rust
#[cfg(test)]
mod tests;
```

`tests.rs` itself starts with `use super::*;` plus whatever else the tests need (`crate::{...}` imports for traits not re-exported by the parent), then the `#[test]` functions verbatim — no renaming, no restructuring beyond the move itself.

For a flat file with no submodule split (a true single-type file), the same rule still applies: move the test module to `<name>/tests.rs` next to it, which promotes the file to a one-entry directory module purely to hold the test file. This is expected and correct, not over-fragmentation.

## READMEs

Every crate under `crates/` has a `README.md` at its root, and every module of `bones-engine` one in its folder. Keep it short and behavioral, matching the tone of existing ones (`crates/bones-engine/src/modules/renderer/README.md`, `crates/bones-engine/src/infra/README.md`): what it is for, its wire contract or public shape if it has one, and any non-obvious constraint a caller needs to know before depending on it — not a restatement of what the code already says via doc comments.
