"""Verify full PR CI for Release, or eligible PR evidence for a single main push."""
import argparse
import io
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import zipfile

CLASSIFIER = "Classify CI change scope"
SHARED = {CLASSIFIER, "Remote issue / owner reconciliation", "Project governance and claim registration",
          "Windows installer fixture", "Format + Check + Clippy + Test"}
NATIVE = {"Windows workspace validation", "macOS Desktop explicit feature",
          "Windows Desktop explicit feature", "Linux Desktop explicit feature",
          "Linux language bundle host checks", "Windows Rust workspace"}
PREFLIGHT = "macOS workspace preflight"
DOCS = "Documentation checks"


def git(*args):
    return subprocess.check_output(["git", *args], timeout=30)


def api(repo, path):
    return json.loads(subprocess.check_output(["gh", "api", f"repos/{repo}/{path}"], timeout=30))


def documentation(before, commit):
    """Recheck the entire pushed delta with the pre-push policy, never the PR classifier."""
    diff = git("diff", "--no-renames", "--name-status", "-z", before, commit)
    fields = diff.split(b"\0")
    if not diff or fields[-1] or len(fields) % 2 != 1:
        return False
    for status, path in zip(fields[:-1:2], fields[1::2], strict=True):
        if status not in (b"A", b"M") or not path.endswith(b".md"):
            return False
    policy = git("show", f"{before}:scripts/classify_ci_changes.py")
    with tempfile.TemporaryDirectory() as directory:
        output = Path(directory) / "classification"
        subprocess.run([sys.executable, "-I", "-", "--repo", ".", "--base", before,
                        "--head", commit, "--github-output", output],
                       input=policy, stdout=subprocess.DEVNULL, check=True, timeout=60)
        return output.read_text(encoding="utf-8").splitlines()[:1] == ["full_validation=false"]


def attempt_jobs(repo, run, attempt):
    result = api(repo, f"actions/runs/{run['id']}/attempts/{attempt}/jobs?per_page=100")
    jobs = result["jobs"]
    if (len(jobs) != result["total_count"] or len({j["name"] for j in jobs}) != len(jobs)
            or any(j["head_sha"] != run["head_sha"] or j["run_id"] != run["id"]
                   or j["run_attempt"] != attempt or j["status"] != "completed" for j in jobs)):
        raise ValueError("incomplete or inconsistent job list")
    return {j["name"]: j for j in jobs}


def source_matches(repo, run, classifier, number):
    # GitHub gives carried jobs new IDs. Locate only the source log for this exact
    # successful execution. Never fill missing check results from another attempt.
    attempt = run["run_attempt"]
    if classifier["started_at"] < classifier["created_at"]:
        keys = ("started_at", "completed_at", "runner_name", "steps", "conclusion")
        for previous in range(attempt - 1, max(0, attempt - 5), -1):
            job = attempt_jobs(repo, run, previous)[CLASSIFIER]
            if any(job[key] != classifier[key] for key in keys):
                return False
            if job["started_at"] >= job["created_at"]:
                attempt = previous
                break
        else:
            return False
    archive = subprocess.check_output(
        ["gh", "api", f"repos/{repo}/actions/runs/{run['id']}/attempts/{attempt}/logs"], timeout=60)
    with zipfile.ZipFile(io.BytesIO(archive)) as logs:
        path = CLASSIFIER + "/system.txt"
        if logs.namelist().count(path) != 1 or logs.getinfo(path).file_size > 1024 * 1024:
            return False
        system = logs.read(path).decode()
    source = f"{repo}/.github/workflows/ci.yml@refs/pull/{number}/merge"
    return re.findall(r"(?m)^\S+ Job defined at: ([^\r\n]+)\r?$", system) == [source]


def successful(jobs, docs):
    expected = SHARED | ({DOCS} if docs else NATIVE | {PREFLIGHT})
    if any(jobs.get(name, {}).get("conclusion") != "success" for name in expected):
        return False
    if docs and any(jobs.get(name, {}).get("conclusion") != "skipped" for name in NATIVE):
        return False
    step = "Reduced documentation validation" if docs else "Release preflight"
    return [s["conclusion"] for s in jobs[DOCS if docs else PREFLIGHT]["steps"]
            if s["name"] == step] == ["success"]


def evidence(commit, before=None):
    repo = os.environ["GITHUB_REPOSITORY"]
    if not re.fullmatch("[0-9a-f]{40}", commit):
        return None
    parents = git("show", "-s", "--format=%P", commit).decode().split()
    if before is not None and (not parents or parents[0] != before):
        return None
    tree = git("rev-parse", f"{commit}^{{tree}}").decode().strip()
    for pr in api(repo, f"commits/{commit}/pulls"):
        if not (pr["merged_at"] and pr["merge_commit_sha"] == commit
                and pr["base"]["ref"] == "main" and pr["base"]["repo"]["full_name"] == repo
                and pr["head"]["repo"] and pr["head"]["repo"]["full_name"] == repo):
            continue
        head = pr["head"]["sha"]
        if before is not None and (pr["base"]["sha"] != before or parents[1:] not in ([], [head])):
            continue
        if api(repo, f"git/commits/{head}")["tree"]["sha"] != tree:
            continue
        runs = api(repo, f"actions/workflows/ci.yml/runs?event=pull_request&head_sha={head}")
        for run in runs["workflow_runs"][:1]:
            if not (run["head_sha"] == head and run["event"] == "pull_request"
                    and run["path"] == ".github/workflows/ci.yml" and run["status"] == "completed"
                    and run["repository"]["full_name"] == run["head_repository"]["full_name"] == repo
                    and run["conclusion"] == "success"):
                continue
            jobs = attempt_jobs(repo, run, run["run_attempt"])
            full = successful(jobs, False)
            if not full and not (before and successful(jobs, True) and documentation(before, commit)):
                continue
            if source_matches(repo, run, jobs[CLASSIFIER], pr["number"]):
                return run["html_url"]
    return None


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("commit")
    parser.add_argument("--before", help="main push only, allow a verified Markdown-only merge")
    args = parser.parse_args()
    try:
        result = evidence(args.commit, args.before)
    except (KeyError, TypeError, ValueError, OSError, subprocess.SubprocessError, zipfile.BadZipFile) as error:
        print(f"PR proof unavailable ({type(error).__name__}). Run full validation.", file=sys.stderr)
        sys.exit(1)
    if result:
        print(result)
    sys.exit(0 if result else 1)
