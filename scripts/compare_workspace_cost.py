"""Check the frozen CI-001 budgets for two reviewed, paired sets of full runs."""

import argparse
import json
import math
from pathlib import Path
import re
from statistics import median
import subprocess

from report_workspace_cost import WORKSPACES
from verified_pr_ci import NATIVE, PREFLIGHT, SHARED


def measure(before, after, limit=None):
    for values in (before, after):
        if not all(type(v) in (int, float) and math.isfinite(v) and v >= 0 for v in values):
            raise ValueError("Incomplete or invalid timing")
    old, new = median(before), median(after)
    if limit is not None and min(before + after) == 0:
        raise ValueError("Missing measured duration")
    result = dict(baseline=[min(before), old, max(before)], candidate=[min(after), new, max(after)],
                  change_pct=round(100 * (new - old) / old, 2) if old else None)
    if limit is not None:
        result.update(limit_pct=limit, passed=new * 100 <= old * (100 + limit))
    return result


def compare(baseline, candidate):
    """Reject mismatches. Never fill a cohort with a retry or a partial route."""
    seen, inputs = set(), set()
    groups = []
    for rows in (baseline, candidate):
        grouped = {"exact": [], "cold": []}
        for r in rows:
            route = tuple(sorted(r["route"]))
            if (r["run"] in seen or r["attempt"] != 1 or r["result"] != "success"
                    or not (NATIVE | SHARED | {PREFLIGHT}).issubset(route)):
                raise ValueError(f"Duplicate or ineligible full run {r['run']}")
            seen.add(r["run"])
            jobs = {j["name"]: j for j in r["workspaces"]}
            if len(r["workspaces"]) != len(WORKSPACES) or jobs.keys() != WORKSPACES:
                raise ValueError("Missing or duplicate workspace")
            cache = {j["cache"] for j in jobs.values()}
            if len(cache) != 1 or not cache.issubset(grouped):
                raise ValueError("Expected a paired cold or exact-hit run")
            for job in jobs.values():
                env = tuple(job[k] for k in ("host", "image", "image_version", "toolchain", "fixture"))
                if job["result"] != "success" or "excluded" in job or not all(env):
                    raise ValueError(f"Ineligible job in {r['run']}")
                inputs.add((job["name"], r["event"], route, env))
            grouped[cache.pop()].append(dict(jobs, route=r))
        if len({r["sha"] for r in rows}) != 1 or any(len(group) < 3 for group in grouped.values()):
            raise ValueError("Require one revision and at least three paired runs per cohort")
        groups.append(grouped)
    if baseline[0]["sha"] == candidate[0]["sha"]:
        raise ValueError("Baseline and candidate must be distinct revisions")
    if len(inputs) != len(WORKSPACES):
        raise ValueError("Runner, toolchain, fixture or route mismatch")

    result = {"baseline": baseline[0]["sha"], "candidate": candidate[0]["sha"], "within_budget": True}
    for cache in ("exact", "cold"):
        metrics = {"elapsed_s": -10 if cache == "exact" else 5,
                   "cargo_s": -15 if cache == "exact" else None, "queue_s": None}
        result[cache] = {"runs": [[row["route"]["run"] for row in group[cache]] for group in groups]}
        for name in [*sorted(WORKSPACES), "route"]:
            result[cache][name] = {}
            for key, limit in ({"runner_s": 5} if name == "route" else metrics).items():
                values = [[row[name][key] for row in group[cache]] for group in groups]
                item = measure(*values, limit)
                result[cache][name][key] = item
                if not item.get("passed", True):
                    result["within_budget"] = False
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    args = parser.parse_args()
    try:
        sets = [[json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()]
                for path in (args.baseline, args.candidate)]
        result = compare(*sets)
    except (KeyError, TypeError, ValueError, OSError) as error:
        parser.error(f"Cannot compare measurements: {error}")
    revisions = [result["baseline"], result["candidate"]]
    if not all(re.fullmatch("[0-9a-f]{40}", rev) for rev in revisions):
        parser.error("Invalid revision")
    diff = subprocess.run(["git", "diff", "--quiet", *revisions, "--", "crates", "Cargo.toml", "Cargo.lock",
                           ".cargo", "rust-toolchain.toml", "tests/fixtures"], timeout=30)
    if diff.returncode:
        parser.error("Revisions unavailable or product, lockfile, toolchain or fixture inputs differ")
    print(json.dumps(result, indent=2))
    raise SystemExit(0 if result["within_budget"] else 1)
