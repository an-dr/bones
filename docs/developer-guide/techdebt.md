# Technical debt

This page lists known problems in what exists today. The [roadmap](roadmap.md) plans a fix only for a problem that was chosen, and its entry names the ID; every other row waits here without a date. A row goes when its fix lands. Limits that are intended are on the design pages instead.

| TD-003 | Widget events for extensions are published on shared topics. Every extension subscribed to `ui/clicked` and its siblings receives the events of all others, and has to recognise its own widget ids.                                                   | `modules/ui.rs`                                             | None |
| TD-005 | A part does not learn that its state was not saved. When the disk is full or the folder is read-only, only the log says so.                                                                                                                            | `infra/persistence.rs`                                      | None |
No open technical debt.
