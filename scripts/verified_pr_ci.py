"""Look up a successful full CI run for the PR that produced a main commit."""
import io
import re
import zipfile
import json
import os
import subprocess
import sys


def output(*args):
    return subprocess.check_output(args, text=True).strip()


def evidence(commit):
    repo = os.environ["GITHUB_REPOSITORY"]

    def api(path):
        return json.loads(output("gh", "api", f"repos/{repo}/{path}"))

    tree = output("git", "rev-parse", f"{commit}^{{tree}}")
    for pr in api(f"commits/{commit}/pulls"):
        if not (pr["merged_at"] and pr["merge_commit_sha"] == commit
                and pr["base"]["ref"] == "main" and pr["base"]["repo"]["full_name"] == repo
                and pr["head"]["repo"] and pr["head"]["repo"]["full_name"] == repo):
            continue
        head = pr["head"]["sha"]
        if api(f"git/commits/{head}")["tree"]["sha"] != tree:
            continue
        runs = api(f"actions/workflows/ci.yml/runs?event=pull_request&head_sha={head}")
        for run in runs["workflow_runs"][:1]:
            if run["head_sha"] != head or run["conclusion"] != "success":
                continue
            jobs = api(f"actions/runs/{run['id']}/attempts/{run['run_attempt']}/jobs?per_page=100")
            passed = {job["name"] for job in jobs["jobs"] if job["conclusion"] == "success"}
            required = {"macOS workspace preflight", "Windows workspace validation",
                        "macOS Desktop explicit feature", "Windows Desktop explicit feature",
                        "Linux Desktop explicit feature", "Linux language bundle host checks",
                        "Windows installer fixture", "Project governance and claim registration",
                        "Remote issue / owner reconciliation", "Classify CI change scope",
                        "Format + Check + Clippy + Test", "Windows Rust workspace"}
            if required <= passed:
                # The REST run can omit pull_requests on a squash merge.
                # The runner-generated system log identifies its actual PR ref.
                archive = subprocess.check_output(["gh", "api",
                    f"repos/{repo}/actions/runs/{run['id']}/attempts/{run['run_attempt']}/logs"])
                with zipfile.ZipFile(io.BytesIO(archive)) as logs:
                    system = logs.read("Classify CI change scope/system.txt").decode()
                source = f"{repo}/.github/workflows/ci.yml@refs/pull/{pr['number']}/merge"
                if re.search(r"(?m)^\S+ Job defined at: " + re.escape(source) + r"\r?$", system):
                    return run["html_url"]
    return None


if __name__ == "__main__":
    result = evidence(sys.argv[1])
    if result:
        print(result)
    sys.exit(0 if result else 1)
