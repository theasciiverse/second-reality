"""Checks Second Reality on any system, for the workflows: the start, the keys,
the part list, every part, the techniques, other window sizes, 24-bit and 256
colors and none, the end of the show, the ways to leave, and closing the
terminal while it plays, after which nothing may stay behind. The sound device
is opened but muted. Fails when something is not what it should be.

    python play-check.py PATH/TO/second-reality
    (pip install pyte ptyprocess; on Windows pyte pywinpty)
"""
import gc
import os
import re
import signal
import subprocess
import sys
import tempfile
import threading
import time

import pyte

WINDOWS = sys.platform == "win32"
sys.stdout.reconfigure(line_buffering=True, encoding="utf-8")
program = os.path.abspath(sys.argv[1])
home = tempfile.mkdtemp()
base = {k: v for k, v in os.environ.items()
        if not k.startswith(("VTE_", "TERM_PROGRAM", "KITTY_", "GHOSTTY_", "WT_", "TMUX", "NO_COLOR"))}
base.update(HOME=home, TERM="xterm-256color", COLORTERM="truecolor", LANG="C.UTF-8", RUST_LOG="debug")


class Show:
    count = 0

    def __init__(self, *args, cols=100, rows=30, **settings):
        Show.count += 1
        self.log = os.path.join(home, f"{Show.count}.log")
        self.screen = pyte.Screen(cols, rows)
        self.stream = pyte.Stream(self.screen)
        self.rest, self.raw = "", ""
        self.lock = threading.Lock()
        run = {k: v for k, v in dict(base, **settings).items() if v is not None}
        if WINDOWS:
            from winpty import PtyProcess
            script = os.path.join(home, f"{Show.count}.cmd")
            with open(script, "w") as file:
                file.write(f"@{subprocess.list2cmdline([program, *args])} 2>\"{self.log}\"\n@exit %errorlevel%\n")
            self.pty = PtyProcess.spawn(["cmd.exe", "/c", script], dimensions=(rows, cols), env=run)
        else:
            from ptyprocess import PtyProcessUnicode
            self.pty = PtyProcessUnicode.spawn(
                ["/bin/sh", "-c", 'log=$1; shift; exec "$@" 2>"$log"', "sh", self.log, program, *args],
                dimensions=(rows, cols), env=run)
        threading.Thread(target=self.read, args=(self.pty,), daemon=True).start()

    def read(self, pty):
        while True:
            try:
                text = pty.read(65536)
            except Exception:
                return
            for query, answer in (("\x1b[6n", "\x1b[1;1R"), ("\x1b[c", "\x1b[?62;22c")):
                if query in text:
                    pty.write(answer)
            self.raw = (self.raw + text)[-400000:]
            text = self.rest + text
            cut = text.rfind("\x1b")
            self.rest = ""
            if cut >= 0 and not re.match(r"\x1b(\[[0-9;:<>?=$ ]*[a-zA-Z~]|[^\[_\]P])", text[cut:]):
                text, self.rest = text[:cut], text[cut:]
            with self.lock:
                self.stream.feed(re.sub(r"\x1b\[([<>?=][0-9;]*u|\?[0-9;]*\$p|>[0-9;]*q)", "", text))

    def text(self):
        with self.lock:
            return "\n".join(self.screen.display)

    def filled(self):
        """Cells that show something: a character or a colored paper."""
        with self.lock:
            return sum(cell.data != " " or cell.bg != "default" and set(cell.bg) != {"0"}
                       for row in range(self.screen.lines)
                       for cell in (self.screen.buffer[row][col] for col in range(self.screen.columns)))

    def logged(self):
        if not os.path.exists(self.log):  # it has only just been started
            return ""
        with open(self.log, encoding="utf-8", errors="replace") as file:
            return file.read()

    def fail(self, what):
        print(self.text())
        print("".join(self.logged().splitlines(True)[-25:]))
        sys.exit(f"FAILED   {what}")

    def wait(self, what, seen, seconds=20):
        end = time.time() + seconds
        while time.time() < end:
            if seen():
                print(f"ok       {what}")
                return
            time.sleep(0.05)
        self.fail(what)

    def key(self, text):
        self.pty.write(text)

    def size(self, cols, rows):
        with self.lock:
            self.screen.resize(rows, cols)
            self.screen.reset()
        self.pty.setwinsize(rows, cols)
        self.wait(f"it hears of {cols}x{rows}", lambda: f"window {cols}x{rows}" in self.logged())

    def leaves(self, how):
        end = time.time() + 20
        while self.pty.isalive():
            if time.time() > end:
                self.fail(f"it does not leave: {how}")
            time.sleep(0.05)
        if self.pty.exitstatus != 0:
            self.fail(f"{how}: exit status {self.pty.exitstatus}")
        time.sleep(0.3)
        if not WINDOWS and not ("\x1b[?1049l" in self.raw and "\x1b[?25h" in self.raw):
            self.fail(f"{how}: the terminal is not given back")
        print(f"ok       {how}")


