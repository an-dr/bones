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

## The rules that govern a change

Each of these is stated in one place, and that place is authoritative — what follows is only a pointer to it.

- **Code conventions** — [docs/developer-guide/contributing/code-style.md](docs/developer-guide/contributing/code-style.md). One type per file, tests out of line, a README per crate, doc comments as bullets rather than prose. They apply to new code and to code you substantially touch, and are not a mandate to churn files you are only passing through.
- **Documentation** — [docs/developer-guide/index.md](docs/developer-guide/index.md) states the two rules: documentation is the authority, and each layer keeps its altitude. [documentation.md](docs/developer-guide/contributing/documentation.md) says where each fact goes, how a user guide page is built, and where images live.
- **Decisions** — [docs/developer-guide/architecture/adr/](docs/developer-guide/architecture/adr/). Immutable once recorded, superseded rather than edited, and only for lasting architectural choices.

## Commits

[Conventional Commits](https://www.conventionalcommits.org/): a `type: imperative summary` subject of 72 characters or less, lowercase, no trailing period, optionally followed by a blank line and `- ` body entries explaining cause or motivation rather than restating the diff.

```text
fix: raise the minimum window width to 1200
```

Types: `feat`, `fix`, `docs`, `refactor`, `test`, `style`, `chore`, `build`, `ci`, `perf`, `revert`. Needing two types means the commit does two things and should be split. Mark a breaking change with `!` and a `BREAKING CHANGE:` footer.

Commit messages record who is accountable for a change, so do not credit tooling in them — no assistant or generator trailers.
