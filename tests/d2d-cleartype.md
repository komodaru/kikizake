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

## 強さ 0 と正の強さで補正に使う色を区別する

Windows build 26300、x86、CP932、96 dpi のソフトウェア DC で、同じ自作三角形の 18 画素を測った。
描画方法は NATURAL_SYMMETRIC、測り方は NATURAL。次の手順では書体を一時ファイルへ戻し、内容を検査してからメモリ中で開く。
4 種類の実測を各 30 回繰り返し、それぞれ全バイト一致を確認する。CI の基準画像とは別の記録である。

```python
import pathlib
import subprocess
import tempfile

root = pathlib.Path.cwd()
with tempfile.TemporaryDirectory() as tmp:
    font = pathlib.Path(tmp) / "triangle.ttf"
    font.write_bytes(bytes.fromhex((root / "tests/fixtures/d2d-triangle.hex").read_text()))
    exe = pathlib.Path(tmp) / "levels.exe"
    subprocess.run(["i686-w64-mingw32-clang++", "-std=c++17", "-O2", "-static", "-municode",
                    "-Wall", "-Wextra", "-Werror", "tests/windows_d2d_levels.cpp", "-o", exe,
                    "-ld2d1", "-ldwrite", "-lgdi32", "-luuid", "-lbcrypt"], check=True)
    for mode, name in (("levels", "combined"), ("zero", "zero"), ("grid", "grid"), ("tiny", "tiny")):
        ref = (root / f"tests/fixtures/d2d-level-{name}.txt").read_bytes()
        out = [subprocess.check_output([exe, "--" + mode, font]) for _ in range(30)]
        assert len(set(out)) == 1 and out[0].splitlines() == ref.splitlines()
        print(mode, len(out[0].splitlines()), len(out))
```

* `--levels` は RGB と BGR、強さ 13 点、3 色を組み合わせる。正の強さでは被覆率の赤と青を BGR のときだけ入れ替えてから各色を合成する。ガンマ 1.8、コントラスト 0.5 で確認した。
* `--zero` は強さ 0 の ClearType と明示的な GRAYSCALE を区別する。黒地白、ガンマ 1、コントラスト 0、画素 (15,20) の値は順に 808080 と 606060 になる。
* `--grid` は強さ 0 で 256 色をガンマ 1 と 1.8、コントラスト 0 と 0.5 で調べる。ガンマ 1.8 の補正に使う値は、ブラシ色の各成分を単精度で 255 倍してから赤・緑・青を 1 対 2 対 1 で平均し、四捨五入する。成分を先に偶数丸めすると 55,296 成分中 46 成分が異なる。

各走査線で 3 色がいずれも 3 標本の場合、強さ 0 と 1 はどちらも 128 の被覆率になる。
背景色 33661a、ブラシ (0.9, 0.3, 0.1)、ガンマ 1.8、コントラスト 0.5 では順に (148,88,26) と (182,89,26) を得る。
このため `Coverage::from_rows` は設定した強さから補正の種類を選ぶ。3 バイトの一致だけでは判定できない。
明示的な GRAYSCALE の対照はこのモデルの比較対象に含めていない。

`--tiny` は強さを binary32 のビット列で指定し、RGB と BGR の各 26 点を 3 色で比較する。
ガンマ 1.8、コントラスト 0.5。画素 (15,20) の色 0 は、強さ 0 で 94581a、
最小の正の非正規化数（00000001）で b6591a になった。黒地に白の対照では
両方とも 808080。色ごとに補正する経路は、被覆率の差が画素に現れる前から選ばれる。

同じ画素 (15,20) の色 0 では、強さ 33000000（2⁻²⁵）で RGB と BGR は共に b6591a。
直後の 33000001 は RGB が b5591a、BGR が b6591a になる。これは色別補正の切り替えより後に現れる差である。
26 点で配列間の差がある成分数は単調には増えないため、観測した各境界の両側を試験する。

## 描画方法4と5の丸め境界（#758）

上の自作三角形と同じ手順で、引数に `--boundary` を指定する。
日本語 Windows x86、ACP 932、96 dpi、黒地に白、ガンマ1、コントラスト0。
各行は描画方法（4 NATURAL または5 NATURAL_SYMMETRIC）、配置（1 RGB または2 BGR）、
強さの binary32 ビット列、斜辺の18画素。4組それぞれ595行である。
強さは0、1/8、1/4、1/2、3/4、7/8、1の後、k=1..84 の k/85 を
単精度に丸めたビット列に −16、−2、−1、0、1、2、16 を順に足す。

方法4の外側の窓は、被覆数を強さで混ぜた単精度値に255を掛け、
単精度に丸めてから6で割り、単精度に丸めて整数化する。半整数は上に丸める。
方法5は各行で42.5を掛け、整数化した後に5行を合成する。両者とも中央窓は混ぜない。
画素 (15,20) の RGB は強さ 3d40c0c0 → 3d40c0c1 で方法4が 7c8084 のまま、
方法5が 7b8083 → 7c8083 となる。試験 `boundary_sweep` は各組で先頭を1とする
成分の通し番号とバイト値の積の総和を照合する。

## 文字アンチエイリアスの選択（#758）

