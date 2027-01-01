"""Offline PR source, whole-push classification and retry evidence fixtures."""
import io
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import zipfile

import verified_pr_ci as ci

REPO = "owner/repo"
HEAD, BASE, COMMIT = "a" * 40, "b" * 40, "c" * 40


def job(name, attempt=1, conclusion="success"):
    return dict(name=name, head_sha=HEAD, run_id=7, run_attempt=attempt, conclusion=conclusion,
                created_at="01", started_at="02", completed_at="03", status="completed",
                runner_name="runner", steps=[dict(name="Release preflight", conclusion="success")])


def log(number=19):
    data = io.BytesIO()
    with zipfile.ZipFile(data, "w") as archive:
        archive.writestr(ci.CLASSIFIER + "/system.txt",
                         f"12:34:56 Job defined at: {REPO}/.github/workflows/ci.yml@refs/pull/{number}/merge\r\n")
    return data.getvalue()


class Evidence(unittest.TestCase):
    def setUp(self):
        repo = {"full_name": REPO}
        self.pr = dict(merged_at="now", merge_commit_sha=COMMIT, number=19,
                       head=dict(sha=HEAD, repo=repo), base=dict(sha=BASE, ref="main", repo=repo))
        self.run = dict(id=7, run_attempt=1, head_sha=HEAD, repository=repo, head_repository=repo,
                        event="pull_request", path=".github/workflows/ci.yml", status="completed",
                        conclusion="success", html_url="proof")
        self.jobs = [job(name) for name in ci.SHARED | ci.NATIVE | {ci.PREFLIGHT}]
        self.pages = {f"commits/{COMMIT}/pulls": [self.pr], f"git/commits/{HEAD}": {"tree": {"sha": "tree"}},
                      f"actions/workflows/ci.yml/runs?event=pull_request&head_sha={HEAD}": {"workflow_runs": [self.run]},
                      "actions/runs/7/attempts/1/jobs?per_page=100": dict(total_count=len(self.jobs), jobs=self.jobs)}
        self.parents = BASE + " " + HEAD
        self.source = log()

    def proof(self, before=None, docs=True):
        with (patch.dict("os.environ", GITHUB_REPOSITORY=REPO),
              patch.object(ci, "api", side_effect=lambda repo, path: self.pages[path]),
              patch.object(ci, "git", side_effect=[self.parents.encode(), b"tree"]),
              patch.object(ci, "documentation", return_value=docs),
              patch("subprocess.check_output", return_value=self.source)):
            return ci.evidence(COMMIT, before)

    def test_full_release_requires_all_checks_and_exact_source(self):
        self.assertEqual(self.proof(), "proof")
        with patch.dict(self.run, event="workflow_dispatch"):
            self.assertIsNone(self.proof())
            self.assertIsNone(self.proof(BASE))
        for item in self.jobs:
            with patch.dict(item, conclusion="skipped"):
                self.assertIsNone(self.proof())
        self.source = log(20)
        self.assertIsNone(self.proof())
        self.source = log()
        for key in ("head_sha", "event", "status", "conclusion", "path"):
            with patch.dict(self.run, {key: "wrong"}):
                self.assertIsNone(self.proof())
        for key in ("merge_commit_sha", "merged_at"):
            with patch.dict(self.pr, {key: None}):
                self.assertIsNone(self.proof())
        with patch.dict(self.pr["head"], repo={"full_name": "fork"}):
            self.assertIsNone(self.proof())
        with patch.dict(self.pages[f"git/commits/{HEAD}"]["tree"], sha="different"):
            self.assertIsNone(self.proof())

    def test_documentation_never_qualifies_a_release_or_unrelated_push(self):
        for item in self.jobs:
            if item["name"] in ci.NATIVE:
                item.update(conclusion="skipped")
            if item["name"] == ci.PREFLIGHT:
                item.update(name=ci.DOCS, steps=[dict(name="Reduced documentation validation", conclusion="success")])
        self.assertEqual(self.proof(BASE), "proof")
        self.assertIsNone(self.proof())
        self.assertIsNone(self.proof(BASE, docs=False))
        self.assertIsNone(self.proof(HEAD))
        with patch.dict(self.pr["base"], sha=HEAD):
            self.assertIsNone(self.proof(BASE))
        self.parents = BASE
        self.assertEqual(self.proof(BASE), "proof")
        self.parents = BASE + " " + COMMIT
        self.assertIsNone(self.proof(BASE))

    def test_retry_only_reuses_the_identical_classifier_execution(self):
        self.run["run_attempt"] = 2
        copies = [dict(item, run_attempt=2, created_at="04") for item in self.jobs]
        self.pages["actions/runs/7/attempts/2/jobs?per_page=100"] = dict(total_count=len(copies), jobs=copies)
        self.assertEqual(self.proof(), "proof")
        original = next(item for item in self.jobs if item["name"] == ci.CLASSIFIER)
        for key in ("started_at", "completed_at", "runner_name", "steps", "conclusion"):
            with patch.dict(original, {key: "different"}):
                self.assertIsNone(self.proof())
        for key in ("run_id", "run_attempt", "head_sha", "status", "name"):
            with patch.dict(copies[0], {key: copies[1]["name"]}), self.assertRaises(ValueError):
                self.proof()
        with patch.dict(copies[1], conclusion="failure"):
            self.assertIsNone(self.proof())
        self.source = b""
        with self.assertRaises(zipfile.BadZipFile):
            self.proof()

    def test_pre_push_policy_with_real_git(self):
        from os import chdir, getcwd
        policy = Path(__file__).with_name("classify_ci_changes.py").resolve().read_bytes()
        with tempfile.TemporaryDirectory() as folder:
            old = getcwd()
            try:
                chdir(folder)
                ci.git("init", "-q")
                ci.git("config", "user.name", "Fixture")
                ci.git("config", "user.email", "fixture@example.invalid")
                Path("scripts").mkdir()
                Path("scripts/classify_ci_changes.py").write_bytes(policy)

                def commit():
                    ci.git("add", ".")
                    ci.git("commit", "-qm", "fixture")
                    return ci.git("rev-parse", "HEAD").decode().strip()

                base = commit()
                Path("README.md").write_bytes(b"guide\n")
                self.assertTrue(ci.documentation(base, commit()))
                Path("README.md").write_bytes(b"binary\0")
                self.assertFalse(ci.documentation(base, commit()))
                Path("README.md").write_bytes(b"guide\n")
                Path("other.rs").touch()
                self.assertFalse(ci.documentation(base, commit()))
            finally:
                chdir(old)


if __name__ == "__main__":
    unittest.main()
