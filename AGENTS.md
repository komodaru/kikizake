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

**アーチ対の罠 (2026-12 確定)**: golden はアーチごとに違う答えを持つ (sNaN の静寂化など
executor の浮動小数点規約由来)。正しい検証は**対を合わせる**こと:

```sh
./target/debug/kikizake.exe model d2dlimits > /tmp/m32.txt          # 既定は arch32
KIKIZAKE_ARCH=64 ./target/debug/kikizake.exe model d2dlimits > /tmp/m64.txt
# m32 は golden/*-32 と、m64 は golden/*-64 と比較する
```

arch32 の出力を golden-64 と比較すると sNaN 系で偽の差異が出る (simp-number-path-signaling-nan
2 件はこの罠で「失敗」に見えた — 正しい対では両アーチ 6596/6596 完全)。


```sh
cargo +1.100.0-x86_64-pc-windows-gnullvm build
./target/debug/kikizake.exe model gdi > /tmp/modelout.txt
./target/debug/kikizake.exe compare golden/gdi-32/stdout.txt /tmp/modelout.txt | tail -1
KIKIZAKE_FITTED=1 ./target/debug/kikizake.exe model gdi > /tmp/modeloutf.txt
KIKIZAKE_FITTED=1 ./target/debug/kikizake.exe compare golden/gdi-32/stdout.txt /tmp/modeloutf.txt | tail -1
```

現状 (2026-12-23): **gdi fitted 816/816 完全** (両アーチ strict 812/816 — 残り 4 件は
convert-8-from-* の逆テーブル穴読みで x64 golden が非ゼロのゴミを持つ環境依存メモリ債務・
原則的にモデル不可能)・pixel は 56/56 完全・stretch strict 308/337・blend 1183/1212 (残りは全て
grad 逆テーブル穴読みのメモリ債務)・lines 686/686 完全・path strict 1010/1031 (9a1f621e で
arcfix 88 件卒業 — GM_COMPATIBLE の整数精度規則・残りは widen-* 21)・xform 727/731 (9b5ec235 で
変換ワイドラインをクラック — 残り draw-31/52・fraclineadv-44・fracmirror-1)。
gdi は 2026-12-23 に完璧になった: 輝度変換は厳密整数テーブル + rop 0xf0 のみコピー変換の
ディスパッチ (下記「mono 輝度テーブル」)、mono パターン位相は u32 ラップのスパン再起動規則。
mono パターンはクラック済み (2026-12-20 — 実現化 = halftone 1:1 パイプライン + despeckle 変更位置の
gap-law「中間バイトは効果的に軽い」 — 詳細は kzwork/mono/MONOPAT-NOTES.md。密コーパス 99/100 holdout exact)。

## ローカル計測の可否 (2026-12-20 検証 — runner/build.sh が llvm-mingw で全スイートビルドできる)

`bash runner/build.sh /tmp/kzout` で executor を作り実機測定できるが、**スイートごとに再現性が違う**:

