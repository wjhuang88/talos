"""Summarize selected CI attempts without saving test output or runner environments."""

import argparse
from collections import Counter, deque
from datetime import datetime
import json
import re
import subprocess

from collect_ci_attempts import api

REPO = "repos/wjhuang88/talos"
WORKSPACES = {"macOS workspace preflight", "Windows workspace validation"}
TIMING = re.compile(r"Finished `(\w+)` profile .* target\(s\) in (?:(\d+)m )?([\d.]+)s$")
BINARY = re.compile(r"Running (?:unittests |tests[\\/]).*[/\\]([\w-]+)-([a-f0-9]{16})(?:\.exe)?\)$")
SUMMARY = re.compile(r"test result: (?:ok|FAILED)\. .* finished in ([\d.]+)s$")
ANSI = re.compile(r"\x1b\[[0-9;]*m")


def seconds(start, end):
    if start and end:
        duration = (datetime.fromisoformat(end) - datetime.fromisoformat(start)).total_seconds()
        if duration >= 0:
            return round(duration, 3)


def parse_log(log):
    """Count finished Cargo intervals and outer libtest reports only."""
    packages, compiling = Counter(), Counter()
    builds, suites = [], []
    cache, restored, start = "unknown", None, None
    image, version, host, rust, fixture = (None,) * 5
    pending, finished = deque(), deque()
    summaries = 0
    running = None
    for raw in log.splitlines():
        stamp, _, text = raw.lstrip("\ufeff").partition(" ")
        if not re.fullmatch(r"[0-9T:.-]+Z", stamp):
            continue
        text = ANSI.sub("", text).strip()
        if re.fullmatch(r"Image: [a-zA-Z0-9_.-]+", text):
            image = text[7:]
        elif image and version is None and re.fullmatch(r"Version: [\d.]+", text):
            version = text[9:]
        elif re.fullmatch(r"host: [a-z0-9_-]+", text):
            host = text[6:]
        elif re.fullmatch(r"rustc [\d.]+ \([a-f0-9]+ [\d-]+\)", text):
            rust = text
        elif text in ("TALOS_TEST_CHECKPOINT_FIXTURE: full", "TALOS_TEST_CHECKPOINT_FIXTURE: compact"):
            fixture = text.split()[-1]
        elif text == "... Restoring cache ...":
            start = stamp
        elif text == "No cache found.":
            cache, restored = "cold", seconds(start, stamp)
        elif match := re.fullmatch(r'Restored from cache key "[^"]+" full match: (true|false)\.', text):
            cache = "exact" if match[1] == "true" else "fallback"
            restored = seconds(start, stamp)
        elif match := re.fullmatch(r"Compiling ([\w-]+ v[\w.+-]+)(?: .*)?", text):
            packages[match[1]] += 1
            compiling[match[1]] += 1
        elif match := TIMING.fullmatch(text):
            builds.append(dict(profile=match[1], end=stamp, packages=compiling,
                               seconds=60 * int(match[2] or 0) + float(match[3])))
            compiling = Counter()
            pending.clear()
            finished.clear()
            summaries = 0
            running = None
        elif match := BINARY.fullmatch(text):
            # Cargo's stderr may lead several suites or trail the stdout
            # banner. Both streams retain the same test executable order.
            suite = dict(binary=match[1], artifact=match[2], start=stamp, seconds=None, summaries=0)
            suites.append(suite)
            if match[1] != "supervised_stdio_macos":  # harness = false in talos-mcp
                pending.append(suite)
        elif text.startswith(("Running ", "##[group]Run ")):
            pending.clear()
            finished.clear()
            summaries = 0
            running = None
        elif running is None and (match := re.fullmatch(r"running (\d+) tests?", text)):
            running = int(match[1])
        elif running is not None and (match := SUMMARY.fullmatch(text)):
            summaries += 1
            # An uncaptured child can emit its own summary or exit without
            # one. Count only the summary covering the outer banner.
            counts = re.findall(r"(\d+) (?:passed|failed|ignored|measured);", text)
            if sum(map(int, counts)) == running:
                finished.append((float(match[1]), summaries))
                summaries = 0
                running = None
        # A small suite may finish before its own stderr header arrives.
        if pending and finished:
            suite = pending.popleft()
            suite["seconds"], suite["summaries"] = finished.popleft()
    return dict(image=image, image_version=version, host=host, toolchain=rust, fixture=fixture,
                cache=cache, restore_s=restored, compiling=sum(packages.values()),
                distinct=len(packages), workspace_compiles={k: v for k, v in packages.items()
                                                         if k.startswith("talos-")},
                cargo_s=round(sum(b["seconds"] for b in builds), 2) if builds else None,
                test_s=(round(sum(t["seconds"] for t in suites if t["seconds"] is not None), 2)
                        if any(t["seconds"] is not None for t in suites) else None),
                builds=builds, suites=suites, unfinished=compiling)


