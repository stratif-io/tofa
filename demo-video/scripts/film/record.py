"""Films several terminals at once, all within the life of one same real code.

usage: python3 scripts/film/record.py <start: seconds since 1970, a multiple of 30>

Each terminal is a real shell in a pty, with the demo vault of the site. Keys are sent at times
relative to the birth of the code. What comes back is kept byte for byte, with its time, in
out/takes/. The clipboard of the Mac is left alone: see pasteboard.m.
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
PASTEBOARD = OUT / "pasteboard.dylib"
TOFA = ROOT / "target/release/tofa"
PASSPHRASE = "winkwink"
T0 = float(sys.argv[1])

ZSHRC = f"""
tofa() {{ DYLD_INSERT_LIBRARIES={PASTEBOARD} {TOFA} "$@" }}
PS1=$'%{{\\e[38;2;122;118;144m%}}~ %{{\\e[38;2;184;158;255m%}}❯%{{\\e[0m%}} '
PS2=$'%{{\\e[38;2;122;118;144m%}}>%{{\\e[0m%}} '
unsetopt PROMPT_SP PROMPT_CR
bindkey -e
"""


def prepare():
    """A home of its own for the shells, that holds nothing but the demo vault."""
    if not TOFA.exists():
        sys.exit("Build the command first: cargo build --release -p tofa")
    vault = HOME / "Library/Application Support/tofa/vault.enc"
    vault.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(ROOT / "landing/public/demo-vault.enc", vault)
    vault.chmod(0o600)
    (HOME / ".zshrc").write_text(ZSHRC)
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

    def __init__(self, name, cols, rows, keys, until):
        super().__init__(name=name)
        self.cols, self.rows, self.until = cols, rows, until
        self.keys = sorted(keys, key=lambda key: key[0])
        self.chunks = []

    def run(self):
        pid, fd = pty.fork()
        if pid == 0:
            os.chdir(HOME)
            os.execve("/bin/zsh", ["zsh", "-i"], {
                "HOME": str(HOME), "ZDOTDIR": str(HOME), "TERM": "xterm-256color", "COLORTERM": "truecolor",
                "LANG": "en_US.UTF-8", "PATH": "/usr/bin:/bin",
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


# 1. In the shell: one command, the code is copied; then the same inside another command.
command, end = typed("tofa code github --copy", 1.55, 0.045, 3)
secret, _ = typed(PASSPHRASE, end + 0.3, 0.045, 4)
script = [(5.6, "aws sts get-session-token \\\r"), (5.85, "  --serial-number $MFA_DEVICE \\\r"), (6.1, "  --token-code ")]
script += typed("$(tofa code aws --raw)", 6.2, 0.042, 5)[0]
shell = [*command, (end + 0.1, "\r"), *secret, (end + 0.78, "\r"), *script]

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
takes = [Take("shell", 50, 11, shell, 12.0), Take("tui", 72, 22, tui, 40.0), Take("watch", 56, 7, watch, 40.0)]
wait = T0 - time.time() - 1.5
if wait < 0:
    sys.exit("This code is already born: node scripts/film/moments.mjs lists the next ones.")
print(f"Filming in {wait:.0f} s, for 42 s.", flush=True)
time.sleep(wait)
for take in takes:
    take.start()
for take in takes:
    take.join()
