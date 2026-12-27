"""Preview obsolete one-off runs. Retain current workflows and unknown history."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import time

# Removed in 569d386ab. Release, CI (including failures), Kit and unknown paths stay.
RETIRED = {".github/workflows/windows-installer-trial.yml"}


def candidates(runs, referenced, current):
    return [run for run in runs
            if run["path"] in RETIRED and run["path"] not in current
            and run["status"] == "completed" and run["id"] not in referenced]


def api(repo, path):
    for attempt in range(4):
        try:
            return json.loads(subprocess.check_output(
                ["gh", "api", f"repos/{repo}/{path}"], timeout=45))
        except (subprocess.CalledProcessError, subprocess.TimeoutExpired):
            if attempt == 3:
                raise
            time.sleep(2 ** (attempt + 1))


def entries(repo, endpoint, key):
    page = 1
    seen = set()
    while True:
        rows = api(repo, f"{endpoint}?per_page=100&page={page}")[key]
        for row in rows:
            number = row["id"]
            if type(number) is not int or number <= 0 or number in seen:
                raise ValueError("invalid or moving inventory")
            seen.add(number)
            yield row
        if len(rows) < 100:
            return
        page += 1


def inventory(repo):
    # A retired workflow can disappear entirely from the API. Never scan the
    # repository's full run history to guess its identity.
    runs = []
    for workflow in entries(repo, "actions/workflows", "workflows"):
        if workflow["path"] not in RETIRED:
            continue
        endpoint = f"actions/workflows/{workflow['id']}/runs"
        for run in entries(repo, endpoint, "workflow_runs"):
            if run["workflow_id"] != workflow["id"] or run["path"] != workflow["path"]:
                raise ValueError("inconsistent workflow inventory")
            runs.append(run)
    return runs


def referenced_runs():
    matches = subprocess.run(
        ["git", "grep", "-h", "-o", "-E", "actions/runs/[0-9]+", "HEAD", "--", "."],
        capture_output=True, text=True, check=False,
    )
    if matches.returncode not in (0, 1) or matches.stderr:
        raise ValueError("could not inventory tracked evidence")
    return {int(number) for number in re.findall(r"actions/runs/([0-9]+)", matches.stdout)}


def maintain(repo, apply):
    if (os.environ["GITHUB_EVENT_NAME"] != "workflow_dispatch"
            or os.environ["GITHUB_REF"] != "refs/heads/main"
            or (apply and os.environ.get("DRY_RUN") != "false")):
        raise ValueError("manual dispatch on main required")
    current = {path.as_posix() for path in Path(".github/workflows").iterdir()}
    runs = inventory(repo)
    selected = candidates(runs, referenced_runs(), current) if runs else []
    for run in selected:
        number = run["id"]
        print(f"{'Delete' if apply else 'Would delete'} {number} ({run['path']})", flush=True)
        if apply:
            path = f"actions/runs/{number}"
            live = api(repo, path)
            if (any(live[field] != run[field] for field in ("id", "path", "status", "run_attempt", "workflow_id"))
                    or api(repo, "commits/main")["sha"] != os.environ["GITHUB_SHA"]):
                raise ValueError("main or run changed during maintenance")
            subprocess.run(["gh", "api", "--method", "DELETE", f"repos/{repo}/{path}"],
                           check=True, timeout=45)
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as report:
        print(f"Actions maintenance — {'deleted' if apply else 'would delete'} {len(selected)} retired runs",
              file=report)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--apply", action="store_true")
    maintain(os.environ["GITHUB_REPOSITORY"], parser.parse_args().apply)
