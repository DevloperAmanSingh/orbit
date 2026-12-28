import { mkdirSync, rmSync } from "node:fs";
import { createServer } from "node:net";
import { homedir } from "node:os";
import { join } from "node:path";
import { openSession } from "./session";
import { command } from "./workspace";

process.umask(0o077);
const dir = process.env.ORBIT_HOME || join(homedir(), ".orbit");
mkdirSync(dir, { recursive: true, mode: 0o700 });
const path = join(dir, "daemon.sock");
const session = await openSession(join(dir, "workspace.sqlite"));

// One newline-delimited JSON command per local connection.
const server = createServer(socket => {
  socket.setTimeout(5000, () => socket.destroy());
  socket.on("error", () => socket.destroy());
  socket.setEncoding("utf8");
  let buffer = "";
  socket.on("data", async chunk => {
    buffer += chunk;
    if (buffer.length > 16384) return socket.destroy();
    if (!buffer.includes("\n")) return;
    socket.pause();
    try {
      const bots = await command(session, JSON.parse(buffer));
      socket.end(JSON.stringify({ bots }) + "\n");
    } catch {
      socket.end('{"error":"Command failed"}\n');
    }
  });
});
server.listen(path, () => console.log("Orbit ready", path));
for (const signal of ["SIGINT", "SIGTERM"]) {
  process.on(signal, async () => {
    server.close();
    rmSync(path, { force: true });
    await session.close();
    process.exit(0);
  });
}
