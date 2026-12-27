import { createLibAi, type LibAi, type Request, type Response } from "../dist/index.mjs";

async function checkTypes() {
  const ai: LibAi = await createLibAi({ allowLinks: false });
  const req: Request = {
    tag: "install",
    val: {
      plugins: ["demo"],
      targets: [{ tag: "tool", val: "claude" }, { tag: "workspace" }],
      method: "copy",
      overwriteEdited: false,
    },
  };
  const res: Response = ai.perform(
    { plugins: ["/tmp/plugin"], home: "/tmp/home", workspace: "/tmp/ws" },
    req,
  );
  if (res.tag === "changed") {
    const _firstAction = res.val[0]?.skills[0]?.action;
    void _firstAction;
  }
}

void checkTypes;
