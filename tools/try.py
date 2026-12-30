#!/usr/bin/env python3
"""Runs the program in a pseudo terminal and checks keys, resizing, signals and
the state it leaves the terminal in. Makes no sound: every run has --no-sound,
or --mute together with a sound setup that cannot open a device.

try.py check <program>
try.py measure <program> <cols>x<rows> [seconds]   CPU and output of every part
"""
import fcntl, os, pty, re, select, signal, struct, subprocess, sys, tempfile, termios, time


class Run:
    def __init__(self, program, args, cols=80, rows=24, env=None):
        self.log = tempfile.TemporaryFile()
        log = self.log.fileno()
        self.pid, self.fd = pty.fork()
        if self.pid == 0:
            fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
            os.dup2(log, 2)
            os.environ.update({"TERM": "xterm-256color", "COLORTERM": "truecolor", "RUST_LOG": "debug"})
            os.environ.update(env or {})
            os.execv(program, [program, *args])
        self.before = termios.tcgetattr(self.fd)
        self.out, self.code = bytearray(), None

    def read(self, seconds):
        end, got = time.time() + seconds, 0
        while (left := end - time.time()) > 0:
            if select.select([self.fd], [], [], left)[0]:
                try:
                    data = os.read(self.fd, 1 << 20)
                except OSError:
                    break
                if not data:
                    break
                got += len(data)
                self.out += data
                if len(self.out) > 8_000_000:
                    del self.out[:-4_000_000]
        return got

    def key(self, text, wait=0.4):
        os.write(self.fd, text.encode())
        return self.read(wait)

    def size(self, cols, rows, wait=0.5):
        self.out = bytearray()
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
        return self.read(wait)

    def cpu(self):
        fields = open(f"/proc/{self.pid}/stat").read().rsplit(")", 1)[1].split()
        return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")

    def end(self, seconds=3):
        stop = time.time() + seconds
        while time.time() < stop:
            self.read(0.05)
            pid, status = os.waitpid(self.pid, os.WNOHANG)
            if pid:
                self.code = os.waitstatus_to_exitcode(status)
                return True
        os.kill(self.pid, signal.SIGKILL)
        os.waitpid(self.pid, 0)
        return False

    def text(self):
        self.log.seek(0)
        return self.log.read().decode()


failed = 0


def check(name, good, more=""):
    global failed
    failed += not good
    print("ok  " if good else "FAIL", name, more if not good else "")


def left_well(name, run, ended):
    tail = run.out[-400:]
    check(f"{name}: ends with code 0", ended and run.code == 0, run.code)
    check(f"{name}: cursor, line wrap and screen are back",
          all(code in tail for code in (b"\x1b[?25h", b"\x1b[?7h", b"\x1b[?1049l")), tail)


