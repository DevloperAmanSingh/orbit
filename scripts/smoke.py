"""Run the daemon twice in an isolated directory and exercise the desktop protocol."""
import json
import os
import socket
import subprocess
import tempfile
import time
from contextlib import contextmanager
from pathlib import Path


@contextmanager
def daemon(directory):
    path = str(Path(directory) / "daemon.sock")
    proc = subprocess.Popen(["bun", "apps/daemon/src/main.ts"], env={**os.environ, "ORBIT_HOME": directory})
    try:
        for _ in range(100):
            if proc.poll() is not None:
                raise RuntimeError("Daemon exited during startup")
            if Path(path).exists():
                break
            time.sleep(0.05)
        yield path
    finally:
        proc.terminate()
        proc.wait(timeout=8)


def request(path, **payload):
    with socket.socket(socket.AF_UNIX) as client:
        client.settimeout(3)
        client.connect(path)
        client.sendall(json.dumps(payload).encode() + b"\n")
        return json.loads(client.makefile().readline())["bots"]


with tempfile.TemporaryDirectory(dir="/tmp") as directory:
    with daemon(directory) as path:
        bot = request(path, op="create", name="Scout")[0]
        saved = request(path, op="draft", id=bot["id"], text="Hello 🌍")
        assert saved[0]["draft"] == "Hello 🌍"
    with daemon(directory) as path:
        assert request(path, op="list") == saved
