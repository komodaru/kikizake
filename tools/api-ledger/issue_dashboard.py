"""Build the compact, public Issue Artifact dashboard from the CI ledger.

This is only a view of the pinned catalog, recorded Windows results and test
source presence. It neither creates observations nor changes the floor.
"""

import argparse
from collections import Counter
import csv
from html import escape
import json
from pathlib import Path
import re

REPO = "https://github.com/komodaru/kikizake"
OBSERVED = "実機結果あり"


def rows(path):
    with path.open(encoding="utf-8-sig", newline="") as stream:
        yield from csv.DictReader(stream)


def coverage(directory, summary):
    tested = {row["id"] for row in rows(directory / "api-tests.csv") if row["id"]}
    seen = set()
    totals, observed, both, presence = Counter(), Counter(), Counter(), Counter()
    for row in rows(directory / "windows-api.csv"):
        api = row["id"]
        if not api or api in seen:
            raise ValueError("missing or duplicate catalog API")
        seen.add(api)
        group = row["namespace"].removeprefix("Windows.Win32.")
        kind = row["kind"]
        if kind not in ("function", "method") or not group:
            raise ValueError("invalid catalog group")
        if row.get("x86") is None or row.get("x64") is None:
            raise ValueError("missing architecture evidence")
        arch_observed = [bool({"golden", "same"} & set(row[arch].split("+")))
                         for arch in ("x86", "x64")]
        if (row["status"] == OBSERVED) != any(arch_observed):
            raise ValueError(f"observation status does not agree with architectures: {api}")
        for scope in ("all", kind, "ns." + group, "family." + group.split(".")[0]):
            totals[scope] += 1
            observed[scope] += int(any(arch_observed))
            both[scope] += int(all(arch_observed))
            presence[scope] += int(api in tested)
    if tested - seen:
        raise ValueError("test presence refers to an API outside the catalog")
    if len(tested) != summary["test_presence"]["resolved_api_names"]:
        raise ValueError("test presence does not agree with summary")
    groups = summary["groups"]
    if not totals or set(totals) != set(groups):
        raise ValueError("catalog scopes do not agree with summary")
    for scope, value in groups.items():
        if (totals[scope] != value["total"] or observed[scope] != value["windows"]
                or type(value["both"]) is not int or both[scope] != value["both"]):
            raise ValueError(f"catalog counts do not agree with summary: {scope}")
    return presence


def meter(count, total, style):
    percent = 100 * count / total
    # Numbers remain readable without CSS. The two bars are NOT stacked:
    # a recorded Windows API may also have test-source presence.
    return (f'<td class="{style}"><strong>{count:,} / {total:,}</strong> '
            f'({percent:.2f}%)<span class="bar" aria-hidden="true">'
            f'<i style="width:{percent:.4f}%"></i></span></td>')