def checks(program):
    quiet = ["--no-sound"]
    run = Run(program, quiet)
    run.read(1.5)
    check("hint is shown", b"Tab list" in run.out)
    run.key("7", 1.0)
    check("a digit starts a part", "part Bars and troll" in run.text())
    run.key("1", 0.2)
    check("a digit that another may follow waits", "part Titles at 0.000" in run.text() and b"1_ Titles" in run.out)
    run.key("1", 1.0)
    check("two digits start a part", "part Plasma" in run.text())
    run.key("2", 1.2)
    check("one digit alone starts its part a little later", "part Ships" in run.text())
    run.key("11", 1.0)
    check("full colours", b"8;2;" in run.out)
    run.key(" ", 0.5)
    check("a pause sends nothing", run.read(0.6) == 0)
    check("the pause is labelled", b"paused" in run.out)
    run.key(" ")
    check("the show goes on", run.read(0.5) > 1000)
    run.key("\x1b[C")
    check("right goes to the next part", "part Plasma cube" in run.text())
    run.key("\x1b[D")
    check("left goes back", run.text().count("part Plasma at") == 3)
    run.key("\t")
    check("Tab opens the list", b"Glass bodies" in run.out)
    run.key("\x1b[B" * 6 + "\r")
    check("the list starts a part", "part City" in run.text())
    for cols, rows in ((200, 60), (20, 8), (5, 2), (1, 1), (300, 100), (100, 30)):
        run.size(cols, rows, 0.7)
        places = [tuple(map(int, p)) for p in re.findall(rb"\x1b\[(\d+);(\d+)H", run.out)]
        inside = all(r <= rows and c <= cols for r, c in places[len(places) // 2:])
        check(f"{cols}x{rows}", f"window {cols}x{rows}" in run.text() and inside)
    looks = run.text().count("look:")
    run.key("t", 0.6)
    check("t changes the technique", run.text().count("look:") == looks + 1)
    run.key("i", 0.6)
    check("i says what it is", b"City:" in run.out)
    run.key("i", 0.3)
    run.key("m")
    run.key("zZ\x1b[Zx")
    check("keys are logged", "input Key" in run.text())
    check("a snapshot is logged every second", run.text().count("kB per second") > 5)
    run.key("q", 0)
    left_well("q", run, run.end())
    for name, sig in (("TERM", signal.SIGTERM), ("INT", signal.SIGINT), ("HUP", signal.SIGHUP)):
        run = Run(program, quiet)
        run.read(0.6)
        os.kill(run.pid, sig)
        left_well(f"signal {name}", run, run.end())
    run = Run(program, quiet)
    run.read(0.6)
    run.key("\x03", 0)
    left_well("Ctrl-C", run, run.end())
    run = Run(program, quiet, env={"COLORTERM": ""})
    run.key("7", 1)
    check("256 colours", b"8;5;" in run.out and b"8;2;" not in run.out)
    run.key("q", 0)
    run.end()
    run = Run(program, [*quiet, "--colours", "none", "--part", "14"])
    run.read(8)
    check("no colour", b"8;5;" not in run.out and b"8;2;" not in run.out and len(run.out) > 5000)
    run.key("q", 0)
    left_well("no colour", run, run.end())
    # The terminal window is closed: the pseudo terminal goes away.
    run = Run(program, quiet)
    run.read(0.8)
    os.close(run.fd)
    stop, gone = time.time() + 3, False
    while not gone and time.time() < stop:
        time.sleep(0.05)
        gone = os.waitpid(run.pid, os.WNOHANG)[0] != 0
    check("a closed terminal ends it", gone)
    if not gone:
        os.kill(run.pid, signal.SIGKILL)
        os.waitpid(run.pid, 0)
    # The end of the show, from the last part.
    run = Run(program, [*quiet, "--part", "22"])
    run.read(9.8)
    check("the list opens at the end", "the show is over" in run.text() and b"Enter play" in run.out)
    run.key(" ", 0.5)
    check("space starts again", "part Titles" in run.text())
    run.key("q", 0)
    run.end()
    run = Run(program, ["--mute"], env={"ALSA_CONFIG_PATH": "/nonexistent"})
    run.read(1.2)
    check("runs without a sound device", "no sound:" in run.text() and run.read(0.5) >= 0, run.text())
    run.key("q", 0)
    left_well("no device", run, run.end())
    sys.exit(failed > 0)


def measure(program, size, seconds):
    cols, rows = map(int, size.split("x"))
    run = Run(program, ["--no-sound"], cols, rows)
    lines = subprocess.run([program, "--list"], capture_output=True, text=True, check=True).stdout
    names = [line.split(None, 2)[2] for line in lines.splitlines()[:-1]]
    # The horizon comes in after 40 seconds, the second body after 19, the ball
    # after 7.
    waits = {"Titles": 42, "Glass bodies": 19, "Circles": 5, "Bars and troll": 5, "Forest scroller": 5,
             "Lens": 8, "Vector balls": 9, "Mirror balls": 9, "Sine field": 9,
             "Jumping picture": 1, "City": 9, "Hidden part": 9}
    for part, name in enumerate(names):
        run.key(str(part + 1) + "\r", 0.2)
        run.read(waits.get(name, 0))
        cpu, clock, sent = run.cpu(), time.time(), run.read(seconds)
        passed = time.time() - clock
        print(f"{size} {name:15} {100 * (run.cpu() - cpu) / passed:5.1f} % CPU {sent / passed / 1000:7.0f} kB/s")
    rates = re.findall(r"([\d.]+) pictures and", run.text())
    print(f"{size} least pictures per second", min(map(float, rates)))
    run.key("q", 0)
    run.end()


if sys.argv[1] == "check":
    checks(sys.argv[2])
else:
    measure(sys.argv[2], sys.argv[3], float(sys.argv[4]) if len(sys.argv) > 4 else 6)
