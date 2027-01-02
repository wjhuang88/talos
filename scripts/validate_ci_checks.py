"""Review standalone CI checks and nested repository commands as one contract."""

import argparse
import ast
import csv
from datetime import date, datetime, timezone
from hashlib import sha256
from pathlib import Path, PurePosixPath
import re

ROOT = Path(__file__).resolve().parents[1]
INVENTORY = ROOT / "docs/reference/ci-checks.tsv"
WORKFLOW = ROOT / ".github/workflows/ci.yml"
FIELDS = "job contract owner seconds isolation review expires exit signature".split()
SCRIPT = re.compile(r"(?:\bscripts/|(?<![\w.-]))((?:[\w-]+/)*[\w-]+\.(?:py|sh|ps1|awk))\b")


def references(name, text):
    if not name.endswith(".py"):
        for line in text.replace("\\\n", " ").splitlines():
            # The claim validator reads these files as text, without running them.
            if not line.lstrip().startswith("validate_required_file_text "):
                yield from SCRIPT.findall(line.replace("\\", "/"))
        return
    tree = ast.parse(text)
    bindings = {}
    for node in ast.walk(tree):
        if isinstance(node, ast.Assign):
            for target in node.targets:
                if isinstance(target, ast.Name):
                    bindings.setdefault(target.id, []).append(node.value)
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            for alias in node.names:
                yield alias.name.replace(".", "/") + ".py"
        elif isinstance(node, ast.ImportFrom):
            base = PurePosixPath(name).parent if node.level else PurePosixPath()
            module = base / (node.module or "").replace(".", "/")
            yield f"{module}.py"
            for alias in node.names:
                yield f"{module / alias.name}.py"
        elif isinstance(node, ast.Call):
            func = ast.unparse(node.func)
            if func.startswith(("subprocess.", "os.exec")) or func.endswith(".with_name") or func in (
                    "run", "Popen", "check_output", "check_call", "os.system"):
                # A command can be assembled in stages or extended in place.
                # Follow each binding once without executing the helper.
                values, visited = [node], set()
                while values:
                    for part in ast.walk(values.pop()):
                        if isinstance(part, ast.Name) and part.id not in visited:
                            visited.add(part.id)
                            values.extend(bindings.get(part.id, ()))
                        elif isinstance(part, ast.Constant) and isinstance(part.value, str):
                            yield from SCRIPT.findall(part.value.replace("\\", "/"))


def signature(block, root):
    """Bind a step to local command sources, following shared helpers once."""
    pending = {"step": block}
    sources = {}
    while pending:
        name, text = pending.popitem()
        sources[name] = "\n".join(line.rstrip() for line in text.splitlines()
                                  if line.strip() and not line.lstrip().startswith("#"))
        children = {ref.rsplit("scripts/", 1)[-1] for ref in references(name, sources[name])}
        if name.endswith(".py") and "/" in name:
            # Python resolves bare imports beside the script used as the entry point.
            children |= {str(PurePosixPath(name).parent / ref) for ref in children if "/" not in ref}
        for child in children - sources.keys() - pending.keys():
            path = root / "scripts" / child
            if path.is_file():
                if not path.resolve().is_relative_to((root / "scripts").resolve()):
                    raise ValueError(f"Unexpected script location: {child}")
                pending[child] = path.read_text(encoding="utf-8")
    digest = sha256()
    for name, source in sorted(sources.items()):
        digest.update(f"{name}\0{source}\0".encode())
    return digest.hexdigest()[:16]


def inventory(workflow, root=ROOT):
    """Use the repository's two-space job and step layout. Reject unknown shapes."""
    jobs = re.split(r"^  ([\w-]+):\n", workflow.split("\njobs:\n", 1)[1], flags=re.M)
    if jobs[0].strip() or len(set(jobs[1::2])) != len(jobs[1::2]):
        raise ValueError("Unexpected job header")
    checks = {}
    for job, block in zip(jobs[1::2], jobs[2::2]):
        parts = re.split(r"^      - ", block, flags=re.M)
        if not parts[1:]:
            if "\n    uses: ./.github/workflows/plugin-testkit.yml" not in block:
                raise ValueError(f"Unrecognized CI job {job}")
            kit = (root / ".github/workflows/plugin-testkit.yml").read_text(encoding="utf-8")
            checks[job, "Test Kit"] = signature(block + kit, root)
            continue
        if not parts[0].endswith("    steps:\n"):
            raise ValueError(f"Unrecognized steps in {job}")
        actions = []
        for step in parts[1:]:
            first = step.splitlines()[0]
            if first.startswith("uses: "):
                if not first.startswith(("uses: actions/checkout@", "uses: dtolnay/rust-toolchain@",
                                         "uses: Swatinem/rust-cache@", "uses: actions/setup-python@")):
                    raise ValueError(f"Name the new action in {job}")
                actions.append(step)
                continue
            if not first.startswith("name: "):
                raise ValueError(f"Name the standalone check in {job}")
            label = first[6:]
            if not label.strip() or label == "Setup actions" or (job, label) in checks:
                raise ValueError(f"Duplicate CI check {job}/{label}")
            checks[job, label] = signature(step, root)
        if actions:
            checks[job, "Setup actions"] = signature("\n".join(actions), root)
    return checks


def validate(checks, rows, today):
    remaining = checks.copy()
    errors = []
    for row in rows:
        if set(row) != set(FIELDS) or None in row.values():
            raise ValueError(f"Malformed inventory row for {row.get('job')}")
        key = row["job"], row["contract"]
        if key not in remaining or remaining.pop(key) != row["signature"]:
            errors.append(f"New, changed or duplicate check {key}. Review nested commands and cost.")
        if not re.fullmatch(r"@[\w-]+", row["owner"]) or not row["seconds"].isdecimal():
            errors.append(f"Missing owner or measured seconds for {key}")
        empty = ("", "-", "tbd", "none")
        if any(row[field].strip().lower() in empty for field in ("isolation", "review")):
            errors.append(f"Missing isolation reason or review trigger for {key}")
        if row["expires"] == "permanent":
            if re.search(r"\bI\d{3,}\b", key[1], re.I):
                errors.append(f"Iteration check needs an expiry: {key}")
        elif (not re.fullmatch(r"\d{4}-\d{2}-\d{2}", row["expires"])
              or date.fromisoformat(row["expires"]) <= today or row["exit"].strip().lower() in empty):
            errors.append(f"Expired check or missing exit condition: {key}")
    errors.extend(f"Unregistered check {key}" for key in remaining)
    if errors:
        raise ValueError("\n".join(errors))


def check():
    checks = inventory(WORKFLOW.read_text(encoding="utf-8"))
    with INVENTORY.open(encoding="utf-8", newline="") as stream:
        rows = csv.DictReader(stream, delimiter="\t")
        if rows.fieldnames != FIELDS:
            raise ValueError("Unexpected CI inventory header")
        validate(checks, rows, datetime.now(timezone.utc).date())
    return len(checks)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--list", action="store_true", help="Print current commands and review signatures")
    if parser.parse_args().list:
        for key, value in inventory(WORKFLOW.read_text(encoding="utf-8")).items():
            print(*key, value, sep="\t")
    else:
        try:
            count = check()
        except (OSError, ValueError, SyntaxError, csv.Error) as error:
            parser.error(f"{error}\nReview docs/reference/ci-workspace-validation.md before updating ci-checks.tsv.")
        print(f"CI inventory validation passed: {count} checks")
