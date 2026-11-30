"""Capture a bounded live log stream before deleting its container."""
import os
import selectors
import subprocess
import time


class LogStream:
    def __init__(self, command, *, timeout=15, max_bytes=65536):
        self.command, self.timeout, self.max_bytes = command, timeout, max_bytes
        self.process = self.selector = None
        self.output = bytearray()

    def __enter__(self):
        try:
            self.process = subprocess.Popen(self.command, stdout=subprocess.PIPE,
                                            stderr=subprocess.STDOUT, bufsize=0)
            self.selector = selectors.DefaultSelector()
            self.selector.register(self.process.stdout, selectors.EVENT_READ)
            self._read(ready=True)
            return self
        except BaseException:
            self._close()
            raise

    def _read(self, ready=False):
        deadline = time.monotonic() + self.timeout
        while True:
            remaining = deadline - time.monotonic()
            if remaining <= 0 or not self.selector.select(remaining):
                raise TimeoutError("container log stream timed out")
            chunk = os.read(self.process.stdout.fileno(), 4096)
            if not chunk:
                code = self.process.wait(timeout=max(0, deadline - time.monotonic()))
                if code:
                    raise RuntimeError(f"container log stream exited {code}: {bytes(self.output)!r}")
                if ready:
                    raise RuntimeError("container log stream ended before health readiness")
                return bytes(self.output)
            self.output.extend(chunk)
            if len(self.output) > self.max_bytes:
                raise RuntimeError("container log stream exceeds capture limit")
            if ready and any(line.startswith(b"health listening on ") and line.endswith(b"\n")
                             for line in self.output.splitlines(keepends=True)):
                return bytes(self.output)

    def finish(self):
        return self._read()

    def _close(self):
        if self.process is not None:
            if self.process.poll() is None:
                self.process.terminate()
                try:
                    self.process.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    self.process.kill()
                    self.process.wait(timeout=3)
            if self.process.stdout is not None:
                self.process.stdout.close()
        if self.selector is not None:
            self.selector.close()

    def __exit__(self, *_):
        self._close()
