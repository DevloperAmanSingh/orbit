import { BACKGROUND_CONTEXT as context } from "@earendil-works/chord/context";
import { createModels } from "@earendil-works/pi-ai/models";
import { createRegistry, Harness } from "@earendil-works/pi-durable";
import { SqliteStorage } from "@earendil-works/pi-durable/storage/sqlite";
import { openDatabase } from "./storage";

export async function openSession(path: string) {
  const db = openDatabase(path);
  try {
    const storage = await SqliteStorage.open(db);
    const harness = await Harness.open(storage, {
      models: createModels(),
      registry: createRegistry(),
    }, context);
    const root = await harness.root(context);
    return { harness, root, close: () => harness.close(context) };
  } catch (error) {
    await db.close();
    throw error;
  }
}
