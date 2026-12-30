# Persistence design

This page describes the two storage endpoints of the kernel: `persistence`, which keeps each part's own bytes, and `files`, which reads from one folder the application grants. Using them is described in the [user guide](../../user-guide/app/saved-state.md).

Decision: [ADR-078](../architecture/adr/ADR-078-a-kernel-optional-native-modules-and-one-public-facade.md).

## Purpose

A guest has no file access, and every part may need to remember something. One trusted endpoint does it for all, so no guest needs access to a folder and no module writes files of its own. `persistence` is in every composition, so a part can rely on it.

## Behaviour

### Saved state

- Loading and saving are direct sends to `persistence`: a tagged request, `load` or `save` with the bytes. The reply is tagged as well: the state, `saved`, or `failed` with the reason. There is no topic for it, because a published message has no answer and a lost save would stay unnoticed.
- The file is named after the sender, which the bus stamps, so a part can reach only its own state. A name that is no plain file name on every system, such as `a:b` or `nul`, saves and loads nothing and gets a failure.
- A part that never saved gets an empty state. A file that exists but cannot be read is a failure, so a part does not start fresh and overwrite good data.
- Every part can load while it starts: both endpoints are registered before the first module.
- An application can make the store read-only: loading works, and every save fails.

The folder is `states` beside the executable unless the application chooses one. An installed application should choose one outside its version folder, or its state stays with the old version.

### Granted files

`files` exists only when the application grants a folder. A direct send with a relative path returns the file's bytes. Both the folder and the target are resolved to their real location before they are compared, so neither `..`, an absolute path, nor a link leads outside. A file over the limit, 4 MiB by default, is not read.

## Interfaces

Direct sends to `persistence` and `files`; the state is bytes, not a format. A guest uses `bus::load_state` and `bus::save_state`, or `bones.load_state` and `bones.save_state` in Lua. A native module has the same two on `Registry`. The builder calls that set the folder, the read-only mode, and the granted root are in the [user guide](../../user-guide/app/saved-state.md).

## Failure cases

| What fails                                               | What happens                                                          |
| -------------------------------------------------------- | --------------------------------------------------------------------- |
| Writing fails: full disk, no rights                      | The log names the part and the reason, and the caller gets the reason |
| The saved file cannot be read                            | The same                                                              |
| Nothing was saved                                        | An empty state                                                        |
| A file outside the folder, missing, or too large         | An empty reply                                                        |
| The application does not let the guest use `persistence` | `UnknownEndpoint`                                                     |
| No folder was granted for `files`                        | `UnknownEndpoint`                                                     |

## Limits

- One block of bytes per part, without keys or versions. A part that changes its format must recognise the old one.
- Reading and writing happen on the frame thread, so state should be small.
- `files` only reads. It neither lists folders nor writes.
