"""Offline checks for run retention and explicit manual authorization."""
from contextlib import redirect_stdout
import io
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import actions_maintenance as maintenance


def run(number=1, **fields):
    return dict(id=number, path=".github/workflows/windows-installer-trial.yml",
                status="completed", run_attempt=1, workflow_id=5) | fields


class Retention(unittest.TestCase):
    def test_current_kit_unknown_active_and_evidence_are_kept(self):
        kept = [run(n, path=f".github/workflows/{name}.yml") for n, name in enumerate((
            "ci", "release", "pages", "actions-maintenance", "plugin-testkit",
            "new", "release-v0.6.1-one-shot"), 2)]
        rows = [*kept, run(10, status="in_progress"), run(11), run()]
        self.assertEqual(maintenance.candidates(rows, {11}, set()), [run()])
        self.assertFalse(maintenance.candidates(rows, set(), {run()["path"]}))

    def test_only_request_runs_for_a_known_retired_workflow(self):
        active = {"id": 2, "path": ".github/workflows/ci.yml"}
        old = {"id": 5, "path": run()["path"]}
        with patch.object(maintenance, "api", return_value={"workflows": [active]}) as api:
            self.assertEqual(maintenance.inventory("test/repo"), [])
            api.assert_called_once_with("test/repo", "actions/workflows?per_page=100&page=1")
        with patch.object(maintenance, "api", side_effect=[
                {"workflows": [active, old]}, {"workflow_runs": [run()]}]) as api:
            self.assertEqual(maintenance.inventory("test/repo"), [run()])
            api.assert_called_with("test/repo", "actions/workflows/5/runs?per_page=100&page=1")

    def test_unstable_inventory_stops(self):
        for rows in ([run(), run()], [run(workflow_id=6)], [run(path="elsewhere")]):
            with patch.object(maintenance, "api", side_effect=[
                    {"workflows": [{"id": 5, "path": run()["path"]}]}, {"workflow_runs": rows}]):
                with self.assertRaises(ValueError):
                    maintenance.inventory("test/repo")

    def test_preview_never_deletes_and_apply_requires_live_main(self):
        with tempfile.TemporaryDirectory() as folder:
            env = dict(GITHUB_EVENT_NAME="workflow_dispatch", GITHUB_REF="refs/heads/main",
                       GITHUB_SHA="a" * 40, GITHUB_STEP_SUMMARY=str(Path(folder) / "notes"))
            with (patch.dict(os.environ, env, clear=True), redirect_stdout(io.StringIO()),
                  patch.object(maintenance, "inventory", return_value=[run()]),
                  patch.object(maintenance, "referenced_runs", return_value=set()),
                  patch.object(maintenance, "api") as api, patch("subprocess.run") as delete):
                maintenance.maintain("test/repo", False)
                for override in [{}, {"DRY_RUN": "true"}, {"DRY_RUN": "false", "GITHUB_REF": "refs/heads/dev"},
                                 {"DRY_RUN": "false", "GITHUB_EVENT_NAME": "push"}]:
                    with patch.dict(os.environ, override), self.assertRaises(ValueError):
                        maintenance.maintain("test/repo", True)
                api.assert_not_called()
                os.environ["DRY_RUN"] = "false"
                api.side_effect = [run(run_attempt=2), run(), {"sha": "b" * 40}, run(), {"sha": "a" * 40}]
                for _ in range(2):
                    with self.assertRaises(ValueError):
                        maintenance.maintain("test/repo", True)
                delete.assert_not_called()
                maintenance.maintain("test/repo", True)
                delete.assert_called_once_with(["gh", "api", "--method", "DELETE",
                                                "repos/test/repo/actions/runs/1"], check=True, timeout=45)

    def test_evidence_scan_errors_stop(self):
        with patch("subprocess.run", return_value=subprocess.CompletedProcess([], 2, "", "failed")):
            with self.assertRaises(ValueError):
                maintenance.referenced_runs()


if __name__ == "__main__":
    unittest.main()
