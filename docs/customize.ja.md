# 表示を変更する

[English](customize.md) | 日本語

吹き出しのセリフ変更、オリジナルキャラクターの追加、組み込み素材の再生成手順を記載する。概要と導入手順は [README](../README.ja.md) を参照。

## 目次

- [セリフを変える](#セリフを変える)
- [自分のキャラクターを作る](#自分のキャラクターを作る)
- [素材を作り直す](#素材を作り直す)

---

## セリフを変える

吹き出しには、選択したキャラクターと[言語](usage.ja.md#言語)に対応するセリフが表示される。変更する場合は、`~/.marimo/dialogue.json` を作成し、変更する分類のみを記載する。

```json
{
  "done.long": [
    "{folder} の作業、{duration}かかって終わったよ。お茶でもどう？"
  ],
  "waiting": [
    "{folder} で手を貸してほしいの。",
    "{folder} があなたの返事を待っているよ。"
  ]
}
```

### 書き方のルール

- 分類ごとに 1 件以上のセリフを文字列の配列で指定する。複数指定した場合は、その中からランダムに 1 件を選択する。
- 吹き出しの表示時にファイルを読み込むため、保存後にアプリを再起動する必要はない。
- JSON を解析できない場合は既定のセリフを使用する。特定の分類の形式に誤りがある場合は、その分類のみを無視する。
- 分類名はドットで区切る。例えば `waiting.permission` の指定がなければ、上位の分類である `waiting` を使用する。
- `~/.marimo/dialogue.json` の指定は、すべてのキャラクターと言語に適用される。

### 分類一覧

| 分類 | 使われる場面 |
| --- | --- |
| `waiting.permission` | コマンドやファイル操作の実行許可待ち |
| `waiting.question` | エージェントからの質問の回答待ち |
| `waiting.plan` | 計画の承認待ち |
| `waiting` | その他の承認待ち |
| `done.short` | 2 分未満で完了 |
| `done` | 2 分以上 15 分未満で完了（または所要時間不明） |
| `done.long` | 15 分以上かかって完了 |
| `error.rate_limit` | 利用制限による停止（Claude Code の `rate_limit`、OpenCode の `provider.rate_limit`） |
| `error.<理由>` | ツール固有の理由での停止（例: `error.overloaded`、`error.max_invocations`）。未定義時は `error` を使用 |
| `error` | その他のエラー |

### 使えるプレースホルダー

完了時間は「プロンプト送信〜応答完了」で計測する。

| プレースホルダー | 置き換わる内容 |
| --- | --- |
| `{folder}` | git リポジトリ名（リポジトリ外では作業フォルダ名） |
| `{duration}` | 所要時間（日本語: `25 分` / `1 時間 10 分` / `1 分足らず`、英語: `25 min` / `1 hr 10 min` / `under a minute`。不明時は空文字） |

> [!TIP]
> 既定セリフの全体は、`assets/character/koharu/dialogue.json`（英語: `dialogue.en.json`）または `assets/character/clawd/dialogue.json` を参照する。

<details>
<summary>旧バージョンが生成した dialogue.json の自動退避について</summary>

起動時に `~/.marimo/dialogue.json` が「旧バージョンの marimo が丸ごと書き出した既定セリフ」と完全一致する場合、未編集とみなして `dialogue.json.unused-default` へリネーム退避する（そのまま残ると既定セリフの修正が反映されないため）。

</details>

---

## 自分のキャラクターを作る

コードの変更や再ビルドを行わず、素材フォルダを配置するだけでオリジナルキャラクターを追加できる。追加したフォルダはアプリ外にあるため、アップデート後も維持される。

### 追加手順

1. `~/.marimo/characters/<キャラクターID>/` フォルダを作成する。
   - ID に使用できる文字は英小文字・数字・`-`・`_` のみである。
   - `MARIMO_HOME` を設定している場合は `$MARIMO_HOME/characters/` 配下に配置する。
2. フォルダ内に画像ファイル、`manifest.json`、`dialogue.json` を配置する（英語用 `dialogue.en.json` は任意。省略時は英語表示でも `dialogue.json` を使用）。
3. marimo を再起動すると、設定ウィンドウの「キャラクター」一覧（組み込みキャラクターの後ろ、名前順）に表示される。

`manifest.json` がないフォルダや、組み込みキャラクターと同じ ID のフォルダは一覧に表示されない。

### 画像素材の仕様

- 形式とサイズ: すべて同じキャンバスサイズの透過 PNG で揃える。
- 表示サイズ: 倍率 1.0 のとき幅 108px 固定、高さはキャンバスの縦横比で自動決定される（例: 小春 800×1200 → 108×162、Clawd 216×180 → 108×90）。ウィンドウ高さもこれに連動する。
- 上部の余白: 吹き出しは立ち絵領域のすぐ上に表示されるため、頭上の余白は飾り分のみに収める。
- 当たり判定: クリック可能範囲は各画像のアルファ値（不透明度）から自動生成されるため、別ファイルは不要である。

### `manifest.json` リファレンス

すべての表情名と切り替えルールを `manifest.json` に定義する（手本: `assets/character/koharu/manifest.json`）。

| キー | 内容 |
| --- | --- |
| `name` | キャラクター ID（フォルダ名と一致させる） |
| `display_name` | 設定画面での表示名。`{"ja": "小春", "en": "Koharu"}` の言語マップ形式に対応（該当言語がなければ他方、省略時は `name`） |
| `pixelated` | `true` でドット絵向け描画（拡大縮小時のぼかし無効・呼吸モーション無効） |
| `mode` | 描画方式。現在は `"standing"` のみ動作（`"sprite"` は型定義のみで未実装のため使用不可） |
| `canvas` | 素材の `width` と `height`（縦横比の計算に使用） |
| `expressions` | 表情名ごとに `image` と、任意で瞬き差分 `blink` を指定（`blink` がある表情のみ瞬き） |
| `rules.status` | 5 つの状態（`idle` / `working` / `waiting` / `done` / `error`）ごとの基本表情 |
| `rules.variants` | セリフ分類名（例: `"done.long": "idle_stretch"`）ごとの表情。基本表情より優先される（親分類へのフォールバックはなし） |
| `rules.working_tools` | 作業中に使用しているツール名に応じた表情ルール（詳細は下記） |
| `rules.working_no_tool` | 作業中にツール未使用（思考・応答中）の表情（既定: `working_think`、省略時は `rules.status.working`） |
| `rules.min_switch_ms` | 作業中表情を切り替える最短間隔（ミリ秒。ちらつき防止、既定: `4000`） |
| `rules.idle_gestures` | 待機中の仕草。`interval_ms`（間隔の最小・最大）と `gestures`（表情と `duration_ms` の最小・最大）。直前と同じ仕草は連続しない |
| `rules.hover` | 状態ごとのホバー時表情（既定: 作業中のみ `idle`） |
| `rules.hover_release_ms` | マウスが離れてから元の表情に戻るまでの時間（ミリ秒。既定: `600`） |

#### `rules.working_tools` の書き方と既定の対応

配列の各要素に `tools`（ツール名配列）、`expression`（表情名）、任意の `max_ms`（最大連続表示時間・ミリ秒）を指定する。

- ツール名末尾の `*` で前方一致する（例: MCP ツール `mcp__<server>__<tool>` をまとめて指定する `mcp__*`）。完全一致が優先される。
- `max_ms` を過ぎると作業中の基本表情へ戻る（サブエージェント実行中にウインクし続けないよう、既定では `working_delegate` に `30000` を設定）。

<details>
<summary>小春における rules.working_tools の既定マッピング</summary>

| 表情名 | 対象ツール |
| --- | --- |
| `working_focus` | `Bash`, `PowerShell` |
| `working_write` | `Edit`, `Write`, `NotebookEdit`, `apply_patch`（Codex） |
| `working_read` | `Read`, `Grep`, `Glob` |
| `working_curious` | `WebSearch`, `WebFetch` |
| `working_plan` | `TodoWrite`, `update_plan`（Codex）, `ToolSearch`, `Skill` |
| `working_listen` | `mcp__*`（MCP ツール） |
| `working_delegate` | `Agent`, `Task`, `spawn_agent`（Codex）（`max_ms: 30000`） |

</details>

<details>
<summary>組み込みキャラクターの構成と読み込み失敗時のフォールバック</summary>

- 組み込みキャラクター: `assets/character/` 配下の `koharu`（秋月小春）と `clawd` がビルド時に組み込まれる。`assets/character/index.json` の配列順で設定画面に並び、先頭が既定になる。
- manifest / index の読み込み失敗:
  - 保存済みキャラが見つからない（フォルダ削除含む）または `manifest.json` を読めない場合、起動時は先頭の既定キャラを読み込む。
  - `index.json` 自体を読めない場合は既定の `koharu` を読み込み、一覧には `koharu` とユーザーキャラを表示する。
  - 設定ウィンドウからの切替に失敗した場合は、変更前のキャラクターを維持する（`"sprite"` 指定時も同様）。
- 表情画像のフォールバック: 画像が読めない・manifest に未定義の場合は、その状態の基本表情 → `idle` の順に代用する。最低限 `idle` 画像が 1 枚あれば動作する。

</details>

---

## 素材を作り直す

小春や Clawd の素材（および[アイコン](development.ja.md#アイコンを描き直す)）を再生成するには、リポジトリ直下で Python 仮想環境をセットアップする（依存バージョンは `tools/character/requirements.txt` で固定）。

```bash
python3 -m venv .venv
.venv/bin/pip install -r tools/character/requirements.txt
```

### 小春の素材（`tools/character/build.py`）

基準画像と表情差分から透過 PNG 一式を生成する。顔差分のみを切り抜いて基準画像へ合成するため、首から下がピクセル単位で一致し、表情切替時に体がちらつかない。背景除去には `rembg`（`isnet-anime`）、髪のエッジ処理には `pymatting` の closed-form matting を使用する。

```bash
# assets/character/koharu へ PNG を出力
.venv/bin/python tools/character/build.py tools/character/koharu.json

# 明暗両背景の目視確認用プレビュー画像も出力（髪エッジのグレー残り確認用）
.venv/bin/python tools/character/build.py tools/character/koharu.json --preview preview.png
```

<details>
<summary>設定ファイル（tools/character/koharu.json）の項目と states の書き方</summary>

| 項目 | 意味 |
| --- | --- |
| `base` | 基準の立ち絵画像 |
| `out_dir` | 出力先フォルダ |
| `canvas` | 出力画像の幅と高さ |
| `rembg_model` | rembg のモデル名（省略時: `isnet-anime`） |
| `face_ellipse` | 切り抜く顔範囲の楕円（中心 `cx`, `cy`、半径 `rx`, `ry`） |
| `states` | 出力画像ごとの生成方法 |

`states` の各エントリは以下のいずれかで記述する。

| 記法 | 生成方法 |
| --- | --- |
| `{"source": "base"}` | 基準画像をそのまま使用 |
| `{"face": "<画像>"}` | 差分画像の顔範囲だけを基準画像へ合成 |
| `{"face": "<画像>", "onto": "<状態>"}` | 顔範囲を別状態の合成結果へ合成（作業中表情の瞬き差分など） |
| `{"whole": "<画像>"}` | 合成せずそのまま使用（腕を描き足した承認待ちや全身描き直しの仕草など） |
| `{"whole": "<画像>", "keep": [[x0, y0, x1, y1]]}` | `whole` に加え、指定矩形内（元画像座標）を背景色との差分で前景抽出（rembg が消しがちな鼻歌の音符などの保持用） |

元画像は `art/<キャラクター名>/` に配置する。`build.py` は PNG のみ出力するため、表情を追加した場合は `manifest.json` も手動で更新する。

</details>

### Clawd の素材（`tools/character/clawd.py`）

Pillow のみを使用し、スクリプト内の文字マップからドット絵 PNG 一式を `assets/character/clawd/` へ出力する（ターミナル文字セルの縦横比に合わせ、ロゴ 1 ドットを 2×4 マスで描画）。

```bash
.venv/bin/python tools/character/clawd.py --preview preview.png
```

`clawd.py` も PNG のみ出力するため、表情を追加した場合は `assets/character/clawd/manifest.json` も手動で更新する。
