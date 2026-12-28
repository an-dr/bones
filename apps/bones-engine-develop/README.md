# bones-develop

The offline developer tool for products built on bones ([ADR-085](../../docs/developer-guide/architecture/adr/ADR-085-three-main-crates-optional-libraries-and-a-version-line-for-each.md)). It creates an application package, launcher, optional starter extension, and checks; runs the app with watch/hot-reload and devtools; pauses, steps, and inspects a running app; builds the product for distribution; manages the bundled `bones-user` AI plugin; and serves the MCP devtools channel.

```sh
cargo install bones-engine-develop
```

While only pre-releases are published, add `--version <version>`. The [guide](../../docs/user-guide/bones-develop/index.md) shows how to use it, and the [reference](../../docs/user-guide/bones-develop/commands.md) lists every command.

## Boundaries

- The tool starts no kernel, makes no network requests, and does not invoke `git`. It uses `bones-engine`'s `build` feature to find Cargo artifacts, `bones-engine-messages` for the ABI catalogue, `bones-engine-lib-deployment` for its version constant, and `bones-engine-lib-ai` to install and remove the bundled `bones-user` plugin.
- Templates, `bones-user/` (rules, skills, MCP configuration), and matching crate versions are compiled directly into the tool.
- It works with engine 7.0 and newer and has its own version line, tagged `develop-v*`. For an older project it stops and names the repository ([ADR-085](../../docs/developer-guide/architecture/adr/ADR-085-three-main-crates-optional-libraries-and-a-version-line-for-each.md)).
- The application and launcher are built from source. The tool does not distribute a stock `bones` executable.

## Modules

| Module                                     | Owns                                                                  |
| ------------------------------------------ | --------------------------------------------------------------------- |
| `new_project`, `kind`, `dependencies`      | Offline project generation, kinds, and crates.io / local path pins.   |
| `scaffold`                                 | The generated application and launcher packages.                      |
| `versions`, `supported`                    | Compile-time crate versions and minimum supported engine check.       |
| `project`, `watch`, `doctor`               | Product build, watch/hot-reload loop, and diagnosis.                  |
| `app`, `screenshot`                        | The commands that work on a running application.                      |
| `port`                                     | Which devtools port to use, and the one a project remembers.          |
| `ai_plugin`                                | Bundled `bones-user` plugin install, remove, and status via `lib-ai`. |
| `mcp`, `devtools_client`, `catalogue`      | Agent tools, app devtools transport, and message descriptions.        |

## Tests

```sh
cargo test -p bones-engine-develop
```

Unit tests cover project generation, crates.io and path dependencies, manifest parsing, bundled `bones-user` file coverage, and isolated plugin install/remove round trips. `cargo xtask test` checks the whole workspace and generated agent documentation.

The [guide](../../docs/user-guide/bones-develop/index.md), the [reference](../../docs/user-guide/bones-develop/commands.md), and the [use cases](../../docs/developer-guide/use-cases/bones-develop.md) change with user-facing commands. Regenerate the `bones-user` plugin references with `cargo xtask plugin-docs` after editing the guide.
