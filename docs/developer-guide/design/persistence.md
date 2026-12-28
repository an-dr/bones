# Persistence design

This page describes the two storage endpoints of the kernel: `persistence`, which keeps each part's own bytes, and `files`, which reads from one folder the application grants. Using them is described in the [user guide](../../user-guide/app/saved-state.md).

Decision: [ADR-078](../architecture/adr/ADR-078-a-kernel-optional-native-modules-and-one-public-facade.md).

## Purpose

A guest has no file access, and every part may need to remember something. One trusted endpoint does it for all, so no guest needs access to a folder and no module writes files of its own. `persistence` is in every composition, so a part can rely on it.

## Behaviour

### Saved state

- Saving is a message, `persistence/save`, with any bytes. They replace what the sender saved before. The file is named after the sender, which the bus stamps, so a part can reach only its own state.
- Loading is a direct send with an empty payload. The reply is the saved bytes, or empty when there are none.
- Every part can load while it starts: both endpoints are registered before the first module.
- An application can make the store read-only: loading works, and saves are ignored.

The folder is `states` beside the executable unless the application chooses one. An installed application should choose one outside its version folder, or its state stays with the old version.

### Granted files

`files` exists only when the application grants a folder. A direct send with a relative path returns the file's bytes. Both the folder and the target are resolved to their real location before they are compared, so neither `..`, an absolute path, nor a link leads outside. A file over the limit, 4 MiB by default, is not read.

## Interfaces

The topic `persistence/save` and direct sends to `persistence` and `files`; their payloads are bytes, not a format. The builder calls that set the folder, the read-only mode, and the granted root are in the [user guide](../../user-guide/app/saved-state.md).

## Failure cases

| What fails                                          | What happens                                                                                                   |
| --------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| Writing fails: full disk, no rights                 | The log names the part and the reason; the part does not learn of it, and its state is missing after a restart |
| Nothing was saved, or the saved file cannot be read | An empty reply; the two cannot be told apart                                                                   |
| A file outside the folder, missing, or too large    | An empty reply                                                                                                 |
| No folder was granted                               | `UnknownEndpoint`                                                                                              |

## Limits

- One block of bytes per part, without keys or versions. A part that changes its format must recognise the old one.
- Reading and writing happen on the frame thread, so state should be small.
- `files` only reads. It neither lists folders nor writes.
