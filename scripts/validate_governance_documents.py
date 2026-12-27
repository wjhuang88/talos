"""Check Markdown references and new completion claims in one pass."""
from pathlib import Path
import os
import re
import subprocess
import sys

OWNERS = ("docs/iterations", "docs/tasks", "docs/backlog/active")
COMPLETE = re.compile(
    rb"^\s*(?:>\s*)?Document\s+status:\s*Complete|^\s*(?:\*\*Status\*\*|Status):\s*Complete"
    rb"|^.*\|\s*Complete(?:d)?\b", re.I
)
LINK = re.compile(r"\[[^\]\n]+\]\(([^)#\n]+\.md)(?:#[^)\n]+)?\)")
SOURCE = re.compile(r"`(src/[A-Za-z0-9_./@-]+\.[A-Za-z0-9]+)`")


def git(root, *args):
    return subprocess.check_output(["git", "--literal-pathspecs", "-C", root, *args])


def changed_owners(root):
    """Use the worktree including staged changes, or replay HEAD on clean checkouts."""
    head = git(root, "rev-parse", "--revs-only", "HEAD").strip()
    base = "HEAD"
    if not head:
        base = subprocess.check_output(
            ["git", "-C", root, "hash-object", "-t", "tree", "--stdin"], input=b""
        ).decode().strip()
    else:
        dirty = subprocess.run(["git", "-C", root, "diff", "--quiet", "HEAD", "--"])
        if dirty.returncode == 0:
            parents = git(root, "rev-list", "--parents", "-1", "HEAD").split()
            if len(parents) > 1:
                base = "HEAD^"
        elif dirty.returncode != 1:
            dirty.check_returncode()
    changed = git(root, "diff", "--name-only", "--no-renames", "-z", base, "--", *OWNERS)
    others = git(root, "ls-files", "--others", "-z", "--", *OWNERS)
    untracked = set(others.split(b"\0"))
    for entry in sorted(set(changed.split(b"\0")) | untracked):
        if not entry.endswith(b".md"):
            continue
        path = Path(os.fsdecode(entry))
        file = root / path
        if file.is_symlink() or not file.is_file():
            continue
        if entry in untracked:
            lines = file.read_bytes().splitlines()
        else:
            patch = git(root, "diff", "--no-renames", "--unified=0", base, "--", path)
            lines = (line[1:] for line in patch.splitlines() if line.startswith(b"+"))
        if any(COMPLETE.search(line) for line in lines):
            yield path


def problems(root):
    for path in changed_owners(root):
        text = (root / path).read_text(encoding="utf-8")
        evidence = re.findall(r"^.*Completion Commits?:.*$", text, re.I | re.M)
        if not evidence:
            yield f"completion status change lacks owner completion evidence: {path} (add 'Completion Commit: <existing SHA>')"
            continue
        hashes = set(re.findall(r"[0-9a-fA-F]{7,40}", "\n".join(evidence)))
        if not hashes:
            yield f"completion status change has no commit SHA in completion evidence: {path}"
        for sha in sorted(hashes):
            if subprocess.run(["git", "-C", root, "rev-parse", "--verify", "-q", sha + "^{commit}"],
                              stdout=subprocess.DEVNULL).returncode:
                yield f"completion evidence references an unknown commit '{sha}': {path}"

    sources = [root / name for name in ("AGENTS.md", "EVOLUTION.md", "README.md")]
    sources.extend((root / "docs").rglob("*.md"))
    for source in sources:
        if not source.is_file():
            continue
        path = source.relative_to(root).as_posix()
        active = path == "AGENTS.md" or path.startswith(("docs/reference/", "docs/sop/"))
        fenced = False
        references = set()
        for line in source.read_text(encoding="utf-8").splitlines():
            for link in LINK.findall(line):
                if "://" not in link and "<" not in link and not (source.parent / link).is_file():
                    yield f"broken Markdown link: {path} -> {link}"
            if "```" in line:
                fenced = not fenced
            elif active and not fenced:
                references.update(SOURCE.findall(line))
        for ref in sorted(references):
            if "MyPage" not in ref and "Example" not in ref and not (root / ref).exists():
                yield f"missing explicit source path referenced by active governance: {path} -> {ref}"


if __name__ == "__main__":
    errors = list(problems(Path(sys.argv[1]).resolve()))
    for message in errors:
        print(f"ERROR: {message}")
    sys.exit(bool(errors))
