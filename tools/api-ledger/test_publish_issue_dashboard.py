"""Verify Issue Artifact publication logic offline; never uses a live token."""

from pathlib import Path
import json
import tempfile
import unittest

import publish_issue_dashboard as publisher

SHA = "a" * 40
OLD_SHA = "0" * 40
NEW_SHA = "b" * 40
RUN = "123"


def body(sha, run=RUN):
    return (f'<!doctype html><a href="https://github.com/{publisher.REPO}/commit/{sha}">'
            f'<a href="https://github.com/{publisher.REPO}/actions/runs/{run}">')


BODY = body(SHA)


class Publisher(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.directory = Path(scratch.name)
        (self.directory / "summary.json").write_text(json.dumps({"commit": SHA}), encoding="utf8")
        (self.directory / "issue-dashboard.html").write_text(BODY, encoding="utf8")
        self.main_sha = SHA
        self.compare_status = {}
        self.item = {"id": publisher.ARTIFACT_ID, "number": 1, "type": "embedded_html",
                     "body": body(OLD_SHA)}
        self.calls = []

    def request(self, method, path, payload=None):
        self.calls.append((method, path, payload))
        if path == publisher.MAIN:
            return {"object": {"sha": self.main_sha}}
        if path.startswith(publisher.COMPARE):
            pair = tuple(path[len(publisher.COMPARE):].split("...", 1))
            self.assertEqual(len(pair), 2)
            return {"status": self.compare_status.get(pair, "ahead")}
        self.assertEqual(path, publisher.ISSUE_ARTIFACT)
        if method == "PATCH":
            self.assertEqual(payload, {"body": BODY})
            self.item["body"] = payload["body"]
            return dict(self.item)
        self.assertEqual(method, "GET")
        return {"artifact": dict(self.item)}

    def run_publish(self):
        return publisher.publish(self.directory, SHA, RUN, self.request)

    def writes(self):
        return [c for c in self.calls if c[0] != "GET"]

    def compares(self):
        return [path for method, path, _ in self.calls if path.startswith(publisher.COMPARE)]

    def test_patch_once_and_verify_readback(self):
        self.assertIn("published and verified", self.run_publish())
        self.assertEqual(self.writes(), [("PATCH", publisher.ISSUE_ARTIFACT, {"body": BODY})])
        self.assertEqual(self.calls[-1], ("GET", publisher.ISSUE_ARTIFACT, None))
        self.assertEqual(self.compares(), [f"{publisher.COMPARE}{OLD_SHA}...{SHA}"])

    def test_stale_run_newer_than_the_artifact_writes(self):
        self.main_sha = NEW_SHA
        result = self.run_publish()
        self.assertIn("newest verified main", result)
        self.assertEqual(self.writes(), [("PATCH", publisher.ISSUE_ARTIFACT, {"body": BODY})])
        self.assertEqual(self.compares(), [
            f"{publisher.COMPARE}{SHA}...{NEW_SHA}",
            f"{publisher.COMPARE}{OLD_SHA}...{SHA}",
        ])

    def test_run_outside_current_main_does_not_write(self):
        self.main_sha = NEW_SHA
        self.compare_status[(SHA, NEW_SHA)] = "diverged"
        self.assertIn("not inside current main", self.run_publish())
        self.assertEqual(self.writes(), [])

    def test_older_run_does_not_replace_a_newer_artifact(self):
        self.main_sha = "c" * 40
        self.item["body"] = body(NEW_SHA)
        self.compare_status[(NEW_SHA, SHA)] = "behind"
        self.assertIn("published dashboard is newer", self.run_publish())
        self.assertEqual(self.writes(), [])

    def test_unversioned_artifact_does_not_write(self):
        self.item["body"] = "old"
        self.assertIn("lacks a verified revision", self.run_publish())
        self.assertEqual(self.writes(), [])

    def test_same_revision_with_a_changed_body_writes(self):
        self.item["body"] = body(SHA, "456")
        self.assertIn("published and verified", self.run_publish())
        self.assertEqual(self.writes(), [("PATCH", publisher.ISSUE_ARTIFACT, {"body": BODY})])

    def test_unchanged_body_does_not_write(self):
        self.item["body"] = BODY
        self.assertIn("already current", self.run_publish())
        self.assertEqual(self.writes(), [])

    def test_wrong_artifact_identity_does_not_write(self):
        self.item["id"] += 1
        with self.assertRaises(ValueError):
            self.run_publish()
        self.assertEqual(self.writes(), [])

    def test_wrong_run_or_sha_does_not_write(self):
        with self.assertRaises(ValueError):
            publisher.publish(self.directory, SHA, "456", self.request)
        with self.assertRaises(ValueError):
            publisher.publish(self.directory, NEW_SHA, RUN, self.request)
        self.assertEqual(self.calls, [])

    def test_unconfirmed_write_does_not_retry(self):
        def wrong(method, path, data=None):
            result = self.request(method, path, data)
            if method == "PATCH":
                result["body"] = "unexpected"
            return result
        with self.assertRaises(ValueError):
            publisher.publish(self.directory, SHA, RUN, wrong)
        self.assertEqual(len(self.writes()), 1)

    def test_wrong_readback_does_not_retry(self):
        def wrong(method, path, data=None):
            result = self.request(method, path, data)
            if method == "GET" and path == publisher.ISSUE_ARTIFACT and self.writes():
                result["artifact"]["body"] = "unexpected"
            return result
        with self.assertRaises(ValueError):
            publisher.publish(self.directory, SHA, RUN, wrong)
        self.assertEqual(len(self.writes()), 1)


if __name__ == "__main__":
    unittest.main()