同じ三角形で `--text-aa` を指定する。旧 DWRITE_RENDERING_MODE の値 0..6、
D2D1_TEXT_ANTIALIAS_MODE の値 0..3、画素配置（RGB、BGR、FLAT）、
強さの千分率、EndDraw の HRESULT を出す。成功時のみ y=14..25 の12行から
斜辺の中央と左右の計36画素を左から RRGGBB で出す。強さ15点、全1,260行。

日本語 Windows x86、96 dpi の不透明なソフトウェア DC、白字黒地、ガンマ1、
コントラスト0、NATURAL 計測で確認した。各組の45件で成否は同じだった。
以下の既定欄は同じ画素配置と強さで36画素の一致を確認した明示指定を示す。

| 描画方法 | 既定 | EndDraw が E_INVALIDARG を返す指定 |
| --- | --- | --- |
| DEFAULT | CLEARTYPE | なし |
| ALIASED | ALIASED | CLEARTYPE、GRAYSCALE |
| GDI_CLASSIC、GDI_NATURAL、NATURAL、NATURAL_SYMMETRIC | CLEARTYPE | ALIASED |
| OUTLINE | GRAYSCALE | CLEARTYPE |

強さ0でも失敗する組み合わせは同じ。CreateCustomRenderingParams は全件成功した。
`Rendering::text_outcome` はこの選択と遅延エラーを表す。OUTLINE の灰色の絶対値は未確定。

## OUTLINE の不透明度境界（#758）

同じ自作三角形に `--outline` を指定する。方法6、文字は既定または灰色、
図形は PER_PRIMITIVE、ガンマ1、強調0、強さ0.5、RGB、自然計測。
DrawGlyphRun と、同じ字形を GetGlyphRunOutline で取り出して
基線 (6,32) に平行移動し FillGeometry で塗った結果を比較する。

各行は文字 AA（0 既定、2 灰色）、白黒反転、ブラシ番号、
対象の binary32 ビット列、画素 (15,20) の文字と図形の RRGGBB、48×48 全域の
RGB が異なる画素数。全160行。

単色ブラシでは番号0で色のα、1でブラシ不透明度を変え、他方は1に固定する。
番号2・3は両端が同色の線形・放射グラデーション、4・5は終点を4090c0に変えたもの。
番号6・7は1画素・2画素の繰り返しビットマップで、2画素目は4090c0。
番号2〜7ではブラシ不透明度を変える。図形の移動には CreateTransformedGeometry を使う。
描画先全体を平行移動するとブラシまで動き、異色のときに比較できなくなる。

単色ブラシの黒地白では 3f7fffff で両方 686868、3f800000 で文字 9c9c9c、図形 686868。
白地黒では順に 979797 と 979797、636363 と 979797 になる。
単色ブラシの差は1ちょうどで64画素、それ以外の測定点では0画素だった。
グラデーションとビットマップは1ちょうどでも差がなかった。
不透明度を8ビットに丸めてからでは、この境界を区別できない。
`OutlineBrush::grayscale_outline` は被覆の選択を表す。完全不透明な文字の被覆値の生成式は未確定。

## 方法6の二値描画で右辺が点灯する位置

日本語 Windows x86、CP932。上記の自作三角形を不透明の白単色で黒地に描く。
文字と図形はともに ALIASED、測定方法は NATURAL。ガンマ1、コントラスト0、強さ0.5、RGB。
`--edges` は大きさ s（10〜41 ppem）、位相 k（0〜1023）、文字 RGB、輪郭塗り RGB を出す。
右辺が原点から 5s/8 の位置にあるので、列 c = 6 + floor(5s/8) を選び、
原点を (c − 5s/8 + k/1024, 32) として (c,30) を読む。
輪郭は GetGlyphRunOutline で取り、同じ原点に移して FillGeometry で塗る。

全32サイズで各経路の黒から白への切り替わりは1回。輪郭塗りの最初の白は常に k=513。
文字は10 ppem の497から37 ppem の451まで早まり、38〜41 ppem で順に515、515、514、515。
`triangle_aliased_edge` はこの測定点に限った境界表で、斜辺や他の字形については未確定。
`fixtures/d2d-edge-x86-cp932.txt` はローカルの出力で、CI の golden とは別に扱う。

## 方法6の二値描画と縦せん断

`--shear` は上記と同じ環境・色・文字設定で、32 ppem の三角形を変形する。
変形後の1 em の基底ベクトルは (u, step/2) と (0, v)。
u と v はそれぞれ 24、28、32、36、37、step は −48〜48 の整数。
c = 6 + floor(5u/8) とし、右下の頂点を (c + 0.5, 32) に移して (c,30) を読む。
`fixtures/d2d-shear-x86-cp932.txt` の列は u、v、step、文字 RGB、輪郭塗り RGB。

輪郭塗りは全2,425組で黒。文字は次の条件を満たす867組で白、残り1,558組で黒になった。

    (75 step)² ≤ (75² − 4u²)(75² − 4v²)

これは上の基底を列に持つ行列の最大特異値が37.5以下という条件を、この範囲で整数化したもの。
例えば u = v = 32 では step = 20 で白、21 で黒になる。21でも各ベクトルの長さは
どちらも37.5未満なので、各軸の長さだけを比べると区別できない。
他の字形、回転や横せん断を含む行列、他の画素への適用は未確定。
