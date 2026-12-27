// Minimal WASI Preview 2 stubs for Rust's wasm32-wasip2 stdlib imports.
// All real filesystem and environment access goes through `bones:lib-ai/host`.

const noopStream = {
  blockingWriteAndFlush() {},
  blockingFlush() {},
  checkWrite() {
    return 65536n;
  },
  write() {},
};

export const wasiImports = {
  "wasi:cli/environment": {
    getEnvironment: () => [],
    getArguments: () => [],
    initialCwd: () => undefined,
  },
  "wasi:cli/exit": {
    exit(code) {
      throw new Error(`wasm component exited: ${JSON.stringify(code)}`);
    },
    exitWithCode(code) {
      throw new Error(`wasm component exited with code ${code}`);
    },
  },
  "wasi:cli/stderr": { getStderr: () => noopStream },
  "wasi:cli/stdin": { getStdin: () => ({}) },
  "wasi:cli/stdout": { getStdout: () => noopStream },
  "wasi:cli/terminal-input": { TerminalInput: class {} },
  "wasi:cli/terminal-output": { TerminalOutput: class {} },
  "wasi:cli/terminal-stderr": { getTerminalStderr: () => undefined },
  "wasi:cli/terminal-stdin": { getTerminalStdin: () => undefined },
  "wasi:cli/terminal-stdout": { getTerminalStdout: () => undefined },
  "wasi:clocks/monotonic-clock": {
    now: () => 0n,
    resolution: () => 1n,
    subscribeInstant: () => ({}),
    subscribeDuration: () => ({}),
  },
  "wasi:io/error": { Error: class {} },
  "wasi:io/poll": { Pollable: class {}, poll: () => [] },
  "wasi:io/streams": { InputStream: class {}, OutputStream: class {} },
  "wasi:random/insecure-seed": { insecureSeed: () => [1n, 2n] },
};
