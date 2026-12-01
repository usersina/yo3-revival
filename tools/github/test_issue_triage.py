#!/usr/bin/env python3
"""The issue rules (.github/scripts/issue_triage.py): which new reports get the first reply and `needs info`, and when
the daily sweep reminds and closes. The bodies are the issue forms' own markdown, as players filled them in."""
import importlib.util
import unittest
from datetime import datetime, timedelta, timezone
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("issue_triage", REPO / ".github/scripts/issue_triage.py")
triage = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(triage)


def form(version="_No response_", logs="_No response_", what="The game froze at the janken."):
    return (f"### What happened?\n\n{what}\n\n### Steps to reproduce\n\n_No response_\n\n### Where?\n\nNone\n\n"
            f"### Application version\n\n{version}\n\n### Report ID or logs (optional)\n\n{logs}\n\n### System details\n\n_No response_\n")


RELEASES = [(0, 1, 31), (0, 1, 30), (0, 1, 29)]


class FirstReply(unittest.TestCase):
    def test_a_report_without_version_or_logs_asks_for_both_with_the_guide(self):
        reply = triage.first_reply(form(), RELEASES)
        self.assertIn("Your version", reply)
        self.assertIn("Your logs", reply)
        self.assertIn(triage.GUIDE, reply)
        self.assertIn("closes by itself", reply)

    def test_a_report_with_a_version_and_a_report_id_gets_no_reply(self):
        self.assertIsNone(triage.first_reply(form("v0.1.31 (c3c9f0d)", "Report ID: R-7K3Q-M2PA."), RELEASES))

    def test_an_attached_report_file_counts_as_logs(self):
        attached = "[yo3-revival-report-20261201-101010.zip](https://github.com/user-attachments/files/123/yo3-revival-report.zip)"
        self.assertIsNone(triage.first_reply(form("0.1.30", attached), RELEASES))
        self.assertIn("Your logs", triage.first_reply(form("0.1.30", "I don't have them"), RELEASES))
        self.assertIsNone(triage.first_reply(form("0.1.31", "I typed /p Server bug janken stuck"), RELEASES), "the duel's recording")

    def test_an_old_version_is_asked_to_update_first(self):
        reply = triage.first_reply(form("v0.1.19 (abc)", "R-7K3Q-M2PA"), RELEASES)
        self.assertIn("v0.1.31 is out", reply)
        self.assertNotIn("Your logs", reply)
        self.assertIsNone(triage.first_reply(form("v0.1.30", "R-7K3Q-M2PA"), RELEASES), "the newest two are current")

    def test_the_form_sections_read_empty_answers_as_missing(self):
        self.assertIsNone(triage.version_of(form()))
        self.assertEqual(triage.version_of(form("v0.1.31 (c3c9f0d)")), (0, 1, 31))
        self.assertEqual(triage.section(form(), "Where?"), "")


class Clock(unittest.TestCase):
    def test_a_reminder_after_a_week_once_and_a_close_after_two(self):
        start = datetime(2026, 12, 1, tzinfo=timezone.utc)
        self.assertIsNone(triage.due(start, start + timedelta(days=6), False))
        self.assertEqual(triage.due(start, start + timedelta(days=7), False), "remind")
        self.assertIsNone(triage.due(start, start + timedelta(days=8), True), "one reminder")
        self.assertEqual(triage.due(start, start + timedelta(days=14), True), "close")

    def test_only_players_reports_get_the_first_reply(self):
        issue = lambda labels, user="player": {"labels": [{"name": l} for l in labels], "user": {"login": user}}
        self.assertTrue(triage.needs_triage(issue(["bug"])))
        self.assertTrue(triage.needs_triage(issue(["bug", "duels"])))
        self.assertFalse(triage.needs_triage(issue(["idea"])))
        self.assertFalse(triage.needs_triage(issue(["setup help"])), "setup help is answered by hand")
        self.assertFalse(triage.needs_triage(issue(["bug", "frozen"])))
        self.assertFalse(triage.needs_triage(issue(["bug"], triage.owner())), "the maintainer's own")


if __name__ == "__main__":
    unittest.main()