print("--- without a terminal")
out = subprocess.run([program], stdin=subprocess.DEVNULL, capture_output=True, text=True)
assert out.returncode == 1 and len(out.stderr.splitlines()) == 1 and "terminal" in out.stderr, out
print("ok       one line:", out.stderr.strip())
print("        ", subprocess.run([program, "--version"], capture_output=True, text=True, check=True).stdout.strip())

PARTS = ["Titles", "Ships", "Explosion", "Glass bodies", "Dot tunnel", "Circles", "Bars and troll",
         "Forest scroller", "Lens", "Rotozoomer", "Plasma", "Plasma cube", "Vector balls", "Mirror balls",
         "Sine field", "Jumping picture", "City", "End logo", "Credits", "End scroller", "Hidden part", "End"]
listed = subprocess.run([program, "--list"], capture_output=True, text=True, check=True).stdout
assert [line.split(None, 2)[2] for line in listed.splitlines()[:-1]] == PARTS, listed

print("--- the show, 100x30")
show = Show("--mute")
show.wait("the keys are named", lambda: "space pause" in show.text())
show.wait("the sound device is tried", lambda: "sound device open" in show.logged() or "no sound:" in show.logged())
print("        ", re.search(r"(sound device open.*|no sound:.*)", show.logged())[1])
show.wait("the first card", lambda: "P r o d u c t i o n" in show.text(), 30)
for number, name in enumerate(PARTS, 1):
    before = show.logged().count(f"part {name} at")
    show.key(f"{number}\r")
    show.wait(f"{number} starts {name}", lambda: show.logged().count(f"part {name} at") > before)
    if name != "Titles":
        show.wait("it shows something", lambda: show.filled() > 20)
show.key("17\r")
show.wait("the city", lambda: show.filled() > 1500)
show.key("t")
show.wait("t changes the technique", lambda: "look: City" in show.logged())
show.key("i")
show.wait("i says what it is", lambda: "City:" in show.text())
show.key(" ")
show.wait("space pauses", lambda: "paused" in show.text())
for cols, rows in ((80, 24), (160, 50), (30, 40), (15, 6), (100, 30)):
    show.size(cols, rows)
show.wait("the picture is back", lambda: show.filled() > 1500)
print(show.text())
show.key(" ")
show.wait("space goes on", lambda: "paused" not in show.text())
show.key("\t")
show.wait("Tab lists the parts", lambda: "Rotozoomer" in show.text())
show.key("\t")
for _ in range(100):  # a held key is not a closed terminal
    show.key("x")
    time.sleep(0.02)
time.sleep(2)
rates = [float(rate) for rate in re.findall(r"([\d.]+) pictures and", show.logged())]
print("         pictures a second:", rates[-8:])
show.key("q")
show.leaves("q leaves")

print("--- the end of the show, 80x24")
show = Show("--mute", "--part", "22", cols=80, rows=24)
show.wait("the list opens at the end", lambda: "the show is over" in show.logged(), 30)
show.key(" ")
show.wait("space shows it again", lambda: "part Titles at" in show.logged())
show.key("\x03")
show.leaves("Ctrl+C leaves")

