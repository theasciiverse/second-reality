"""Runs a program in a pseudo-terminal inside a headless recording and presses
keys at set times.

    python3 -I drive.py "SECONDS:KEYS,SECONDS:KEYS" -- PROGRAM [ARGS]
"""
import fcntl
import os
import pty
import select
import sys
import termios
import time

keys = [(float(when), text.encode().decode("unicode_escape").encode())
        for when, text in (part.split(":") for part in sys.argv[1].split(","))]
pid, fd = pty.fork()
if pid == 0:
    time.sleep(0.2)  # until the size is set
    os.execvp(sys.argv[3], sys.argv[3:])
fcntl.ioctl(fd, termios.TIOCSWINSZ, fcntl.ioctl(1, termios.TIOCGWINSZ, bytes(8)))
start = time.monotonic()
while True:
    while keys and time.monotonic() - start >= keys[0][0]:
        os.write(fd, keys.pop(0)[1])
    if select.select([fd], [], [], 0.005)[0]:
        try:
            data = os.read(fd, 65536)
        except OSError:
            break
        if not data:
            break
        os.write(1, data)
os.waitpid(pid, 0)
