# AI support from TypeScript

This page shows how a Node.js program, such as a VS Code extension or a build script, installs instructions for AI agents without a **bones** application. What a plugin is and what the user gets is explained in [AI support](setup.md).

**Package:** [`@bones-engine/lib-ai`](https://www.npmjs.com/package/@bones-engine/lib-ai) · **Needs:** Node.js 22 or newer

## The idea

The package is the same library that a **bones** application uses, compiled to WebAssembly. So both understand the same plugins, and either can update or remove what the other installed. It has no other dependencies and brings its own types.

You give each call two things: the setup, which says which plugins you ship and which folder the user works in, and the request, which says what to do.

## Try it

```sh
npm install @bones-engine/lib-ai
```

You need a plugin to install. The smallest is a folder with two files:

```text
my-app/
├── plugin.json              { "name": "my-app", "version": "1.0.0", "description": "Work with My App." }
└── skills/my-app/SKILL.md   what an agent should know
```

Install it into a folder:

<!-- generated: snippet crates/bones-engine-lib-ai/npm/test/guide.ts#install -->

```ts
import { createLibAi } from "@bones-engine/lib-ai";

export async function install(pluginFolder: string, folder: string): Promise<void> {
  const ai = await createLibAi();
  const setup = { plugins: [pluginFolder], workspace: folder };

  const answer = ai.perform(setup, {
    tag: "install",
    val: {
      plugins: ["my-app"],
      targets: [{ tag: "workspace" }],
      method: "copy",
      overwriteEdited: false,
    },
  });

  if (answer.tag === "error") throw new Error(answer.val);
  if (answer.tag === "changed") {
    for (const { plugin, skills, error } of answer.val) {
      console.log(plugin, error ?? skills); // my-app [ { name: 'my-app', action: 'installed' } ]
    }
  }
}
```

<!-- /generated -->

The folder now has the skill in `.ai/skills/my-app/`, and an `AGENTS.md` that points to it.

## How to

### Install into the user's AI tools

Use a tool as the target instead of the folder: `{ tag: "tool", val: "claude" }`. Ask first which tools the user has:

<!-- generated: snippet crates/bones-engine-lib-ai/npm/test/guide.ts#describe -->

```ts
const answer = ai.perform(setup, { tag: "describe" });
const tools = answer.tag === "description" ? answer.val.tools : [];
const present = tools.filter((tool) => tool.present).map((tool) => tool.name);
```

<!-- /generated -->

### Offer an update

<!-- generated: snippet crates/bones-engine-lib-ai/npm/test/guide.ts#inspect -->

```ts
const answer = ai.perform(setup, { tag: "inspect", val: {} });
const offerUpdate =
  answer.tag === "installed" &&
  answer.val.some(({ skills }) => skills.some(({ state }) => state.tag === "outdated"));
```

<!-- /generated -->

The same `install` request then updates what is there. It keeps what the user edited, unless you set `overwriteEdited`.

### Leave a note for agents

<!-- generated: snippet crates/bones-engine-lib-ai/npm/test/guide.ts#section -->

```ts
const file = `${folder}/AGENTS.md`;
ai.setSection(file, {
  id: "my-app-review",
  lifetime: "temporary",
  text: "A review is open in My App. Read `.my-app/review.md` first.",
});

// when the review is closed
ai.removeSection(file, "my-app-review");
```

<!-- /generated -->

The rest of the file stays as it is.

### Handle errors

`perform` does not throw when a request cannot be done. It answers with `error` when the whole request failed, and puts an `error` into the entry of each target that failed. `readSections`, `setSection`, and `removeSection` do throw.

### Choose where files go

`createLibAi` takes three options:

| Option       | Does                                                                                     | Default                |
| ------------ | ---------------------------------------------------------------------------------------- | ---------------------- |
| `homeDir`    | where the folders of the AI tools are looked for; set it in tests                        | the user's home folder |
| `allowLinks` | `false` refuses the method `link`, for an environment that must not contain folder links | `true`                 |
| `host`       | your own access to files, in place of Node's                                             | `createNodeHost()`     |

A host can add to the one for Node. This one says what it writes:

<!-- generated: snippet crates/bones-engine-lib-ai/npm/test/guide.ts#host -->

```ts
const files = createNodeHost();
const host: Host = {
  ...files,
  writeBytes(path, content) {
    console.log(`writes ${path}`);
    files.writeBytes(path, content);
  },
};
```

<!-- /generated -->

A host that fails must throw `{ kind, message }`, with the kind `not-found`, `already-exists`, `unsupported`, or `io`. An ordinary `Error` ends the call as a crash.

## Reference

[AI requests](../reference/ai-requests.md) lists the requests and answers. In TypeScript, `action` is the `tag` of the request, its fields are in `val`, and a state is an object such as `{ tag: "outdated" }`. `performJson` takes and returns the JSON of that page instead.

## Limits

- It runs in Node.js, not in a browser, unless you write a host that offers the files.
- All calls but `createLibAi` finish before they return, so a large installation holds up your program for that time.

## Go deeper

- [AI setup design](../../developer-guide/design/ai-setup.md): how it decides what is outdated, edited, or not its own.
- [The package](../../../crates/bones-engine-lib-ai/npm/README.md): building and testing it.
