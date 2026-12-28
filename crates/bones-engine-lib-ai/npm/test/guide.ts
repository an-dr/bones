// Snippets of Docs: AI support from TypeScript. `npm run typecheck` compiles
// them; `cargo xtask guide` copies each region into the page.

import type { ChangedOutcome, Host, LibAi, SetupConfig } from "@bones-engine/lib-ai";
import { createNodeHost } from "@bones-engine/lib-ai";

// guide: install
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
// guide: end

export function tools(ai: LibAi, setup: SetupConfig): string[] {
  // guide: describe
  const answer = ai.perform(setup, { tag: "describe" });
  const tools = answer.tag === "description" ? answer.val.tools : [];
  const present = tools.filter((tool) => tool.present).map((tool) => tool.name);
  // guide: end
  return present;
}

export function outdated(ai: LibAi, setup: SetupConfig): boolean {
  // guide: inspect
  const answer = ai.perform(setup, { tag: "inspect", val: {} });
  const offerUpdate =
    answer.tag === "installed" &&
    answer.val.some(({ skills }) => skills.some(({ state }) => state.tag === "outdated"));
  // guide: end
  return offerUpdate;
}

export function section(ai: LibAi, folder: string): void {
  // guide: section
  const file = `${folder}/AGENTS.md`;
  ai.setSection(file, {
    id: "my-app-review",
    lifetime: "temporary",
    text: "A review is open in My App. Read `.my-app/review.md` first.",
  });

  // when the review is closed
  ai.removeSection(file, "my-app-review");
  // guide: end
}

export function customHost(): Host {
  // guide: host
  const files = createNodeHost();
  const host: Host = {
    ...files,
    writeBytes(path, content) {
      console.log(`writes ${path}`);
      files.writeBytes(path, content);
    },
  };
  // guide: end
  return host;
}

export type Outcome = ChangedOutcome;