def render(directory, run_id=None):
    summary = json.loads((directory / "summary.json").read_text(encoding="utf8"))
    presence = coverage(directory, summary)
    sha = summary["commit"]
    if not re.fullmatch(r"[0-9a-f]{40}", sha):
        raise ValueError("invalid commit SHA")
    if run_id is not None and not re.fullmatch(r"[0-9]+", run_id):
        raise ValueError("invalid Actions run ID")
    groups = summary["groups"]
    depth = summary["behavioral_depth"]
    if sum(depth.get(key, 0) for key in ("1", "2-4", "5+")) != groups["all"]["windows"]:
        raise ValueError("behavioral depth does not agree with observed names")
    overall = groups["all"]
    link = f'{REPO}/actions/runs/{run_id}' if run_id else f'{REPO}/commit/{sha}'
    sections = [
        ("全体", [key for key in ("all", "function", "method") if key in groups]),
        ("API分野", sorted(key for key in groups if key.startswith("family."))),
        ("全名前空間", sorted(key for key in groups if key.startswith("ns."))),
    ]
    tables = []
    for heading, keys in sections:
        table = []
        for key in keys:
            group = groups[key]
            name = escape(key.removeprefix("family.").removeprefix("ns."))
            table.append(
                f'<tr><th scope="row">{name}</th><td>{group["total"]:,}</td>'
                + meter(group["windows"], group["total"], "observed")
                + meter(presence[key], group["total"], "presence")
                + f'<td>{group["both"]:,}</td><td>{group["total"] - group["windows"]:,}</td></tr>'
            )
        tables.append(
            f'<h2>{heading}</h2><div class="scroll"><table><thead><tr>'
            '<th scope="col">分類</th><th scope="col">API名数</th>'
            '<th scope="col">実機観測</th><th scope="col">テスト存在</th>'
            '<th scope="col">両アーキ観測</th><th scope="col">未観測</th>'
            '</tr></thead><tbody>' + "".join(table) + '</tbody></table></div>'
        )
    return f"""<!doctype html>
<html lang="ja"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>利き酒 | Windows API 検証ダッシュボード</title>
<style>
:root{{color-scheme:light dark;font:15px/1.5 system-ui,sans-serif;--green:#16804d;--blue:#2563eb;--line:#8a929955}}
body{{margin:1.2rem auto;padding:0 1rem;max-width:1100px}}h1,h2{{line-height:1.3}}.cards{{display:grid;grid-template-columns:repeat(auto-fit,minmax(175px,1fr));gap:.8rem}}
.card{{border:1px solid var(--line);border-radius:12px;padding:1rem}}.card strong{{display:block;font-size:1.7rem}}
.scroll{{overflow-x:auto}}table{{border-collapse:collapse;width:100%;font-variant-numeric:tabular-nums}}
th,td{{text-align:left;border-bottom:1px solid var(--line);padding:.5rem;vertical-align:top}}
th[scope=row]{{overflow-wrap:anywhere}}.bar{{display:block;height:.38rem;border-radius:.3rem;background:var(--line);margin-top:.25rem}}
.bar i{{display:block;height:100%;border-radius:inherit}}.observed .bar i{{background:var(--green)}}.presence .bar i{{background:var(--blue)}}
</style></head><body>
<h1>Windows API 検証ダッシュボード</h1>
<p>Win32Metadata {escape(str(summary["metadata"]))} · <a href="{REPO}/commit/{sha}">{sha[:12]}</a> · <a href="{link}">CI・全APIの詳細データ</a></p>
<div class="cards">
<div class="card">カタログAPI名数<strong>{overall["total"]:,}</strong></div>
<div class="card">Windows 実機観測<strong>{overall["windows"]:,}</strong>{100 * overall["windows"] / overall["total"]:.3f}%</div>
<div class="card">テスト存在<strong>{presence["all"]:,}</strong>{100 * presence["all"] / overall["total"]:.3f}%</div>
<div class="card">カタログ外の対応付け未確定候補<strong>{summary["unmapped_candidates"]:,}</strong>分母の外</div>
</div>
<p>緑＝Windowsで帰属が確認されたAPI、青＝テストソース上の存在（実行・合格を意味しない）。両者は重複し得るため別々に表示。未観測は未実装や不合格を意味しない。API名の範囲であり、全挙動・モデルの正しさの割合ではない。</p>
<h2>実機観測の深さ</h2><p>1ケース：{depth.get("1", 0):,} API · 2–4ケース：{depth.get("2-4", 0):,} API · 5ケース以上：{depth.get("5+", 0):,} API</p>
{"".join(tables)}
<p>詳細なAPI・ケース・アーキテクチャのCSVとオフライン検索画面は、CIの <code>windows-api-ledger</code> を参照。</p>
</body></html>
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--run-id")
    args = parser.parse_args()
    page = render(args.directory, args.run_id)
    (args.directory / "issue-dashboard.html").write_text(page, encoding="utf8")


if __name__ == "__main__":
    main()
