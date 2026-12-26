#!/usr/bin/env python3
"""Observer receipt parser regressions, no guest execution or external requests."""
from pathlib import Path
import tempfile
import hashlib
import json
import unittest
from unittest.mock import patch
import subprocess

from observe_search_wasm import (
    CASES, InvalidObservation, classify, ipv4_route_count, observe_traces, run_trace, verify_case_output,
    parse_membership, membership_snapshot, provenance_candidates, provenance_row, redacted_provenance_summary,
    observe_with_provenance, reviewed_quota_read,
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

    def test_effect_shapes_stay_unresolved_and_private(self):
        fd = "746</memfd:PRIVATE (deleted)>"
        events = (f'memfd_create(""..., MFD_CLOEXEC|MFD_ALLOW_SEALING) = {fd}\n'
                  f'write({fd}, ""..., 98765) = 98765\n'
                  f'fcntl({fd}, F_ADD_SEALS, F_SEAL_WRITE|F_SEAL_SEAL) = 0\n'
                  f'mmap(NULL, 4096, PROT_READ, MAP_PRIVATE, {fd}, 0) = 0xabcd\n')
        path = self.root / "trace.1"
        path.write_text(self.entry + events + self.end)
        raw = observe_traces([path], self.binary)
        kwargs = dict(before="/a", after="/a")
        plain = observe_with_provenance([path], self.binary, **kwargs)
        self.assertNotIn("unresolved_effect_shapes", plain)
        got = observe_with_provenance([path], self.binary, named_case=CASES[1], **kwargs)
        self.assertEqual({k: got[k] for k in raw}, raw)
        self.assertEqual(got["fixed_fixture_quota_disposition"]["unresolved"], raw["unexpected_categories"])
        self.assertEqual({r["shape"] for r in got["unresolved_effect_shapes"]},
                         {"write-memfd-shape", "private-memfd-shape", "add-seals-memfd-shape", "sealable-create"})
        self.assertNotRegex(json.dumps(got), "PRIVATE|746|98765|abcd")

    def test_external_marker_telemetry_only(self):
        fd = "817</memfd:wasm-memory-image>(deleted)"
        events = (f'memfd_create(""..., MFD_CLOEXEC|MFD_ALLOW_SEALING) = {fd}\n'
                  f'write({fd}, ""..., 8192) = 8192\n'
                  f'fcntl({fd}, F_ADD_SEALS, F_SEAL_WRITE|F_SEAL_SEAL) = 0\n'
                  f'fcntl({fd}, F_GET_SEALS) = 0xf (seals F_SEAL_SEAL|F_SEAL_WRITE)\n'
                  f'mmap(NULL, 8192, PROT_READ, MAP_PRIVATE|MAP_FIXED, {fd}, 0) = 0xabcd\n')
        path = self.root / "trace.1"
        raw = self.receipt(events)
        got = observe_with_provenance([path], self.binary, before="/a", after="/a", named_case=CASES[1])
        self.assertEqual(got["fixed_fixture_quota_disposition"]["unresolved"], raw["unexpected_categories"])
        rows = got["unresolved_effect_shapes"]
        self.assertEqual(sum(row["count"] for row in rows), 5)
        self.assertEqual({row["annotation"] for row in rows}, {"image-label-external-marker"})
        self.assertEqual({row["detail"] for row in rows},
                         {"fd-returned", "full-write", "add-seals", "get-seals", "private"})
        self.assertNotRegex(json.dumps(got), "wasm-memory-image|817|8192|abcd")

    def test_fcntl_diagnostics_never_dispose(self):
        fd = "817</memfd:wasm-memory-image>(deleted)"
        seals = "F_SEAL_SEAL|F_SEAL_SHRINK|F_SEAL_GROW|F_SEAL_WRITE"
        events = (f"fcntl({fd}, F_GETFD) = 0x1 (flags FD_CLOEXEC)\n"
                  f"fcntl({fd}, F_ADD_SEALS, {seals}) = 0\n")
        raw = self.receipt(events)
        got = observe_with_provenance([self.root / "trace.1"], self.binary,
                                      before="/a", after="/a", named_case=CASES[1])
        self.assertEqual(got["fixed_fixture_quota_disposition"]["unresolved"], {"fcntl:unsafe-fd-control": 2})
        self.assertEqual({k: got[k] for k in raw}, raw)
        self.assertEqual({r["detail"] for r in got["unresolved_effect_shapes"]},
                         {"four-seals-returned-zero", "getfd-cloexec"})
        self.assertNotRegex(json.dumps(got), "817|wasm-memory-image|F_SEAL|FD_CLOEXEC")

    def test_fcntl_diagnostic_near_misses(self):
        from observe_search_wasm import EFFECT_KEYS, effect_details
        def detail(command, result):
            return effect_details(EFFECT_KEYS[2], "3</memfd:x>(deleted), " + command, result)[1]
        result = "0x1 (flags FD_CLOEXEC)"
        self.assertEqual(detail("F_GETFL", result), "getfl")
        self.assertEqual(detail("F_GETFD", result + " extra"), "getfd-other")
        for cmd in ("F_GETFDX", "F_SETFD, F_GETFD", 'F_SETFL, "F_GETFD"'):
            self.assertEqual(detail(cmd, result), "unknown")
        base = "F_ADD_SEALS, F_SEAL_WRITE|F_SEAL_SHRINK|F_SEAL_GROW"
        full = base + "|F_SEAL_SEAL"
        for cmd in (base, full + "|F_SEAL_WRITE", full + "|F_SEAL_EXEC", base + "|F_SEAL_WRITE"):
            self.assertEqual(detail(cmd, "0"), "add-seals")
        self.assertEqual(detail(full, "-1 EPERM (Denied)"), "add-seals")

    def test_effect_detail_boundaries(self):
        from observe_search_wasm import effect_details, EFFECT_KEYS
        for fd in ("1</memfd:x>(deleted)junk", "1</memfd:x", "1</tmp/<x>>", "1</memfd:x>..."):
            self.assertEqual(effect_details(EFFECT_KEYS[2], fd + ", F_GET_SEALS", "0"), ("unknown", "unknown"))
        self.assertEqual(effect_details(EFFECT_KEYS[3], '4, ""..., 12', "3"), ("bare", "short-write"))
        self.assertEqual(effect_details(EFFECT_KEYS[3], '4, "F_GET_SEALS", 11', "11"), ("unknown", "unknown"))
        self.assertEqual(effect_details(EFFECT_KEYS[2], "4</tmp/PRIVATE>, F_GET_SEALS", "0"),
                         ("other-annotation", "get-seals"))
        self.assertEqual(effect_details(EFFECT_KEYS[1], "NULL, 1, PROT_READ, MAP_SHARED, 4</memfd:x>, 0", "0x1"),
                         ("memfd-label", "shared"))

    def test_effect_near_misses(self):
        from observe_search_wasm import effect_shape, EFFECT_KEYS
        for fd in ("4</tmp/memfd:name>", "4</memfd:x>junk", "4</memfd:x/y>"):
            self.assertEqual(effect_shape(EFFECT_KEYS[3], f'{fd}, ""..., 9', "-1 EPERM (PRIVATE)"),
                             ("unknown", "denied"))
        self.assertEqual(effect_shape(EFFECT_KEYS[3], '4</memfd:x>, ""..., 9', "3"),
                         ("write-memfd-shape", "partial"))

    def test_effect_count_drift(self):
        path = self.root / "trace.1"
        path.write_text(self.entry + 'memfd_create(""..., 0) = -1 EPERM (PRIVATE)\n' + self.end)

        def drop(*args, **kwargs):
            kwargs.pop("on_effect", None)
            return observe_traces(*args, **kwargs)

        with patch("observe_search_wasm.observe_traces", side_effect=drop):
            with self.assertRaisesRegex(InvalidObservation, "^provenance-replay-invalid$"):
                observe_with_provenance([path], self.binary, before="/a", after="/a", named_case=CASES[1])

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

    def test_provenance_membership_is_bounded_and_exact(self):
        self.assertEqual(parse_membership(b"0::/\n"), "/")
        self.assertEqual(parse_membership(b"0::/a/b.scope\n"), "/a/b.scope")
        for value in (b"", b"0::/a\n1:cpu:/b\n", b"0::/a\n0::/a\n", b"0:://a",
                      b"0::/../a", b"0::/a/.", b"0::/a/", b"0::/a\\b", b"0::/a\x00",
                      b"0::/a\r\n", b"0::/a b", b"0::/" + b"x" * 4093,
                      b"0::/" + b"/".join([b"x"] * 17), b"0::/\xff"):
            self.assertIsNone(parse_membership(value))
        with patch("builtins.open") as opened:
            opened.return_value.__enter__.return_value.read.return_value = b"0::/a\n"
            self.assertEqual(membership_snapshot(), "/a")
            opened.assert_called_once_with("/proc/self/cgroup", "rb")
            opened.return_value.__enter__.return_value.read.assert_called_once_with(4097)
        with patch("builtins.open", side_effect=OSError("private-path")):
            self.assertIsNone(membership_snapshot())

    def test_provenance_candidates_are_exact_and_stable(self):
        labels, alias = provenance_candidates("/a/b", "/a/b", 123)
        self.assertEqual(labels, {"/proc/self/cgroup": "self-cgroup",
                                  "/sys/fs/cgroup/a/b/cgroup.controllers": "v2-controllers",
                                  "/sys/fs/cgroup/a/b/cpu.max": "v2-cpu-max",
                                  "/sys/fs/cgroup/a/cpu.max": "v2-cpu-max",
                                  "/sys/fs/cgroup/cpu.max": "v2-cpu-max"})
        self.assertEqual(alias, "/proc/123/cgroup")
        self.assertEqual(len(provenance_candidates("/", "/", 123)[0]), 3)
        for before, after, tid in (("/a", "/b", 123), (None, None, 123), ("/../a", "/../a", 123),
                                   ("/a", "/a", 0), ("/a", "/a", True), ("/a", "/a", 2**31)):
            self.assertIsNone(provenance_candidates(before, after, tid))

    def test_provenance_open_label_and_identity_not_category(self):
        c = provenance_candidates("/a/b", "/a/b", 123)
        def row(path, result):
            return provenance_row("openat", f'AT_FDCWD, "{path}", O_RDONLY|O_CLOEXEC', result, c)
        self.assertEqual(row("/proc/self/cgroup", "3</proc/123/cgroup>"),
                         ("openat", "self-cgroup", "self-cgroup", "success", "match"))
        self.assertEqual(row("/proc/123/cgroup", "3</proc/123/cgroup>")[1:],
                         ("other", "self-cgroup", "success", "mismatch"))
        self.assertEqual(row("/sys/fs/cgroup/a/b/cpu.max", "3</sys/fs/cgroup/a/cpu.max>")[1:],
                         ("v2-cpu-max", "v2-cpu-max", "success", "mismatch"))
        self.assertEqual(row("/sys/fs/cgroup/a/b/cgroup.controllers", "-1 EACCES (Denied)")[1:],
                         ("v2-controllers", "unavailable", "denied", "unavailable"))
        for result in ("3", "3</proc/123/cgroup> extra", "3</proc/123/cgroup (deleted)>",
                       "3</proc/123/cgroup<char 1:3>>"):
            self.assertEqual(row("/proc/self/cgroup", result)[1:],
                             ("unavailable", "unavailable", "unavailable", "unavailable"))
        for path in ("/proc/124/cgroup", "/sys/fs/cgroup/a/bad/cpu.max",
                     "/sys/fs/cgroup/a/b/../cpu.max", "/sys/fs/cgroup/a/cgroup.controllers"):
            self.assertEqual(row(path, "-1 ENOENT (Missing)")[1], "other")
        self.assertIsNone(provenance_row("openat", 'AT_FDCWD, "/proc/self/cgroup", O_WRONLY', "-1 EACCES", c))
        self.assertIsNone(provenance_row("openat2", 'AT_FDCWD, "/proc/self/cgroup", {flags=O_RDONLY|0x4000, resolve=0}, 24', "-1 EINVAL", c))

    def test_provenance_stat_and_fd_shapes(self):
        c = provenance_candidates("/a", "/a", 123)
        a = "3</sys/fs/cgroup/a/cpu.max>"
        self.assertEqual(provenance_row("statx", f'{a}, "", AT_STATX_SYNC_AS_STAT|AT_EMPTY_PATH, STATX_ALL, {{}}', "0", c)[1:],
                         ("unavailable", "v2-cpu-max", "success", "unavailable"))
        self.assertEqual(provenance_row("newfstatat", f'{a}, "", {{}}, AT_EMPTY_PATH', "0", c)[2], "v2-cpu-max")
        self.assertEqual(provenance_row("statx", 'AT_FDCWD, "/proc/self/cgroup", AT_STATX_SYNC_AS_STAT, STATX_BASIC_STATS|STATX_BTIME, {}', "0", c)[1:],
                         ("self-cgroup", "unavailable", "success", "unavailable"))
        self.assertEqual(provenance_row("read", f'{a}, ""..., 32', "32", c)[2], "v2-cpu-max")
        self.assertEqual(provenance_row("lseek", f'{a}, 0, SEEK_SET', "0", c)[2], "v2-cpu-max")
        for args in (f'{a}junk, "", AT_EMPTY_PATH, STATX_ALL, {{}}',
                     f'{a}, "", AT_EMPTY_PATH|AT_UNKNOWN, STATX_ALL, {{}}',
                     f'{a}, "", AT_STATX_SYNC_AS_STAT, STATX_ALL, {{}}',
                     f'{a}, "", AT_EMPTY_PATH, STATX_UNKNOWN, {{}}',
                     f'{a}, "", AT_EMPTY_PATH|AT_STATX_FORCE_SYNC|AT_STATX_DONT_SYNC, STATX_ALL, {{}}',
                     f'{a}, "", 0, STATX_ALL, {{AT_EMPTY_PATH}}'):
            self.assertEqual(provenance_row("statx", args, "0", c)[2], "unavailable")
        self.assertEqual(provenance_row("read", f'{a}junk, ""..., 1', "1", c)[2], "unavailable")
        self.assertEqual(provenance_row("read", '3</proc/124/cgroup>, ""..., 1', "1", c)[2], "other")
        self.assertEqual(provenance_row("read", f'{a}, ""..., 32', "32", None)[1:],
                         ("unavailable", "unavailable", "success", "unavailable"))

    def test_provenance_summary_privacy_and_gate_parity(self):
        secret = "/tmp/secret-canary-7734"
        c = provenance_candidates("/a", "/a", 123)
        events = [('openat', f'AT_FDCWD, "{secret}", O_RDONLY', "-1 ENOENT (Missing)"),
                  ('read', '3</proc/123/cgroup>, ""..., 33', "33"),
                  ('lseek', '3</proc/123/cgroup>, 0, SEEK_SET', "0")]
        receipt_events = "".join(f"{name}({args}) = {result}\n" for name, args, result in events)
        before = self.receipt(receipt_events + 'socket(AF_INET, SOCK_STREAM, 0) = -1 EPERM (Denied)\n')
        rows = (provenance_row(name, args, result, c) for name, args, result in events)
        summary = redacted_provenance_summary(rows, before["unexpected_categories"])
        after = self.receipt(receipt_events + 'socket(AF_INET, SOCK_STREAM, 0) = -1 EPERM (Denied)\n')
        self.assertEqual(before, after)
        self.assertEqual(sum(row["count"] for row in summary["rows"]), 3)
        self.assertEqual(summary["residual"], 1)
        self.assertEqual(len(after["unexpected_syscalls"]), 4)
        wire = json.dumps(summary)
        for value in (secret, hashlib.sha256(secret.encode()).hexdigest(), "7734", "/proc/123", "cgroup/cpu.max"):
            self.assertNotIn(value, wire)
        for row in summary["rows"]:
            self.assertEqual(set(row), {"syscall", "requested", "descriptor", "outcome", "match", "count"})
        with self.assertRaisesRegex(InvalidObservation, "^provenance-count-drift$"):
            redacted_provenance_summary([], before["unexpected_categories"])
        with self.assertRaisesRegex(InvalidObservation, "^provenance-row-invalid$"):
            redacted_provenance_summary([("read", secret, "other", "success", "match")],
                                        before["unexpected_categories"])
        # Tolerated unknown positive-control events aren't actual unexpected events.
        path = self.root / "trace.1"
        path.write_text(self.entry + receipt_events + self.end)
        control = observe_traces([path], self.binary, control=True)
        self.assertEqual(control["unexpected_categories"], {})
        self.assertEqual(redacted_provenance_summary([], control["unexpected_categories"]),
                         {"rows": [], "residual": 0})

    def test_provenance_replay_preserves_receipt_and_uses_verified_root(self):
        # Child may sort before its root; only verified sole initial exec gets alias.
        root, child = self.root / "trace.123", self.root / "trace.122"
        root.write_text(self.entry +
                        'clone(child_stack=0x1000, flags=CLONE_VM|CLONE_SIGHAND|CLONE_THREAD) = 122\n'
                        'openat(AT_FDCWD, "/proc/self/cgroup", O_RDONLY) = 3</proc/123/cgroup>\n' + self.end)
        child.write_text('read(3</proc/123/cgroup>, ""..., 2) = 2\n'
                         'read(3</proc/122/cgroup>, ""..., 2) = 2\n'
                         'lseek(3</sys/fs/cgroup/a/cpu.max>, 0, SEEK_SET) = 0\n'
                         'socket(AF_INET, SOCK_STREAM, 0) = -1 EPERM (Denied)\n' + self.end)
        files = [child, root]
        original = observe_traces(files, self.binary)
        actual = observe_with_provenance(files, self.binary, before="/a", after="/a")
        labels = actual.pop("redacted_provenance")
        self.assertEqual(original, actual)
        self.assertEqual(original["unexpected_syscalls"], {"openat": 1, "read": 2, "lseek": 1, "socket": 1})
        self.assertEqual(labels["residual"], 1)
        self.assertEqual(sum(row["count"] for row in labels["rows"]), 4)
        self.assertIn({"syscall": "openat", "requested": "self-cgroup", "descriptor": "self-cgroup",
                       "outcome": "success", "match": "match", "count": 1}, labels["rows"])
        self.assertIn({"syscall": "read", "requested": "unavailable", "descriptor": "other",
                       "outcome": "success", "match": "unavailable", "count": 1}, labels["rows"])
        wire = json.dumps(labels)
        for secret in ("/proc/123", "/proc/122", "/sys/fs/cgroup/a", "trace."):
            self.assertNotIn(secret, wire)
        changed = observe_with_provenance(files, self.binary, before="/a", after="/other")
        for row in changed.pop("redacted_provenance")["rows"]:
            self.assertEqual((row["requested"], row["descriptor"], row["match"]),
                             ("unavailable", "unavailable", "unavailable"))
        self.assertEqual(original, changed)

    def test_provenance_replay_rejects_incomplete_drift_and_raw_exceptions(self):
        path = self.root / "trace.1"
        data = self.entry + 'read(3</private-secret>, ""..., 1) = 1\n' + self.end
        path.write_text(data)
        original = observe_traces([path], self.binary)
        def drift(*args, **kw):
            kw["private_root"].append(2 if kw.get("on_unexpected") else 1)
            return original
        with patch("observe_search_wasm.observe_traces", side_effect=drift):
            with self.assertRaisesRegex(InvalidObservation, "^provenance-replay-invalid$"):
                observe_with_provenance([path], self.binary, before="/", after="/")
        with patch("observe_search_wasm.observe_traces", side_effect=[
                original, InvalidObservation("private-secret")]):
            with self.assertRaisesRegex(InvalidObservation, "^provenance-replay-invalid$"):
                observe_with_provenance([path], self.binary, before="/", after="/")
        with patch("observe_search_wasm.provenance_row", side_effect=ValueError("private-secret")):
            with self.assertRaisesRegex(InvalidObservation, "^provenance-replay-invalid$"):
                observe_with_provenance([path], self.binary, before="/", after="/")
        path.write_text(data.removesuffix(self.end))
        with self.assertRaisesRegex(InvalidObservation, "^missing-normal-trace-exit$"):
            observe_with_provenance([path], self.binary, before="/", after="/")

    def test_provenance_replay_control_does_not_count_tolerated_startup(self):
        path = self.root / "control.1"
        path.write_text(self.entry +
                        f'openat(AT_FDCWD, "observer-control.tmp", O_WRONLY|O_CREAT|O_EXCL, 0600) = 3<{self.root}/observer-control.tmp>\n'
                        'unlink("observer-control.tmp") = 0\n'
                        'socket(AF_UNIX, SOCK_STREAM, 0) = 3<UNIX-STREAM:[1]>\n'
                        'read(3</proc/1/cgroup>, ""..., 1) = 1\n' + self.end)
        original = observe_traces([path], self.binary, control=True, control_dir=self.root)
        result = observe_with_provenance([path], self.binary, before="/", after="/", control=True,
                                         control_dir=self.root)
        self.assertEqual(result.pop("redacted_provenance"), {"rows": [], "residual": 0})
        self.assertEqual(original, result)

    def test_run_trace_snapshots_immediately_around_subprocess(self):
        order = []
        def snapshot():
            order.append("snapshot")
            return "/"
        def launch(*args, **kw):
            order.append("launch")
            return subprocess.CompletedProcess([], 0)
        def replay(*args, **kw):
            order.append("replay")
            self.assertEqual((kw["before"], kw["after"]), ("/", "/"))
            return {}
        with patch("observe_search_wasm.membership_snapshot", side_effect=snapshot), \
                patch("observe_search_wasm.subprocess.run", side_effect=launch), \
                patch("observe_search_wasm.observe_with_provenance", side_effect=replay):
            self.assertEqual(run_trace("test", [self.binary], self.root), ({}, ""))
        self.assertEqual(order, ["snapshot", "launch", "snapshot", "replay"])

    def test_relative_pathnames_cannot_impersonate_pipe_descriptors(self):
        events = (
            'open("pipe:[123]", O_RDONLY) = -1 EACCES (Denied)\n'
            'openat(AT_FDCWD, "pipe:[123]", O_RDONLY) = -1 EACCES (Denied)\n'
            'openat(9</tmp/other>, "pipe:[123]", O_RDONLY) = 3<pipe:[123]>\n'
            'openat2(AT_FDCWD, "pipe:[123]", {flags=O_RDONLY, resolve=0}, 24) = -1 EACCES (Denied)\n'
            'statx(AT_FDCWD, "pipe:[123]", AT_STATX_SYNC_AS_STAT, STATX_ALL, {}) = -1 EACCES (Denied)\n'
            'access("relative-file", R_OK) = -1 ENOENT (Missing)\n'
            'openat(AT_FDCWD, "/etc/ld.so.cache", O_RDONLY) = 3</etc/ld.so.cache>\n'
            'read(3<pipe:[123]>, ""..., 1) = 1\n'
            'newfstatat(3<pipe:[123]>, "", {}, AT_EMPTY_PATH) = 0\n'
        )
        path = self.root / "trace.1"
        path.write_text(self.entry + events + self.end)
        for control in (False, True):
            got = observe_traces([path], self.binary, control=control)
            self.assertEqual(got["unexpected_syscalls"],
                             {"open": 1, "openat": 2, "openat2": 1, "statx": 1, "access": 1})
            self.assertEqual(got["counts"]["unexpected-path"], 6)
            self.assertEqual(got["counts"]["test-pipe"], 2)
            self.assertEqual(got["counts"]["host-runtime"], 1)
            self.assertEqual(sum(got["path_rejections"].values()), 6)
            self.assertTrue(all(k.endswith(":relative-path") for k in got["path_rejections"]))
            self.assertNotIn("pipe:[123]", str(got))
            self.assertNotIn("relative-file", str(got))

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

    def test_madvise_mutation_and_unreviewed_advice_never_qualify(self):
        events = (
            'mmap(NULL, 4096, PROT_READ, MAP_PRIVATE, 3</lib/a>, 0) = 0x1000\n'
            'madvise(0x1000, 4096, MADV_REMOVE) = -1 EACCES (Denied)\n'
            'madvise(0x1000, 4096, MADV_REMOVE) = 0\n'
            'madvise(0x1000, 4096, MADV_HWPOISON) = -1 EPERM (Denied)\n'
            'madvise(0x1000, 4096, 0x4000) = -1 EINVAL (Invalid)\n'
            'madvise(0x1000, 4096, MADV_FREE|MADV_REMOVE) = -1 EINVAL (Invalid)\n'
            'madvise(0x1000, 4096, MADV_DONTNEED) = 0\n'
            'madvise(0x1000, 4096, MADV_HUGEPAGE) = 0\n'
        )
        path = self.root / "trace.1"
        path.write_text(self.entry + events + self.end)
        for control in (False, True):
            got = observe_traces([path], self.binary, control=control)
            self.assertEqual(got["unexpected_syscalls"], {"madvise": 5})
            self.assertEqual(got["counts"]["filesystem-mutation"], 2)
            self.assertEqual(got["counts"]["unclassified"], 3)
            self.assertEqual(got["counts"]["local"], 2)

    def test_mapping_and_process_launch(self):
        self.assertEqual(classify("mmap", "NULL, 4096, PROT_WRITE, MAP_SHARED, 3</lib/a>, 0",
                                  self.binary, 1), "filesystem-mutation")
        self.assertEqual(classify("clone", "child_stack=0x1000, flags=CLONE_THREAD|CLONE_VM|CLONE_SIGHAND", self.binary, 1), "thread")
        self.assertEqual(classify("clone", "child_stack=NULL, flags=SIGCHLD", self.binary, 1), "unexpected-process")

    def test_unparsed_trace_and_second_exec_rejected(self):
        with self.assertRaises(InvalidObservation):
            self.receipt("not a syscall\n")
        result = self.receipt('execve("/fixture", [""...], 0x7) = 0\n')
        self.assertEqual(result["unexpected_syscalls"], {"execve": 1})

    def test_positive_control_receipt(self):
        path = self.root / "control.1"
        path.write_text(self.entry +
                        f'openat(AT_FDCWD, "observer-control.tmp", O_WRONLY|O_CREAT|O_EXCL|O_CLOEXEC, 0600) = 3<{self.root}/observer-control.tmp>\n'
                        'unlink("observer-control.tmp") = 0\n'
                        'socket(AF_UNIX, SOCK_STREAM, 0) = 3<UNIX-STREAM:[1]>\n' +
                        self.end)
        result = observe_traces([path], self.binary, control=True, control_dir=self.root)
        self.assertEqual(result["control"], {"create": 1, "unlink": 1, "socket": 1})
        self.assertEqual(result["control_attempts"], {"create": 1, "unlink": 1, "socket": 1})
        self.assertEqual(result["unexpected_syscalls"], {})

    def test_positive_control_rejects_extra_effect(self):
        path = self.root / "control.1"
        path.write_text(self.entry +
                        'connect(3, {}, 16) = -1 EPERM (Operation not permitted)\n' +
                        'unlink("/other") = 0\n' + self.end)
        result = observe_traces([path], self.binary, control=True)
        self.assertEqual(result["unexpected_syscalls"], {"connect": 1, "unlink": 1})

    def test_open_flag_fields_reject_unknown_tokens_bits_and_malformed_how(self):
        path = self.root / "trace.1"
        events = (
            'open("/etc/ld.so.cache", O_RDONLY|0x40000000) = -1 EINVAL (Invalid argument)\n'
            'openat(AT_FDCWD, "/etc/ld.so.cache", O_RDONLY|O_UNREVIEWED) = -1 EINVAL (Invalid argument)\n'
            'openat2(AT_FDCWD, "/etc/ld.so.cache", {flags=O_RDONLY|0x40000000, resolve=0}, 24) = -1 EINVAL (Invalid argument)\n'
            'openat2(AT_FDCWD, "/etc/ld.so.cache", {flags=O_RDONLY, resolve=0x80000000}, 24) = -1 EINVAL (Invalid argument)\n'
            'openat2(AT_FDCWD, "/etc/ld.so.cache", {flags=O_RDONLY, mode=0600, resolve=0}, 24) = -1 EINVAL (Invalid argument)\n'
            'openat2(AT_FDCWD, "/etc/ld.so.cache", {flags=O_RDONLY, resolve=0}, 32) = -1 EINVAL (Invalid argument)\n'
            'openat2(AT_FDCWD, "/etc/ld.so.cache", 0x1234, 24) = -1 EFAULT (Bad address)\n'
            'openat2(AT_FDCWD, "/etc/ld.so.cache", {flags=O_RDONLY, resolve=0}, 24) = 3</etc/ld.so.cache>\n'
            'openat2(AT_FDCWD, "/etc/ld.so.cache", {flags=O_RDONLY|O_CLOEXEC, resolve=RESOLVE_NO_SYMLINKS}, 24) = 3</etc/ld.so.cache>\n'
            'openat(AT_FDCWD, "/etc/ld.so.cache", O_RDONLY|O_CLOEXEC) = 3</etc/ld.so.cache>\n'
        )
        path.write_text(self.entry + events + self.end)
        for control in (False, True):
            got = observe_traces([path], self.binary, control=control)
            self.assertEqual(got["unexpected_syscalls"], {"open": 1, "openat": 1, "openat2": 5})
            self.assertEqual(got["counts"]["unsafe-open-flags"], 7)
            self.assertEqual(got["counts"]["host-runtime"], 3)

    def test_openat2_dirfd_rooted_resolution_never_qualifies(self):
        path = self.root / "trace.1"
        events = (
            'openat2(3</tmp/outside>, "/etc/ld.so.cache", {flags=O_RDONLY, resolve=RESOLVE_IN_ROOT}, 24) = -1 EACCES (Denied)\n'
            'openat2(3</tmp/outside>, "/etc/ld.so.cache", {flags=O_RDONLY, resolve=RESOLVE_IN_ROOT|RESOLVE_NO_SYMLINKS}, 24) = -1 ENOENT (Missing)\n'
            'openat2(AT_FDCWD, "/etc/ld.so.cache", {flags=O_RDONLY, resolve=RESOLVE_IN_ROOT}, 24) = 3</etc/ld.so.cache>\n'
            'openat2(3</tmp/outside>, "/etc/ld.so.cache", {flags=O_RDONLY, resolve=RESOLVE_BENEATH}, 24) = -1 EXDEV (Invalid cross-device link)\n'
            'openat2(3</tmp/outside>, "/etc/ld.so.cache", {flags=O_RDONLY, resolve=0}, 24) = 3</etc/ld.so.cache>\n'
        )
        path.write_text(self.entry + events + self.end)
        for control in (False, True):
            got = observe_traces([path], self.binary, control=control)
            self.assertEqual(got["unexpected_syscalls"], {"openat2": 4})
            self.assertEqual(got["counts"]["unsafe-open-flags"], 4)
            self.assertEqual(got["counts"]["host-runtime"], 1)

    def test_open_mutation_stays_an_attempt_and_path_text_is_not_flags(self):
        got = self.receipt(
            'openat2(AT_FDCWD, "/etc/ld.so.cache", {flags=O_RDWR|O_CREAT, mode=0600, resolve=0}, 24) = -1 EACCES (Denied)\n'
            'openat(AT_FDCWD, "/usr/lib/O_RDONLY", 0x40000000) = -1 EINVAL (Invalid argument)\n'
            'openat(AT_FDCWD, "/usr/lib/O_CREAT", O_RDONLY) = 3</usr/lib/O_CREAT>\n'
            'openat(AT_FDCWD, "/usr/lib/O_RDONLY", O_RDWR) = -1 EACCES (Denied)\n'
        )
        self.assertEqual(got["unexpected_syscalls"], {"openat2": 1, "openat": 2})
        self.assertEqual(got["counts"]["filesystem-mutation"], 2)
        self.assertEqual(got["counts"]["unsafe-open-flags"], 1)
        self.assertEqual(got["counts"]["host-library"], 1)

    def test_nested_device_descriptors_are_parsed_without_broadening_controls(self):
        events = ('fcntl(0</dev/null<char 1:3>>, F_GETFD) = 0\n'
                  'newfstatat(0</dev/null<char 1:3>>, "", {st_mode=S_IFCHR|0666}, AT_EMPTY_PATH) = 0\n'
                  'openat(AT_FDCWD, "/dev/null", O_RDONLY) = 3</dev/null<char 1:3>>\n'
                  'ioctl(0</dev/null<char 1:3>>, TCGETS, 0x1) = -1 ENOTTY (Not a tty)\n'
                  'ioctl(0</dev/null<char 1:3>>, FS_IOC_SETFLAGS, 0x1) = -1 EPERM (Operation not permitted)\n'
                  'fcntl(0</dev/null<unknown 1:3>>, F_GETFD) = 0\n')
        for control in (False, True):
            path = self.root / "trace.1"
            path.write_text(self.entry + events + self.end)
            got = observe_traces([path], self.binary, control=control)
            self.assertEqual(got["unexpected_syscalls"], {"ioctl": 1, "fcntl": 1})
            self.assertEqual(got["counts"]["host-runtime"], 2)
            self.assertEqual(got["counts"]["local-fd-control"], 2)

    def test_positive_control_rejects_extra_denied_mutation(self):
        path = self.root / "control.1"
        create = ('openat(AT_FDCWD, "observer-control.tmp", O_WRONLY|O_CREAT|O_EXCL|O_CLOEXEC, 0600)'
                  f' = 3<{self.root}/observer-control.tmp>\n')
        base = (self.entry + create + 'unlink("observer-control.tmp") = 0\n'
                'socket(AF_UNIX, SOCK_STREAM|SOCK_CLOEXEC, 0) = 3<UNIX-STREAM:[1]>\n')
        for extra in (
            'openat(5</outside>, "observer-control.tmp", O_WRONLY|O_CREAT, 0600) = -1 EACCES (Denied)\n',
            'openat(AT_FDCWD, "observer-control.tmp", O_WRONLY|O_CREAT|O_EXCL|O_CLOEXEC, 0600) = -1 EACCES (Denied)\n',
            'unlink("observer-control.tmp") = -1 ENOENT (Missing)\n',
        ):
            path.write_text(base + extra + self.end)
            got = observe_traces([path], self.binary, control=True, control_dir=self.root)
            self.assertEqual(got["control"], {"create": 1, "unlink": 1, "socket": 1})
            self.assertEqual(sum(got["unexpected_syscalls"].values()), 1)
            self.assertEqual(got["counts"]["filesystem-mutation"], 3)

    def test_annotated_cwd_and_malformed_empty_path(self):
        result = self.receipt(
            'openat(AT_FDCWD</tmp/scratch>, "/etc/ld.so.cache", O_RDONLY) = 3</etc/ld.so.cache>\n'
            'newfstatat(3</etc/ld.so.cache>, "", {}, AT_EMPTY_PATH) = 0\n'
            'newfstatat(3</etc/ld.so.cache>, "", {}, 0) = -1 ENOENT (Missing)\n'
        )
        self.assertEqual(result["counts"]["host-runtime"], 2)
        self.assertEqual(result["unexpected_syscalls"], {"newfstatat": 1})

    def test_observer_failure_cannot_pass(self):
        with patch('observe_search_wasm.subprocess.run',
                   return_value=subprocess.CompletedProcess([], 1, '', 'observer failed')):
            with self.assertRaisesRegex(InvalidObservation, 'trace-or-process-failed'):
                run_trace('failed', [self.binary], self.root)

    def test_mutating_or_unknown_fd_control_rejected_even_in_control(self):
        events = ('ioctl(3</usr/lib/liba.so>, FS_IOC_SETFLAGS, 0x1) = -1 EPERM (Operation not permitted)\n'
                  'fcntl(3</usr/lib/liba.so>, F_SETFL, O_NONBLOCK) = 0\n'
                  'ioctl(1</dev/null>, TIOCGWINSZ, 0x1) = -1 ENOTTY (Inappropriate ioctl for device)\n'
                  'fcntl(3</usr/lib/liba.so>, F_GETFD) = 0\n')
        path = self.root / "trace.1"
        path.write_text(self.entry + events + self.end)
        for control in (False, True):
            result = observe_traces([path], self.binary, control=control)
            self.assertEqual(result["unexpected_syscalls"], {"ioctl": 1, "fcntl": 1})
            self.assertEqual(result["counts"]["failed-syscalls"], 2)
            self.assertEqual(result["counts"]["local-fd-control"], 2)

    def test_path_traversal_and_resolved_out_of_allowlist(self):
        result = self.receipt(
            'openat(AT_FDCWD, "/usr/lib/../../tmp/unexpected", O_RDONLY) = -1 EACCES (Permission denied)\n'
            'openat(AT_FDCWD, "/usr/lib/symlink", O_RDONLY) = 3</tmp/unexpected>\n'
            'openat(AT_FDCWD, "/usr/lib/liba.so", O_RDONLY) = 3</usr/lib/liba.so>\n'
        )
        self.assertEqual(result["unexpected_syscalls"], {"openat": 2})
        self.assertEqual(result["counts"]["host-library"], 1)

    def test_only_thread_naming_prctl_allowed(self):
        result = self.receipt(
            'prctl(PR_SET_NAME, ""...) = 0\n'
            'prctl(PR_SET_DUMPABLE, 1) = 0\n'
        )
        self.assertEqual(result["counts"]["thread-name"], 1)
        self.assertEqual(result["unexpected_syscalls"], {"prctl": 1})

    def test_clone_flags_and_fields_reject_unsafe_denied_attempts(self):
        path = self.root / "trace.1"
        flags = "CLONE_THREAD|CLONE_VM|CLONE_SIGHAND"
        tail = ", exit_signal=0, stack=0x1000, stack_size=0x1000"
        for flag in ("CLONE_INTO_CGROUP", "CLONE_NEWNET", "CLONE_NEWPID", "CLONE_UNTRACED",
                     "CLONE_PTRACE", "CLONE_PIDFD", "0x4000000000000000"):
            events = (
                f'clone3({{flags={flags}|{flag}{tail}}}, 88) = -1 EINVAL (Denied)\n'
                f'clone(child_stack=0x1000, flags={flags}|{flag}) = -1 EINVAL (Denied)\n'
            )
            path.write_text(self.entry + events + self.end)
            for control in (False, True):
                result = observe_traces([path], self.binary, control=control)
                self.assertEqual(result["unexpected_syscalls"], {"clone3": 1, "clone": 1})
                self.assertEqual(result["counts"]["unexpected-process"], 2)
        extras = (
            f'clone3({{flags={flags}{tail}, cgroup=3}}, 88) = -1 EINVAL (Denied)\n'
            f'clone3({{flags={flags}{tail}, set_tid=[1], set_tid_size=1}}, 88) = -1 EINVAL (Denied)\n'
            f'clone3({{flags={flags}, exit_signal=SIGCHLD, stack=0x1000, stack_size=0x1000}}, 88) = -1 EINVAL (Denied)\n'
            f'clone3({{flags={flags}{tail}}}, 96) = -1 EINVAL (Denied)\n'
            'clone3({flags=CLONE_THREAD|CLONE_VM, exit_signal=0, stack=0x1000, stack_size=0x1000}, 88) = -1 EINVAL (Denied)\n'
            f'clone(child_stack=0x1000, flags={flags}|SIGCHLD) = -1 EINVAL (Denied)\n'
        )
        got = self.receipt(extras)
        self.assertEqual(got["unexpected_syscalls"], {"clone3": 5, "clone": 1})

    def test_reviewed_pthread_clone_formats(self):
        flags = ("CLONE_VM|CLONE_FS|CLONE_FILES|CLONE_SIGHAND|CLONE_THREAD|"
                 "CLONE_SYSVSEM|CLONE_SETTLS|CLONE_PARENT_SETTID|CLONE_CHILD_CLEARTID")
        clone = (f"child_stack=0x1000, flags={flags}, parent_tid=[2], "
                 "tls=0x2000, child_tidptr=0x3000")
        clone3 = (f"{{flags={flags}, child_tid=0x3000, parent_tid=0x4000, exit_signal=0, "
                  "stack=0x1000, stack_size=0x1000, tls=0x2000} => {parent_tid=[2]}, 88")
        self.assertEqual(classify("clone", clone, self.binary, 1), "thread")
        self.assertEqual(classify("clone3", clone3, self.binary, 1), "thread")

    def test_complete_clone_receipt_inventory(self):
        parent = self.root / "trace.1"
        child = self.root / "trace.2"
        parent.write_text(self.entry + 'clone3({flags=CLONE_THREAD|CLONE_VM|CLONE_SIGHAND, exit_signal=0, stack=0x1000, stack_size=0x1000}, 88) = 2\n' + self.end)
        with self.assertRaisesRegex(InvalidObservation, "incomplete-tracee-inventory"):
            observe_traces([parent], self.binary)
        child.write_text('gettid() = 2\n' + self.end)
        receipt = observe_traces([child, parent], self.binary)
        self.assertEqual(receipt["cloned_tracees"], 1)
        self.assertEqual(receipt["unexpected_syscalls"], {})
        child.write_text('gettid() = 2\n')
        with self.assertRaisesRegex(InvalidObservation, "missing-normal-trace-exit"):
            observe_traces([parent, child], self.binary)
        child.write_text('gettid() = 2\n' + self.end)
        extra = self.root / "trace.3"
        extra.write_text('gettid() = 3\n' + self.end)
        with self.assertRaisesRegex(InvalidObservation, "incomplete-tracee-inventory"):
            observe_traces([parent, child, extra], self.binary)

    def test_failed_clone_does_not_expect_child(self):
        result = self.receipt('clone3({flags=CLONE_THREAD|CLONE_VM|CLONE_SIGHAND, exit_signal=0, stack=0x1000, stack_size=0x1000}, 88) = -1 ENOSYS (Function not implemented)\n')
        self.assertEqual(result["cloned_tracees"], 0)
        self.assertEqual(result["unexpected_syscalls"], {})

    def test_read_only_shared_mapping_cannot_qualify(self):
        result = self.receipt(
            'openat(AT_FDCWD, "/usr/lib/liba.so", O_RDONLY) = 3</usr/lib/liba.so>\n'
            'mmap(NULL, 4096, PROT_READ, MAP_SHARED, 3</usr/lib/liba.so>, 0) = 0x1000\n'
            'mprotect(0x1000, 4096, PROT_READ|PROT_WRITE) = -1 EACCES (Permission denied)\n'
        )
        self.assertEqual(result["unexpected_syscalls"], {"mmap": 1})
        self.assertEqual(result["counts"]["filesystem-mutation"], 1)
        self.assertEqual(classify("mmap", "NULL, 4096, PROT_READ, MAP_SHARED_VALIDATE, 3</lib/a>, 0",
                                  self.binary, 1), "filesystem-mutation")
        self.assertEqual(classify("mmap", "NULL, 4096, PROT_READ, MAP_PRIVATE, 3</lib/a>, 0",
                                  self.binary, 1), "host-library")
        self.assertEqual(classify("mmap", "NULL, 4096, PROT_READ|PROT_WRITE, MAP_PRIVATE|MAP_ANONYMOUS, -1, 0",
                                  self.binary, 1), "local-memory")

    def test_prlimit_self_query_only(self):
        path = self.root / "trace.1"
        path.write_text(self.entry +
                        'prlimit64(0, RLIMIT_STACK, NULL, {rlim_cur=8192, rlim_max=RLIM64_INFINITY}) = 0\n'
                        'prlimit64(0, RLIMIT_STACK, {rlim_cur=4096, rlim_max=8192}, NULL) = 0\n'
                        'prlimit64(123, RLIMIT_CPU, {rlim_cur=1, rlim_max=1}, NULL) = -1 EPERM (Operation not permitted)\n'
                        'prlimit64(123, RLIMIT_CPU, NULL, {}) = -1 ESRCH (No such process)\n' + self.end)
        for control in (False, True):
            result = observe_traces([path], self.binary, control=control)
            self.assertEqual(result["counts"]["self-limit-query"], 1)
            self.assertEqual(result["unexpected_syscalls"], {"prlimit64": 3})

    def test_empty_route_table_is_zero_but_entries_and_unknown_header_fail(self):
        header = "Iface Destination Gateway Flags RefCnt Use Metric Mask MTU Window IRTT"
        self.assertEqual(ipv4_route_count(""), 0)
        self.assertEqual(ipv4_route_count(header + "\n\n"), 0)
        self.assertEqual(ipv4_route_count(header + "\nlo 00000000 00000000 0001 0 0 0 00000000 0 0 0\n"), 1)
        with self.assertRaisesRegex(InvalidObservation, "invalid-ipv4-route-table"):
            ipv4_route_count("unknown text")

    def test_reviewed_quota_read_exact_shapes(self):
        candidates = provenance_candidates("/a/b", "/a/b", 17)
        cpu = "/sys/fs/cgroup/a/b/cpu.max"
        ancestor = "/sys/fs/cgroup/a/cpu.max"
        for name, args, result in (
            ("openat", 'AT_FDCWD, "/proc/self/cgroup", O_RDONLY|O_CLOEXEC', '4</proc/17/cgroup>'),
            ("openat", f'AT_FDCWD, "{cpu}", O_RDONLY|O_CLOEXEC', f'5<{cpu}>'),
            ("openat", f'AT_FDCWD, "{ancestor}", O_RDONLY|O_CLOEXEC', '-1 ENOENT (Missing)'),
            ("statx", '4</proc/17/cgroup>, "", AT_EMPTY_PATH, STATX_SIZE, {}', "0"),
            ("statx", 'AT_FDCWD, "/sys/fs/cgroup/a/b/cgroup.controllers", 0, STATX_BASIC_STATS, {}', "0"),
            ("read", '4</proc/17/cgroup>, ""..., 128', "32"),
            ("read", f'5<{cpu}>, "", 128', "0"),
            ("lseek", f'5<{ancestor}>, 0, SEEK_CUR', "0"),
        ):
            with self.subTest(name=name, args=args):
                self.assertTrue(reviewed_quota_read(name, args, result, candidates))
                self.assertFalse(reviewed_quota_read(name, args, result, None))

    def test_reviewed_quota_read_near_misses(self):
        candidates = provenance_candidates("/a/b", "/a/b", 17)
        cpu = "/sys/fs/cgroup/a/b/cpu.max"
        for name, args, result in (
            ("openat", 'AT_FDCWD, "/proc/self/cgroup", O_RDONLY|O_CLOEXEC', '4</proc/18/cgroup>'),
            ("openat", 'AT_FDCWD, "/proc/self/cgroup", O_RDONLY|O_CLOEXEC', '4</proc/self/cgroup>'),
            ("openat", 'AT_FDCWD, "/proc/17/cgroup", O_RDONLY|O_CLOEXEC', '4</proc/17/cgroup>'),
            ("openat", 'AT_FDCWD, "/proc/self/cgroup", O_RDONLY|O_CLOEXEC', '-1 EACCES (Denied)'),
            ("openat", f'AT_FDCWD, "{cpu}", O_RDONLY', f'5<{cpu}>'),
            ("openat", f'AT_FDCWD, "{cpu}", O_RDONLY|O_CLOEXEC|O_NONBLOCK', f'5<{cpu}>'),
            ("openat", f'AT_FDCWD, "{cpu}", O_WRONLY|O_CLOEXEC', '-1 EACCES (Denied)'),
            ("openat", f'AT_FDCWD, "{cpu}", O_RDONLY|O_CLOEXEC', '5</sys/fs/cgroup/a/cpu.max>'),
            ("openat", f'AT_FDCWD, "{cpu}", O_RDONLY|O_CLOEXEC', f'5<{cpu} (deleted)>'),
            ("openat", 'AT_FDCWD, "/sys/fs/cgroup/a/c/cpu.max", O_RDONLY|O_CLOEXEC', '-1 ENOENT (Missing)'),
            ("openat", 'AT_FDCWD, "/sys/fs/cgroup/a/b/../cpu.max", O_RDONLY|O_CLOEXEC', '-1 ENOENT (Missing)'),
            ("openat", 'AT_FDCWD, "cpu.max", O_RDONLY|O_CLOEXEC', f'5<{cpu}>'),
            ("openat2", f'AT_FDCWD, "{cpu}", {{flags=O_RDONLY|O_CLOEXEC, resolve=0}}, 24', f'5<{cpu}>'),
            ("statx", '4</proc/17/cgroup>, "", AT_EMPTY_PATH|0x8000, STATX_SIZE, {}', "0"),
            ("statx", '4</proc/17/cgroup>, "", 0, STATX_SIZE, {}', "0"),
            ("statx", '4</proc/17/cgroup>, "", AT_EMPTY_PATH, 0x8000, {}', "0"),
            ("statx", '4</proc/17/cgroup>, "", AT_EMPTY_PATH, STATX_SIZE, {}', '-1 EACCES (Denied)'),
            ("statx", 'AT_FDCWD, "/sys/fs/cgroup/a/cgroup.controllers", 0, STATX_BASIC_STATS, {}', "0"),
            ("statx", f'AT_FDCWD, "{cpu}", 0, STATX_SIZE, {{}}', "0"),
            ("read", '4</proc/18/cgroup>, ""..., 128', "32"),
            ("read", f'5<{cpu}>, ""..., 1', "2"),
            ("read", f'5<{cpu}>, ""..., 128', '-1 EACCES (Denied)'),
            ("read", f'5<{cpu}>, "private", 128', "7"),
            ("lseek", f'5<{cpu}>, 0, SEEK_HOLE', "0"),
            ("lseek", f'5<{cpu}>, 0, SEEK_CUR', '-1 ESPIPE (Denied)'),
            ("readv", f'5<{cpu}>, [], 1', "0"),
            ("write", f'5<{cpu}>, ""..., 1', "1"),
        ):
            with self.subTest(name=name, args=args):
                self.assertFalse(reviewed_quota_read(name, args, result, candidates))

    def test_quota_disposition_preserves_original_receipt_and_residual(self):
        path = self.root / "trace.1"
        cpu = "/sys/fs/cgroup/a/cpu.max"
        good = f'openat(AT_FDCWD, "{cpu}", O_RDONLY|O_CLOEXEC) = 5<{cpu}>\n'
        bad = ('openat(AT_FDCWD, "/sys/fs/cgroup/other/cpu.max", O_RDONLY|O_CLOEXEC) = -1 ENOENT (Missing)\n'
               'socket(AF_INET, SOCK_STREAM, IPPROTO_IP) = -1 EPERM (Denied)\n')
        for events, unresolved in ((good, {}), (good + bad, {"openat:unclassified": 1, "socket:network-attempt": 1})):
            path.write_text(self.entry + events + self.end)
            raw = observe_traces([path], self.binary)
            observed = observe_with_provenance([path], self.binary, before="/a", after="/a", named_case=CASES[0])
            self.assertEqual({key: observed[key] for key in raw}, raw)
            self.assertEqual(observed["fixed_fixture_quota_disposition"],
                             {"reviewed": {"openat:unclassified": 1}, "unresolved": unresolved})
            self.assertNotIn(cpu, json.dumps(observed))
            plain = observe_with_provenance([path], self.binary, before="/a", after="/a")
            self.assertNotIn("fixed_fixture_quota_disposition", plain)
            self.assertEqual(plain["unexpected_syscalls"], raw["unexpected_syscalls"])
        for before, after in ((None, "/a"), ("/a", "/b")):
            with self.assertRaisesRegex(InvalidObservation, "provenance-replay-invalid"):
                observe_with_provenance([path], self.binary, before=before, after=after, named_case=CASES[0])
        for kwargs in ({"named_case": "unreviewed"}, {"named_case": CASES[0], "control": True}):
            with self.assertRaisesRegex(InvalidObservation, "invalid-quota-disposition-scope"):
                observe_with_provenance([path], self.binary, before="/a", after="/a", **kwargs)
        with self.assertRaisesRegex(InvalidObservation, "invalid-quota-disposition-command"):
            run_trace("wrong", [self.binary, "--exact", CASES[0], "--test-threads=1"], self.root,
                      named_case=CASES[0])

    def test_named_case_and_count(self):
        case = CASES[0]
        verify_case_output(case, f"test {case} ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored;")
        for output in ("", "test result: ok. 0 passed; 0 failed; 0 ignored;",
                       f"test {case} ... ok\ntest result: ok. 2 passed; 0 failed; 0 ignored;"):
            with self.assertRaises(InvalidObservation):
                verify_case_output(case, output)


if __name__ == "__main__":
    unittest.main()
