# AI requests

This page lists the requests an application answers when it offers [AI support](../ai/setup.md), and what each word in the answers means. The Rust library and the [TypeScript package](../ai/typescript.md) take the same operations and give the same answers as typed values.

A request is JSON on `ai/request`; its answer is JSON on `ai/result`.

## Requests

| `action`    | Takes                                             | Answers with  |
| ----------- | ------------------------------------------------- | ------------- |
| `describe`  | —                                                 | `description` |
| `inspect`   | optional `plugins`, `targets`                     | `installed`   |
| `install`   | `plugins`, `targets`, `method`, `overwriteEdited` | `changed`     |
| `uninstall` | `plugins`, `targets`, `removeEdited`              | `changed`     |
| `check`     | —                                                 | `findings`    |

- `plugins` holds names from the plugins the application ships.
- `targets` holds `antigravity`, `claude`, `codex`, `copilot`, `deepseek`, or `workspace`.
- `method` is `copy`, the default, or `link`. A workspace always gets copies.
- `overwriteEdited` and `removeEdited` are `false` unless given: what the user edited stays.

## Answers

| Answer        | Holds                                                                                                                                   |
| ------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| `description` | `plugins`, each with `name`, `version`, `description`, `skills`, `servers`; `tools`, each with `id`, `name`, `present`; and `workspace` |
| `installed`   | one entry for each plugin at each target: `plugin`, `target`, `skills`, `servers`, and `error` when it failed                           |
| `changed`     | the same entries, with the `action` taken on each skill and server                                                                      |
| `findings`    | one entry for each problem: `kind`, `path`, `problem`, and `fix`                                                                        |
| `error`       | a text that says what to change, when the request cannot be read or names something unknown                                             |

One failed entry does not stop the others.

### States

`installed` gives each skill and server a `state`:

| `state`         | Means                                             |
| --------------- | ------------------------------------------------- |
| `missing`       | not installed                                     |
| `current`       | the same as in the plugin                         |
| `outdated`      | the plugin changed                                |
| `edited`        | the user changed it                               |
| `renamed`       | the plugin now calls it by the name in `to`       |
| `withdrawn`     | the plugin no longer has it                       |
| `provided`      | the same skill, placed by something else          |
| `other-version` | another `version` of it, linked by something else |
| `foreign`       | something else has this name                      |
| `unsupported`   | this tool cannot use it                           |

### Actions

`changed` says what was done: `installed`, `updated`, `removed`, `unchanged`, `kept-edited`, `kept-foreign`, or `unsupported`.

### Findings

`check` reports what keeps a tool from loading what was set up:

| `kind`             | Means                                                                                                         |
| ------------------ | ------------------------------------------------------------------------------------------------------------- |
| `broken-link`      | a link points to a folder that is gone                                                                        |
| `differing-skill`  | two tools have different skills under one name                                                                |
| `invalid-skill`    | no tool can load the skill                                                                                    |
| `leftover-section` | a temporary section is still in a file, named in `section`; ignore the ones whose work you know to be running |
| `broken-section`   | the markers of a section do not pair up                                                                       |

## Topics

<!-- generated: topics ai/ -->

| Topic        | Fields                              | What it does                                                                            |
| ------------ | ----------------------------------- | --------------------------------------------------------------------------------------- |
| `ai/request` | `request_id`, `request`             | Asks the ai module for one operation; answered on `ai/result`.                          |
| `ai/result`  | `requester`, `request_id`, `result` | Published by the ai module: the answer to an `ai/request`, naming who asked and its id. |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->
