"""Films real terminals, all within the life of one same real code.

usage: python3 scripts/film/record.py <start: seconds since 1970, a multiple of 30> [take...]

Each terminal is a real shell in a pty, with the demo vault of the site. Keys are sent at times
relative to the birth of the code. What comes back is kept byte for byte, with its time, in
out/takes/. The clipboard of the Mac is left alone: see pasteboard.m. So is its screen: the one
that `tofa scan` reads is out/screen.png, a picture of the film itself.
"""
import base64
import fcntl
import json
import os
import pathlib
import pty
import random
import select
import shutil
import struct
import subprocess
import sys
import termios
import threading
import time

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
OUT = HERE.parents[1] / "out"
HOME = OUT / "home"
TAKES = OUT / "takes"
SCREEN = OUT / "screen.png"
NEW_VAULT = HOME / "new-vault.enc"
PASTEBOARD = OUT / "pasteboard.dylib"
TOFA = ROOT / "target/release/tofa"
PASSPHRASE = "winkwink"
T0 = float(sys.argv[1])
WANTED = sys.argv[2:]

ZSHRC = f"""
tofa() {{ DYLD_INSERT_LIBRARIES={PASTEBOARD} {TOFA} "$@" }}
PS1=$'%{{\\e[38;2;122;118;144m%}}~ %{{\\e[38;2;184;158;255m%}}❯%{{\\e[0m%}} '
PS2=$'%{{\\e[38;2;122;118;144m%}}>%{{\\e[0m%}} '
unsetopt PROMPT_SP PROMPT_CR
bindkey -e
"""


# What TOFA asks macOS for a picture of the first display. There is no second one.
SCREENCAPTURE = f"""#!/bin/sh
[ "$5" = 1 ] && sleep 0.3 && cp '{SCREEN}' "$6"
"""


def prepare():
    """A home of its own for the shells: the demo vault, and an empty one."""
    if not TOFA.exists():
        sys.exit("Build the command first: cargo build --release -p tofa")
    vault = HOME / "Library/Application Support/tofa/vault.enc"
    vault.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(ROOT / "landing/public/demo-vault.enc", vault)
    vault.chmod(0o600)
    NEW_VAULT.unlink(missing_ok=True)
    subprocess.run([TOFA, "--vault", NEW_VAULT, "init"], check=True, env={"TOFA_PASSPHRASE": PASSPHRASE}, stderr=subprocess.DEVNULL)
    (HOME / ".zshrc").write_text(ZSHRC)
    (HOME / "bin").mkdir(exist_ok=True)
    (HOME / "bin/screencapture").write_text(SCREENCAPTURE)
    (HOME / "bin/screencapture").chmod(0o755)
    TAKES.mkdir(exist_ok=True)
    source = HERE / "pasteboard.m"
    subprocess.run(["clang", "-dynamiclib", "-fobjc-arc", "-framework", "AppKit", "-o", PASTEBOARD, source], check=True)


def typed(text, at, pace, seed):
    """Keys one after the other, with the small irregularities of a hand. Gives them, and the end."""
    hand, keys = random.Random(seed), []
    for char in text:
        keys.append((at, char))
        at += pace * hand.uniform(0.6, 1.4)
    return keys, at


class Take(threading.Thread):
    """One terminal: its size, the keys that it receives, and the second when it stops."""

    def __init__(self, name, cols, rows, keys, until, **env):
        super().__init__(name=name)
        self.cols, self.rows, self.until, self.env = cols, rows, until, env
        self.keys = sorted(keys, key=lambda key: key[0])
        self.chunks = []

    def run(self):
        pid, fd = pty.fork()
        if pid == 0:
            os.chdir(HOME)
            os.execve("/bin/zsh", ["zsh", "-i"], {
                "HOME": str(HOME), "ZDOTDIR": str(HOME), "TERM": "xterm-256color", "COLORTERM": "truecolor",
                "LANG": "en_US.UTF-8", "PATH": f"{HOME}/bin:/usr/bin:/bin", **self.env,
            })
        fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", self.rows, self.cols, 0, 0))
        while (now := time.time() - T0) < self.until:
            while self.keys and self.keys[0][0] <= now:
                os.write(fd, self.keys.pop(0)[1].encode())
            wait = min(0.01, max(0.0, self.keys[0][0] - now)) if self.keys else 0.01
            if select.select([fd], [], [], wait)[0]:
                try:
                    data = os.read(fd, 65536)
                except OSError:
                    break
                self.chunks.append((round(time.time() - T0, 4), base64.b64encode(data).decode()))
        os.kill(pid, 9)
        os.waitpid(pid, 0)
        take = {"cols": self.cols, "rows": self.rows, "t0": T0, "chunks": self.chunks}
        (TAKES / f"{self.name}.json").write_text(json.dumps(take))


# 0. The first scan: an empty vault, and a screen that shows one QR code.
command, end = typed("tofa scan", 0.5, 0.075, 1)
secret, _ = typed(PASSPHRASE, end + 0.8, 0.05, 2)
scan = [*command, (end + 0.15, "\r"), *secret, (end + 1.35, "\r")]

# 1. In the shell: one command, and the code is copied.
command, end = typed("tofa code github --copy", 1.55, 0.045, 3)
secret, _ = typed(PASSPHRASE, end + 0.3, 0.045, 4)
shell = [*command, (end + 0.1, "\r"), *secret, (end + 0.78, "\r")]

# 2. The interface: unlock, move, find, open, copy, and stay.
command, end = typed("tofa", 8.2, 0.06, 6)
secret, _ = typed(PASSPHRASE, end + 0.75, 0.07, 7)
search, _ = typed("git", 13.3, 0.12, 8)
moves = [(11.0, "j"), (11.25, "j"), (11.5, "j"), (11.75, "j"), (12.25, "k"), (12.5, "k"), (12.75, "k")]
tui = [*command, (end + 0.1, "\r"), *secret, (end + 1.45, "\r"), *moves,
       (13.0, "/"), *search, (14.2, "\r"), (15.0, " "), (17.0, "y")]

# 3. The same code, watched. It starts a little before a second, to tick with the clock.
command, end = typed("tofa code github --watch", 6.0, 0.05, 9)
secret, _ = typed(PASSPHRASE, end + 0.6, 0.05, 10)
watch = [*command, (end + 0.12, "\r"), *secret, (int(end + 2) - 0.13, "\r")]

prepare()
takes = [
    Take("scan", 60, 8, scan, 6.0, TOFA_VAULT=str(NEW_VAULT)),
    Take("shell", 50, 11, shell, 5.5),
    Take("tui", 72, 22, tui, 40.0),
    Take("watch", 56, 7, watch, 40.0),
]
takes = [take for take in takes if not WANTED or take.name in WANTED]
wait = T0 - time.time() - 1.5
if wait < 0:
    sys.exit("This code is already born: node scripts/film/moments.mjs lists the next ones.")
print(f"Filming in {wait:.0f} s, for {max(take.until for take in takes) + 1.5:.0f} s.", flush=True)
time.sleep(wait)
for take in takes:
    take.start()
for take in takes:
    take.join()
