"""Exercise changed-owner detection and reference checks with real Git history."""
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from validate_governance_documents import changed_owners, problems


class GovernanceDocuments(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.git("init", "-q")
        self.git("config", "user.email", "fixture@example.invalid")
        self.git("config", "user.name", "Fixture")
        self.path = Path("docs/tasks/[sample] α.md")
        self.file = self.root / self.path
        self.file.parent.mkdir(parents=True)
        self.file.write_text("Status: Review\n", encoding="utf-8")

    def git(self, *args):
        return subprocess.check_output(["git", "-C", self.root, *args]).decode().strip()

    def commit(self):
        self.git("add", ".")
        self.git("commit", "-qm", "test")
        return self.git("rev-parse", "HEAD")

    def test_unborn_staged_untracked_and_ignored(self):
        self.file.write_text("**Status**: Complete\n")
        self.assertEqual(list(changed_owners(self.root)), [self.path])
        self.git("add", ".")
        self.assertEqual(list(changed_owners(self.root)), [self.path])
        self.commit()
        (self.root / ".gitignore").write_text("*.md\n")
        other = Path("docs/tasks/new.md")
        (self.root / other).write_text("| task | Completed |\n")
        self.assertEqual(list(changed_owners(self.root)), [other])

    def test_evidence_and_clean_replay(self):
        base = self.commit()
        self.file.write_text("> Document status: Completed\n")
        self.assertIn("lacks owner", next(problems(self.root)))
        self.git("add", ".")
        self.assertIn("lacks owner", next(problems(self.root)))
        self.file.write_text("Status: Complete\nCompletion Commit: invalid\n")
        self.assertIn("no commit SHA", next(problems(self.root)))
        self.file.write_text("Status: Complete\nCompletion Commit: 000000000000\n")
        self.assertIn("unknown commit", next(problems(self.root)))
        self.file.write_text(f"Status: Complete\nCompletion Commit: {base}\n")
        self.assertEqual(list(problems(self.root)), [])
        self.commit()
        self.assertEqual(list(changed_owners(self.root)), [self.path])
        self.file.write_text("Status: Review\n")
        self.assertEqual(list(changed_owners(self.root)), [])

    def test_rename_into_owners_and_delete(self):
        self.commit()
        before = self.root / "outside.md"
        before.write_text("**Status**: Complete\n")
        self.commit()
        after = Path("docs/tasks/new name.md")
        self.git("mv", before.name, str(after))
        self.assertEqual(list(changed_owners(self.root)), [after])
        self.commit()
        (self.root / after).unlink()
        self.assertEqual(list(changed_owners(self.root)), [])

    def test_unchanged_docs_do_not_spawn_git_per_owner(self):
        for index in range(100):
            (self.file.parent / f"{index}.md").write_text("# title\n")
        self.commit()
        self.file.write_text("Status: Review\nnew text\n")
        with patch("subprocess.run", wraps=subprocess.run) as run:
            self.assertEqual(list(changed_owners(self.root)), [])
            self.assertLess(run.call_count, 10)

    def test_active_and_historical_references(self):
        self.commit()
        guide = self.root / "docs/sop/a.md"
        guide.parent.mkdir()
        guide.write_text("[ok](../tasks/ok.md#anchor) [bad](lost.md) [web](https://example.org/x.md)\n"
                         "```\n`src/example.rs`\n```\n`src/missing.rs`\n")
        (self.file.parent / "ok.md").write_text("`src/past.rs`\n")
        errors = list(problems(self.root))
        self.assertEqual(len(errors), 2)
        self.assertIn("lost.md", errors[0])
        self.assertIn("src/missing.rs", errors[1])


if __name__ == "__main__":
    unittest.main()
