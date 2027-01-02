"""Regression cases for attempt denominators and failure accounting."""

import re
import unittest
from datetime import datetime, timezone
from pathlib import Path

from report_ci_attempts import INPUT_FIELDS, summarize


def attempt(number, result, **fields):
    return dict(run=12, attempt=number, run_sha="same", status="completed",
                conclusion=result, jobs=[], url=f"attempt/{number}", **fields)


class QualityReportTests(unittest.TestCase):
    def test_first_failure_retained_after_comparable_retry(self):
        inputs = dict.fromkeys(INPUT_FIELDS, "controlled-fixture")
        report = summarize([attempt(1, "failure", verified_inputs=inputs, input_evidence_url="fixture://run"),
                            attempt(2, "success", verified_inputs=inputs, input_evidence_url="fixture://run")])
        self.assertEqual(report["first_attempt"], {"success": 0, "eligible": 1})
        self.assertEqual(report["attempt_outcomes"], {"failure": 1, "success": 1})
        self.assertEqual(report["adjacent_retry_pairs"]["discordant"], 1)

    def test_missing_first_and_unverified_environment(self):
        report = summarize([attempt(2, "failure"), attempt(3, "success")])
        self.assertEqual(report["missing_attempt_numbers"], [[12, 1]])
        self.assertEqual(report["first_attempt"]["eligible"], 0)
        self.assertEqual(report["adjacent_retry_pairs"]["excluded"], 2)

    def test_partial_evidence_does_not_establish_equivalence(self):
        proof = {"verified_inputs": {"fixture": "full"}, "input_evidence_url": "fixture://run"}
        report = summarize([attempt(1, "failure", **proof), attempt(2, "success", **proof)])
        self.assertEqual(report["adjacent_retry_pairs"], {"excluded": 1, "comparable": 0, "discordant": 0})

    def test_same_stage_distinct_signatures_and_timeout(self):
        row = attempt(1, "failure")
        for index, signature in enumerate(["controlled-A", "controlled-B", "controlled-A"]):
            row["jobs"].append({"id": index, "url": "job", "name": "workspace",
                                "conclusion": "timed_out", "reviewed": {"signature": signature},
                                "steps": [{"number": 2, "name": "Test workspace", "conclusion": "timed_out"}]})
        report = summarize([row])
        self.assertEqual(report["repeated_reviewed_failures"], {"controlled-A": 2})
        self.assertEqual(list(report["repeated_stage_fingerprints"].values()), [3])
        self.assertEqual(report["nonaggregate_failure_counts"], {"test execution": 3})

    def test_named_assertion_without_confirmed_cause_keeps_age(self):
        row = attempt(1, "failure", started="2026-11-04T13:36:31Z")
        row["jobs"] = [{"id": 126607611621, "url": "job", "conclusion": "failure",
                        "steps": [], "reviewed": {"signature": "named assertion", "url": "job"}}]
        report = summarize([row], datetime(2026, 11, 6, 14, tzinfo=timezone.utc))
        self.assertEqual(report["unattributed_failures"], 1)
        self.assertEqual(report["failed_jobs"][0]["unknown_age_days"], 2)
        row["jobs"][0]["reviewed"]["confirmed_cause"] = "controlled fixture mismatch"
        confirmed = summarize([row])
        self.assertEqual(confirmed["unattributed_failures"], 0)
        self.assertIsNone(confirmed["failed_jobs"][0]["unknown_age_days"])

    def test_live_gate_names_do_not_count_as_root_failures(self):
        ci = (Path(__file__).parents[1] / ".github/workflows/ci.yml").read_text(encoding="utf-8")
        row = attempt(1, "failure")
        for job in ("governance", "macos-gate", "windows-rust"):
            body = re.split(r"^  [\w-]+:$", ci.split(f"\n  {job}:\n", 1)[1], maxsplit=1, flags=re.M)[0]
            names = re.findall(r"^      - name: (.+)$", body, re.M)
            self.assertTrue(names, job)
            for name in names:
                row["jobs"].append({"id": len(row["jobs"]), "url": "job", "conclusion": "failure",
                                    "steps": [{"number": 1, "name": name, "conclusion": "failure"}]})
        report = summarize([row])
        self.assertEqual(report["nonaggregate_failure_counts"], {"governance": 3, "build or static checks": 1})
        self.assertEqual(sum(job["category"] == "aggregate" for job in report["failed_jobs"]), 2)

    def test_governance_and_downstream_gate(self):
        row = attempt(1, "failure")
        for index, stage in enumerate(["Validate project governance", "Require applicable macOS checks",
                                       "Require workspace, language bundle and Desktop checks"]):
            row["jobs"].append({"id": index, "url": "job", "conclusion": "failure",
                                "steps": [{"number": 1, "name": stage, "conclusion": "failure"}]})
        report = summarize([row])
        self.assertEqual(len(report["failed_jobs"]), 3)
        self.assertEqual(report["nonaggregate_failure_counts"], {"governance": 1})
        self.assertEqual(report["nonaggregate_failures_by_layer"], {"not applicable": 1})


