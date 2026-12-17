#!/usr/bin/env python3
"""Offline regressions for closed-Issue owner reconciliation."""

import sys
import unittest

sys.dont_write_bytecode = True
from validate_remote_issue_owners import owner_is_terminal


class TerminalOwnerTests(unittest.TestCase):
    def test_superseded_cancelled_owner_is_terminal(self):
        self.assertTrue(owner_is_terminal("# TASK-001\n\n**Status**: Cancelled / Superseded\n"))

    def test_plain_cancelled_owner_is_terminal(self):
        self.assertTrue(owner_is_terminal("**Status**: Cancelled\n"))

    def test_existing_completion_forms_remain_supported(self):
        for text in ("**Status**: Complete", "Status: Complete / Closed"):
            with self.subTest(text=text):
                self.assertTrue(owner_is_terminal(text))

    def test_plain_complete_in_owner_header(self):
        self.assertTrue(owner_is_terminal("# TOOL-028\n\nStatus: Complete\n\nCompletion Commit: 93b45517\n"))
        self.assertTrue(owner_is_terminal("Status: Complete"))

    def test_plain_complete_in_history_does_not_close_an_owner(self):
        for text in (
            "# TASK-001\n\nStatus: Active\n\n## History\n\nStatus: Complete",
            "# TASK-001\n\n> Status: Complete",
            "# TASK-001\n\n```md\nStatus: Complete\n```",
            "# TASK-001\n\n    Status: Complete",
            "# TASK-001\n\nStatus: CompleteLater",
            "# TASK-001\n\nStatus: Complete after review",
        ):
            with self.subTest(text=text):
                self.assertFalse(owner_is_terminal(text))

    def test_active_or_historical_cancellation_is_not_terminal(self):
        for text in (
            "**Status**: Active\nCancellation remains planned.",
            "> **Status**: Cancelled / Superseded",
            "**Status**: Deferred\nThe previous task was Cancelled / Superseded.",
            "**Status**: CancelledLater",
        ):
            with self.subTest(text=text):
                self.assertFalse(owner_is_terminal(text))


if __name__ == "__main__":
    unittest.main()
