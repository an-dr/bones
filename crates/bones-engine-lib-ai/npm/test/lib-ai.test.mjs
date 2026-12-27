import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";

import { createLibAi } from "../dist/index.mjs";

function makeFixture() {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "bones-lib-ai-wasm-"));
  const pluginDir = path.join(root, "plugin");
  const skillDir = path.join(pluginDir, "skills", "demo-skill");
  const homeDir = path.join(root, "home");
  const workspaceDir = path.join(root, "workspace");

  fs.mkdirSync(skillDir, { recursive: true });
  fs.mkdirSync(path.join(homeDir, ".claude"), { recursive: true });
  fs.mkdirSync(path.join(homeDir, ".codex"), { recursive: true });
  fs.mkdirSync(workspaceDir, { recursive: true });

  fs.writeFileSync(
    path.join(pluginDir, "plugin.json"),
    JSON.stringify({
      name: "demo",
      version: "1.0.0",
      description: "Demo plugin",
    }),
  );
  fs.writeFileSync(
    path.join(pluginDir, "instructions.md"),
    "Always read the demo rules first.\n",
  );
  fs.writeFileSync(
    path.join(pluginDir, "mcp.json"),
    JSON.stringify({
      mcpServers: {
        demoTool: { type: "stdio", command: "demo-mcp", args: ["--serve"] },
      },
    }),
  );
  fs.writeFileSync(
    path.join(skillDir, "SKILL.md"),
    "---\nname: demo-skill\ndescription: A demo skill.\n---\nBody\n",
  );

  return {
    root,
    pluginDir,
    skillDir,
    homeDir,
    workspaceDir,
    config: {
      plugins: [pluginDir],
      home: homeDir,
      workspace: workspaceDir,
    },
    cleanup() {
      fs.rmSync(root, { recursive: true, force: true });
    },
  };
}

test("describe, install (copy), inspect, edited protection, and uninstall across tools and workspace", async () => {
  const fx = makeFixture();
  try {
    const ai = await createLibAi();

    const descRes = ai.perform(fx.config, { tag: "describe" });
    assert.equal(descRes.tag, "description");
    assert.equal(descRes.val.plugins.length, 1);
    assert.equal(descRes.val.plugins[0].name, "demo");
    assert.ok(descRes.val.tools.some((t) => t.id === "claude" && t.present));
    assert.ok(descRes.val.tools.some((t) => t.id === "codex" && t.present));
    assert.ok(descRes.val.tools.some((t) => t.id === "copilot" && !t.present));

    // Install into Claude Code (JSON MCP), Codex (TOML MCP), and workspace.
    const installRes = ai.perform(fx.config, {
      tag: "install",
      val: {
        plugins: ["demo"],
        targets: [
          { tag: "tool", val: "claude" },
          { tag: "tool", val: "codex" },
          { tag: "workspace" },
        ],
        method: "copy",
        overwriteEdited: false,
      },
    });
    assert.equal(installRes.tag, "changed");
    assert.equal(installRes.val.length, 3);
    for (const outcome of installRes.val) {
      assert.equal(outcome.error, undefined);
      assert.equal(outcome.skills[0].action, "installed");
    }
    assert.equal(installRes.val[0].servers[0].action, "installed");
    assert.equal(installRes.val[1].servers[0].action, "installed");

    // Inspect reports current everywhere.
    const inspectRes = ai.perform(fx.config, {
      tag: "inspect",
      val: { plugins: undefined, targets: undefined },
    });
    assert.equal(inspectRes.tag, "installed");
    for (const outcome of inspectRes.val) {
      assert.equal(outcome.skills[0].state.tag, "current");
    }

    // Edit the installed copy in Claude Code and verify it is protected.
    const installedSkillMd = path.join(
      fx.homeDir,
      ".claude",
      "skills",
      "demo-skill",
      "SKILL.md",
    );
    fs.appendFileSync(installedSkillMd, "\nUser local edit\n");

    const keptRes = ai.perform(fx.config, {
      tag: "install",
      val: {
        plugins: ["demo"],
        targets: [{ tag: "tool", val: "claude" }],
        method: "copy",
        overwriteEdited: false,
      },
    });
    assert.equal(keptRes.tag, "changed");
    assert.equal(keptRes.val[0].skills[0].action, "kept-edited");

    // Uninstall with removeEdited: true cleans up everything.
    const uninstallRes = ai.perform(fx.config, {
      tag: "uninstall",
      val: {
        plugins: ["demo"],
        targets: [
          { tag: "tool", val: "claude" },
          { tag: "tool", val: "codex" },
          { tag: "workspace" },
        ],
        removeEdited: true,
      },
    });
    assert.equal(uninstallRes.tag, "changed");
    for (const outcome of uninstallRes.val) {
      assert.equal(outcome.error, undefined);
      assert.equal(outcome.skills[0].action, "removed");
    }
  } finally {
    fx.cleanup();
  }
});

