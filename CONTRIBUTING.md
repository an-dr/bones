# Contributing

Thanks for looking. Open an issue before starting anything large — [docs/developer-guide/roadmap.md](docs/developer-guide/roadmap.md) is short on purpose, and some things are deliberately deferred rather than missing.

## Getting set up

- [docs/developer-guide/contributing/building.md](docs/developer-guide/contributing/building.md) — toolchain, prerequisites, and the `cargo xtask` commands.
- [docs/developer-guide/contributing/testing.md](docs/developer-guide/contributing/testing.md) — what `cargo xtask test` gates, and the SDL main-thread trap that will bite you if you skip it.
- [docs/developer-guide/contributing/releasing.md](docs/developer-guide/contributing/releasing.md) — cutting a release on any version line.

`cargo xtask test` must be green before you open a pull request. [CI](.github/workflows/ci.yml) runs it again on Windows and Linux, x64 and ARM64, together with `cargo xtask check-commits`, which rejects any commit that credits an AI tool as an author: the person committing is the author, and `cargo xtask check-docs`, which warns when a change to what users see leaves the [user guide](docs/user-guide/index.md) alone. Both use the Rust version in [rust-toolchain.toml](rust-toolchain.toml): rustup installs it in a local checkout, and CI reads it, so a local run sees the same lints as CI. Updating Rust means changing that file.

## Understanding the project

- [docs/developer-guide/architecture/](docs/developer-guide/architecture/index.md) — what the parts are and why the boundaries fall where they do. Start here.
- [docs/developer-guide/design/](docs/developer-guide/design/) — the behaviour of one subsystem in detail.
- [docs/developer-guide/architecture/adr/](docs/developer-guide/architecture/adr/) — the decisions, with their status.

## Documents first, then code

**bones is built from its documents. Every change MUST start with them, and the code MUST be written from what they say.** The documents are the specification, so they are always right: no gaps, nothing outdated, no mistakes.

1. **Change the documents.** Write what **bones** will do, as if it already did, with its failures and limits. [Where a fact goes](docs/developer-guide/contributing/documentation.md#where-a-fact-goes) names the document for each kind of change: a use case, a user guide page, a design page, the wire format, or a decision. Correct every other place that the change makes wrong.
2. **Settle them.** Somebody who reads only the documents could now write the code. An open question is answered there, not in the code. For a large change, get agreement on the documents before you go on.
3. **Build the code from them.** Write the tests from what the documents promise, and add nothing that they do not describe.
4. **When the code shows that a document is wrong, stop.** Change the document first, then go on with the code.
5. **Compare at the end.** Check every statement the change touches against the code, and run the commands and examples. The checks find broken links and stale generated blocks; they cannot tell whether a sentence is true.

A bug fix or a refactoring may need no new text. The first step is then to find where the documents describe the behaviour. If they describe it correctly, build to that; if they are wrong or silent, correct them first.

Generated tables and compiled examples appear on a page only once their source exists, so they follow with the code. Documents and code land together, because a page describes the present. A mistake you find on the way is corrected too, or gets an issue when it is too large for your change.

## The rules that govern a change

Each of these is stated in one place, and that place is authoritative — what follows is only a pointer to it.

- **Code conventions** — [docs/developer-guide/contributing/code-style.md](docs/developer-guide/contributing/code-style.md). One type per file, tests out of line, a README per crate, doc comments as bullets rather than prose. They apply to new code and to code you substantially touch, and are not a mandate to churn files you are only passing through.
- **Documentation** — [docs/developer-guide/contributing/documentation.md](docs/developer-guide/contributing/documentation.md). The rules a page follows, where each fact goes, how a user guide page is built, and where images live.
- **Decisions** — [docs/developer-guide/architecture/adr/](docs/developer-guide/architecture/adr/). Immutable once recorded, superseded rather than edited, and only for lasting architectural choices.

## Commits

[Conventional Commits](https://www.conventionalcommits.org/): a `type: imperative summary` subject of 72 characters or less, lowercase, no trailing period, optionally followed by a blank line and `- ` body entries explaining cause or motivation rather than restating the diff.

```text
fix: raise the minimum window width to 1200
```

Types: `feat`, `fix`, `docs`, `refactor`, `test`, `style`, `chore`, `build`, `ci`, `perf`, `revert`. Needing two types means the commit does two things and should be split. Mark a breaking change with `!` and a `BREAKING CHANGE:` footer.

Commit messages record who is accountable for a change, so do not credit tooling in them — no assistant or generator trailers.
