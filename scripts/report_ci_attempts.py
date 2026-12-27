"""Summarize the JSONL output of collect_ci_attempts without erasing retries."""

import argparse
import json
import hashlib
from datetime import datetime, timezone
from collections import Counter, defaultdict
from pathlib import Path


FAILED = {"failure", "timed_out", "startup_failure", "action_required", "stale"}


def failure_stage(job):
    failed = sorted((s for s in job["steps"] if s["conclusion"] in FAILED),
                    key=lambda step: step["number"])
    stage = failed[0]["name"] if failed else None
    if stage in {"Require both native Windows validation jobs", "Require applicable macOS checks",
                 "Require workspace, language bundle and Desktop checks",
                 "Require all selected workspace, platform and packaging checks"}:
        category = "aggregate"
    elif stage in {"Validate open Issue ownership and synchronization comments",
                   "Validate project governance", "Validate collaboration claims",
                   "Check workflow inventory, routing, reports and release fixtures"}:
        category = "governance"
    elif stage in {"Format", "Check workspace", "Clippy workspace", "Build Windows workspace test binaries",
                   "Lint changed Actions workflows"}:
        category = "build or static checks"
    elif stage == "Test workspace":
        category = "test execution"
    else:
        category = "unknown"
    return stage, category


def runner_os(labels):
    for label in labels:
        family = label.lower().split("-")[0]
        if family in {"macos", "windows", "ubuntu", "linux"}:
            return "linux" if family == "ubuntu" else family
    return "unknown"


# Reviewed values describe the complete attempt, including the executed job set.
INPUT_FIELDS = {"checkout", "runner_image", "toolchain", "features", "fixture", "jobs", "command"}


def complete_inputs(record):
    values = record.get("verified_inputs")
    if not isinstance(values, dict) or not INPUT_FIELDS.issubset(values):
        return None
    for key in INPUT_FIELDS:
        value = values[key]
        if not isinstance(value, str) or value.strip().lower() in {"", "unknown", "unavailable"}:
            return None
    if not record.get("input_evidence_url"):
        return None
    return values


def summarize(rows, as_of=None):
    as_of = as_of or datetime.now(timezone.utc)
    groups = defaultdict(dict)
    results = Counter()
    jobs = Counter()
    missing = []
    failures = []
    categories = Counter()
    fingerprints = Counter()
    known_failures = Counter()
    input_records = []
    unattributed = 0
    by_os = Counter()
    by_layer = Counter()
    for row in rows:
        attempts = groups[row["run"]]
        number = row["attempt"]
        if number in attempts:
            raise ValueError(f"Duplicate run {row['run']} attempt {number}")
        attempts[number] = row
        results[row.get("conclusion") or "unavailable"] += 1
        inputs = row.get("verified_inputs", {})
        input_records.append({"run": row["run"], "attempt": number, "run_sha": row.get("run_sha"),
                              "verified_inputs": inputs, "evidence": row.get("input_evidence_url"),
                              "missing": sorted(INPUT_FIELDS - inputs.keys())})
        for job in row["jobs"]:
            jobs[job.get("conclusion") or "unavailable"] += 1
            if job.get("conclusion") in FAILED:
                stage, category = failure_stage(job)
                platform = runner_os(job.get("labels", []))
                signature = json.dumps([platform, job.get("name"), stage, category])
                fingerprint = hashlib.sha256(signature.encode()).hexdigest()[:24]
                attribution = job.get("reviewed", {})
                known = attribution.get("signature")
                if category != "aggregate" and known:
                    known_failures[known] += 1
                layer = attribution.get("layer", "unknown")
                if category in {"governance", "build or static checks", "aggregate"}:
                    layer = "not applicable"
                if category != "aggregate":
                    fingerprints[fingerprint] += 1
                    by_os[platform] += 1
                    by_layer[layer] += 1
                    categories[category] += 1
                age = None
                cause = attribution.get("confirmed_cause") if attribution.get("url") else None
                if category != "aggregate" and not cause:
                    unattributed += 1
                if not cause and category != "aggregate" and row.get("started"):
                    observed = datetime.fromisoformat(row["started"].replace("Z", "+00:00"))
                    age = (as_of - observed).days
                failures.append({"triage_owner": attribution.get("owner", "@wjhuang88"),
                                 "confirmed_cause": cause, "signature": known, "evidence": attribution.get("url"),
                                 "disposition": attribution.get("disposition",
                                      "downstream gate" if category == "aggregate" else "needs triage"),
                                 "fingerprint": fingerprint, "os": platform, "layer": layer,
                                 "unknown_age_days": age, "job": job["id"], "url": job["url"], "attempt": number,
                                 "run": row["run"], "stage": stage, "category": category})
        if row.get("missing"):
            missing.append(row["url"])

    eligible = successes = comparable = discordant = unknown = 0
    absent = []
    comparable_pairs = []
    for run, attempts in groups.items():
        absent.extend([run, n] for n in range(1, max(attempts) + 1) if n not in attempts)
        first = attempts.get(1, {})
        if first.get("status") == "completed" and first.get("conclusion") in {"success", "failure", "timed_out"}:
            eligible += 1
            successes += first["conclusion"] == "success"
        for n, retry in attempts.items():
            if n == 1:
                continue
            prior = attempts.get(n - 1, {})
            # A workflow head alone cannot identify checkout, inputs or which jobs reran.
            inputs = complete_inputs(retry)
            if (not inputs or inputs != complete_inputs(prior)
                    or not retry.get("run_sha") or retry["run_sha"] != prior.get("run_sha")
                    or any(r.get("conclusion") not in {"success", "failure", "timed_out"} for r in (prior, retry))):
                unknown += 1
                continue
            comparable_pairs.append({"run": run, "attempts": [n - 1, n],
                                     "evidence": [prior["input_evidence_url"], retry["input_evidence_url"]]})
            comparable += 1
            discordant += prior["conclusion"] != retry["conclusion"]
    return {"first_attempt": {"success": successes, "eligible": eligible},
            "adjacent_retry_pairs": {"discordant": discordant, "comparable": comparable,
                                     "excluded": unknown},
            "comparable_pair_evidence": comparable_pairs,
            "attempt_inputs": input_records,
            "repeated_reviewed_failures": {key: n for key, n in known_failures.items() if n > 1},
            "attempt_outcomes": dict(results), "job_outcomes": dict(jobs),
            "repeated_stage_fingerprints": {key: n for key, n in fingerprints.items() if n > 1},
            "nonaggregate_failures_by_os": dict(by_os), "nonaggregate_failures_by_layer": dict(by_layer),
            "unattributed_failures": unattributed, "failed_jobs": failures, "nonaggregate_failure_counts": dict(categories),
            "missing_attempt_numbers": absent, "incomplete_records": missing}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ledger", type=Path)
    parser.add_argument("--evidence", type=Path,
                        help="Reviewed JSON inputs indexed by run/attempt, with evidence URLs")
    args = parser.parse_args()
    evidence = json.loads(args.evidence.read_text()) if args.evidence else {}

    with args.ledger.open() as ledger:
        rows = []
        for line in ledger:
            row = json.loads(line)
            key = f"{row['run']}/{row['attempt']}"
            if key in evidence:
                row["verified_inputs"] = evidence[key].get("verified_inputs", {})
                row["input_evidence_url"] = evidence[key].get("input_evidence_url")
                for job in row["jobs"]:
                    job["reviewed"] = evidence[key].get("jobs", {}).get(str(job["id"]), {})
            rows.append(row)
        print(json.dumps(summarize(rows), indent=2))
