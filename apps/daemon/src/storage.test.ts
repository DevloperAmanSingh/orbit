import { test, expect } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { BACKGROUND_CONTEXT as context } from "@earendil-works/chord/context";
import { defineDoc } from "@earendil-works/pi-durable";
import { openSession } from "./session";
import { openDatabase } from "./storage";

test("Pi restores conversation data after a fresh open", async () => {
  const dir = mkdtempSync(join(tmpdir(), "orbit-"));
  const path = join(dir, "test.sqlite");
  const notes = defineDoc<{ value: string }>({
    kind: "test.notes", version: 1, scope: "conversation", history: "latest",
    fork: "initial", initial: () => ({ value: "" }), checkpointWhen: () => false,
  });
  try {
    const first = await openSession(path);
    await first.root.commit(async tx => {
      (await tx.doc(notes, first.root.id)).value = "remember this";
    }, context);
    await first.close();
    const next = await openSession(path);
    expect(await next.harness.snapshot(notes, next.root.id, context)).toEqual({ value: "remember this" });
    await next.close();
  } finally {
    rmSync(dir, { recursive: true });
  }
});

test("an unrelated read waits for rollback", async () => {
  const db = openDatabase(":memory:");
  await db.exec("CREATE TABLE notes(value TEXT)");
  const write = db.transaction(async tx => {
    await tx.run("INSERT INTO notes VALUES (?)", "partial");
    await Bun.sleep(5);
    throw new Error("cancel");
  });
  const read = db.all("SELECT * FROM notes");
  await expect(write).rejects.toThrow("cancel");
  expect(await read).toEqual([]);
  await db.close();
});