def execution_key(job):
    # The API can assign new job IDs to unchanged results on a partial retry.
    return job["name"], job["started_at"], job["completed_at"]


def job_report(job, attempt, read_log, reused=False):
    """Retain retries, skipped jobs and gaps, even if no logs survive."""
    row = dict(job=job["id"], name=job["name"], result=job["conclusion"],
               steps=[{k: step[k] for k in ("name", "conclusion", "started_at", "completed_at")}
                      for step in job.get("steps", [])],
               queue_s=seconds(job["created_at"], job["started_at"]),
               elapsed_s=seconds(job["started_at"], job["completed_at"]))
    if reused or job["run_attempt"] != attempt or job["conclusion"] == "skipped":
        # Copied results retain old start and end times under a new job ID.
        row.update(queue_s=None, elapsed_s=None, excluded="skipped or reused")
        return row
    if job["conclusion"] == "cancelled":
        row["excluded"] = "cancelled"
        return row
    log = read_log(job["id"])
    if not log:
        row["excluded"] = "missing log"
        return row
    row.update(parse_log(log))
    if job["conclusion"] != "success" or attempt != 1:
        row["excluded"] = "failure or retry"
    elif row["unfinished"] or any(row[k] is None for k in ("queue_s", "elapsed_s", "cargo_s", "test_s", "restore_s")):
        row["excluded"] = "incomplete timings"
    else:
        residual = round(row["elapsed_s"] - row["cargo_s"] - row["test_s"] - row["restore_s"], 2)
        if residual < 0:
            row["excluded"] = "overlapping times"
        else:
            row["other_s"] = residual
    return row


def read_log(job):
    # The response stays in memory. Only allowlisted metadata is serialized.
    try:
        result = subprocess.run(["gh", "api", "--allow-escape-sequences",
                                 f"{REPO}/actions/jobs/{job}/logs"],
                                capture_output=True, timeout=120)
    except subprocess.TimeoutExpired:
        return None
    if result.returncode == 0:
        return result.stdout.decode("utf-8-sig", errors="replace")


def report(run_id):
    endpoint = f"{REPO}/actions/runs/{run_id}"
    run = api(endpoint)
    seen = set()
    for attempt in range(1, run["run_attempt"] + 1):
        path = f"{endpoint}/attempts/{attempt}"
        data = api(path)
        jobs = api(f"{path}/jobs?per_page=100")
        if jobs["total_count"] != len(jobs["jobs"]):
            raise ValueError("Incomplete job inventory")
        times = [seconds(j["started_at"], j["completed_at"]) for j in jobs["jobs"]
                 if j["conclusion"] != "skipped" and j["run_attempt"] == attempt
                 and execution_key(j) not in seen]
        workspaces = [job_report(j, attempt, read_log, execution_key(j) in seen)
                      for j in jobs["jobs"] if j["name"] in WORKSPACES]
        for row in workspaces:
            if data["conclusion"] != "success":
                row.setdefault("excluded", "unsuccessful route")
            elif row.get("cache") not in ("exact", "cold") or not all(
                    row.get(k) for k in ("image", "image_version", "host", "toolchain", "fixture")):
                row.setdefault("excluded", "fallback or unknown environment")
        yield dict(run=run_id, attempt=attempt, sha=data["head_sha"], event=data["event"],
                   result=data["conclusion"], created=data["created_at"],
                   runner_s=sum(times) if times and None not in times else None,
                   route=sorted(j["name"] for j in jobs["jobs"] if j["conclusion"] != "skipped"),
                   workspaces=workspaces)
        seen.update(map(execution_key, jobs["jobs"]))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("run", nargs="+", type=int)
    for run_id in parser.parse_args().run:
        for record in report(run_id):
            print(json.dumps(record), flush=True)
