import { BACKGROUND_CONTEXT as context } from "@earendil-works/chord/context";
import { defineDoc } from "@earendil-works/pi-durable";
import type { openSession } from "./session";

type Bot = { id: string; name: string; draft: string };
const workspace = defineDoc<{ bots: Bot[] }>({
  kind: "orbit.workspace", version: 1, scope: "session",
  initial: () => ({
    bots: ["Inbox Manager", "Research Assistant", "Code Reviewer"].map(name => ({
      id: crypto.randomUUID(), name, draft: "",
    })),
  }),
  checkpointWhen: () => true,
});

export function command(session: Awaited<ReturnType<typeof openSession>>, input: unknown) {
  if (!input || typeof input !== "object" || !("op" in input)) throw Error("Invalid command");
  return session.harness.commit(async tx => {
    const { bots } = await tx.doc(workspace);
    switch (input.op) {
      case "list": break;
      case "create": {
        const name = "name" in input && typeof input.name === "string" && input.name.trim();
        if (!name || name.length > 40) throw Error("Invalid name");
        bots.unshift({ id: crypto.randomUUID(), name, draft: "" });
        break;
      }
      case "draft": {
        const bot = bots.find(b => "id" in input && b.id === input.id);
        if (!bot || !("text" in input) || typeof input.text !== "string" || input.text.length > 2000)
          throw Error("Invalid draft");
        bot.draft = input.text;
        break;
      }
      default: throw Error("Unknown operation");
    }
    return bots.map(({ id, name, draft }) => ({ id, name, draft }));
  }, context);
}
