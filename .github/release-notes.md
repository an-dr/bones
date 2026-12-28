
## Get this release

Install the tools of this release, then follow the [bones-develop manual](https://github.com/an-dr/bones/blob/{tag}/docs/user-guide/tools/bones-develop.md):

```sh
cargo install --git https://github.com/an-dr/bones --tag {tag} bones-engine-develop
bones-develop new my-game   # a project pinned to {tag}
```

A project on bones 7 moves here with `bones-develop upgrade {tag}`; one on bones 6 follows [moving to bones 7](https://github.com/an-dr/bones/blob/{tag}/docs/user-guide/tools/migrate-to-7.md). An embedder pins `bones-engine = { git = "https://github.com/an-dr/bones", tag = "{tag}" }`.
