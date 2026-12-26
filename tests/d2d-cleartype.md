# Direct2D の ClearType 混色を測る

Windows x86、CP932、96 dpi、ソフトウェアの DC 描画先、BGRA8、アルファ無視で測定した。フォントは cases/dwrite.txt の face-0 で生成したものだけを使う。機械のフォントコレクションは参照しない。

リポジトリ直下から次の手順で空の作業用ディレクトリにフォントを書き、実行する。出力はリダイレクト前のバイト列で比較する。

```python
import pathlib
import subprocess
import tempfile

root = pathlib.Path.cwd()
cases = (root / "cases/dwrite.txt").read_text(encoding="utf-8")
face = cases.split("case face-0\n", 1)[1].splitlines()[0]
op, data = face.split()
assert op == "dwfont"
with tempfile.TemporaryDirectory() as d:
    work = pathlib.Path(d)
    (work / "fixture.ttf").write_bytes(bytes.fromhex(data))
    exe = work / "capture.exe"
    subprocess.run(["i686-w64-mingw32-clang++", "-std=c++17", "-O2", "-static",
                    "tests/windows_d2d_cleartype.cpp", "-o", exe, "-ld2d1", "-ldwrite",
                    "-lgdi32", "-luuid"], check=True)
    answers = [subprocess.check_output([exe], cwd=work) for _ in range(30)]
    assert len(set(answers)) == 1
    recorded = (root / "tests/fixtures/d2d-cleartype-x86-cp932.txt").read_bytes()
    assert answers[0].splitlines() == recorded.splitlines()
```

各行はブラシ不透明度の番号、インクの番号、DirectWrite の R・G・B 被覆率、実際に描いた RGB 値の順。5 字形、6 基線、4 段階の不透明度、5 色の各 48×48 画素を調べる。同じ入力に異なる結果があれば終了コード 3 で停止する。重複を除くと 108 組の被覆率 × 20 条件で 2,160 行になる。

`cargo test --locked --test laws_d2d_cleartype` で記録を照合する。別の試験では各成分について被覆率 0〜255 を有理数で計算した値と照合する。実測で現れた各成分の値は合わせて 48 種類で、残りの値は式の検証だけである。CP1252 の CI で取得する golden とは区別する。
