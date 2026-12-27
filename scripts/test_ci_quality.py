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


if __name__ == "__main__":
    unittest.main()
