# `@bones-engine/lib-ai`

Installs the instructions that your product ships for AI agents: skills, MCP servers, and sections of `AGENTS.md`, in Claude Code, Codex, GitHub Copilot CLI, Antigravity, DeepSeek Harness, or one folder. It is [`bones-engine-lib-ai`](https://github.com/an-dr/bones/tree/main/crates/bones-engine-lib-ai) compiled to WebAssembly, with TypeScript types and no other dependencies.

```sh
npm install @bones-engine/lib-ai
```

```ts
import { createLibAi } from "@bones-engine/lib-ai";

const ai = await createLibAi();
const answer = ai.perform(
  { plugins: ["/path/to/my-app"], workspace: "/path/to/folder" },
  {
    tag: "install",
    val: {
      plugins: ["my-app"],
      targets: [{ tag: "tool", val: "claude" }, { tag: "workspace" }],
      method: "copy",
      overwriteEdited: false,
    },
  },
);
if (answer.tag === "error") throw new Error(answer.val);
```

It needs Node.js 22 or newer. The [guide](https://github.com/an-dr/bones/blob/main/docs/user-guide/ai/typescript.md) shows how to choose tools, offer updates, handle errors, and bring your own file access; the [reference](https://github.com/an-dr/bones/blob/main/docs/user-guide/reference/ai-requests.md) lists every request and answer.

## Building and testing from source

Requires Rust with the `wasm32-wasip2` target and Node.js 22+:

```sh
npm ci
npm run build
npm test
npm run typecheck
```
