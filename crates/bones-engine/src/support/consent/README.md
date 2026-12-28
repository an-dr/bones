# Consent

Turns what a guest requests into what it may do ([ADR-050](../../../../../docs/developer-guide/architecture/adr/ADR-050-guests-request-capabilities-and-the-user-grants-them.md)). A plain library with no bus, reached through `bones-engine`'s `consent` feature as `bones_engine::consent`. It names no guest runtime, so the WASM host and the Lua host use it alike.

- The composition root declares **capabilities**: an id, a sentence the user reads, and the bus patterns it covers.
- A guest's `manifest.toml` **requests** capability ids, and may declare **settings**:

  ```toml
  description = "Tiles windows"
  requests = ["windows", "hotkeys", "overlays"]

  [[settings]]
  key = "gap"            # a dot nests: border.width
  type = "int"           # bool, int, number, string, color, choice, keys
  label = "Gap"
  default = 8
  min = 0
  max = 64
  unit = "px"            # shown after a number's value
  ```

- The user's answer is stored per guest. An unchanged request keeps its answer; a changed one asks again.
- `Consent::deny_list` gives the patterns of every capability not granted, ready for the host's ADR-042 deny-list. A guest waiting for an answer is denied every capability.
- `Consent::prompt` builds the approval prompt as a widget subtree, and `PromptAnswer::from_event` reads the user's click.
- `values` merges the user's stored values over a manifest's setting defaults, and `nest` turns dotted keys into the nested table a host hands its guest.

## API

| Item                                        | Does                                                                    |
| ------------------------------------------- | ----------------------------------------------------------------------- |
| `Capability::new(id, label, patterns)`      | One power the application guards                                        |
| `Manifest::read(dir)`                       | Reads a guest's `manifest.toml`: description, requests, settings        |
| `Consent::open(path, capabilities)`         | Opens the stored answers                                                |
| `Consent::status(guest, manifest)`          | `Answered { granted }` for the manifest's current request, or `Pending` |
| `Consent::answer(guest, manifest, granted)` | Records the user's answer; only requested ids can be granted            |
| `Setting::accept(value)`                    | Checks and normalises a value the user entered                          |
| `Consent::deny_list(guest, manifest)`       | The patterns the guest may not reach                                    |
| `values(settings, stored)`, `nest(values)`  | Setting values for the guest                                            |

Run the tests with `cargo test -p bones-engine --features consent --lib consent`.
