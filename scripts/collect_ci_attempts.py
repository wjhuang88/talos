"""Collect read-only CI metadata for a bounded UTC interval using authenticated gh."""

import argparse
import json
import subprocess
from datetime import datetime, timedelta, timezone
from urllib.parse import urlencode


def api(path):
    result = subprocess.run(["gh", "api", path], capture_output=True, check=True)
    return json.loads(result.stdout)


def runs_in_window(repo, start, end):
    # Actions caps filtered run searches at 1000. Split a saturated interval
    # before pagination so busy periods cannot silently truncate the ledger.
    query = {"created": f"{start.isoformat()}..{end.isoformat()}", "per_page": 100}
    endpoint = f"repos/{repo}/actions/workflows/ci.yml/runs?"
    first = api(endpoint + urlencode(query))
    if first["total_count"] > 1000:
        seconds = int((end - start).total_seconds())
        if seconds == 0:
            raise ValueError("More than 1000 CI runs started in one second")
        middle = start + timedelta(seconds=seconds // 2)
        yield from runs_in_window(repo, start, middle)
        yield from runs_in_window(repo, middle + timedelta(seconds=1), end)
        return
    yield from first["workflow_runs"]
    for page in range(2, (first["total_count"] + 99) // 100 + 1):
        yield from api(endpoint + urlencode(dict(query, page=page)))["workflow_runs"]


def collect(repo, runs):
    for run in runs:
        for number in range(1, run["run_attempt"] + 1):
            endpoint = f"repos/{repo}/actions/runs/{run['id']}/attempts/{number}"
            row = {"run": run["id"], "attempt": number, "run_sha": run["head_sha"],
                   "url": f"{run['html_url']}/attempts/{number}", "jobs": []}
            try:
                attempt = api(endpoint)
                row.update(status=attempt["status"], conclusion=attempt["conclusion"],
                           started=attempt["run_started_at"], event=attempt["event"])
                page = 1
                while True:
                    jobs = api(f"{endpoint}/jobs?per_page=100&page={page}")["jobs"]
                    for job in jobs:
                        steps = [{key: step.get(key) for key in ("number", "name", "conclusion")}
                                 for step in job["steps"]]
                        row["jobs"].append({
                            "id": job["id"], "name": job["name"], "url": job["html_url"],
                            "labels": job["labels"], "conclusion": job["conclusion"],
                            "steps": steps,
                        })
                    if len(jobs) < 100:
                        break
                    page += 1
            except subprocess.CalledProcessError as error:
                if b"HTTP 404" not in error.stderr and b"HTTP 410" not in error.stderr:
                    raise
                row["missing"] = "attempt or jobs unavailable"
            yield row


def utc_second(value):
    timestamp = datetime.fromisoformat(value)
    if timestamp.tzinfo is None or timestamp.microsecond:
        raise ValueError("Specify timezone and whole seconds")
    return timestamp.astimezone(timezone.utc)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("start", nargs="?", type=utc_second)
    parser.add_argument("end", nargs="?", type=utc_second)
    parser.add_argument("--run-id", type=int)
    parser.add_argument("--repo", default="wjhuang88/talos")
    args = parser.parse_args()
    if args.run_id and not (args.start or args.end):
        runs = [api(f"repos/{args.repo}/actions/runs/{args.run_id}")]
    elif not args.run_id and args.start and args.end and args.start <= args.end:
        runs = runs_in_window(args.repo, args.start, args.end)
    else:
        parser.error("Specify a UTC interval or a run ID")
    for record in collect(args.repo, runs):
        print(json.dumps(record, ensure_ascii=False), flush=True)
