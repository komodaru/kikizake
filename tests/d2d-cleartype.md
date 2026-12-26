# Direct2D の ClearType 混色を測る

Windows x86、CP932、96 dpi、ソフトウェアの DC 描画先、BGRA8、アルファ無視で測定した。書体は cases/dwrite.txt の face-0 と、下記の自作三角形だけを使う。機械のフォントコレクションは参照しない。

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
    colors = [subprocess.check_output([exe, "--colors"], cwd=work) for _ in range(30)]
    assert len(set(colors)) == 1
    recorded = (root / "tests/fixtures/d2d-colors-x86-cp932.txt").read_bytes()
    assert colors[0].splitlines() == recorded.splitlines()
    (work / "triangle.ttf").write_bytes(bytes.fromhex((root / "tests/fixtures/d2d-triangle.hex").read_text()))
    levels = [subprocess.check_output([exe, "--levels"], cwd=work) for _ in range(30)]
    assert len(set(levels)) == 1
    recorded = (root / "tests/fixtures/d2d-levels-x86-cp932.txt").read_bytes()
    assert levels[0].splitlines() == recorded.splitlines()
```

各行はブラシ不透明度の番号、インクの番号、DirectWrite の R・G・B 被覆率、実際に描いた RGB 値の順。5 字形、6 基線、4 段階の不透明度、5 色の各 48×48 画素を調べる。同じ入力に異なる結果があれば終了コード 3 で停止する。重複を除くと 108 組の被覆率 × 20 条件で 2,160 行になる。

`cargo test --locked --test laws_d2d_cleartype` で記録を照合する。別の試験では各成分について被覆率 0〜255 を有理数で計算した値と照合する。実測で現れた各成分の値は合わせて 48 種類で、残りの値は式の検証だけである。CP1252 の CI で取得する golden とは区別する。

## インクの丸めと下地の色

同じ環境で `--colors` を指定し、字形 1・2 を基線 (6,32) に描いた。各行は入力番号、下地の RGB、被覆率が順に (92,92,92)、(213,128,43)、(227,227,227)、(255,255,255) の画素の実測 RGB。638 行の全出力が 30 回一致した。

- 0〜509 は n = 入力番号 mod 255 とし、赤は (n+0.5)/255、緑は (254.5−n)/255、青は 0.3、アルファは 1。前半のブラシ不透明度は 1、後半は 0.5。
- 510〜637 は RGB、アルファ、ブラシ不透明度を個別に 1/256 刻みで変えた。どちらの系列も下地を入力ごとに変え、試験で入力の列と描画結果の両方を確認する。

最初の 510 条件で、丸めを一箇所だけ変えて 6,120 成分を比べた。補正項の色を四捨五入から偶数丸めに変えると 139 成分、最後に混ぜる色を偶数丸めから四捨五入に変えると 2,142 成分、不透明度を掛けた後の重みを四捨五入から偶数丸めに変えると 142 成分が外れた。現行の式では全成分が一致した。

描画先のアルファは無視した。透明な面や別のガンマ値は測っていない。

## ClearType の強さと斜辺

`--levels` は黒地に白、ガンマ 1、コントラスト 0、RGB、NATURAL_SYMMETRIC で描く。
自作書体の 1 em は 1024 単位で、字形 1 は (0,0)、(640,768)、(640,0) をつないだ命令なしの三角形。
32 ppem、基線 (6,32) では斜辺が 6×5 格子の走査線ごとに横に 1 標本ずつ移動する。
各行の先頭は強さの分母 d と分子 c。d は 256 と 1000 の順で c は 0 から d まで。続く 18 個の RGB は y=20〜25 の順に、
x=6+floor((31−y)×5/6) とその左右を左から並べた。1,258 行の出力が 30 回一致した。

各走査線で色と緑の 6 標本のうち覆われた数を a, g とする。
強さ t=c/d を単精度で求める。赤・青は a×t と g×(1−t) をそれぞれ単精度で計算してから単精度で加算し、緑は g を使う。
その値を単精度で 42.5 倍して四捨五入し、5 行に上から 4,9,10,9,4 の重みを掛けて足す。
この和 S を floor(6S/255) に戻し、255/216 倍して四捨五入すると 67,932 成分すべてが一致する。
例えば全行で a=1, g=0、強さ 1/2 なら各行は 21、和は 756、216 段階の値は 17 で出力は 20。
先に行を合計してから強さを掛けると 18 になり、出力は 21 になる。

d=1000 の 54,054 成分を有理数のまま計算すると 8 成分で差が出る。例えば (15,20) の青は t=0.1 で実測 135、有理数で 136。
緑自身も補間すると同じ座標の t=0.007 で実測 128 に対して 126 になる。他の描画方法での適用は未測定。
