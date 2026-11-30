import sys
import unittest

from logstream import LogStream

READY = "print('health listening on 0.0.0.0:8080', flush=True);"
FINAL = "print('tick=6 hash=1234567890abcdef', flush=True);"


class LogStreamTests(unittest.TestCase):
    def stream(self, code, **kwargs):
        return LogStream([sys.executable, "-u", "-c", code], **kwargs)

    def assert_closed(self, stream):
        self.assertIsNotNone(stream.process.poll())
        self.assertTrue(stream.process.stdout.closed)

    def test_captures_ready_and_final_status_from_a_real_process(self):
        stream = self.stream(READY + FINAL)
        with stream as capture:
            result = capture.finish()
        self.assertEqual(result, b"health listening on 0.0.0.0:8080\n"
                                 b"tick=6 hash=1234567890abcdef\n")
        self.assert_closed(stream)

    def test_partial_readiness_line_does_not_allow_deletion(self):
        stream = self.stream("print('health listening on ', end='', flush=True)")
        with self.assertRaisesRegex(RuntimeError, "ended before health readiness"):
            with stream:
                self.fail("partial readiness accepted")
        self.assert_closed(stream)

    def test_failed_attachment_is_reported_and_closed(self):
        stream = self.stream("import sys; print('access denied'); sys.exit(3)")
        with self.assertRaisesRegex(RuntimeError, "exited 3.*access denied"):
            with stream:
                self.fail("failed attachment accepted")
        self.assert_closed(stream)

    def test_nonzero_exit_after_readiness_rejects_valid_looking_status(self):
        stream = self.stream(READY + FINAL + "import sys; sys.exit(3)")
        with stream as capture, self.assertRaisesRegex(RuntimeError, "exited 3"):
            capture.finish()
        self.assert_closed(stream)

    def test_attachment_timeout_terminates_the_child(self):
        stream = self.stream("import time; time.sleep(60)", timeout=0.1)
        with self.assertRaises(TimeoutError):
            with stream:
                self.fail("silent stream accepted")
        self.assert_closed(stream)

    def test_finish_timeout_terminates_the_child(self):
        stream = self.stream(READY + "import time; time.sleep(60)", timeout=1)
        with self.assertRaises(TimeoutError):
            with stream as capture:
                capture.finish()
        self.assert_closed(stream)

    def test_capture_size_limit_terminates_the_child(self):
        stream = self.stream(READY + "print('x' * 70000); import time; time.sleep(60)")
        with self.assertRaisesRegex(RuntimeError, "exceeds capture limit"):
            with stream as capture:
                capture.finish()
        self.assert_closed(stream)

    def test_caller_failure_terminates_the_child(self):
        stream = self.stream(READY + "import time; time.sleep(60)")
        with self.assertRaisesRegex(ValueError, "delete failed"):
            with stream:
                raise ValueError("delete failed")
        self.assert_closed(stream)


if __name__ == "__main__":
    unittest.main()
