# Review a change to bones

Review the diff against its base (`git diff origin/main...HEAD`), and read the files around it. Report what would make the change wrong or costly to keep; leave formatting to the tools.

## What to look for

| Look at        | Ask                                                                                                                                                                                                     |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Correctness    | What input, order, or timing breaks it? Check each error path, and what shutdown does to work under way.                                                                                                |
| Both platforms | Does it hold on Windows and Linux: path separators, links, line endings, case of file names, the window system?                                                                                         |
| The wire       | Did a byte of an existing message change? A vector that changed, not one that was added, breaks every extension.                                                                                        |
| Trust          | Can a guest name a path, a command, or a URL it should not? A new power needs a permission the composition root can deny.                                                                               |
| Diagnostics    | Does a failure name who, the cause, and the fix, once?                                                                                                                                                  |
| Dependencies   | Does source point inward, from the kernel facade to its modules to the infrastructure? Is a new crate worth its weight, and is it behind a feature?                                                     |
| The frame      | Does the frame thread wait for a file, the network, or a lock?                                                                                                                                          |
| Tests          | Do they fail without the change? Do they avoid the user's real home folder, clipboard, and network?                                                                                                     |
| Documentation  | Do the documents describe all of the behaviour, its failures, and its limits, and does the code do what they say and nothing else? Does the changelog name the change? Are the generated files current? |

The [invariants](invariants.md) and [code style](../../../../../docs/developer-guide/contributing/code-style.md) apply as well.

## Act on a review

When you fix the comments of a review, resolve each one yourself as soon as its fix is in the working tree, with a reply that says what changed. Leave open, with the reason, only what you did not fix. In a Commits review, `.commits/AGENTS.md` says how.

## How to report

1. Confirm a finding before reporting it: trace the code, or write the failing test. Mark one you could not confirm as a question.
2. Order findings by consequence. Give each the file and line, the case that fails, and a fix.
3. Say what you checked, which gates ran, and what you could not check, such as the other platform.
4. Say plainly when there is nothing to fix. Do not fill the list with matters of taste.
