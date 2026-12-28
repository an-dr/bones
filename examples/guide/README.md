# User guide examples

The Rust code blocks of the [user guide](../../docs/user-guide/index.md), as crates that compile. A page shows a region of these files through a generated block, `<!-- generated: snippet <path>#<region> -->`, and `cargo xtask guide` copies the region onto the page, so an example in the guide is code that builds.

| Crate                              | Holds                                                                                                              | Built by                                                   |
| ---------------------------------- | ------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------- |
| [app/](app/src/lib.rs)             | Native code: compositions, modules, behaviours, effects, widgets, and the tests the testing and game UI pages show | the workspace, as `guide-app`                              |
| [guest/](guest/src/lib.rs)         | What an extension writes: the smallest extension, and each page's publishes and handlers                           | `cargo xtask test`, for `wasm32-wasip2`, as a test fixture |
| [extension/](extension/src/lib.rs) | The drawing page's extension, a rectangle the arrow keys move; `app`'s testing test loads it                       | `cargo xtask test`, and that test itself                   |

Each file names the page it serves. A region sits between `// guide: <region>` and its `// guide: end`; regions nest, and the code around a region gives it only the names it uses, so a region reads on its own. To change an example, change it here and run `cargo xtask guide`; the [documentation guide](../../docs/developer-guide/contributing/documentation.md#written-by-hand-or-generated) explains the blocks.