class WorkspaceCostTests(unittest.TestCase):
    def setUp(self):
        self.job = dict(id=9, name="Windows workspace validation", conclusion="success",
                        created_at="2026-01-01T00:00:01Z", started_at="2026-01-01T00:00:04Z",
                        completed_at="2026-01-01T00:02:04Z", run_attempt=1)

    def test_cache_variants_and_nested_summaries(self):
        from report_workspace_cost import job_report
        for result, cache in [('Restored from cache key "key" full match: true.', "exact"),
                              ('Restored from cache key "other" full match: false.', "fallback"),
                              ("No cache found.", "cold")]:
            log = f"""2026-01-01T00:00:04Z ... Restoring cache ...
2026-01-01T00:00:09Z {result}
2026-01-01T00:00:10Z    Compiling talos-runtime v1.0.0 (private path)
2026-01-01T00:00:11Z    Compiling talos-runtime v1.0.0 (private path)
2026-01-01T00:01:12Z    Finished `test` profile [unoptimized] target(s) in 1m 02s
2026-01-01T00:01:13Z     Running unittests src\\lib.rs (target\\debug\\deps\\talos_runtime-abcdefabcdef1234.exe)
2026-01-01T00:01:14Z running 25 tests
2026-01-01T00:01:15Z test result: ok. 1 passed; finished in 2.00s
2026-01-01T00:01:16Z Running tests/another.rs (target/debug/deps/another-abcdefabcdef1234)
2026-01-01T00:01:17Z test result: ok. 25 passed; finished in 4.00s"""
            r = job_report(self.job, 1, lambda _: log)
            self.assertEqual((r["cache"], r["queue_s"], r["restore_s"]), (cache, 3, 5))
            self.assertEqual((r["compiling"], r["distinct"]), (2, 1))
            self.assertEqual((r["cargo_s"], r["test_s"], r["other_s"]), (62, 4, 49))
            self.assertEqual(r["builds"][0]["packages"], {"talos-runtime v1.0.0": 2})
            self.assertEqual(r["suites"][0]["artifact"], "abcdefabcdef1234")
            self.assertEqual(r["suites"][0]["summaries"], 2)
            self.assertNotIn("private path", str(r))
            incomplete = log + "\n2026-01-01T00:01:18Z Compiling unfinished v1.0.0"
            self.assertEqual(job_report(self.job, 1, lambda _: incomplete)["excluded"], "incomplete timings")
            overlap = log.replace("1m 02s", "2m 00s")
            self.assertEqual(job_report(self.job, 1, lambda _: overlap)["excluded"], "overlapping times")

    def test_stdout_can_lead_or_trail_several_cargo_headers(self):
        from report_workspace_cost import parse_log

        def header(name):
            return f"Running tests/{name}.rs (target/debug/deps/{name}-abcdefabcdef1234)"

        def finish(count, seconds):
            return (f"test result: ok. {count} passed; 0 failed; 0 ignored; 0 measured; "
                    f"0 filtered out; finished in {seconds}s")

        lines = [
            header("first"), "running 3 tests", finish(3, 6.68),
            "running 8 tests", header("second"), finish(8, 0.09),
            header("supervised_stdio_macos"), header("third"), "running 5 tests",
            "running 1 test", finish(1, 2), header("fourth"), header("fifth"),
            finish(5, 3), "running 1 test", finish(1, 1),
            "running 2 tests", "Doc-tests crate", finish(2, 4),
            "running 1 test", finish(1, 7),
        ]
        report = parse_log("\n".join(f"2026-01-01T00:00:00Z {line}" for line in lines))
        self.assertEqual([(s["binary"], s["seconds"]) for s in report["suites"]],
                         [("first", 6.68), ("second", 0.09), ("supervised_stdio_macos", None),
                          ("third", 3), ("fourth", 1), ("fifth", 4)])
        self.assertEqual(report["test_s"], 14.77)

        # A short redirected suite can finish before stderr delivers
        # even its own Cargo header. Do not shift later times by one.
        lines = [
            "running 1 test", finish(1, 0.02), header("late"),
            header("next"), "running 2 tests", finish(2, 1.4),
            "Doc-tests crate", "running 1 test", finish(1, 7),
            "Finished `test` profile [unoptimized] target(s) in 0.35s",
            header("listed"),
        ]
        report = parse_log("\n".join(f"2026-01-01T00:00:00Z {line}" for line in lines))
        self.assertEqual([(s["binary"], s["seconds"]) for s in report["suites"]],
                         [("late", 0.02), ("next", 1.4), ("listed", None)])
        self.assertEqual(report["test_s"], 1.42)

    def test_compare_fixed_cohorts_and_hold_inputs_constant(self):
        from compare_workspace_cost import compare
        from verified_pr_ci import NATIVE, PREFLIGHT, SHARED

        def sample(run, cache, seconds):
            jobs = [dict(name=name, result="success", cache=cache, host=name, image="image",
                         image_version="v1", toolchain="stable", fixture="full", elapsed_s=seconds,
                         cargo_s=seconds, queue_s=2) for name in (PREFLIGHT, self.job["name"])]
            return dict(run=run, attempt=1, result="success", event="push", runner_s=seconds * 4,
                        sha=("a" if run < 10 else "b") * 40, workspaces=jobs,
                        route=sorted(SHARED | NATIVE | {PREFLIGHT}))

        baseline = [sample(i, "exact" if i < 3 else "cold", 100) for i in range(6)]
        candidate = [sample(i + 10, "exact" if i < 3 else "cold", 85 if i < 3 else 105)
                     for i in range(6)]
        result = compare(baseline, candidate)
        self.assertTrue(result["within_budget"])
        windows = self.job["name"]
        self.assertEqual(result["exact"][windows]["cargo_s"]["change_pct"], -15)
        candidate[0]["workspaces"][1]["cargo_s"] = 90
        self.assertTrue(compare(baseline, candidate)["within_budget"])
        candidate[1]["workspaces"][1]["cargo_s"] = 90
        self.assertFalse(compare(baseline, candidate)["within_budget"])
        for invalid in (candidate[:-1], candidate + [candidate[0]],
                        [dict(r, sha="a" * 40) for r in candidate]):
            with self.assertRaises(ValueError):
                compare(baseline, invalid)
        for change in (dict(attempt=2), dict(result="cancelled"), dict(route=[PREFLIGHT]),
                       dict(sha="a" * 40), dict(event="pull_request"), dict(runner_s=None),
                       dict(runner_s=0), dict(runner_s=-1), dict(runner_s=float("nan"))):
            with self.assertRaises(ValueError):
                compare(baseline, [{**candidate[0], **change}, *candidate[1:]])
        for change in (dict(image_version="v2"), dict(cache="fallback"), dict(cache="cold"),
                       dict(result="skipped"), dict(excluded="missing log"), dict(host=None)):
            jobs = candidate[0]["workspaces"]
            invalid = dict(candidate[0], workspaces=[{**jobs[0], **change}, jobs[1]])
            with self.assertRaises(ValueError):
                compare(baseline, [invalid, *candidate[1:]])

    def test_missing_cancelled_retried_and_reused(self):
        from report_workspace_cost import job_report
        for status in ("skipped", "cancelled"):
            self.assertIn("excluded", job_report(dict(self.job, conclusion=status), 1, self.fail))
        self.assertIn("excluded", job_report(self.job, 1, lambda _: None))
        retry = dict(self.job, run_attempt=2)
        self.assertIn("excluded", job_report(retry, 2, lambda _: "partial"))
        copied = dict(retry, created_at="2026-01-01T00:04:00Z")
        carried = job_report(copied, 2, self.fail, reused=True)
        self.assertIn("excluded", carried)
        self.assertIsNone(carried["queue_s"])
        self.assertIsNone(carried["elapsed_s"])
        self.assertIsNone(job_report(copied, 2, lambda _: None)["queue_s"])


if __name__ == "__main__":
    unittest.main()
