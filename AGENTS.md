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

現状 (2026-02, commit 1935210f): strict 791/816 same・fitted 803/816 same。
fitted の残り: rop3-1-pattern (輝度テーブルの ±1)・mono-pattern-vertical-origin/packed-target・
mp1-o* (ブラシ原点/位相 — MONOPATTERN 側の井戸)・convert-8-from-* (GDI.GRAD.HOLE 別条項)。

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