test("folder links work when supported and report unsupported when disabled", async () => {
  const fx = makeFixture();
  try {
    const aiWithLinks = await createLibAi({ allowLinks: true });
    const linkRes = aiWithLinks.perform(fx.config, {
      tag: "install",
      val: {
        plugins: ["demo"],
        targets: [{ tag: "tool", val: "claude" }],
        method: "link",
        overwriteEdited: false,
      },
    });
    assert.equal(linkRes.tag, "changed");
    assert.equal(linkRes.val[0].error, undefined);
    assert.equal(linkRes.val[0].skills[0].action, "installed");

    const installedLink = path.join(
      fx.homeDir,
      ".claude",
      "skills",
      "demo-skill",
    );
    assert.equal(fs.lstatSync(installedLink).isSymbolicLink(), true);

    // Uninstall leaves source skill intact.
    aiWithLinks.perform(fx.config, {
      tag: "uninstall",
      val: {
        plugins: ["demo"],
        targets: [{ tag: "tool", val: "claude" }],
        removeEdited: false,
      },
    });
    assert.equal(fs.existsSync(fx.skillDir), true);

    // Host without link capability reports unsupported cleanly while copy works.
    const aiNoLinks = await createLibAi({ allowLinks: false });
    const denied = aiNoLinks.perform(fx.config, {
      tag: "install",
      val: {
        plugins: ["demo"],
        targets: [{ tag: "tool", val: "claude" }],
        method: "link",
        overwriteEdited: false,
      },
    });
    assert.equal(denied.tag, "changed");
    assert.match(denied.val[0].error ?? "", /not supported/i);

    const copied = aiNoLinks.perform(fx.config, {
      tag: "install",
      val: {
        plugins: ["demo"],
        targets: [{ tag: "tool", val: "claude" }],
        method: "copy",
        overwriteEdited: false,
      },
    });
    assert.equal(copied.tag, "changed");
    assert.equal(copied.val[0].error, undefined);
    assert.equal(copied.val[0].skills[0].action, "installed");

    // Requesting a link over an existing copy when allowLinks is false must
    // fail cleanly without deleting the installed copy.
    const linkOverCopy = aiNoLinks.perform(fx.config, {
      tag: "install",
      val: {
        plugins: ["demo"],
        targets: [{ tag: "tool", val: "claude" }],
        method: "link",
        overwriteEdited: false,
      },
    });
    assert.equal(linkOverCopy.tag, "changed");
    assert.match(linkOverCopy.val[0].error ?? "", /not supported/i);
    assert.equal(fs.existsSync(installedLink), true);
  } finally {
    fx.cleanup();
  }
});

test("sections, health check, and performJson work through WASM", async () => {
  const fx = makeFixture();
  try {
    const ai = await createLibAi();
    const agentsPath = path.join(fx.workspaceDir, "AGENTS.md");

    assert.equal(
      ai.setSection(agentsPath, {
        id: "temp-note",
        lifetime: "temporary",
        text: "Review in progress.",
      }),
      "installed",
    );

    const sections = ai.readSections(agentsPath);
    assert.equal(sections.length, 1);
    assert.equal(sections[0].id, "temp-note");
    assert.equal(sections[0].lifetime, "temporary");

    const checkRes = ai.perform(fx.config, { tag: "check" });
    assert.equal(checkRes.tag, "findings");
    assert.ok(
      checkRes.val.some(
        (f) => f.kind === "leftover-section" && f.section === "temp-note",
      ),
    );

    assert.equal(ai.removeSection(agentsPath, "temp-note"), "removed");
    assert.equal(fs.existsSync(agentsPath), false);

    const jsonOut = JSON.parse(
      ai.performJson(fx.config, JSON.stringify({ action: "describe" })),
    );
    assert.equal(jsonOut.description.plugins[0].name, "demo");
  } finally {
    fx.cleanup();
  }
});
