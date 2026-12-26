"""Publish only the trusted main revision's compact ledger to Issue #676.

The existing read-only test job generates the report. Only the separate
main-only publisher job receives an issue-write token; it never runs code
from a PR artifact, and never creates/deletes an Issue Artifact.
"""

import argparse
import json
import os
from pathlib import Path
import re
import subprocess

REPO = "komodaru/kikizake"
ISSUE_ARTIFACT = f"repos/{REPO}/issues/676/artifacts/1"
MAIN = f"repos/{REPO}/git/ref/heads/main"
COMPARE = f"repos/{REPO}/compare/"
ARTIFACT_ID = 841413
API_VERSION = "2026-03-10"
# Local publication budget, not a claimed GitHub API limit.
MAX_BODY_BYTES = 512 * 1024


def github(method, endpoint, payload=None):
    command = ["gh", "api", "--method", method, "--header",
               "Accept: application/vnd.github+json", "--header",
               f"X-GitHub-Api-Version: {API_VERSION}", endpoint]
    if payload is not None:
        command += ["--input", "-"]
    result = subprocess.run(command, input=json.dumps(payload) if payload is not None else None,
                            capture_output=True, text=True, check=False, timeout=40)
    if result.returncode:
        # Do not echo token-bearing command environments or service responses.
        status = re.search(r"HTTP (\d{3})", result.stderr)
        detail = f"HTTP {status[1]}" if status else f"exit {result.returncode}"
        raise RuntimeError(f"GitHub {method} {endpoint} failed ({detail})")
    return json.loads(result.stdout)


def read_body(directory, sha, run_id):
    if not re.fullmatch(r"[0-9a-f]{40}", sha) or not re.fullmatch(r"[0-9]+", run_id):
        raise ValueError("invalid main revision or Actions run")
    summary = json.loads((directory / "summary.json").read_text(encoding="utf8"))
    if summary["commit"] != sha:
        raise ValueError("ledger does not belong to this main revision")
    path = directory / "issue-dashboard.html"
    if not 0 < path.stat().st_size <= MAX_BODY_BYTES:
        raise ValueError("dashboard exceeds the compact publication budget")
    html = path.read_text(encoding="utf8")
    if (not html.startswith("<!doctype html>")
            or f'https://github.com/{REPO}/commit/{sha}' not in html
            or f'https://github.com/{REPO}/actions/runs/{run_id}"' not in html):
        raise ValueError("dashboard lacks the verified revision and run links")
    return html


def artifact(response):
    item = response["artifact"]
    if item["id"] != ARTIFACT_ID or item["number"] != 1 or item["type"] != "embedded_html":
        raise ValueError("unexpected dashboard artifact identity")
    return item


def dashboard_sha(html):
    match = re.search(rf"https://github\.com/{REPO}/commit/([0-9a-f]{{40}})", html)
    return match[1] if match else None


def is_ancestor(request, ancestor, descendant):
    if ancestor == descendant:
        return True
    comparison = request("GET", f"{COMPARE}{ancestor}...{descendant}")
    return comparison.get("status") == "ahead"


def publish(directory, sha, run_id, request=github):
    html = read_body(directory, sha, run_id)
    main_sha = request("GET", MAIN)["object"]["sha"]
    if not is_ancestor(request, sha, main_sha):
        return "run is not inside current main: no issue write"

    before = artifact(request("GET", ISSUE_ARTIFACT))
    if before["body"] == html:
        return "dashboard already current: no issue write"
    published_sha = dashboard_sha(before["body"])
    if published_sha is None:
        return "published dashboard lacks a verified revision: no issue write"
    if not is_ancestor(request, published_sha, sha):
        return "published dashboard is newer: no issue write"

    response = request("PATCH", ISSUE_ARTIFACT, {"body": html})
    if (response["id"] != ARTIFACT_ID or response["number"] != 1
            or response["type"] != "embedded_html" or response["body"] != html):
        raise ValueError("GitHub did not confirm the exact dashboard revision")
    if artifact(request("GET", ISSUE_ARTIFACT))["body"] != html:
        raise ValueError("published dashboard readback differs")
    currency = "current main" if sha == main_sha else f"newest verified main, main is {main_sha[:12]}"
    return f"published and verified {sha[:12]} in Issue #676 artifact 1 ({currency})"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    if (os.environ.get("GITHUB_REPOSITORY") != REPO
            or os.environ.get("GITHUB_REF") != "refs/heads/main"
            or os.environ.get("GITHUB_EVENT_NAME") not in ("push", "workflow_dispatch")):
        raise RuntimeError("publication is restricted to trusted main CI")
    print(publish(args.directory, os.environ["GITHUB_SHA"], os.environ["GITHUB_RUN_ID"]))


if __name__ == "__main__":
    main()