print("--- colors")
for name, settings, yes, no, wanted in (
        ("24-bit", {}, r"38;2;", r"38;5;", "True"),
        ("256", {"COLORTERM": None}, r"38;5;", r"38;2;", "Palette"),
        ("none", {"NO_COLOR": "1"}, r"\x1b\[", r"[34]8;[25];", "None")):
    show = Show("--no-sound", "--part", "11", **settings)
    show.wait(f"{name}: a picture", lambda: show.filled() > 500)
    if f"colours {wanted}," not in show.logged():
        show.fail(f"{name}: other colors than asked for")
    # The console of Windows translates them on the way.
    if not WINDOWS and not (re.search(yes, show.raw) and not re.search(no, show.raw)):
        show.fail(f"{name}: other colors than asked for")
    show.key("q")
    show.leaves("q leaves")


def left_behind():
    """Whether a program of ours still runs."""
    if WINDOWS:
        name = os.path.basename(program)
        return name in subprocess.run(["tasklist", "/fi", f"imagename eq {name}"], capture_output=True, text=True).stdout
    found = subprocess.run(["ps", "-axo", "pid=,stat=,command="], capture_output=True, text=True).stdout
    return any(program in line and "play-check" not in line and not line.split()[1].startswith("Z")
               for line in found.splitlines())


def is_gone(what):
    end = time.time() + 5
    while left_behind():
        if time.time() > end:
            sys.exit(f"FAILED   {what}: it stayed behind")
        time.sleep(0.05)
    print(f"ok       {what}: nothing stays behind")


print("--- signals, and a terminal that is closed")
is_gone("so far")
if WINDOWS:
    show = Show("--mute", "--part", "2")
    show.wait("a picture", lambda: show.filled() > 100)
    assert left_behind(), "the check itself does not see the program"
    pty, show.pty = show.pty, None
    pty.close(force=False)
    del pty
    gc.collect()
    is_gone("closed while it plays")
else:
    for name in ("SIGTERM", "SIGHUP", "SIGINT"):
        show = Show("--mute", "--part", "2")
        show.wait("a picture", lambda: show.filled() > 100)
        os.kill(show.pty.pid, getattr(signal, name))
        show.leaves(f"{name} ends it")
    import fcntl
    import pty
    import select
    import struct
    import termios

    def start(deaf=False, cols=100, rows=30):
        """The program with a terminal of its own, as a window gives it one."""
        pid, fd = pty.fork()
        if pid == 0:
            if deaf:
                signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGHUP})
            fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
            os.dup2(os.open(os.devnull, os.O_WRONLY), 2)
            os.execve(program, [program, "--mute", "--part", "2"], base)
        return pid, fd

    def look(fd, seconds):
        end, got = time.time() + seconds, 0
        while time.time() < end:
            if select.select([fd], [], [], 0.05)[0]:
                got += len(os.read(fd, 65536))
        return got

    def ended(pid, what):
        end = time.time() + 5
        while time.time() < end:
            done, status = os.waitpid(pid, os.WNOHANG)
            if done:
                print(f"ok       {what}: gone after {5 - (end - time.time()):.2f} s, status {status}")
                return
            time.sleep(0.02)
        os.kill(pid, signal.SIGKILL)
        sys.exit(f"FAILED   {what}: it stayed behind")

    for what, keys, deaf in (("closed while it plays", b"", False), ("closed in a pause", b" ", False),
                               ("closed without a signal", b"", True),
                             ("closed in a pause without a signal", b" ", True)):
        # The rare case is one of bad luck, so it gets more tries.
        for moment in (1.0, 1.23, 1.51) if not deaf else [0.6 + 0.037 * n for n in range(12)]:
            pid, fd = start(deaf)
            assert look(fd, moment) > 1000, "it drew nothing"
            os.write(fd, keys)
            look(fd, 0.3)
            os.close(fd)
            ended(pid, what)
    pid, fd = start(cols=300, rows=90)
    time.sleep(4)  # nobody reads, so it is stuck in writing
    os.kill(pid, signal.SIGTERM)
    if sys.platform == "darwin":  # macOS itself holds a process until its output is read
        time.sleep(2)
        os.close(fd)
    ended(pid, "a signal while the terminal does not listen")
    if sys.platform != "darwin":
        os.close(fd)
is_gone("after all of it")
print("all right")
