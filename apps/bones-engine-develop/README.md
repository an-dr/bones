# bones-develop

The developer tool for products built on bones. It creates an application package, launcher, optional starter extension, and checks; runs the app with hot reload and devtools; and builds the product for distribution. User commands are in the [manual](../../docs/user-guide/tools/bones-develop.md).

## Boundaries

- The tool starts no kernel. It uses `bones-engine`'s `build` feature to find Cargo artifacts, and `bones-engine-messages` for the ABI catalogue. It runs the product app as a separate process and talks to its devtools channel.
- A project's templates, rules, MCP configuration, and ABI pin come from the release source it selects. Copies compiled into this tool are the fallback for a local checkout.
- It works with engine 7.0 and newer and has its own version line, tagged `develop-v*`. For an older project it stops and names the repository ([ADR-067](../../docs/developer-guide/adr/ADR-067-bones-is-three-main-crates-and-optional-libraries.md)).
- The application and launcher are built from source. The tool does not distribute a stock `bones` executable.

## Modules

| Module                                                 | Owns                                                               |
| ------------------------------------------------------ | ------------------------------------------------------------------ |
| `new_project`, `kind`, `dependencies`                  | Project files, kinds, and dependency pins.                         |
| `scaffold`                                             | The generated application and launcher packages.                   |
| `source`, `sources`, `home`, `repository`, `submodule` | Release source and local checkout discovery.                       |
| `supported`                                            | Which engine releases the tool works with, and the newest of them. |
| `project`, `dev`, `screenshot`, `doctor`               | Product build, development loop, captures, and diagnosis.          |
| `add`, `upgrade`, `self_update`                        | Existing-crate setup, release changes, and tool updates.           |
| `mcp`, `devtools_client`, `catalogue`                  | Agent tools, app devtools transport, and message descriptions.     |

## Tests

```sh
cargo test -p bones-engine-develop
```

Unit tests include project generation and path dependencies. `cargo xtask test` checks the whole workspace and generated agent documentation. A created project should also be checked with `cargo check -p <name>-app --bins` and `bones-develop build` when changing its templates.

The [manual](../../docs/user-guide/tools/bones-develop.md) and the [use cases](../../docs/developer-guide/use-cases/bones-develop.md) change with user-facing commands. Regenerate the `bones-user` plugin reference with `cargo xtask plugin-docs` after editing the manual.
