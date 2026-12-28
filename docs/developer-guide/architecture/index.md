# Architecture

These pages explain how **bones** is built as a whole. Read them in this order when you are new; afterwards, each answers one kind of question. Behaviour inside one part belongs to the [design pages](../design/index.md).

| Page                      | Read it when you ask                                                                             |
| ------------------------- | ------------------------------------------------------------------------------------------------ |
| [Structure](structure.md) | What parts exist, what is each responsible for, and in which folder does a change belong?        |
| [Concepts](concepts.md)   | Which rules hold for every part: messages, trust, errors, state, threads, permissions, versions? |
| [Runtime](runtime.md)     | What happens, step by step, at startup, in a frame, and at shutdown, and when a step fails?      |
| [Decisions](adr/)         | Why is it this way, and what was rejected?                                                       |

## Decision records

Every lasting decision is an ADR in [adr/](adr/), and the file name says what was decided. A decision that no longer holds moves to [adr/archived/](adr/archived/), and its status line names what replaced it. The pages above state the rules in force and link the ADR behind each; read an ADR for the reasons.

Older records keep the crate names of their time, such as `bones-module-window-manager`; [ADR-085](adr/ADR-085-three-main-crates-optional-libraries-and-a-version-line-for-each.md) says what each is called now.

Write one when a change settles something later work will depend on and would be expensive to reverse. A choice inside one part, or of a tool, needs none.
