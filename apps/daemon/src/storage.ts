import { Database } from "bun:sqlite";
import type { SqliteDatabase, SqliteExecutor, SqliteValue } from "@earendil-works/pi-durable/storage/sqlite";

type Schedule = <T>(op: () => T | Promise<T>) => Promise<T>;

function executor(db: Database, schedule: Schedule): SqliteExecutor {
  return {
    exec: sql => schedule(() => { db.exec(sql); }),
    run: (sql, ...args) => schedule(() => { db.query(sql).run(...args); }),
    runCounted: (sql, ...args) => schedule(() => db.query(sql).run(...args).changes),
    get: <T extends object>(sql: string, ...args: SqliteValue[]) =>
      schedule(() => db.query<T, SqliteValue[]>(sql).get(...args) ?? undefined),
    all: <T extends object>(sql: string, ...args: SqliteValue[]) =>
      schedule(() => db.query<T, SqliteValue[]>(sql).all(...args)),
  };
}

export function openDatabase(path: string): SqliteDatabase {
  const db = new Database(path, { create: true, strict: true });
  db.exec("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON; PRAGMA busy_timeout=5000");

  // Bun transactions are synchronous. Keep other callers queued across Pi's awaits.
  let tail = Promise.resolve();
  const queue: Schedule = op => {
    const result = tail.then(op);
    tail = result.then(() => {}, () => {});
    return result;
  };
  return {
    ...executor(db, queue),
    close: () => queue(() => db.close()),
    transaction: fn => queue(async () => {
      db.exec("BEGIN IMMEDIATE");
      let active = true;
      const tx = executor(db, async op => {
        if (!active) throw new Error("Transaction has ended");
        return op();
      });
      try {
        const result = await fn(tx);
        db.exec("COMMIT");
        return result;
      } catch (error) {
        try { db.exec("ROLLBACK"); }
        catch (rollback) { throw new AggregateError([error, rollback]); }
        throw error;
      } finally {
        active = false;
      }
    }),
  };
}