- **再現する** (CPU/ソフトウェア確定 — 計測キャンペーン可能): d2d (0 diff — tessellation/
  raster は完全 CPU — #13/#14 の計測が可能)、d3d7-32/64・d3d7 のソフトウェア
  ラスタ経路 (d3d7shade の gstep/gdither は 0 diff — RGB/MMX の guard/clip 計測は可能)、
  d3dx9/d3dx9load (dll 内部の CPU 数学 — x64 クラッシュまで一致)
- **部分的**: d3d10res は fmt マスクは一致するが ms 品質ビット (末尾桁) が機器依存でずれる。
  dwrite は glyph 数数えだけずれる (インストール済みフォントの版差 — ロジック計測は可能なはず)
- **再現しない** (GPU/ドライバ/版依存): d3d9draw — 965/2358 不一致、aniso 系 88/88 全滅
  (D3D9.TEX.FILTER の計測は記録機が要る)。d3d7shade の **HAL 経路** (gouraud-*/clip-*/
  interpolated-* — #658 の領域) もこちらではずれる — HAL の最終bit算術は機器依存で、
  このマシンは記録機とも違う答えを出す

compare の方向: ワイルドカード (`??`・oneof) を効かせるには **model を第1引数** にする
(`compare /tmp/model.txt golden/x/stdout.txt`)。逆だと dd8/d3d12 で偽の差異が出る。
`kikizake coverage` (scan) は正しい方向で比較する権威。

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
- **SRCCOPY 以外の rop はフィルタを通らない** (2026-12 確定・7bfb0ca6): 真値表バイト
  (byte2) が 0xcc ちょうどの時だけハーフトーンフィルタが走り、他の全ての rop は
  **出力中心の点サンプリング** (floor((2i+1)*sn/(2dn))、ビットマップ内はメモリ読み・
  外はゼロ)。D を参照するかは無関係 (MERGECOPY も点サンプリング)。下位ワードの
  RPN パースは存在しない — byte2 がそのまま真値表。stretch strict 322 → 328
- **4bpp 出力は未解明** — 逆テーブルが最近傍でない (入力 (30,15,10) が明るい赤と黒に
  ディザされる)。RGB555 逆テーブル仮説・cube+最近傍仮説ともに反証済み。
  キューブ量子化とテーブル参照の分離測定が必要な深い井戸

## PlgBlt の走査変換とライタのクリップ規則 (2026-12 確定・blend strict 1171 → 1178、plgscan 41/41 完全)

win32kfull の逆アセンブリ (kzwork/re) と実機プローブ (kzwork/plg、runner-gdi/kzgdi.exe に
アドホックの症例ファイルを渡す) の組み合わせで確定。blend-32 の plgscan 全 41 件が厳密一致。

- **順方向の走査変換**: ソースの各テクセルは小さい平行四辺形で、装置空間で行走査変換される。
  パンプは bInitPlgDDA の 3 レーン固定小数点 DDA (角の並べ替え・ceil 量子化・band ごとの
  レーン切り替え) — prunPlgRead24 は検証済みの prunPumpDDA+vAdvXDDA を呼ぶが、
  **prunPlgRead32 は融合インラインポンプ**で別実装。エミュレーション (unicorn) でビット exact に
  再現済み — kzwork/re/emuplg.py・emuread32.py
- **ライタ (vPlgWrite32) のクリップ — cover 規則** (実機のクリップ掃引プローブで確定):
  平行四辺形の角のバウンディングボックス (vBound — 対角の頂点対を向きの xor で選ぶ。
  幾何の min/max 箱とは限らない) を右・下だけ +1 に膨らませた箱について、
  **スキャン (クリップ領域の帯) がその箱を全 4 辺で覆うときは x のクリップが外れて
  自由に書く (領域の端・表面の端まで)。覆わないときは画素ごとに スキャン∩箱+1 に切る**。
  掃引の遷移は箱+1 の境界でぴったり起きる (thin-1 は右 17・左 2/3、deg-2 は右 18・左 5/6)
- **メモリ切り捨て**: 書き込みループはビットマップのメモリ (pvScan0..+cjBits) の外に出る
  最初の画素でスパンの残りを**全部捨てる** (スキップではなくループ脱出) — 負の x で始まる
  スパンは行 0 では中身の画素まで書かれない (rep-19 の (0,0),(1,0) が出ない理由)
- 結果: endpoint 過剰 7 件 (deg-2・rep-19/39/74 他) は全部「箱+1 が表面をはみ出す → 切る側
  に倒れてフリンジの画素が死ぬ」で説明できた。自由自在に見えた thin-1 は箱+1 が表面に
  収まるので無クリップだっただけ
- transparent-* は解決済み (strict 1183): mono デストのビット機構は win32kfull
  vTransparentScan (0xf6000) のシフトレジスタ式バイトマシン — asm-verbatim で実装
  (kzwork/trans16/TRANS16-NOTES.md セッション 3)。クリップ領域のセグメント分割は未モデル
- 残余の blend の井戸は gradrect8/gradtri-fmt/gradrect-dither/gradht の 29 件のみ。
  これらは逆テーブルの**穴読み**で、
  測定の結果メモリ履歴依存の環境差と確定 (kzwork/plg/GRADHOLE-NOTES.md — DITHER3 行列・
  量子化閾値・3 帯構造は全て厳密一致を検証済み、残りはリサイクルされたプールメモリの
  中身で CI 機とこのマシンで 107 画素ずれる。モデル不可能な債務)

## widen 計測資産 (2026-12-22 — path widen-* 井戸)

`/c/Users/kota/prj/kzwork/wprobe/` — wp1-18 プローブ群 + wcases*.txt モデル入力 + wdiff.py
機械比較器。WPROBE-NOTES.md に全知見。核心: 幅 1・直線・任意角度単独セグメント・ペン形状は
全て正確 — 残りは急勾配セグメント同士のジョイン構造 (回転非対称あり) とワイドナ内部平坦化。
実機プローブはこのマシンで直接コンパイル・実行できる (gcc wpN.c -o wpN.exe -lgdi32)

## 測定資産の場所

- `/c/Users/kota/prj/kzwork/mp/` — mono pattern/輝度測定プローブ・ソルバー・全生データ
- `/c/Users/kota/prj/kzwork/re/` — win32k 逆アセンブル成果物
- `C:\Users\kota\kikizake-re\gdi\RE-PIPELINE.md` — 逆アセンブリの手順と知見の統合ノート
- プローブは **kzwork/mp から実行すること** — 他のディレクトリからだと出力が汚染される

## mono 輝度テーブル — クラック完了 (2026-12-23・gdi fitted 816/816)

**変換は厳密に分離可能だった** — 整数テーブル `MONO_T_R/G/B` + `MONO_THR` + `MONO_RANK`
の構造で 127 万測定全てに 0 違反の厳密解が存在 (scipy linprog 制約生成ループ・
kzwork/mp/lpmono.py + monoiterate.py — max-slack 中心化解が一般化するのが鍵)。
以前の「非分離証拠」は退化頂点解の過学習 artifact だった。

- **2 つの変換がある**: コピー変換 (MONO_T_*) とミキシング変換 (MONO_MIX_T_*) —
  チャンネルテーブルは共通で閾値が半ステップ高い (floor vs round の違い)。
  **rop index が 0xf0 ちょうどの時だけコピー変換**、他の全 rop はミキシング
  (256 rop 全掃引で測定 — 対角 rop 00/11/../ff はパターンbitが消える退化)。
  下位 16 bit・BitBlt/PatBlt 文脈は無関係
- 構造: 比率 g/r 1.9628・b/r 0.3817 ≈ BT.601 厳密、閾値は等間隔 mean 1.0、
  チャンネルテーブルは凸のガンマ状曲線 (npatbig プローブで 7000 測定/秒)
- mono パターンの水平位相 — **`startidx = ((dx - ox) as u32) % w` クリップスパンごと**
  (c654 キャンペーン 324/324 検証済みだった — 符号なしラップが「4 ローテート」幻觉の
  正体: 2^32 ≡ 4 mod 7。2 の冪幅では 2^32 ≡ 0 で正常)。クリップでスパン左端から
  位相が再起動する (clipprobe 確定)。垂直は完全に正常な device アンカー
- strict の残り 4 件 (convert-8-from-16/16565/24/32) は逆テーブル穴読みの
  メモリ債務 — **x64 golden は同じ穴に非ゼロのゴミ (56/0e/06) を持つ** —
  環境依存で原則的にモデル不可能。fitted x86 はゼロで一致・x64 fitted は
  この 3 件だけ残る

## WARP のフィルタードサンプラの逆解析 (2026-12 — d2dlimits opacity-mask-filtered)

JIT キャプチャ手法: lldb (`~/llvm-mingw/.../bin/lldb.exe`) で executor を実行、
`breakpoint set --func-regex "SetupTriangleInternal2"` で止めてメモリ走査すると
シェーダーごとに 4KB の実行可能ページ 2 つ (コード) + 直前に定数プールページがある。
キャプチャスクリプトは /tmp/kzre/dumpsmall2.py・captureall.py、逆アセンブルは capstone。
進捗ノートは /tmp/kzre/REPROGRESS.md。

確定したパイプライン (round=false シェーダーを完全デコード):

- 係数は rsi+0x48..0x5c のメモリから — 平面方程式セットアップ由来で、逆行列の
  生値ではない。再構築 (a+tx)-tx で a/b/d は厳密一致、c は 2ulp ずれる (真の規則は
  頂点属性からの平面フィット — LT,RT,LB 三角形で B が厳密一致することを確認済み)
- 画素ごとの評価: スキャンライン基底 base = fl(fl(ypos·Cy) + C0) を先に計算し、
  u = fl(fl(xpos·Cx) + base) — mulps+addps 分離で FMA なし
- クランプ ±10 (NaN ガード) → fl(fl(u·width) + (-0.5)) → ×256 (厳密) →
  round=false なら floor (roundps imm1)、round=true なら cvtps2dq (nearest-even、
  別構造のシェーダー) → 上位がテクセル・下位 8bit が重み。整数クランプは量子化の後
- 双線形は 16bit 固定小数点 (pmullw)、垂直パスは 7bit 中間

解決済み (e17d6016 — nearest-boundary を含む 9 件全て strict 一致):
- 残りの 1 ピクセルは**スキャンラインのインクリメンタル累積**で決着 — 基底属性は
  最初のスキャンラインの最初の被覆画素中心で一度だけ評価し、行ごとに y 係数を
  累積加算する (画素ごとに x ステップを分離丸めで足す)。累積ノイズが行依存なので
  タイの分裂するプローブ行 (6-9 で分裂) がそのまま説明できる — 頂点フレームの
  直接評価や属性平面フィットの列挙では出なかった行依存の摂動が自然に出る
- 係数の規則はシェーダー変種で分かれる: floor 重み変種 (2 冪ビットマップ) は
  平面セットアップの値切り詰め (a+tx)-tx を通し、nearest-even 変種は逆行列の
  値を厳密に保つ。nearest-even 変種のタイ丸めは half-down ((w-0.5).ceil())
- 最終状態: d2dlimits strict x64 6594/6596 (残りは既存の simp-nan 2 件)・
  x86 6596/6596 完全。d2d・d2dgradientmap・d2dhugecurve 完全・blend 既存差異のみ

round=true 抽出シーケンスのデコード進捗 (2026-12 — 項目 3 の途中経過):
- 抽出チェーンを完全デコード: `cvtps2dq(fl(fl(fl(fl(u·1.0)·width) + xmm9) + 0.0)·256)` —
  cvtps2dq は nearest-even、xmm15=+0.0 は常にゼロ (xorps で初期化後に書き換えなし)
- xmm6-xmm10 は**呼び出し側からのレジスタ入力**で静的には読めない — 定数プールには
  +0.5・1.0・256 しかなく -0.5 は無し (xmm9 はランタイム供給)
- 測定済みの事実: スキャンライン累積パイプラインで行 7/8/9 の重みは**厳密に .5 のタイ**
  (111.5/119.5/127.5) で、golden は全て下 (奇数フロアで nearest-even なら上になる) —
  つまり cvtps2dq の入力はタイちょうどにはならない構造がある
- 候補: (a) xmm9 が厳密な -0.5 でない、(b) ハードウェアの u 値がモデルと低ビットで違う、
  (c) 抽出に未デコードの構造。モデルの half-down ((w-0.5).ceil()) は測定としては全件適合
- 次の一手: JIT シェーダー内にブレークを置き [rbp-0xe0] を直接読む動的キャプチャ
  (ページエントリのブレークはヒットしない — エントリオフセットが 0 でない)

round=true シェーダーのフレーム構造の訂正と深化 (2026-12 追記):
- 前記の「xmm6-xmm10 はレジスタ入力」は**誤り** — プロローグのスピルは callee-save で、
  係数は実際にはメモリからロード: `rax=[rcx+0x28]` がラスタライザ状態、
  `rcx=[rax+0x10f8]` が平面方程式係数ブロック (xmm2/4/3/5 = [rcx+0/4/8/c] broadcast)
- 抽出パラメータは stride 0x40 のスロット系列: scale-u=[rax+0x890]・scale-v=[rax+0x8d0]・
  スキャンライン基底用=[rax+0x910]・shift-u=[rax+0x950]・shift-v=[rax+0x990]・基底加数=[rax+0x9d0]
- ループはソフトウェアパイプライン構造: イテレーション内で先に texel gather
  (pminsd/pmaxsd で整数クランプ・pslld 2 でバイト化・pextrd で 4 レーン収集・punpck で転置)、
  後半で座標を固定小数点に変換して [r12+0x800/0x810] にストア (r12 は 0x890 進む)
- xmm8=[rax+0x910]·pool定数+[rax+0x9d0] がスキャンライン基底の事前計算 ([rbp-0xd0] 経由)
- 状態メモリの実測値 (nearest 3x3 ケース): 1/3・2/3 のビットは 3eaaaaab/3f2aaaab —
  0.5・0.25 の混在パターンあり。shift-u スロットの値確定は未了 (1.0 の候補は-0.5 と不整合で
  スロット対応の検証が必要)
- 動的キャプチャの罠: ページエントリのブレークはヒットしない (エントリオフセット≠0)、
  +0x785 のブレークは誤ページで中間命令に当たる — cvtps2dq のバイト列 660f5bcb で
  ページを識別してからブレークすること

round=true 抽出の静的クラック (2026-12 — d3d10warp.pdb + capstone で確定):
- 手順: llvm-pdbutil dump -publics でシンボル+アドレス (10 進オフセット+0x1000 が RVA)、
  DLL からバイトを切り出して capstone で逆アセンブル — /tmp/kzre 由来の資産は
  kzwork/warpcc に複製済み (texcoord-asm.txt・sampleonce-asm.txt も追加)
- **TexCoordToIntLinear@UNORM8Sampler_4Channels** (RVA 0x58538) — 固定小数点変換の生成器:
  固定小数点ビットは可変で `1 << bits` (xmm1 = float(scale) として即値化)、
  bits は入力記述子の byte[+0x40] が 0xf より大なら 8・以下なら 5 (cmova)。
  texel = 算術シフト右 bits、weight = AND (bits マスク) の分離も確認 (op 0xb5/0x2e/0x2d
  に bits・マスク・1 が即値として書き込まれる)
- **SampleOnceLinear** (RVA 0xaaba4) — 座標セットアップで **-0.5 が即値 0xbf000000 として
  JIT ノードに書き込まれる (offset 026c) — shift は厳密に -0.5 で確定**
- シェーダー内のスキャンラインウォークを直接確認: ループで `addps xmm3, [rbp-0x90]`
  (係数 xmm4=[rcx+4]) — **インクリメンタル累積はシリコン通り**。画素ごとの評価は
  `mulps xmm0, [rbp-0x80]` + `addps xmm0, [rbp-0xa0]` (係数 xmm3/xmm5)
- 残る矛盾: shift=-0.5 厳密・cvtps2dq=nearest-even なのに測定タイは下に丸まる —
  従って**ハードウェアのスキャンラインウォーカーが生む u 値は厳密タイにならない**
  (モデルの半減丸めはネット効果の近似として全測定に適合)。残りの鍵はウォーカーの
  逐次加算の厳密な列 — xmm8=[rax+0x910]·pool定数+[rax+0x9d0] の基底計算と、
  画素 x 方向の評価開始点のデコード

round=true のタイ矛盾 — スイープ計測による定量 (2026-12 — sweepcmp.py / kzwork/warpcc):
- 画素 (9,7) 行 7-9 のフリップ位置を dx 掃引で精密特定 (二分探索):
  ハードウェア 14.7499976500・モデル half-down 14.7499938500 (-3.8e-6)・
  モデル nearest-even 14.7500023500 (+4.7e-6) — **ハードウェアは両モードの間**
- 行 7/8/9 でギャップは完全に一致 (+3.8e-6) — **行依存でない** = スキャンライン
  累積ノイズが原因ではない。u 値の系統的ずれ ~1.6ulp (係数か評価順序レベル)
- 隣接重量フリップは dx 0.08 内に無し — 1 重量単位は dx 換算で大きく、
  ギャップは重量単位の万分の一オーダー = ulp スケールのずれと整合
- 結論: 抽出は nearest-even が構造的正しいが、モデルの u 値がハードウェアより
  系統的に低い — 残りの鍵はループ本体の座標構築 (036d-0448 の xmm3/xmm0 生成)
  と係数ビットの厳密な一致

2^21 不変量の精密確定 (2026-12 — scprobe 計測・kzwork/warpcc):
- lin-scale 変異でフリップするスケールを二分探索: **9.999751701334e15** (1 行→4 行塗り)
- 小さい方の頂点 x (2.097204176707948e-10) × スケール = **2097152.000** (2^21 厳密、
  残余は f32 のスケール粒度) — 不変量は頂点デバイス x が 2^21 を跨ぐ点で完全確定
- ただしパターンは単純な on/off でない — 0.75e16 ではハードウェアは行 3 のみ、
  モデルは行 0/1/2/4 を塗る (カバレッジ計算自体が固定小数点の走査変換に依存)
- 構造仮説: 2^21 は WARP の頂点 float→固定小数点変換の精度境界 — EdgeIterator::Init
  は 8 ビット小数 (shl cl=8) + 2^42 スケーリングの 64 ビット除算、BigEdgeIterator は
  32/32 分離の拡張精度 — 座標の大きさでイテレータが切り替わる構造が静的に確認済み
- 完全なクラックには頂点変換 (float→固定) の逆アセンブルと巻き数キャンセルの
  固定小数点カバレッジの忠実な実装が必要 — 項目 4 と同じ井戸

round=true ウォーカーの仮説排除 (2026-12 — 数値列挙で確定):
- **係数摂動仮説は死** — a/c/tx の ±1-3ulp の全組み合わせで行 7/8/9 をタイ直下に
  ずらすものは**ゼロ** — 摂動は累積の丸め (u の ulp 2.98e-8) に洗い流される
- **純粋な x 逐次累積は逆方向** — ピクセルごと +a 累積は u を +1-2ulp 上げる
  (3e9faaac — タイの上) がハードウェアは下を要する。アンカー (0/0.5/1.0)・
  tx 帰属 (x/y)・開始行の全列挙で下方向のずれは出ない
- ループ構造の確定事項: シェーダーはソフトウェアパイプライン — gather (02d1-0304)
  は前反復のインデックスを使い、座標抽出 (0740-0785) は `u ×[rip-0x16a7] ×[rbp-0xb0]
  +[rbp-0xe0] +xmm15(0.0) ×[rip-0x172e]` の 5 段 — 2 つの乗算係数が連続する構造は
  テクスチャ寸法と正規化係数の分離を示唆。 gather は 2x2 近傍 + 重み付き合成で
  bilinear 構造 (nearest ケースでもこの形で JIT される)
- 残る可能性: 混合構造 (x は直接評価・y は累積だが開始アンカーがラスタライザの
  内部状態依存) か係数スロットの値自体が逆行列と異なる生成経路 — 動的キャプチャで
  [rbp-0xb0]/[rbp-0xe0] の実値を読むのが次の一手

round=true シェーダーのフレームスロット完全マップ (2026-12 — 静寂 + ダンプ合成):
- プロローグで係数がロードされる: 座標変換は rcx=[rax+0x1100] の指す 16 バイト
  ベクトル — u = input·[rcx+0] + [rcx+4]・v = input·[rcx+8] + [rcx+0xc]
  (036d/0377 と 03b1/03bd のペア、フレーム [rbp-0x70/-0x90/-0x80/-0xa0])
- 抽出スケールはラスタライザ状態の stride-0x40 スロットからの**複写**:
  scale-u [rax+0x890]→[rbp-0xb0]・scale-v [rax+0x8d0]→[rbp-0xc0]・
  shift-u [rax+0x950]→[rbp-0xe0]・shift-v [rax+0x990]→[rbp-0xf0]
- ウォーカー基底 [rbp-0xd0] = [rax+0x910]·0.5 + [rax+0x9d0] で反復レコード
  [r12+0x820] に書かれる (r12 は反復ごとに 0x890 進む)
- 定数プール実値をダンプから読み出し確定: 第 1 乗数 [rip-0x16a7] = **1.0** (no-op
  プレースホルダ — テクスチャ寸法スケールのテンプレートスロット)・第 2 乗数 = **256.0**。
  よって抽出は正確に `cvtps2dq(fl(fl(u·scale) + shift)·256)` nearest-even —
  ×1.0 と +0.0 は厳密な no-op で丸めに影響しない
- プールの他の内容: レーンオフセット 0/1/2/3 (+0xf0)・符号マスク -0.0 (+0xe0)・
  全 1 マスク (+0xc0)・整数定数群 — ページ末尾に配置
- 残る核心: 座標変換の**入力** (xmm5 マスク前) の供給構造 — スキャンラインごとの
  前計算テーブル説が有力 (gather に見えた [rsi+rdx] ロードは座標テーブル参照の可能性)

round=true 座標供給構造のクラック (2026-12 — ループ本体デコード):
- **座標はシェーダー内で計算されない** — ループの整数チェーン (01d5-01f0) は
  (count−iteration)·4+lane のピクセルインデックスを作り、`movaps xmm4, [rdi+rdx]`
  (rdx=(count−iter)·16) で**ピクセルグループごとの前計算テーブル**から読む
- **スキャンラインウォーカーはラスタライザの走査変換に居る** — シェーダーは
  テーブルを読んで座標変換 (u = input·C0 + C1) → 抽出するだけ。u 値の 1.6ulp の
  系統ずれの答えは走査変換の属性補間算術にある
- **項目 3 と項目 4 は統合された** — 両方とも WARP の走査変換の属性ウォーカー
  (平面方程式評価・累積構造) のデコードが共通の井戸。ターゲット:
  PixelJITRasterizeTriangleT・EdgeIterator 系・属性方程式セットアップ —
  ただしセットアップ自体が JIT オペレーション発行コードで、完全デコードには
  JIT IR の理解が要る大規模プロジェクト

c 係数の切り詰めマグニチュード解析 (2026-12):
- hw c = 3d4ccccc は `fl(fl(c+L)-L)` で **L ≈ -0.25** (be800000 周辺 ±0.001) で
  厳密に出る — tx (-0.1156) でも ty (0.5016) でもない。
- 解釈: 切り詰めは係数ごとの安定的な規則ではなく**頂点属性値のマグニチュード**
  に依存する — 平面フィットが頂点値の差分から係数を復元する際に、頂点値
  (大きな値) の丸めが係数に残る構造。c の -0.25 は頂点の u 値のどれかに対応
  するはず — 頂点位置の捕捉 (固定小数点) と属性値で検証するのが次の一手
- キャプチャ基盤は kzwork/warpcc/capinfra に保全 (lldb 復旧手順つき)

係数切り詰めの実測確定 (2026-12 — ExitProcess 時点のメモリ走査で捕捉):
- 描画**後**のメモリに再構築値が出現 (描画前は厳密逆変換のみ) — 切り詰めは
  ラスタライザの係数計算で**実際に生成される**ハードウェア挙動と確定
- 係数フレーム捕捉 (abc ケース): `[a, c, tx, b, d, ty]` 連続 6 浮動小数点 —
  a=3e19999a(厳密)・c=**3d4ccccc**・tx・b=**3cccccc0**・d=**bd999998**・ty
- **次元対応の切り詰めを数値特定**: b/d (v の係数) は `(v+ty)-ty` と厳密一致、
  a は `(a+tx)-tx` と一致 — モデルの一律 tx 再構築は b/d については結果的に
  同じビットを出していたが、真の構造は**軸ごとのペアリング**
- c のハードウェア値 3d4ccccc は tx/ty どちらの切り詰めとも違う (exact 3d4ccccd
  より -1ulp) — 頂点属性差分の平面フィット算術からのみ出る値。係数生成の
  厳密な再現には平面方程式チェーン (AttrSSE) の入力頂点値が必要
- メモリ内の係数フレームは 0x40 ストライドではなく連続レイアウト — baadf00d
  のデッドビートパターンが後続 (未初期化マーカー)

AlphaBlt 属性セットアップのデコード (2026-12 — warpd.py capstone 基盤確立):
- **マスク描画は AlphaBlt パス** — alphablt-hdr (0x4c460) がヒット確認
  (三角形セットアップ経路はヒットしない — 1x1 の無関係なプリミティブのみ)
- `AlphaBltAttributeSetup` (0x4d1e0): テクスチャ座標のコーナー評価は
  `u = fl(fl(fl(a·(l+0.5)) + fl(b·(t+0.5))) + tx)` — 分離 mulss/addss・FMA なし・
  **+0.5 のピクセル中心オフセット**が dest 座標に入る (xmm12 = 0.5)
- 座標は **16.16 固定小数点**に変換: `cvtss2si(u·65536)` — ガードは ±2^31
  (xmm10 = 65536.0・xmm11 = +2^31・xmm7 = -2^31 — 範囲外は変換しない)
- 定数プール位置 0x4d555c-6c: 255.0・65536.0・+2^31・-2^31・1/256
- **キャプチャ基盤の確立**: python310 embeddable の dll を llvm-xz/bin に入れて
  lldb 復旧 — LoadLibraryExW ブレークで dll ロードを待ち .text セクションから
  image base を計算して RVA+base にブレークする方式が動作 (/tmp/kzcap/capv*.py)
- rowsplit ウォーカーとの対照: コーナー評価は x+y 先結合だがウォーカーは
  y+tx 先結合で通っている — ピクセルシェーダー係数の生成経路は別にある
  (この検証用コーナー評価とは異なる) — 係数生成は引き続き項目 4 の核心

floor 再構築の必要性が独立確認 (2026-12 — KZNOFLOOR 実験):
- ウォーカークラック後も `(a+tx)-tx` 再構築を外すと affine-boundary-control と
  color-bounds-cutoff-control の 2 件が壊れる — 再構築はウォーカー誤差の補償
  ではなく**実在する係数切り詰め**。floor 変種 (2 冪ビットマップ) の係数生成は
  頂点属性評価の値切り詰めを本当に通る。厳密な生成算術のデコードは残債務
  (項目 4) — 頂点属性の平面フィット評価連鎖の逆アセンブルが必要

EdgeIterator::Init の詳細デコード (0xd8360 — 項目 2 の 2^21 解析基盤):
- 入力は**整数** — 頂点座標は既に固定小数点。`sar r8d,8` でスキャンライン行を
  取るので座標は **24.8 固定小数点** (小数 8 ビット)
- エッジ傾き: `slope = (dx << 42) / dy` — unsigned 64-bit 除算・切り詰め。
  逆向きエッジは `(dx·2^42 + dy)/dy` (切り上げ) して neg — **方向で丸めが非対称**
- x 位置: `(x_start << 42) + offset·slope + (2^49-1)` — 補正項つき。
  傾きはさらに `<< 8` (またはオーバーライドシフト) したものを別スロットに保持
- スキャンライン位置の抽出は `sar 50` (2^42·2^8) — 行パリティ (`and 1`) を
  別バイトに保存 — パリティ依存の振る舞いがある
- slope の精度: dx/dy を 2^42 スケールの rational として保持 — 勾配の
  固定小数点丸めは除算の切り詰め/切り上げのみ
- 2^21 の有力仮説: `x_start << 42` が 64bit に収まるには fixed-x < 2^21+8=2^29
  つまり画素座標で 2^21 — **x 座標のシフト溢出が不変量の候補** (除算 quotient
  の溢出ではなく x<<42 の保持範囲)。動的計測で x 固定小数点値を読む検証が次の一手

round=true ウォーカー **クラック完了** (2026-12 — スイープ計測+構造列挙で確定):
- **ウォーカー構造**: 行ウォーカー `roww = fl(fl(0.5·c) + tx)` を +c で行ごと累積、
  スキャンライン開始で `u = fl(roww + fl(0.5·a))`、x は **u 全体に +a を逐次累積**。
  行 7/8/9 の u は 3e9faaaa/3ea4ffff/3eaa5554 — 全て厳密にタイ以下で
  nearest-even が下に丸まる。行不変ノイズ (ハードウェア実測と一致) を再現
- **抽出は nearest-even 全体固定小数点変換で確定**: `fixed = roundtieseven(u·256)`、
  texel = sar 8・weight = AND 0xff — cvtps2dq の構造通り。half-down は不要に
 なった (u が正しくタイを外れるので nearest-even が全て正解) —
  「ハードウェアは丸めモードの間に位置する」謎は解消: u がタイちょうどで
  なかっただけで、丸めは正真正銘の nearest-even
- 検証: この構造で d2dlimits x86/x64 両方 6596/6596・d2d 2197/2197・
  d2dgradientmap 2460/2460・d2dhugecurve 117/117 — デフォルト昇格済み。
  スイープの列フリップも col7 で厳密一致・col9 で -3.8e-6 (サブ出力解像度)
- 残存: col9 の微差は係数生成 (逆行列ビット) か抽出詳細の可能性 —
  バイト出力には影響しない。ウォーカーはターゲット原点からの行数/列数で
  累積する構造 — 矩形がターゲット全体を覆うケース群では検証済み

unmodeled.tsv の全面再生成 (2026-12 — 18 分テストの権威ある出力を採用):
- 長期間フルテストが走らず tsv が陳腐化していた — 48 件が実は卒業済み:
  **pixel スイート全 16 件** (dibits-* — 両アーチ 56/56 完全 strict)・
  gdi convert-8-from-* 8 件・stretch random-142 2 件・xform draw-13/22/31/52/58+
  fracmirror-* 22 件。target/unmodeled.tsv (707 件) を権威として採用
- **変形で伸びた幅 1 のペン (2026-12-22 解決)**: xform draw-31・draw-52・fraclineadv-44・
  fracmirror-1 の画素ずれは、変形した円の多角形 (gdipenxf) を gdiwide が広げる規則で両アーチ
  一致。規則は GDI.MAP.DRAWADV、測定は penline・penrect スイート。shirusu の記録は 1 スイートの
  出力が 1.7 MB ほどを超えると 32bit で呼び出しを取りこぼすので、画素の多いケースは別スイートに分ける
- xfprobe 計測基盤を確立 (kzwork/xfprobe — llvm-mingw clang で実機 GDI を直接計測、
  executor 不要)。draw-31 の再現に成功し構造分離: **Rectangle は LineTo/Polyline/
  StrokePath のどれとも違う独自経路**で、垂直エッジの両端点を ±1 ピクセル超越する
  (LineTo は端点包括だが超越なし)。塗りは巻き数フィルで独立に正しい。詳細は
  kzwork/xfprobe/XFPROBE-NOTES.md — 次は非整数頂点での量子化規則と幅スケールの計測
- approx ゲートの検証済み機構化 (2026-12): wide_polyline・wide_page_line・wide_world_line・
  insideframe の 4 つの approx ゲートは陳腐化していた — 除去すると lines 686/686・xform 724/731
  が strict で厳密一致 (両アーチ)。Hobby pen の widen 機構は測定済みで正しかった。
  unmodeled 台帳は 707 → 581 件 (xform 100・lines 26 が全消滅)。
  9b5ec235 で変換ワイドラインの完全クラック (下記) — fraclineadv-35/36/43 は卒業。
  92e650ec で浅い分数ラインのタイブレークをクラック (端点整数丸め+常に始点から
  遠い側 — fracclip-14/23・fracmirror-2 を修正)
- **win32k WIDENER の逆アセンブル開始** (2026-12 — kzwork/re/RE-WIDENER.md に全資産):
  幅 1 変換ラインの zonotope が exact-math では対角内部ピクセルを欠く問題の根本原因を
  調査中。確定済み: (1) ワイド化輪郭は連続垂直ベクトルではなくホビーペン多角形の
  頂点選択 (二分探索+交叉積)、(2) 垂直ベクトルは固定小数点除算 round-to-nearest
  (qx = |dx|×A/(A+B) — A/B は LINEDATA フィールドで未解明) + **半ピクセル格子量子化**
  quant(v) = v≥0 ? (v+4)&~7 : (v+3)&~7、(3) 幅は float で LINEATTRS+0xc から読み
  0.5 倍 (半幅) で保持・整数化コピーがペン多角形選択を駆動、(4) 左右輪郭を別パスで
  たどり反転連結。全シンボル RVA マップとデコード済み .asm は kzwork/re に保全。

- **変換ワイドラインのクラック確定** (9b5ec235 — kzwork/xfprobe/XFPROBE-NOTES.md に全検証):
  非一様/シアーの world 変換を通る幅 1 ラインは (1) 論理空間の八角形ペン半径 w/2、
  (2) 頂点ベクトルを線形部で厳密変換、(3) 垂直方向 (側面) とライン方向 (キャップ) の
  支持頂点を厳密ベクトルで選択 (dot 最大 — RE の corehelper 二分探索に対応)、
  (4) 選択ベクトルのみ半ピクセル格子に量子化 ties away、(5) ±両符号を両端点に配置して
  凸包を ceil 規則で走査変換。6 難症例 total err1・全プローブ測定 err0。
  選択は量子化**前**が本質 — 量子化後だと対角頂点が膨張して急勾配で誤選択される。
  実装は wide_logical_model (gdiline.rs) — 一様対角/反転対角は従来のデバイステーブル経路。
  残存: fraclineadv-44 err1 (キャップ角 — 選択規則のより精密な構造か scan DDA)、
  fracmirror-1 (page 経路 — snap-endpoints err4 が現最良・縦浅ラインのキャップ構造)、
  draw-31/52 (Rectangle ストローク — 別経路)。
  次: 0x14c15c (LINEDATA 構築) と vAddJoin (マイター頂点 — draw-31/52 に直結)
- 残りの unmodeled 内訳: stretch 224 (HALFTONE.MISC の random 系 — 4bpp と
  回転スクリーンの深井戸)・path 218・xform 100・blend 100・lines 26・gdi 26
  (npat のモノパターン輝度 — ComputeBGRMappingTable の固定小数点累乗算術が要る)

d2dlimits の strict 完全卒業 (2026-12 — ウォーカー+平面フィット・クラックの帰結):
- **全 18 件の unmodeled 症例が strict で golden と厳密一致**することを確認 —
  fill-gradient-overflow-fitted-linear/radial (両アーチ) と opacity-mask-filtered の
  境界制御 7 症例 (affine-boundary/nearest-boundary/color-bounds-cutoff/
  visible-affine-bgra-wider/mixed-dpi-outside-dpi-grid/fractional-scale-off-grid/
  dpi-phase-shear-default-destination、両アーチ)
- 走査変換クラック (rowsplit ウォーカー + 平面フィット係数) の帰結として
  strict パイプラインがこれらを自然に正しく処理するようになった —
  フィッティングではなく構造の修正の効果
- tests/fixtures/unmodeled.tsv から d2dlimits の全項目を除去 (残り 755 件は
  GDI 側の井戸: stretch 226・path 218・xform 122・blend 100・gdi 34・lines 26・
  pixel 16・d3dres 8・plgformat 2)。tests/windows.rs のアサーションも strict 等価に更新
- 残る開放債務: 0.75e16 変異スケールでの不一致 (staged 経路の境界) と
  2^21 遷移のサブフリップ領域 — 固定スケールの本症例は通るが、変異プローブの
  全レジームを通すには固定小数点スキャン変換の完全な忠実実装が依然必要

round=true ウォーカーの列依存測定 (2026-12 — スイープ二分探索):
- **係数はメモリ上で厳密** — SetupTriangleInternal2 停止時点の全メモリ走査で
  a=c=3c2aaaab が 6 箇所・tx=3e0a0000 が 8 箇所、±1ulp 変種は**ゼロ** —
  逆行列の値がそのまま使われる (nearest ケース)。ノイズは係数でなく評価算術
- **列依存ノイズの実証** — 行 8 でのフリップ位置: col7 hw 14.7812514500 vs
  model 14.7812504500 (差 -1.0e-6)・col9 hw 14.7499976500 vs model 14.7499938500
  (差 -3.8e-6) — **列が進むほどモデルとのギャップが増大** (2 列で 2.8e-6)
- x 累積シミュレーション (0.5a 起点 +a 逐次): 誤差は pixel 7 で **0 ulp**、
  pixel 8/9 で **-1ulp**、pixel 11 で -2ulp — 列依存パターンと**定性的に一致**。
  ウォーカーは x 方向にピクセルごと +a を逐次加算する構造で確定方向
- 定量解釈には抽出を通るノイズ伝播のモデル化が残る — バイト出力の量子化と
  v 方向の寄与を分離する必要あり

2^21 遷移の構造測定 (2026-12 — fitted-linear スケール掃引で確定):
- 遷移は**連続でなくシャープ** — 9e15 以下では巨大三角形はターゲットに
  **全く描画されず**、1e16 では行 0-2 に正しいカバレッジが出る。固定小数点の
  レジーム切替 (イテレータ選択か溢出) と整合、幾何学的な漸入ではない
- 1e16/1.5e16 では**モデルは既にハードウェアと一致** — fitted モデルは
  通常レジームで正しい。発散はサブフリップ領域のみ: ハードウェアは無描画、
  モデルは行 0-2 + 幻の行 4 (全列) を描く
- 幻の行 4 は別の不一致成分 — 行 0-2 の三角形とは別の図形要素 (小矩形か
  ワインディングの相互作用) が絡む
- クリア色は 452b0fc9・(7,7) の手動 d2fill は常に描画される参照ピクセル —
  測定の罠として記録。プローブは /tmp/kzre/probe.txt 生成スクリプト

勾配オーバーフロー: fill-gradient-overflow-fitted-* は fitted 計算が golden と
バイト一致するためゲートを開放済み。0.75e16 変異での不一致 (staged 経路の境界) は
未解決のまま — 境界測定キャンペーンの途中経過 (2026-12、/tmp/kzre/mutate_grad2.py):

- **フリップ不変量を確定**: 描画は `f32(x_tiny·scale)` が **厳密に 2^21 を超える**と
  オンになる (2^21 ちょうどではオフ) — x_tiny は三角形の上側 2 頂点の小さい方の x。
  スケールのビット単位二分探索で確定 (5a0e1ae2→5a0e1ae3)
- **抑制は無限大頂点が要る**: C.x を有限値 (-1e22 等) にすると抑制が消える — 三角形の
  カバレッジが行 4 に見えるようになり、行 0-2 は矩形単独と同じになる
- **巻き数キャンセルではない**: alt/巻き数両規則・三角形の巻き方向反転で挙動が不変
- 抑制はジオメトリ全体に及ぶ (矩形は別図形だがその行も描かれない)
- 三角形単独はどのスケールでもどこにも描かれない
- 矩形単独はスケール依存のカバレッジを持つ (それ自体が変形で動く)
- モデルは現状スケール不感 (0.75e16 でも 1e16 の出力を出す) — discard_early_y の
  条件に有限値の大きさ (2^21 閾値) が入っていない

## xform fracmirror のクラック途中経過 (2026-12 — ctypes 実機プローブで確定)

このマシン自体が Windows なので **`ctypes.windll.gdi32` で実機 GDI を直接プローブできる** —
kzwork/xf/xfprobe.py にハーネス。モデルとの対照はカスタム症例ファイル
(`kikizake model xform cases.txt` — 第 2 引数) で行単位に比較できる。

確定事実:
- cosmetic width-1 ペンはスケールを含む変換で太く描かれる (幅は logical 1 の変換スケール)
- cosmetic-under-transform ≈ geometric-w1-round 同一変換 — diag45 で完全一致、
  shallow では cosmetic が右端 +1px (終点画素)
- モデルの幾何ペンは恒等変換で厳密 (gdiwide+fix_polygon_pixels は正しい) —
  uniform scale でも厳密。**ギャップは非等方変換でのペン幅算定のみ**
- ペンの垂直幅は方向依存: horiz 2/3px・vert 3px (fracmirror x-3,y2/3) — 楕円ペンと整合
- 未解決: 非等方での正確な幅算定と量子化規則 — 角度掃引データ kzwork/xf/angsweep.txt
- WIDELG (logical 空間ワイドン) は悪化 692 — 量子化は device 空間と示唆

詳細は kikizake-re/gdi/RE-PIPELINE.md の xform 節。


## WidenPath プローブキャンペーン (2026-02 — kzwork/wp/wpprobe.py)

実機 ctypes で WidenPath を直接測定する基盤あり (GetPath で頂点列を取得)。
確定事実:

- **開パスは完全クラック済み** — 単セグメントのキャップファン構造・2セグメントのジョインは
  長さ 2px まで全て厳密一致 (角度掃引 14 件 + 縮尺掃引 7 件)
- **閉じた CW 図形で分岐** — 左輪郭 (right=false) の外側ジョインでモデルはペン円弧を
  長い方 (内側経由) に歩く — 実機は短い外側弧。WIDEREV=1 (閉パス限定・env ゲート) で
  逆方向に歩くと位置はほぼ厳密 — 残差は弧端の重複頂点のみ (win32k は弧を固定角度ステップで
  刻む可能性、リング頂点刻みでない場合再現に別規則が要る)
- CCW 図形・整数八角形は既に厳密 — 楕円の残差はこれとは別にペン頂点選択
  (draw_vertices) の角度しきい値のずれ (浅い八角形辺で 1 頂点分)
- 再現資産: kikizake/wclosed.txt + kzwork/wp/wclosed-real.txt

## xform 変換ペンの測定規則 (2026-02 — kzwork/xf/xfprobe.py)

- cosmetic width-1 は拡大変換下で幾何ラウンドペンと厳密に同じ描画
- ペンは軸ごとにスケール (垂直線幅 = w*|xscale| ちょうど・線形) — 楕円ペン
- 中心線は half-up で整数ピクセルにスナップしてから描画 (2/7 掃引で証明)
- キャップは楕円形 (ミンコフスキー和) — 円形でない
- モデルの scaled-hobby 機構は等方・垂直・45度で厳密 — 残差は浅い角度の帯域位置と
  キャップ頂点の量子化規則。WIDEGEO=1 で幾何ペンを wide_transformed 経路に通す実験あり

## 項目 4 — 係数生成チェーンの静的クラック (2026-12-22 セッション)

d2d1.dll の PDB 逆アセンブルで行列算術を完全デコード (全て float32・FMA なし・丸め順序厳密):

### MILMatrix3x2::Invert (RVA 0x6f810) — 厳密算術

レイアウト [m11@0, m12@4, m21@8, m22@0xc, dx@0x10, dy@0x14]:
```
det  = fl(fl(m11·m22) − fl(m12·m21))
r    = fl(1.0/det)                   — divss
i11  = fl(r·m22)      i12 = fl((−m12)·r)
i21  = fl((−m21)·r)   i22 = fl(r·m11)
idx  = fl(fl(fl(m21·dy) − fl(m22·dx))·r)
idy  = fl(fl(fl(m12·dx) − fl(dy·m11))·r)
```

### 行列乗算 (RVA 0xd7870) — out = A·B 厳密算術

```
o11 = fl(fl(A11·B11) + fl(B21·A12))   o12 = fl(fl(B22·A12) + fl(B12·A11))
o21 = fl(fl(A21·B11) + fl(B21·A22))   o22 = fl(fl(A21·B12) + fl(B22·A22))
odx = fl(fl(fl(B21·Ady) + fl(Adx·B11)) + Bdx)   — 加算の結合順序が厳密に効く
ody = fl(fl(fl(Adx·B12) + fl(B22·Ady)) + Bdy)
```

### GetWorldToBitmapBrushSampleTransform (RVA 0x23dc0c) の合成

`out = Scale(1/w,1/h)行スケール · mul(Scale(1/s)+Trans(−origin), Invert(world))` —
ただし opacity mask の abc ケースでは**一度も呼ばれない** (キャプチャ確認)。

### 実測キャプチャ (abc ケース・lldb 復旧済み)

- ライブキャプチャ: FillOpacityMask 中に multiply が 1 回発火 —
  A=[16,0,0,4,−13.5,−0.25]·B=dpi 済み世界変換 → C1=[3,1,0.5,−1.5,−1.3125,6.25] ビット厳密一致
  (B は xform を dpi 比 x0.5・y2.0 でスケールしたもの — 48/96・192/96)
- **しかし invert は全経路で一度も発火しない** (MILMatrix3x2::Invert・XMMatrixInverse・
  MILMatrix2x2::Invert・CalculateInverseMappingMatrix 全て張ったがゼロ) —
  逆行列はインラインか別経路。CMatrix22::Invert (0x132148) は倍精度版と確認
- WARP 側: AlphaBltHeaderSetup は 1 回ヒットするが入力構造に行列は無い。
  AlphaBltAttributeSetup (0x4d1e0) は**このケースでは一度も呼ばれない**
  (16.16 固定小数点ウォーカー経路は blt 専用でマスクには使われない可能性)

### フレーム構造の特定 (数値解析)

exit 時メモリフレーム [xu,yu,tu,xv,yv,tv] (列優先: u 行が先) =
`3e19999a 3d4ccccc bdeccccd 3cccccc0 bd999998 3f006667` は:
**inv(A·B) を行スケール (x 行 ÷2・y 行 ÷8 — マスクビットマップサイズ正規化) して列優先に並べたもの**とほぼ一致:
- xu・tu・tv は**ビット厳密一致**
- yu は 1ulp 下 (3d4ccccc vs 厳密チェーン 3d4ccccd)
- xv は 13ulp 下 (3cccccc0 vs 3ccccccd)・yv は 2ulp 下 (bd999998 vs bd99999a)
- 偏差は全て線形係数のみ・平行移動は厳密 — det のずれではなく要素固有の偏差。
  2 の冪スケーリングでは説明不可能 (正確なので) — 真の逆行列算術は未同定の別経路
  (インライン or 頂点評価+再フィット or 数値差分の可能性)

### WARP AlphaBlt 構造 (副次デコード)

AlphaBltAttributeSetup: 係数は trunc(coef·65536) の 16.16 固定小数点量子化、
±2^31 ガード、u0 を最初の画素中心で float 評価 `fl(fl(xu·x05)+fl(yu·y05))+tu`、
歩行は整数累積。属性レコード stride 0x38: +0 xu, +4 yu, +8 u0, +0xc xv, +0x10 yv, +0x14 v0。

### キャプチャ基盤の修復

- lldb の python3.dll 問題: python-3.10.11 embeddable を `/c/Users/kota/prj/kzwork/py310/x` に展開、
  PATH に入れて lldb を起動 (`export PATH="/c/Users/kota/prj/kzwork/py310/x:$PATH"`)
- capchain/capmask/caphdr/capwhen.py が /tmp/kzcap にある — d2d1 の RVA で直接ブレーク可能
- 全メモリスキャンは lldb python では非常に遅い (数分) — 小さいヒープ領域に限定すべき

## 項目 4 — クラック: 偏差係数 = 平面方程式フィット出力 (2026-12-22)

**「(a+tx)−tx 切り詰め」は実在しない — 偏差は平面フィットのキャンセレーションだった。**

attrSSE (RVA 0x463a0) の完全デコードと捕捉で証明:

### 平面フィット算術 (mulps/addps/subps・FMA なし・4ch 並列)

入力: v0/v1/v2 の頂点属性値 (r9・[rsp+0x28]・[rsp+0x30] が指す 4float ずつ)、
coef68-80 は三角形の逆重心係数 (rcx+0x68..0x84):
```
dv10 = v1 − v0   dv20 = v2 − v0   (subps)
A = (coef78·dv20 + coef7c·dv10)·scale80
B = (coef6c·dv20 + coef70·dv10)·scale80
C = v0 − coef68·A − coef74·B      — coef68/74 は v0 のデバイス座標 (アンカー)
```
平面方程式 u(x,y) = A·(x−x0) + B·(y−y0) + v0attr の形でアンカーされる

### abc ケースの捕捉値 (マスク三角形 — coefs: 68=0 6c=1 70=−1 74=0 78=0 7c=1 80=1)

```
v0attr = (tu, tv) 厳密 (bdeccccd 3f006667) — 頂点 0 は評価空間の原点に乗る
v1attr = (3d0cccce, 3f06cccd)   v2attr = (3daccccd, 3ee73334)
```
この coefs だと A = dv10・B = dv20 − dv10 に退化。計算すると:
```
u: A=3e19999a B=3d4ccccc C=bdeccccd
v: A=3cccccc0 B=bd999998 C=3f006667
```
**これらが「偏差フレーム」の 6 値全てとビット厳密一致** —
つまりメモリの偏差係数は平面フィット出力そのもの。
正しい逆行列係数 (インターリーブレイアウト版) も別コピーとしてメモリに存在し、
こちらは厳密チェーン inv(A·B) 行スケール (2,8) と 6/6 ビット一致する。

### チェーン全体の構造 (確定)

1. 逆行列は厳密チェーンで正しく計算される (correct copy)
2. 頂点 UV を三角形の各頂点で評価 — ここで float 丸めが乗る (v1/v2attr)
3. 平面フィット (上記算術) — dv20 − dv10 のキャンセレーションで ulp 偏差が出る
   (例: B_u = fl(0.200000003 − 0.150000006) = 0.049999997 = 厳密 yu より 1ulp 下)
4. ウォーカーは平面係数を歩く — モデルの rowsplit が対応

### 残りの層 (次の井戸)

- 頂点 UV 評価の厳密な算術順序と、三角形頂点のデバイス座標 (量子化の有無)
  v1u − v0u = 0.150000006 は xu と厳密一致 → v1 は x 方向に 1.0 の位置か
  v1v − v0v = 0.0249999762 は xv (0.0250000004) と一致しない → 評価丸めの痕跡
- coef68-80 の逆重心係数の生成算術 (三角形セットアップ側)
- 捕捉資産: capfit/capattr2/capplane/captime/capctx.py in /tmp/kzcap + kzwork/warpcc

## 項目 2 — 調査方向の転換: グラデーションの走査変換は WARP ではなく d2d1.dll (2026-12-22)

**決定的な発見**: grad1 (fill-gradient-overflow-fitted-linear) の実行で WARP の
幾何ラスタライズ経路が**一切ヒットしない**ことを lldb キャプチャで確認:
- WarpGeometry::AddEdges (0xd91c0) — 0 ヒット
- PixelJITRasterizeGeometry (0x3f120) — 0 ヒット
- FillEdgesWindingHelper (0xca190/0x11a590) — 0 ヒット
- RasterizeGeometry (0x3dd50) — 0 ヒット
出力は正常に生成されるのに — つまり幾何の走査変換は d2d1.dll 内部で完結している。

**d2d1.dll の走査変換インフラ** (d2dsyms.pkl から特定):
- `CScanner` — milcore 系のロバスト走査変換器 (RobustIntersections 名前空間つき)
- `CAATessellator`/`SwAATessellator`/`HwAATessellator` — テセレータ系
- `AddBeziers@CScanner` (0x1670b0)・`AddLines@CScanner` (0x1f130) — MilPoint2D 入力
- CVertex/CChain/CIntersection のプール構造 — 精密 arithmetic の複雑なパイプライン

**つまり EdgeIterator/BigEdgeIterator の解析はこの経路では間違った井戸だった** —
あれは warp の直接三角形描画用。d2dlimits のグラデーション幾何は d2d1 側で
テセレート+走査変換され、warp には三角形かマスクとして降りてくる。
2^21 の構造は d2d1.dll の CScanner/テセレータ内にある — 次の一手は
AddLines/AddBeziers への入力捕捉 (MilPoint2D は double 2 つ) と、
固定小数点変換の場所の特定。静的定数走査では 2^21/2^29 の意味ある即値は
見つかっていない (動的構築の可能性)。

キャプチャ資産: capedge*.py・capwide2.py in kzwork/warpcc — 同期モード lldb
(SetAsync(False)) が必須 — 非同期だと Continue のスピンでヒットを逃す罠。

## 項目 2 — さらなる排除: テセレーション経路もヒットせず (2026-12-22)

grad1 で広い網 (AddFigureVertices 3 種・AddFigure@CShape・AddLines/AddBeziers@CScanner)
も**全て 0 ヒット** — 幾何はこれらの既知経路を通らない。仮説:
- テセレーションはパス定義時ではなく別のシンク経路 (SimplifiedGeometrySink 系)
- またはカバレッジが解析的に評価される (巨大座標でクリップされた結果)
d2d1.dll の .text ベース計算は検証済み (vaddr 0x1000 でブレーク位置は正しい —
ヒットしないのは経路が存在しないため)。次の一手: EventClass_Geometry_Tessellate
のトレースクラスがある — ETW プロバイダか CShapeGroupSink/SandboxSimplifiedGeometrySink
系のシンボル (2110f8 等) に網を広げるか、FillContainsPoint の経路を逆アセンブルして
幾何マスクの実装を特定する。

## 項目 2 — グラデーション fill は三角形パイプラインを通る (2026-12-22)

grad1 で attrSSE がヒット — fill は warp の AlphaBlt 三角形経路で描かれる。
捕捉した属性: v0=(−0.0833, 0.5)・v1=(−0.0833, 0.5)・v2=(0.25, 0.5) —
これはマスク UV ではなく**グラデーションのパラメータ t** (lin 0..3 の範囲と整合)。
v0u==v1u は退化または単位三角形構造。

つまり構造は: d2d1 側でクリップ+テセレートされた三角形群が warp に降り、
属性として勾配パラメータを運ぶ。**行フリップの機構は d2d1 のクリップ/テセレーションが
どの三角形を生成するかの問題** — 巨大座標の幾何がターゲットにクリップされるときの
固定小数点変換。CScanner/テセレータの捕捉がヒットしないのは、クリップが先に
幾何を小さくする経路 (CShapeGroupSink 系) の可能性。attrSSE 捕捉は capgsync.py。

## 項目 2 (gradient overflow 2^21) — パイプライン構造クラック (2026-12 セッション)

lllldb 捕捉で fill の実パイプラインを特定 (d2d1.dll 側):

- **描画は d2d1 のソフトウェアテセレータが三角形に分解**し、WARP の三角形パイプラインに
  降りる。`TransformRasterizerPointsTo28_4` (RVA 0x44470) が float 点を **28.4 固定小数点**に
  変換 — 呼び出し元は `CFigureData::SendToD2DSinkInternal` (0x43b40) 内のバッチループ
  (0x43d01-0x43d6b): 32 点ごとに `[rbx+8+i*8]` の qword 点列を変換・カウンタは [rbx+0x138]
- 捕捉したテセレーション出力 (スケール s = scale/1e16 で線形変化):
  - base (s=1): 三角形 (3.75,0.375),(3.0625,3.125),(-0.1875,3.125) + 孤立点 (0.5,0.375)
  - high (s=2): (7.28125,0.375),(6.59375,3.125),(0.09375006,3.125) + (0.78125006,0.375)
  - low (s=0.5): **変換ヒット自体がゼロ** — テセレーションが出力を生まない
- 頂点対応を厳密検証: 出力三角形は **fig2 の矩形の変換済み姿と厳密一致**。
  座標連鎖: d2xf 行列 (0,1e16,1,0,0.375,-0.25) で x' = y+0.375・y' = scale·x−0.25、
  次いで world (-0.25,1,0.25,0,0.375,0) で x'' = −0.25x'+0.25y'+0.375・y'' = x'。
  合成: x'' = 0.25·scale·x_path − 0.25·y_path + 0.21875・y'' = y_path + 0.375。
  fig2 の角 (1.125e-16,0)→(0.28125s+0.21875, 0.375) 等 — 測定とビット級で一致
  (ただし high の 0.09375006 は 6e-8 の丸め残差あり — 変換連鎖の f32 丸めが居る)
- **fig1 (巨大三角形) の役割が核心**: 幾何学的には fig1 は y ∈ [4.375, 5.43] の帯で
  fig2 (y 0.375-3.125) と交差しないはず。なのに low では出力全体が消え、base/high では
  出る — **巻き数計算が巨大座標で数値的に壊れてテセレーション出力自体が変わる**。
  つまり 2^21 遷移はテセレータ (CScanner 系) の内部算術にある
- 不変量の再解釈: x_path·scale = y'+0.25 が 2^21 を跨ぐときフリップ — **y' は d2xf の
  ジオメトリ変換の中間座標** (world 適用前)。中間座標が固定小数点化されるか f32 に
  実現される構造の証拠。最終 x'' では 2^19 に相当 (0.25 倍の world があるため)
- fig1 の C 頂点: y' = scale·(−1.361e23) = −1.36e39 は **f32 オーバーフローで −inf**。
  inf 座標がテセレータに入る — 丸め・クリップ挙動の根源
- WARP 側の attrSSE 状態はスケール間で完全同一 (頂点属性・逆重心係数とも) —
  WARP は遷移に無関係と確定。遷移は全て d2d1 テセレーション内
- 捕捉資産: /tmp/kzcap/capt28*.py (TransformRasterizerPointsTo28_4 + 呼び出し元アドレス)
  — 逆アセンブラは kzwork/warp/d2dis.py (d2d1.dll 対応・capstone)

### 次の一手
- CScanner::AddLines 等が捕捉できなかった理由の解明 — テセレータ入力経路を
  SendToD2DSinkInternal の上位から逆トレース (誰がシンクに線を流すか)
- fig1 単体のプローブ症例を作り、巨大座標の走査変換挙動をスケール掃引で分離測定
- 28.4 固定小数点の変換丸め規則を TransformRasterizerPointsTo28_4 の逆アセンブルで確定

### 項目 2 — クリッピング機構のクラック (測定で確定・2026-12 セッション続き)

プローブキャンペーン (kzre/sweep*.py — 素のパス+identity 変換で干渉なしに測定可能と判明):

- **巻き数結合はラスタライザ内** — 逆向き三角形の重なりが孔になることを確認 (probe_w2)。
  テセレーションは三角形を**無結合で通す** (t284 入力が元の頂点のまま) —
  ブール演算は無く、coverage 蓄積が画素ごとに巻き数を足す構造 (TIR coverage mask)
- **クリップ平面は ±524287 デバイス画素** (2^19 境界): 頂点 x=524287 は素通り、
  524288 は x=524287 でクリップされ補間 y がつく。ポリゴンクリップで頂点 clamp ではない
  (辺とクリップ平面の交点が生成される)。**元症例の 2^21 不変量はこれで説明** —
  x_path·scale = 2^21 ⇔ デバイス x'' = 2^19 (world の 0.25 倍のため) —
  つまりフリップは頂点がクリップ平面を跨ぐ幾何学的遷移で、固定小数点 overflow ではない
- **クリップ補間は交叉積形で f32 overflow する**:  corruption onset を二分探索で厳密特定 —
  頂点 magnitude 2^126 (bits 0x7e800000) ちょうど。**x·4 が f32 で inf になる境界**と一致。
  ただし y 値は 4 だったので y·x 交叉積 (4x) の overflow と整合 —
  onset = f32max/4 ではなく厳密に x·4 ≥ 2^128 の点 (ratio 0.2500000074)
- corruption 帯 (2^126 < x < f32max) では補間 y が **inf** になる (t284 入力で直接観測:
  (2,4),(524287,inf),(524287,1)) — inf が下流の走査変換を壊して見かけの coverage が生まれる
- f32max 超 (inf 入力) では図形全体が**カリング**され出力ゼロ
- 単独三角形は magnitude 1e3〜1e20 で coverage 不変 — 2^21/2^19 の単独遷移は無く、
  遷移は全てクリップ平面 cross の幾何 + 補間 overflow の組み合わせ
- 変換行列は t284 入力で `16 0 0 16 -8 -8` — ×16 して -8 (28.4 固定 + 半画素)
- 変換消費側: 0x44500 はベジェ係数セットアップ (shl 28/29 の高倍率固定小数点) —
  線も縮退ベジェとして処理される可能性

### 残る解明点 (項目 2)
- クリッパの厳密な補間式 (どの項がオーバーフローするか) — 静的デコード対象は
  t284 の上流 (クリップは SendToD2DSinkInternal より前の realization 段)
- なぜ low スケールで出力が全消えするか — corruption 片の巻き数打ち消し仮説の検証が要る
- coverage 蓄積ラスタライザの算術 (2^126→inf の下流で何が起きるか)

### 項目 2 — 遷移機構の完全解明 (スケール掃引で確定)

素パス掃引 (kzre/sweep5.py) で元症例の遷移マップを精密測定:

- scale < 9.99975e15: 出力**全消え** (0.5e16〜0.999e16 全て空)
- scale ≥ 1e16: coverage 出現・スケールとともに右に拡大 (1e16 で `####....` 系、
  3e16 で `.#######`、1e17 で `...#####` にシフト)
- **フリップ点の厳密検証**: 頂点 B のデバイス x'' = 524288 (= 2^19) となるスケールを
  変換連鎖から計算 → s = 9.99975e15 — 測定された遷移点と厳密一致。
  **2^21 不変量の正体はクリップ平面 crossing**: x_path·scale = 2^21 ⇔ x'' = 2^19 (world の
  0.25 係数で割った値) — 固定小数点 overflow ではなく純粋に幾何的遷移だった

### 全頂点のスケール依存レジーム (機構の統合理解)

- 頂点 A/B (正・ moderately huge): scale に比例して x'' ≈ 26万 (low) → 52万 (base) →
  105万 (high) — low ではクリップボックス内、base で境界 crossing、high で遥か外
- 頂点 C (負): x'' = −3.4028234663852885e38·s (s = scale/1e16) — **f32max ちょうどに
  作り込まれている**。low で −1.7e38 (有限・corruption 帯 2^126 超)、base で境界ちょうど
  (丸め次第で finite/inf)、high で −inf (カリング)
- 統合物語: low では C が有限 corruption 帯 → クリップ補間の交叉積が overflow して
  inf 座標を生み、壊れた pieces が巻き数を腐敗させ fig2 領域が全消え。
  base/high では C が inf 化して図形ごとカリング → fig2 がクリーンに出る。
  base での row0 col0/col3 の微妙な差異は境界ちょうどでの丸め依存挙動

### 実装に必要な要素 (次フェーズ)

1. ±524287 (2^19−1 .. 2^19) への f32 ポリゴンクリップ — 補間は交叉積形
   `y = (y0·(x1−xc) + y1·(xc−x0))/(x1−x0)` (積の順序重要 — y0·(x1−xc) が先に overflow)
2. corruption 帯 (|x| > 2^126 で積が inf 化) の inf 伝播セマンティクス
3. f32max 超の座標を含む図形のカリング規則
4. 巻き数 coverage 蓄積ラスタライザ (28.4 固定小数点・×16−8 変換)
- 変換の合成精度 (f32 段階的か f64 か) は未測定 — 中間 y' が inf 化するかで
  C の運命が変わる — 次の測定課題

### 項目 2 — 汚染経路の分離と未解決の矛盾 (2026-12 セッション測定)

確定した事実:
- fig2 単独は**全スケールで正しく描画** (low でも小さい coverage が出る) —
  fig1 の存在が fig2 を殺す媒介であることが確定
- C 頂点を小さい値・中程度 (-1e10 → device −1.25e25) に変えた複合症例では
  low スケールでも coverage が出る — **C の超巨大 magnitude が汚染源**
- corruption 閾値と整合: device x'' ≈ −1.7e38 (low) は交叉積 overflow 帯 (2^126 超)、
  −1.25e25 は安全 — クリップ補間の交叉積 overflow が汚染の入口
- low スケールで **t284 ヒットがゼロ** — fig2 の pieces すら現れない。
  汚染は coverage 蓄積でなくテセレーション上流で起き、パイプライン全体を止める

未解決の矛盾 (次セッションの最初の課題):
- 合成プローブ (d2xf 2^127 → world 2^-127・net identity) は**カリング** —
  中間座標が f32 実現される証拠に見える。だが元症例で C が全スケールで inf なら
  スケール依存挙動を説明できない
- 整合する仮説: 変換合成は f64 で行われ最終だけ f32 実現 — この場合
  元症例の C: x'' = −0.25·5.654 + 0.25·(−6.8e38·s') + 0.375 ≈ −1.7e38 (low・有限) →
  −3.4e38 境界 (base) → −inf (high) でスケール依存を説明できるが、
  プローブのカリングと矛盾 — プローブは行列要素 2^127 が f32 行列に入る時点で
  問題になる等の別機構がある可能性。要再検討
- NaN 生成の可能性: y'' = x'·1 + y'·0 で y' = −inf のとき 0·(−inf) = NaN

測定資産は kzwork/warpcc/gradprobe に保全 (sweep1-9・capt28 系列)

### 項目 2 — 変換適用アーキテクチャの判明 (2026-12 セッション後半)

`MILMatrix3x2::TransformPoints` (0x114b40) を逆アセンブル — **算術が厳密確定**:
```
x' = fl(fl(fl(y·m21) + fl(x·m11)) + dx)    — 全て mulss/addss スカラ・FMA なし
y' = fl(fl(fl(y·m22) + fl(x·m12)) + dy)    — y 項が先・x 項を加算・平行移動が最後
```
メモリ内行列レイアウト: [0]=m11 [4]=m12 [8]=m21 [0xc]=m22 [0x10]=dx [0x14]=dy
特殊変種あり: TransformPoints_Identity/TranslationOnly/TranslateOrScaleOnly —
対角行列は別経路を通る

**t284 への入力構造の実測 (ビット精度キャプチャ)**:
- 対角ジオメトリ変換の場合: pts = x·s (f32) が入力、行列は **16·W + (−8,−8)**
  (world 変換が変換行列に折り込まれる — dx' = 16·wdx − 8)
- しかし元症例 (shear ジオメトリ変換) では: pts は**完全なデバイス座標**で
  行列は素の 16 — つまり W·G が合成適用された形。トリガ条件は未確定
  (ジオメトリ変換が非対角だと合成経路になる可能性)
- 合成プローブ (2^127 → 2^-127 net identity) のカリングは、ジオメトリ段の
  f32 実現で x·s1 = inf になるためと判明 — 行列 folding 経路では world は
  t284 内でしか掛からず、先にジオメトリ段で死ぬ

矛盾の現状: 元症例のスケール依存挙動は「合成適用で中間が f64 的に有限」を要求するが、
合成の算術精度 (f32 要素積か f64 か) は未確定。行列が 16·W に折り込まれる構造から、
**クリップは world 適用前の空間で行われる**可能性が浮上 — クリップ面 ±524287 の
空間意味論も要再検討

### 項目 2 — 変換パイプラインの決定的クラック (2026-12 セッション終盤)

**staged 変換をビット厳密で確認** — 判別子実験 (s=1.5128074681544228, 頂点 (3,2),
world (0.3,0.8,0.7,0.2,0.1,0.05)) で x'' = 0x40372341 — staged 予測と厳密一致
(f64 合成は 0x40372340 で反証)。**変換は段階的 f32 で合成なし**:
ジオメトリ変換が先に f32 で実現され、world が後から掛かる

**2 つのラスタライズ経路の存在を特定**:
- fast (ret 0x3953a): 行列 = 16·W + (−8,−8) に world が折り込まれ、
  pts はジオメトリ変換のみ — 小さい座標の通常パス
- slow/careful (ret 0x43d3d/0x43fdc): 行列は素の 16、pts は**完全変換済みの
  デバイス座標** — **巨大座標 (実測 −1.3e23) で切り替わる**。複合パスや
  非対角変換はトリガではない (反証済み)
- slow 経路ではデバイス座標で ±524287 にクリップ (実測: y = −524287 の
  クリップ頂点が捕捉された)

**元症例の構造**:
- fig1 (巨大三角形) は base スケールでも t284 に**一度もヒットしない** —
  上流でクリップ/カリングされる。fig2 の矩形だけが t284 に到達
- high スケールでは n=1 の小片 (0.78125006, 0.375) のみ — fig1 は完全に消える
- staged 確定により y'_C = fl(scale·x) は scale ≥ 0.5e16 で全て −inf のはず —
  **スケール依存性はクリップ/カリング算術が inf/巨大値を消費する際の差から生じる**
  (2^126 の交叉積オーバーフロー境界はこの一部)
- t284 前に unknown5999530 が 15 ヒット — fig1 の実際の処理経路の候補

残る井戸: (a) 経路切り替えの正確な閾値・判定ロジック、(b) fig1 のクリップ済み
エッジがラスタライザに入る経路 (unknown5999530 の解析)、(c) inf 伝播の
クリップ意味論 — これらが揃えば 2^21 不変量の完全再現が可能

### 項目 2 — fast/slow 経路切り替え閾値の測定 (2026-12 セッション終盤 B)

probe (world (0.3,0.8,0.7,0.2,0.1,0.05)・geom (1.2,0.3,0.4,0.9,0.1,0.2)・三角形の
一頂点を (−m, 5.2) とする) での入力マグニチュード閾値を二分測定:

- **m = 433000 fast (0x3953a)・m = 433500 slow (0x43xxx)** — 閾値はこの狭い間
- m = 10000 までは確実に fast・1e6 以上は確実に slow
- **x' (ジオメトリ変換後座標) = ±2^19 説は反証** — 閾値での x' は 2^19 の 0.991-0.992
  に過ぎない。デバイス座標 (x'' ≈ 247000・y'' ≈ 442000) も 2^19 や 524287 に対応しない
- 正体不明のまま — 次の測定は identity 変換での閾値 (変換係数が絡まず定数が直接読める)
- 候補: fast 経路内部の固定小数点レンジ・バウンディングボックス対角・辺の傾きの
  固定小数点表現限界 — 静的には .rdata 0x3721ae に f32 655360 (=1.25·2^19) の定数あり
  (xref 未追跡)

### 項目 2 — 経路選択の更なる転回 (2026-12 セッション終盤 C)

**恒等 world でも slow 経路 (0x43xxx) になることを確認** — 小さい三角形+明示的恒等
world で ret 0x43fdc。つまり:

- fast 経路 (0x3953a) は**非自明な world 変換がある時だけ**選ばれる —
  world が恒等なら座標に関わらず slow
- shear world + 巨大座標でも slow に落ちる (前節の二分測定) — ただしこの
  閾値測定は world 依存の可能性があり定数読み取りは無効だった
- fast 経路の意味の再解釈: t284 が行列乗算を内包する経路 — world が
  折り込める時に使われ、恒等なら素通しする必要がないため別経路になる?
  あるいは非恒等 world でのみ必要になるクリップ/変換パイプライン
- 元症例は shear world + 巨大座標なので slow — 恒等world時の slow とは
  理由が違う可能性 (両方とも同じ 0x43xxx だが)

次の検証課題: world の型 (translation-only/scale-only/shear) と経路の対応付け、
非恒等 world でのマグニチュード閾値の再測定 (shear ありきで world 固定)

### 項目 2 — 経路選択の真の構造 (2026-12 セッション終盤 D)

**fast/slow 選択は world の型ではなくジオメトリ変換 (d2xf) の存在で決まる**:

- d2xf なし → 常に slow (0x43xxx) — world が恒等・平行移動・スケール・
  シアー・回転のどれでも slow (全て実測)
- d2xf あり → fast (0x3953a) — **恒等行列でも fast** (値ではなく存在が効く)
- d2xf あり + 巨大座標 → slow にフォールバック (マグニチュードオーバーライド)
- 元症例: d2xf ありだが巨大座標で slow — 構造的に説明がついた

解釈: d2xf あり = ID2D1TransformedGeometry の realize — 変換込みジオメトリは
行列 folding が自然な fast 経路を通る。なし = 素のジオメトリは常に pre-transform
される slow 経路。つまり「slow」がデフォルトで fast は変換ジオメトリ専用の最適化

**マグニチュードオーバーライドの閾値** (d2xf shear (1.2,0.3,0.4,0.9,0.1,0.2) +
world shear での二分測定): 入力マグニチュード 433000 fast / 433500 slow —
ただしこの値は変換係数依存で素の定数ではない。恒等変換での再測定が必要だが
d2xf 恒等 + world 恒等のプローブで行うこと (d2xf なしでは測定にならない)

### 項目 2 — マグニチュード閾値 = 2^19 を厳密確定 (2026-12 セッション終盤 E)

d2xf 恒等 + world 恒等のプローブで二分測定:
- **入力座標 m = 524287 (2^19−1) → fast・m = 524288 (2^19) → slow** — 閾値は厳密に 2^19
- クリップ面 ±524287 と一致 — fast 経路はクリップ範囲内の座標だけを扱える設計と整合

ただし shear 変換プローブ (G=(1.2,0.3,0.4,0.9,0.1,0.2)+W=(0.3,0.8,0.7,0.2,0.1,0.05))
では閾値が入力 m ≈ 433000-433500 — geom x' = 2^19 のクロスは m = 434000 で
**ずれがある** (433500 では x' は 2^19 の 0.992)。入力座標・geom・device の
どの単純仮説も両方の測定を同時に説明しない — 残る候補:
- 全頂点の最大値や bbox 対角など複合的な判定
- geom 変換でクリップ/拡大された後の座標 (変換済みジオメトリの realize 内)
- 乗算の中間積 (x·16w) のオーバーフロー — shear probe の行列は 16W で乗算が先

## DirectWrite native API テスト完結 (2026-12-25)

- tests/windows_dwrite_{core,font,analyzer,render,versioned,modern}_api.rs の 6 スイート 32 テスト +
  tests/windows_dwritecore_render_api.rs。ledger 登録で **DirectWrite カタログ 458/458 = 100%**
- IDWriteLocalFontFileLoader のキーメソッド 3 件は OS 本体の local loader で genuine 実行できる:
  CreateFontFileReference の reference key を GetLoader→QI して直接呼ぶと、loader は canonical 化した
  path と write time を返す (tests/windows_dwrite_core_api.rs)。カスタム loader を OS が逆駆動しないのとは別経路
- IDWriteBitmapRenderTarget3 の 3 件は inbox dwrite.dll では E_NOINTERFACE だが、Windows App SDK の
  DWriteCore.dll を C:\Windows\SystemApps\Microsoft.WindowsAppRuntime.* から動的に load すると
  genuine に届く (tests/windows_dwritecore_render_api.rs・x64 で実実行。x86 runtime が無い環境では skip)
- 深い隅の genuine 到達: COLRv1 paint reader (Segoe UI Emoji が feature level COLR_V1 を返し
  layer tree を sibling walk)・download queue (空キューの完了で OS が listener の
  DownloadCompleted を genuine に発火)・remote loader/stream (localhost 到達不能 URL で
  locality が remote を返し BeginDownload が real wait handle 付きの async result を返す)・
  TextRenderer1 は OS が v1 拡張スロットを base に**優先**することをカウンタ移行で実証
- ABI の罠 (dwrite 版): IDWriteFactory4/8::TranslateColorGlyphRun と ComputeGlyphOrigins は
  D2D1_POINT_2F を**値で**取る — x64 では pack した u64 で渡す (x/y 別々は誤り)。
  winapi は dwrite_3 時代で止まっているので Factory4-8・FontSet1-4・Collection2/3・
  TextFormat3/Layout4・FontFace6/7・PaintReader 等は全て手動 vtable — slot は mingw
  ヘッダの vtable 宣言を数えて確定すること (winapi の enum 値自体も古い:
  DWRITE_FONT_PROPERTY_ID_FAMILY_NAME=1 は実際は WSS family で typographic は 2)
- OS の実挙動: in-memory/remote loader は使用前に factory に RegisterFontFileLoader
  必須 (E_INVALIDARG — plain C でも再現する genuine な仕様)。UnpackFontFile は
  well-formed な WOFF のみ (totalSfntSize が正確に要る)。AnalyzeContainerType は
  WOFF/WOFF2 専用で raw TTF は UNKNOWN が正解。SetCustomColorPalette はフォントの
  palette entry count と厳密一致が必要。ゼロ長 fragment は trivially local を返す
- **最重要の不変条件**: tests/native/d2d.rs の object_release はテスト自作オブジェクト
  (ObjectHeader) 専用 — 実 OS COM オブジェクトに使うとヒープを破壊して遅延発火の
  fastfail を起こす。OS オブジェクトは必ず com_release (本物の IUnknown::Release)。
  もう一つの罠: `if let Some(x) = Com(rawptr).query::<T>()` は一時 Com が drop で
  rawptr を release する — 後で使うポインタを包んではいけない (二重 release 事故)

## Direct2D native API テスト完結 (2026-12-24 — commit 99df6c68)

- tests/windows_d2d_{core,device,svg,misc,commandsink,effect}_api.rs の 6 スイート 28 テスト —
  全て skip なしで実機実行。カスタム COM オブジェクト (コマンドシンク・effect impl・各種 transform)
  を OS が逆駆動する構成。ledger 登録 624 シンボルで **Direct2D カタログ 537/537 = 100%**
- 深い隅の genuine 到達: source transform は OS パイプラインが CPU rasterize・analysis transform は
  実行時に d3dcompiler_47.dll でコンパイルした compute shader (RWStructuredBuffer 契約 — i2ali/RAD
  の DebugImageData が唯一の実装例) を WARP が実行し OS が ProcessAnalysisResults に返送
  (1.0f32 画素で内容検証)・GdiMetafileSink1_ProcessRecord はメタファイル再生で発火・
  print control は PrintDocumentPackageTargetFactory (CLSID 348ef17d-…) 経由の実ページレイアウト
- winapi の罠 (gnullvm + MSVC コンパイル済み system DLL の ABI): struct 戻り値は MSVC 側が
  sret (hidden 第2引数) — winapi の #[fixme] 付き宣言は正しいが未マークの宣言 (SVG GetViewportSize・
  effectauthor GetOffset) は壊れる。大きな struct 戻り値では rustc-windows-gnu が引数レジスタを
  MSVC と逆にする。正しい形は常に fn(this, ret, ...) の sret 手動 vtable 呼び出し。
  winapi の ID2D1SvgElement は CreateChild (slot 18) 抜けでそれ以降の slot が全て +1 ずれ、
  GetSvgGlyphImage は幻影の第1引数で全引数ずれ — これらは手動 vtable で呼ぶこと
- FillOpacityMask と DrawSpriteBatch の記録は antialias mode を ALIASED にしないと失敗する
- zero-input effect の登録 XML は `<Inputs/>` (属性なし自己完結) のみ通る。analysis effect は
  `<Effect type='Analysis'>` + 入力 1 個 + compute transform 必須
- d2dlimits strict は両アーチ 6596/6596 完全・fitted も完全 — simp-number-path-signaling-nan の
  2 件は arch 対の罠 (アーチ跨ぎ比較) であり正しい対では残っていない
- 残る open は spec の研究井戸のみ: D2D.SIMP (走査変換の adaptive subdivision・recut exchange の
  crossing anchor 等) と D2D.RT (gradient tie sample・layer guard の backing copy 条件) —
  どちらも measured controls を spec に蓄積済みの長期研究項目

## runner 追加時の golden/api-ledger 手順 (2026-12-23・dcomp で確定)

- `runner/golden.py src` は case file + `runner/*.c`/`*.h`/`build.sh` 全てをハッシュする。
  build.sh は全モジュールをリンクし main.c は全 reset を呼ぶ設計なので、**どれか 1 つの
  runner モジュールを追加・変更すると全スイート両アーチの golden/*/src と calls/*.txt
  ヘッダが stale になる**
- runner/cases は `.gitattributes` で LF 必須。Windows で生成した runner/*.c/*.h は
  ハッシュ計算前に CRLF を LF に正規化すること (CRLF のままだとローカル計算と CI の
  clean checkout で src hash がずれる)
- 新スイートの ledger 更新は 4 点: `REVIEWED[suite] = sha256(runner/<suite>.c)`、
  rules import/extend、`tools/api-ledger/observed.txt` に pinned API 名ごとに `<id> 32/64`
  の floor 行、そして `EXPECTED_CRASHES` の 7 個の digest を新しい global runner digestへ
  更新する。crash digest を忘れると golden/calls 更新後に ledger が
  `stale or unreviewed Windows crash source` で落ちる
- 他スイートの `golden/*/src` や `calls/*.txt` を手で再スタンプしてはいけない
  (再測定の provenance を偽る)。windows workflow が golden を、shirusu workflowが calls を
  再記録して bot commit する。実装 commit 直後の api-ledger/spec が stale hash で落ちるのは
  この多段 workflow の途中状態。ローカルでは shirusu の MSVC ビルドが無いので calls は
  再記録できない
- offline 検証は git plumbing で「実装 commit」と「workflow 後を模した commit」を別に作り、
  後者では全 golden/src を再計算し calls header の src だけを差し替えて ledger を生成すると
  CI 後状態を検証できる

## windows-sys native API 全面カバレッジキャンペーン (2026-12-30 完結 — 20,208/20,208)

**windows-sys 0.61.2 の全宣言関数 (Win32 16,155 + Wdk 2,484 + winrt 66 他 = 244 家族 20,208 関数)
を tests/windows_*_api.rs (451 ファイル) でカバー。** 台帳 (tools/api-ledger/build.py の
NATIVE_API_TESTS) に全登録・test_ledger OK。このセクションはキャンペーンで確立した
方法論と machine truth の資産記録。

### 測定ハーネス (Temp/kz*.py — 再生成が必要ならこの仕様で)

- **null-shape probe** (kzprobe.py): mod.rs の `windows_link::link!` 宣言を走査し、
  全引数を None で ctypes child 呼出 → outcome 分類 (CRASH/HOSTABSENT/ABSENT/HANG/値)。
  child 分離必須 — in-process では crash で測定器ごと死ぬ
- **正しい arity の罠**: マクロ内 zero-arg 関数 `fn Foo());` は regex `(.*?)\)` が
  マクロ閉じまで食って arity を 1 と誤計数する (args=')' を空に補正)。variadic は
  `...` を削る。probe 結果の大半の「crash」は実は **ctypes arity artifact** —
  correct-shape (zeroed) で再検証しない crash 結論は信用しないこと
- **correct-shape crash 検証** (kzgen_family.py が生成): crash 候補を zeroed 正形引数で
  子プロセス呼出。survive したら probe artifact (by-value zeroed struct は validation を
  通る — FsRtlIsFatDbcsLegal 事例)。crashed 数を assert_eq で verdict 強化する
- **narrow-width garbage**: ctypes の restype=c_int は bool/u8/u16 返りの上位ゴミを拾う
  (RtlUpperChar が 0xfd00 に見える等)。**narrow 返り型は exact にしない** (positional 行き)
- **heap artifact**: ポインタ返りの ctypes 値は 32bit 切捨てアドレスで非決定的
  (IoGetConfigurationInformation 0xc93f9838 等) — **pointer 返り型も exact にしない**
- **context-dependent truth**: PID/ハンドル/アドレスを返す関数 (RtlGetConsoleSession-
  ForegroundProcessId) はプロセスごとに違う値 — exact 不可・positional 行き

### positional 層の鉄則 (shell-proven)

**positional validation surface は逐次 in-process で実行してはいけない** — 個別には
生存する呼出が 1 プロセス内で逐次実行すると destructive に交互作用する (heap/thread
状態破壊を検証済み)。また RtlExitUserProcess 系はハーネスプロセスごと殺す。
正しいエンコードは **per-invocation isolated children** (テストバイナリ自身を
`positional_child <case>` で再帰起動)。326 (shell)・306 (ddi)・78 (clustering) 件で運用実績。

### カーネル surface の usermode truth (Wdk キャンペーン)

- **ntoskrnl.exe/hal.dll/bootvid.dll は usermode でロードできる** (PE イメージとして) が、
  その export を呼ぶと **correct-shape でも crash する** (カーネルコンテキスト不在 —
  wdkss 738・wdkfs 411・offreg 21 件全件 genuine)。これが dominant machine truth
- **gs-relative truth**: KeIsExecutingDpc は `mov eax, gs:[0x3a3c]` — カーネルでは KPCR、
  usermode では TEB を踏む。**生存はヒープレイアウト依存の非決定** (python では生存・
  rust テストバイナリでは crash)。テストバイナリ文脈での crash としてエンコード
- **.sys は静的リンク不可能** (dll 検索パスに無い — 直接リンクは binary-poisoning) だが
  **full-path LoadLibrary ではロードできるものがある** (clfs/ndis/vhf — crash truth が取れる)。
  fltmgr/ksecdd はカーネル import 連鎖で full-path でも不可 — census。sysinvoke 機構:
  universal signature `fn(usize x12)->usize` に transmute して zero 引数で呼ぶ
  (ctypes null-shape と同義)
- **x86 では kernel host は全て absent** (SysWOW64 に ntoskrnl/hal 無し) — x86 では
  wdk テストバイナリ自体がロードできない既知の制限。CI は ubuntu で cargo test するだけで
  windows api テストを実行しないので実害なし (後述)

### comctl32 v5/v6 分裂 (controls/shell で確定)

system32 の comctl32.dll は **v5 copy** (119 exports)。subclass 機械等 13+ シンボルは
v6 side-by-side assembly (150 exports) にのみ存在。manifest 無しバイナリは v5 に bind される
ので直接リンクは **binary-poisoning 0xc0000139** (プロセスが無言死)。v6-only 層は
winsxs assembly 経由の runtime-resolution でエンコード。export absent の調査は
`llvm-objdump -p` で import dll 走査 + 自前 PE parser で export 直読み (loader 文脈に依存しない)

### destructive/blocking surface の誠実エンコード

- **destructive census**: PowerRestoreDefaultPowerSchemes は null-shape で genuinely 成功し
  システム電源設定をリセットする (probe で実害発生 — ユーザーに開示済み)。自動テストで
  実行してはいけない surface は documented non-invocation census (名前と truth を記録し
  呼ばない) — 台帳カバレッジはテストソース中の名前で計上される
- **blocking census**: RestartDialog/SHEmptyRecycleBin 等の dialog surface は null-shape で
  genuinely block する — timed-kill child で「ブロックすること」を machine truth として assert

### 台帳登録・着地の正規フロー (厳守 — 事故 3 件の教訓)

1. テスト生成 → コンパイル → 実行 green
2. `python3 kzregister.py <mod.rs> <test file> <child test name> tests/windows_power_api.rs`
   で登録 (**直列で** — 並列は build.py 書込み競合。anchor の二重 `tests/` 接頭バグは修復済み)
3. `python -B tools/api-ledger/test_ledger.py` が **OK と出るまで commit しない**
   (FAILED 見逃し着地事故あり — composite の grep は exit-critical に扱う)
4. commit → `python3 tools/api-ledger/build.py --metadata target/win32.tsv` で report 再生成
   (snapshot は git HEAD 参照なので **commit 後でないと検証に反映されない**)
5. 再度 test_ledger OK → `git merge-base --is-ancestor` ゲートで update-ref
   (並列セッション着地による巻き戻し防止。rebase 時は **main 側 Cargo.toml を採用して
   feature だけ surgical に追加** — union 解決スクリプトは依存行ラッパーを破壊した事故あり。
   rebase 後は必ず `python3 -c "import tomllib; tomllib.loads(...)"` で TOML 健全性検証)
- 名前衝突は修飾名で解決: `Windows.Win32.UI.Shell.IUnknown_AtomicRelease` 形式
  (IUnknown_/IStream_ 接頭辞は COM interface 解決パスに誤導される。TBS GetDeviceID 同様)

### catalog の Wdk 拡張 (2026-12-30)

win32.tsv は `microsoft.windows.sdk.win32metadata` (Windows.Win32.winmd + D3D12) のみだった。
Wdk は別パッケージ `microsoft.windows.wdk.win32metadata` 0.13.25-experimental の
Windows.Wdk.winmd — export.ps1 が両方を pin ダウンロードして統合するよう拡張。
metadata.json の names/definitions は 64509/64666 → 67150/67307。**Win32/Wdk 両方に
宣言される重複関数 154 件は物理 identity (dll+entrypoint 一致) で縮退解決** —
同じ物理関数なので ambiguous エラーにしない (build.py test_presence)

### CI アーキテクチャの真実 (重要)

- **`cargo test` は ubuntu leg でのみ走る** — windows api テストは `#![cfg(windows)]` で
  空コンパイル。**実行は CI ではなくローカル検証資産**。だからこそ cfg ゲートは
  ubuntu コンパイルの生死を握る — キャンペーン生成ファイル 161 件に欠落していたのを
  一括修復済み (6eb3b0029)。新規テストファイルは必ず先頭に `#![cfg(windows)]` を置くこと
- ledger validation (test_ledger) は ubuntu で動く python — こちらが CI の実質ゲート
