"""Runs command scripts in solidcraft-cli, without the app: each in a fresh process, with a time limit and at low
priority. From the program's own help (solidcraft-cli --help, 0.68.0). Original code."""

import contextlib
import json
import pathlib
import re
import shutil
import signal
import subprocess
import tempfile
import time

SECONDS = 180  # for one step of one part, however many runs it needs

_end = None


class CadError(Exception):
    """SolidCraft refused a step or did not finish. `step` is its index in the script, or None."""

    def __init__(self, text, step=None):
        super().__init__(text)
        self.step = step


class Late(CadError):
    """The time for this step is over. It can depend on what else the computer does."""


@contextlib.contextmanager
def limit(seconds=SECONDS):
    """All that is done inside of it, our own reckoning too, has to finish within this time together."""
    global _end
    before, _end = _end, time.monotonic() + seconds

    def ring(*_):
        raise Late("not finished in time")

    old = signal.signal(signal.SIGALRM, ring)
    signal.setitimer(signal.ITIMER_REAL, seconds + 0.5)
    try:
        yield
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
        signal.signal(signal.SIGALRM, old)
        _end = before


def left(seconds=SECONDS):
    """The seconds that a program may still take."""
    here = seconds if _end is None else min(seconds, _end - time.monotonic())
    if here <= 0:
        raise Late("not finished in time")
    return here


def nameless(text, *files):
    """An error text without the paths and names of the files that it speaks of."""
    for file in filter(None, files):
        file = pathlib.Path(file)
        for name in (str(file), str(file.resolve()), file.name, *([file.stem] if len(file.stem) > 3 else [])):
            text = text.replace(name, "the file")
    return re.sub(r"(?:/|[A-Za-z]:\\)[^:'\"`]*", "a path", text)


def found():
    """Is solidcraft-cli there and does it answer? Its version, or a CadError. Asked once before the first part."""
    if not shutil.which("solidcraft-cli"):
        raise CadError("solidcraft-cli is not on the PATH")
    done = subprocess.run(["solidcraft-cli", "--version"], capture_output=True, text=True, timeout=30)
    if done.returncode:
        raise CadError("solidcraft-cli does not run")
    return done.stdout.strip()


def run(commands, start=None, save=None, seconds=SECONDS):
    """The replies of these [(command, params)], on an empty design or on the file `start`."""
    script = [{"command": c, "params": p} for c, p in commands]
    with tempfile.TemporaryDirectory(prefix="roundtrip-") as folder:
        folder = pathlib.Path(folder)
        (folder / "script.json").write_text(json.dumps(script), encoding="utf-8")
        args = ["nice", "solidcraft-cli", "run", str(folder / "script.json"), "--results", "--json-out", str(folder / "out.json")]
        args += ["--in", str(start)] if start else []
        args += ["--save", str(save)] if save else []
        try:
            done = subprocess.run(args, capture_output=True, text=True, errors="replace", timeout=left(seconds))
        except subprocess.TimeoutExpired as late:
            raise Late("not finished in time") from late
        out = folder / "out.json"
        reply = json.loads(out.read_text(encoding="utf-8")) if out.exists() else {}
        if isinstance(reply, dict) and "error" in reply:
            at = reply["error"].get("step")  # counted from 1
            raise CadError(nameless(f"{reply['error'].get('command')}: {reply['error'].get('error')}", start, folder), at - 1 if at else None)
        if done.returncode or not isinstance(reply, list):
            raise CadError(nameless((done.stderr.strip() or "no reply").splitlines()[-1], start, folder)[:300])
        return reply
