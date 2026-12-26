"""Verify Issue Artifact publication logic offline; never uses a live token."""

from pathlib import Path
import json
import tempfile
import unittest

import publish_issue_dashboard as publisher

SHA = "a" * 40
RUN = "123"
BODY = (f'<!doctype html><a href="https://github.com/{publisher.REPO}/commit/{SHA}">'
        f'<a href="https://github.com/{publisher.REPO}/actions/runs/{RUN}">')


class Publisher(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.directory = Path(scratch.name)
        (self.directory / "summary.json").write_text(json.dumps({"commit": SHA}), encoding="utf8")
        (self.directory / "issue-dashboard.html").write_text(BODY, encoding="utf8")
        self.heads = [SHA, SHA]
        self.item = {"id": publisher.ARTIFACT_ID, "number": 1, "type": "embedded_html",
                     "body": "old"}
        self.calls = []

    def request(self, method, path, payload=None):
        self.calls.append((method, path, payload))
        if path == publisher.MAIN:
            return {"object": {"sha": self.heads.pop(0)}}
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

    def test_patch_once_and_verify_readback(self):
        self.assertIn("published and verified", self.run_publish())
        self.assertEqual(self.writes(), [("PATCH", publisher.ISSUE_ARTIFACT, {"body": BODY})])
        self.assertEqual(self.calls[-1], ("GET", publisher.ISSUE_ARTIFACT, None))

    def test_stale_run_does_not_write(self):
        self.heads = ["b" * 40]
        self.assertIn("stale", self.run_publish())
        self.assertEqual(self.writes(), [])

    def test_main_advancing_does_not_write(self):
        self.heads = [SHA, "b" * 40]
        self.assertIn("advanced", self.run_publish())
        self.assertEqual(self.writes(), [])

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
            publisher.publish(self.directory, "b" * 40, RUN, self.request)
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
