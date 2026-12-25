#!/usr/bin/env python3
"""Observer receipt parser regressions, no guest execution or external requests."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import subprocess

from observe_search_wasm import (
    CASES, InvalidObservation, classify, observe_traces, run_trace, verify_case_output,
)


class ObserverTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.binary = Path("/fixture")
        self.entry = 'execve("/fixture", [""...], 0x7) = 0\n'
        self.end = "+++ exited with 0 +++\n"

    def receipt(self, events, *, end=True):
        path = self.root / "trace.1"
        path.write_text(self.entry + events + (self.end if end else ""))
        return observe_traces([path], self.binary)

    def test_rejects_missing_trace_and_truncated_exit(self):
        with self.assertRaises(InvalidObservation):
            observe_traces([], self.binary)
        with self.assertRaises(InvalidObservation):
            self.receipt("close(3) = 0\n", end=False)

    def test_denied_network_and_mutation_are_attempts(self):
        result = self.receipt(
            'socket(AF_INET, SOCK_STREAM, IPPROTO_IP) = -1 EPERM (Operation not permitted)\n'
            'openat(AT_FDCWD, "/synthetic", O_WRONLY|O_CREAT, 0600) = -1 EACCES (Permission denied)\n'
        )
        self.assertEqual(result["counts"]["failed-syscalls"], 2)
        self.assertEqual(result["unexpected_syscalls"], {"socket": 1, "openat": 1})

    def test_known_read_and_output(self):
        result = self.receipt(
            'openat(AT_FDCWD, "/etc/ld.so.cache", O_RDONLY|O_CLOEXEC) = 3</etc/ld.so.cache>\n'
            'read(3</etc/ld.so.cache>, ""..., 10) = 10\n'
            'write(1<pipe:[123]>, ""..., 1) = 1\n'
        )
        self.assertEqual(result["unexpected_syscalls"], {})
        self.assertEqual(result["counts"]["host-runtime"], 2)
        self.assertEqual(result["counts"]["test-output"], 1)

    def test_unknown_syscall_and_read_stop(self):
        result = self.receipt('io_uring_setup(8, {}) = -1 ENOSYS (Function not implemented)\n'
                              'openat(AT_FDCWD, "/unclassified", O_RDONLY) = -1 ENOENT (No such file or directory)\n')
        self.assertEqual(result["unexpected_syscalls"], {"io_uring_setup": 1, "openat": 1})
        self.assertNotIn("/unclassified", str(result))

    def test_bounded_output_descriptor(self):
        outputs = ("/tmp/designated.stdout", "/tmp/designated.stderr")
        self.assertEqual(classify("write", '1</tmp/designated.stdout>, ""..., 1',
                                  self.binary, 1, outputs), "test-output")
        self.assertEqual(classify("write", '3</tmp/designated.stdout>, ""..., 1',
                                  self.binary, 1, outputs), "filesystem-mutation")
        self.assertEqual(classify("write", '1</tmp/other>, ""..., 1',
                                  self.binary, 1, outputs), "filesystem-mutation")

    def test_mapping_and_process_launch(self):
        self.assertEqual(classify("mmap", "NULL, 4096, PROT_WRITE, MAP_SHARED, 3</lib/a>, 0",
                                  self.binary, 1), "filesystem-mutation")
        self.assertEqual(classify("clone", "flags=CLONE_THREAD|CLONE_VM", self.binary, 1), "thread")
        self.assertEqual(classify("clone", "flags=SIGCHLD", self.binary, 1), "unexpected-process")

    def test_unparsed_trace_and_second_exec_rejected(self):
        with self.assertRaises(InvalidObservation):
            self.receipt("not a syscall\n")
        result = self.receipt('execve("/fixture", [""...], 0x7) = 0\n')
        self.assertEqual(result["unexpected_syscalls"], {"execve": 1})

    def test_positive_control_receipt(self):
        path = self.root / "control.1"
        path.write_text(self.entry +
                        'openat(AT_FDCWD, "observer-control.tmp", O_WRONLY|O_CREAT, 0600) = 3</tmp/observer-control.tmp>\n'
                        'unlink("observer-control.tmp") = 0\n'
                        'socket(AF_UNIX, SOCK_STREAM, 0) = 3<UNIX-STREAM:[1]>\n' +
                        self.end)
        result = observe_traces([path], self.binary, control=True)
        self.assertEqual(result["control"], {"create": 1, "unlink": 1, "socket": 1})
        self.assertEqual(result["unexpected_syscalls"], {})

    def test_positive_control_rejects_extra_effect(self):
        path = self.root / "control.1"
        path.write_text(self.entry +
                        'connect(3, {}, 16) = -1 EPERM (Operation not permitted)\n' +
                        'unlink("/other") = 0\n' + self.end)
        result = observe_traces([path], self.binary, control=True)
        self.assertEqual(result["unexpected_syscalls"], {"connect": 1, "unlink": 1})

    def test_observer_failure_cannot_pass(self):
        with patch('observe_search_wasm.subprocess.run',
                   return_value=subprocess.CompletedProcess([], 1, '', 'observer failed')):
            with self.assertRaisesRegex(InvalidObservation, 'trace-or-process-failed'):
                run_trace('failed', [self.binary], self.root)

    def test_named_case_and_count(self):
        case = CASES[0]
        verify_case_output(case, f"test {case} ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored;")
        for output in ("", "test result: ok. 0 passed; 0 failed; 0 ignored;",
                       f"test {case} ... ok\ntest result: ok. 2 passed; 0 failed; 0 ignored;"):
            with self.assertRaises(InvalidObservation):
                verify_case_output(case, output)


if __name__ == "__main__":
    unittest.main()
