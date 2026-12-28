# OS

Desktop capabilities for sandboxed guests: clipboard, browser, native file dialogs and HTTPS fetch ([ADR-034](../../../../../docs/developer-guide/architecture/adr/ADR-034-os-capabilities-are-an-optional-module-splittable-per-capability.md)). The trusted side of the sandbox boundary — an extension asks over the bus and this module does the work.

**Using it:** [Desktop capabilities](../../../../../docs/user-guide/app/os.md) in the user guide.

- How requests are correlated, why answers arrive out of order, and the backend seam: [docs/developer-guide/design/os.md](../../../../../docs/developer-guide/design/os.md).
- Message field layouts: [wit/docs/wire-format.md](../../../../bones-engine-messages/wit/docs/wire-format.md).

Off by default: it pulls in a TLS stack and native dialogs a headless or game-only build has no use for. Enable the kernel's `os` feature, then `.os()` on the builder.
