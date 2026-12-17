# kikizake 作業メモ

## ビルド環境 (このマシン: Visual Studio なし — 2026-02 確立)

rust-toolchain.toml は MSVC を指すが link.exe が無いので、gnullvm + llvm-mingw でビルドする:

```sh
export PATH="$HOME/.cargo/bin:$HOME/llvm-mingw/llvm-mingw-20261202-ucrt-x86_64/bin:$PATH"
cargo +1.100.0-x86_64-pc-windows-gnullvm check   # / build / test
```

- `.cargo/bin` を先に入れないと `/c/Program Files/Rust stable MSVC 1.99/bin` の cargo が選ばれて `+toolchain` を解釈できない
- リンカの罠は sake/AGENTS.md と同じ (coreutils の link・CRT 不整合) — llvm-mingw の clang を通すこと
- コミットは MSVC ツールチェーンの CI が正規 — gnullvm はローカル検証用

## 検証ループ

```sh
cargo +1.100.0-x86_64-pc-windows-gnullvm build
./target/debug/kikizake.exe model gdi > /tmp/modelout.txt
./target/debug/kikizake.exe compare golden/gdi-32/stdout.txt /tmp/modelout.txt | tail -1
KIKIZAKE_FITTED=1 ./target/debug/kikizake.exe model gdi > /tmp/modeloutf.txt
KIKIZAKE_FITTED=1 ./target/debug/kikizake.exe compare golden/gdi-32/stdout.txt /tmp/modeloutf.txt | tail -1
```

現状 (2026-12): gdi strict 804/816・pixel は 56/56 完全・stretch strict 291/337。
fitted の残り: rop3-1-pattern (輝度テーブルの ±1)・mono-pattern-vertical-origin/packed-target・
mp1-o* (ブラシ原点/位相 — MONOPATTERN 側の井戸)・convert-8-from-* (GDI.GRAD.HOLE 別条項)。

## HALFTONE StretchBlt の測定規則 (2026-12 確定・stretch-32 213 → 291 strict)

kzwork/ht にプローブ群 (ht16*.c・htidx*.c) と HT16-NOTES.md がある。確定した構造:

- パイプラインは形式に関わらず**バイト域**で走る: ソースは形式ごとの規則でバイトに展開
  (16bpp は replication ではなく**素シフト** — 赤青 v<<3 (max 248)・緑 v<<2 (max 252)、
  ht16i で測定)、フィルタ (縮小は 1/8192 単位の固定小数点ボックス+アンシャープ、拡大は
  中心複写 — 既存の測定済み規則) を掛け、出力側で形式ごとに逆量子化する
- **16bpp 出力**: チャンネルごとに `min(31, (W*31 + B[y][x]) / 255)` (床) — 緑はさらに
  q を `2q + (q>=16)` で 6bit 化 (内部は 555 精度)。B は位置依存で**回転スクリーン** —
  厳密には周期性がなく閾値が数画素ごとに 1 歩ドリフトする。32x16 窓で全 131072 回答が
  厳密一致する測定テーブルを HALFTONE5_RED/GREEN/BLUE に焼いてある (fitbig/fitwide)
- **8bpp 出力**: チャンネル独立に位置依存の閾値テーブルで 6 水準のハーフトーンキューブに
  量子化 (赤緑はキューブ経由なので既定パレットの 2/5 水準は決して出ない)、青は 4 水準、
  キューブ色の最近傍パレットを取る。16x16 の測定テーブル HALFTONE8_* (htidxbig)
- **1bpp 出力**: ブラシ変換と同じ測定済み順序ディザ (mono_dither_lit) — 残余ビット差あり
- **負の大きさ**: 符号がソースとデストで違う軸はミラー転送、矩形は大きさ+1 だけずれる
  (htneg プローブ)
- **範囲外のソース**: 黒として読む (golden からの推論 — 19 件改善、残余はメモリ意味論の井戸)
- **4bpp 出力は未解明** — 逆テーブルが最近傍でない (入力 (30,15,10) が明るい赤と黒に
  ディザされる)。RGB555 逆テーブル仮説・cube+最近傍仮説ともに反証済み。
  キューブ量子化とテーブル参照の分離測定が必要な深い井戸

## 測定資産の場所

- `/c/Users/kota/prj/kzwork/mp/` — mono pattern/輝度測定プローブ・ソルバー・全生データ
- `/c/Users/kota/prj/kzwork/re/` — win32k 逆アセンブル成果物
- `C:\Users\kota\kikizake-re\gdi\RE-PIPELINE.md` — 逆アセンブリの手順と知見の統合ノート
- プローブは **kzwork/mp から実行すること** — 他のディレクトリからだと出力が汚染される

## mono 輝度テーブルの現状 (重要)

- 実装は整数テーブル `MONO_T_R/G/B` + `MONO_THR` + `MONO_RANK` (8x8 行列は厳密確定済み)
- テーブルは 7000+ 測定を厳密に適合するが、完全ホールドアウトで ~9% が ±1 カウント誤差 —
  **真の変換は 3 テーブルの和では厳密に表現できない (非分離) 証拠**。バイト量子化ガンマ+
  線形輝度モデルも検証済みで否定 (同輝度で異カウントが多数)
- 正確なクラックには `ComputeBGRMappingTable`/`CreateHalftoneBrushPat` (win32kfull) の
  固定小数点累乗算術のデコードが必要 — ヘルパー `0x12550c` = fixmul (1e6 スケール)、
  `0x125a78` = 固定小数点除数/指数までは判明済み
- ソルバーは solve_mono9.py (稠密 7000 測定・0 違反) — monosolve9.pkl
- 測定データ: npatfull/npatbits/npatextract/npatdense(2500 色)/npatval/npathold/rop3meas
