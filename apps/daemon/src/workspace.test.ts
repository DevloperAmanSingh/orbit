import { expect, test } from "bun:test";
import { openSession } from "./session";
import { command } from "./workspace";

test("drafts belong to the selected bot", async () => {
  const session = await openSession(":memory:");
  try {
    const [bot] = await command(session, { op: "create", name: "Scout" });
    const bots = await command(session, { op: "draft", id: bot!.id, text: "Look up Rune" });
    expect(bots[0]?.draft).toBe("Look up Rune");
    expect(bots[1]?.draft).toBe("");
    await expect(command(session, { op: "create", name: " " })).rejects.toThrow();
    expect(await command(session, { op: "list" })).toEqual(bots);
  } finally {
    await session.close();
  }
});
