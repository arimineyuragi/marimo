# marimo の開発

[English](development.md) | 日本語

marimo のビルド、フック登録の仕組み、保存データ、プライバシー、テストと CI、および各ツールとの内部連携仕様を記載する。概要と導入手順は [README](../README.ja.md) を参照。

## 目次

- **ビルドと登録**: [ソースからビルドする](#ソースからビルドする) / [フックと statusLine の登録](#フックと-statusline-の登録)
- **データと安全性**: [ファイルとデータ](#ファイルとデータ) / [プライバシーとセキュリティ](#プライバシーとセキュリティ)
- **開発・検証・公開**: [リポジトリ構成](#リポジトリ構成) / [テストと検査](#テストと検査) / [動作確認の状況](#動作確認の状況) / [リリース手順](#リリース手順) / [アイコンを描き直す](#アイコンを描き直す)
- **内部アーキテクチャ**: [仕組みの概要](#仕組みの概要)（[データの流れ](#データの流れ) / [状態の決め方](#状態の決め方) / [異常終了・中断の検知](#プロセスが異常終了したとき) / [ツール別仕様](#codex-のフックから記録するもの)）

---

## ソースからビルドする

具体的なビルドコマンドは README の [1. ビルドする](../README.ja.md#1-ビルドする) を参照。アプリ本体は Tauri v2 で構築している。

### 必要なもの

| ツール | バージョン | 用途 |
| --- | --- | --- |
| Rust（rustc / cargo） | 1.90 以降（`Cargo.toml` の `rust-version`）、edition 2024 | `marimo-hook` とアプリ本体のビルド |
| Node.js / npm | 22.12 以上の 22 系、24 系、または 26 以降（23・25 系は Vitest 非対応） | UI のビルドとテスト（Vite / Vitest 要件） |

### ビルドの成果物

`cargo build --release -p marimo-hook` は `target/release/marimo-hook`（Windows: `.exe`）を生成する。`npm run tauri -- build` は `beforeBuildCommand` で `npm run build` を先行実行し、リポジトリ直下の `target/` に以下を生成する。

| OS | 成果物 |
| --- | --- |
| macOS | `target/release/bundle/macos/marimo.app` |
| Windows | `target/release/marimo.exe`、NSIS インストーラ `target/release/bundle/nsis/marimo_<ver>_x64-setup.exe`、MSI インストーラ `target/release/bundle/msi/marimo_<ver>_x64_en-US.msi` |

Windows の `target\release\marimo.exe` を直接起動すると実行中ロックにより再ビルドの上書きに失敗するため、日常利用には向かない。MSI は全ユーザー向け（Program Files・管理者権限要）である。

### ad-hoc 署名について

`marimo.app` は Apple の開発者証明書ではなく ad-hoc 署名（公証なし）のため、初回起動時に macOS が警告を表示することがある。Finder で `Control`＋クリック →「開く」、またはシステム設定の「プライバシーとセキュリティ」→「このまま開く」から起動する。

---

## フックと statusLine の登録

登録手順は README の [2. 各ツールに登録する](../README.ja.md#2-各ツールに登録する) を参照。

### `install` が行うこと

1. バイナリの配置: 自分自身を `~/.marimo/bin/marimo-hook`（Windows: `.exe`）へコピーする。設定ファイルはこのパスを参照するため、リポジトリの `target/` を削除・再ビルドしてもフックは止まらない。Windows で実行中ロックにより上書きできない場合は、現行ファイルを `.marimo-hook.old.<PID>.exe` へ退避してから配置し、次回 `install` 時に不要分を削除する。
2. Claude Code フック登録: 対象設定ファイルの `hooks` に 16 イベント（タイムアウト 5 秒）を exec form で登録する。`--settings` 未指定かつ設定フォルダ（`~/.claude` または `CLAUDE_CONFIG_DIR`）がない場合は、その旨を表示して手順 2・3 をスキップする。
3. Claude Code statusLine 登録: 既存設定を保持しつつラップ登録する（[statusLine のラップのしかた](#statusline-のラップのしかた)）。
4. 他ツールへの自動登録: 下表の設定フォルダが存在するツールのみ自動登録する（フォルダがなければ何も出力せずスキップ）。Hermes Agent は手動登録である（[Hermes のフック](#hermes-のフック)）。

| ツール | 検出する設定フォルダ | 登録先 |
| --- | --- | --- |
| Codex | `CODEX_HOME`（未設定時は `~/.codex`） | `hooks.json` |
| OpenCode | `$XDG_CONFIG_HOME/opencode`（未設定時は `~/.config/opencode`、全 OS 共通） | `plugins/marimo.js` |
| Antigravity | `~/.gemini/config`、T3 Code の agy のプロファイル（`<T3CODE_HOME>/userdata/providers/antigravity/*/config`、`T3CODE_HOME` の既定は `~/.t3`） | `hooks.json` |

<details>
<summary>Claude Code に登録する 16 イベントと exec form の詳細</summary>

**登録イベント（16 件）**

`SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PermissionRequest`, `PermissionDenied`, `PostToolUse`, `PostToolUseFailure`, `Notification`, `Elicitation`, `ElicitationResult`, `Stop`, `StopFailure`, `SessionEnd`, `MessageDisplay`, `SubagentStart`, `SubagentStop`

**登録形式（macOS の例。Windows は `\` 区切り絶対パス）**

```json
{
  "type": "command",
  "command": "/Users/user/.marimo/bin/marimo-hook",
  "args": ["hook"],
  "timeout": 5
}
```

- `args` を使用する exec form により、シェルを経由せずに直接起動されるため、パスの空白クォートやシェル初期化出力の混入を避けられる（対応バージョンは[動作環境](../README.ja.md#動作環境)）。
- 実行ファイル名が `marimo-hook`（Windows: `marimo-hook.exe`）のエントリを marimo 製と識別する（前に別コマンドや変数代入があるものはユーザー定義として触れない）。
- 旧来のシェル形式や別パスの `marimo-hook` フックがある場合は、現在のパスの exec form 1 つへ統合・置換する。

</details>

### statusLine のラップのしかた

- 未設定時: `marimo-hook statusline` のみを登録する。
- 既存設定あり: 元のコマンドを `marimo-hook statusline -- sh -c '<元コマンド>'` でラップし、標準入力・標準出力・終了コードを透過するため表示は変わらない（`command` 形式以外は変更しない）。
- 二重ラップの正規化: 別パスの `marimo-hook` や二重ラップがある場合、すべて剥がしてから一重にラップし直す（`uninstall` 時は元コマンドへ復元）。

<details>
<summary>Windows での statusLine シェル互換ルール</summary>

Windows の Claude Code は Git Bash があれば Git Bash、なければ PowerShell で statusLine を実行し、両者でクォート規則が異なる。そのため引用符を使用せず両シェルで同一解釈される形式のみ登録する。

- `marimo-hook` のパスはホーム配下なら `~/.marimo/bin/marimo-hook.exe statusline`、それ以外は `/` 区切り絶対パスとする（空白等で記述不能なら登録・ラップしない）。
- 既存 statusLine は引用符・記号（`$`, `|`, `;`, `\` 等）および `~` 始まりの語を含まない単一空白区切りコマンド（例: `bash C:/Users/user/.claude/statusline.sh`）のみ `sh -c` なしで後続ラップする。`~` が原因でラップできない場合は `C:/Users/user` へ書き換えて再実行する。
- ラップ先頭が `bash` のような裸名の場合、WSL の `System32\bash.exe` を誤起動しないよう、`marimo-hook` は `PATH` 順に探索して起動する。

</details>

### 既存設定の保護

`install` / `uninstall` は `settings.json` および Codex・Antigravity の `hooks.json` を以下の原則で更新する。

- 自動バックアップ: 変更前に同フォルダへ `<元ファイル名>.marimo-backup-<UTC YYYYMMDD-HHMMSS>`（重複時は `-1` 等付与）を作成（新規作成時は除く）。
- 非破壊編集: 他フック・無関係項目・キー順・パーミッションを維持し、シンボリックリンクはリンク先を更新。
- 冪等性: 登録済みなら「変更はありません」と表示してファイルにもバックアップにも触れない（再ビルド後は `~/.marimo/bin/marimo-hook` のみ置換。更新スクリプトもこの `install` を実行する）。
- ツール別エラー分離: ある設定ファイルが破損していても他ツールの処理を続行し、最後に失敗一覧を表示して非 0 で終了。
- 安全な `--dry-run`: `env` 内のトークン漏洩を防ぐためファイル全体は出力せず、変更差分のみ表示。

### サブコマンドと設定ファイルの場所

- サブコマンド（9 種）: ユーザー操作用は `install` / `uninstall` のみである。その他（`hook`, `codex-hook`, `hermes-hook`, `opencode-hook`, `antigravity-hook`, `statusline`, `record`）は各ツール呼出・調査用である。`help` / `--help` / `-h` でヘルプを表示する。
- 未知サブコマンドの挙動: 端末実行時はエラー＋非 0 終了、フック実行時（非 TTY）はツールを止めないよう 1 行エラー出力＋終了コード 0 とする。
- 対象ファイル指定: `--settings <パス>` で Claude Code の設定ファイルを指定できる（既定は `CLAUDE_CONFIG_DIR/settings.json` または `~/.claude/settings.json`）。

### Codex のフック

`hooks.json` に 10 イベント（タイムアウト 5 秒）を登録する。

`SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PermissionRequest`, `PostToolUse`, `Stop`, `Interrupt`, `SessionEnd`, `SubagentStart`, `SubagentStop`

```json
{
  "type": "command",
  "command": "/Users/user/.marimo/bin/marimo-hook codex-hook",
  "timeout": 5
}
```

- Codex には exec form がないためシェル経由のコマンド文字列で登録する（macOS は必要に応じ単一引用符、Windows は PowerShell / cmd 両互換の空白・記号なし `\` パスのみ登録し、不可時は通知してスキップ）。
- 初回信頼: Codex CLI の `/hooks` で marimo のフックを確認・信頼する（marimo は `config.toml` を書き換えない）。`marimo-hook` のパスが変わらない限り再登録しても再信頼は不要である。

### Hermes のフック

Hermes の `config.yaml` はコメントやユーザー定義フックが混在するため、`install` / `uninstall` の対象外である。以下の手順で手動登録する。

1. Hermes フォルダ（`HERMES_HOME`、未設定時は Windows `%LOCALAPPDATA%\hermes` / 他 OS `~/.hermes`）の `config.yaml` に 12 イベントを追加する。パスに空白がある場合は二重引用符で囲み、`fail_closed` は付けない。

   ```yaml
   hooks:
     on_session_start: &marimo
       - command: 'C:\Users\user\.marimo\bin\marimo-hook.exe hermes-hook'
         timeout: 5
     on_session_reset: *marimo
     on_session_finalize: *marimo
     pre_llm_call: *marimo
     post_llm_call: *marimo
     on_session_end: *marimo
     pre_tool_call: *marimo
     post_tool_call: *marimo
     pre_approval_request: *marimo
     post_approval_response: *marimo
     api_request_error: *marimo
     post_api_request: *marimo
   ```

   既存フックがあるイベントでは `*marimo` を使用せず一覧へ追記する。
2. ターミナルで `hermes` を起動して各イベントを承認する（`hermes --accept-hooks` で一括承認可。`hermes hooks list` で確認）。未承認フックは gateway でスキップされる。
3. Hermes gateway を再起動する。

削除時は `config.yaml` から該当項目を削除し、`hermes hooks revoke '<command文字列>'` を実行する（`marimo-hook` のパス変更時は書き直し＋再承認）。

### OpenCode のプラグイン

OpenCode v2 は設定フォルダの `plugins/` 内 JS を自動ロードするため、`opencode.jsonc` を変更せず `plugins/marimo.js` を配置する（雛形は `crates/marimo-hook/src/opencode_plugin.js`、`marimo-hook` の絶対パスを JSON 文字列として埋め込み、シェル非経由で起動）。

- 1 行目が `// marimo-opencode-plugin` のファイルのみ marimo 管理対象とみなす（マーカーなしの同名ファイルには触れない）。
- 内容一致時は変更なし、手動編集時は次回の `install` で復元する。シンボリックリンクはリンク先を更新する。バックアップは作成せず一時ファイルからの原子的リネームで書き込む。
- 作成・削除時は OpenCode とバックグラウンドサービスの再起動（`opencode service restart`）を案内する。

### Antigravity のフック

`~/.gemini/config/hooks.json` の最上位に `marimo` エントリのみを追加・更新する（他エントリには触れない）。

T3 Code は agy を `agy acp --gemini-dir <プロファイル>` で起動し、プロファイルへは `AGENTS.md`、`GEMINI.md`、`config/skills.json`、`config/mcp_config.json` とスキルのフォルダしかリンクしないため、`~/.gemini/config/hooks.json` は読まれない（T3 Code 0.1.16 の本体のコードで確認）。そこで `config/` があるプロファイルごとの `hooks.json` にも同じ `marimo` エントリを登録する。`install` の後に作成されたプロファイルには、`install` を再実行するまでフックがない。プロファイルの `hooks.json` がシンボリックリンクのときは、T3 Code が管理している場合があるため書き込まない。T3 Code は、フックか MCP の設定があるプロファイルでは Antigravity による文章の生成を使用しなくなる。

agy はフック終了まで処理が止まるため、状態決定に必要な 4 イベントのみ（タイムアウト 10 秒）を登録し、イベント名を引数で渡す。

```json
{
  "marimo": {
    "PreInvocation": [
      { "type": "command", "command": "/Users/user/.marimo/bin/marimo-hook antigravity-hook PreInvocation", "timeout": 10 }
    ],
    "PreToolUse": [
      { "matcher": "*", "hooks": [{ "type": "command", "command": "/Users/user/.marimo/bin/marimo-hook antigravity-hook PreToolUse", "timeout": 10 }] }
    ],
    "PostToolUse": [
      { "matcher": "*", "hooks": [{ "type": "command", "command": "/Users/user/.marimo/bin/marimo-hook antigravity-hook PostToolUse", "timeout": 10 }] }
    ],
    "Stop": [
      { "type": "command", "command": "/Users/user/.marimo/bin/marimo-hook antigravity-hook Stop", "timeout": 10 }
    ]
  }
}
```

<details>
<summary>Antigravity フック登録の細則</summary>

- agy のハンドラは `args` を持たず、Unix は `sh -c`、Windows は `cmd /c` へ渡すため、Codex と同じ引用・パス制限を適用する。
- 全ハンドラが `marimo-hook` の `antigravity-hook` を呼ぶエントリを marimo 製と判定し、旧パス指しのエントリは名前を問わず新 `marimo` へ置換する。
- 名前が `marimo` で他社製のエントリがある場合は書き換えずにエラー終了する。
- 変更時は agy CLI と Gemini デスクトップアプリの再起動を案内する（Gemini デスクトップアプリの Hub は再起動なしで再読込することも確認済）。

</details>

### `uninstall` が行うこと

`--dry-run` / `--settings <パス>` に対応し、変更前にバックアップを作成する。旧形式や別パスの marimo フックも含め、marimo 追加分のみを取り除く（他フックは保持、空になったグループ／イベントは削除）。

| ツール | 削除・復元内容 |
| --- | --- |
| Claude Code | `settings.json` の marimo フックを削除。statusLine は marimo 単体なら削除、ラップ時は元コマンドへ復元 |
| Codex | `hooks.json` の marimo フックを削除 |
| OpenCode | marimo が作成した `plugins/marimo.js` を削除（`plugins/` フォルダは残す） |
| Antigravity | `hooks.json` の marimo エントリを削除 |
| Hermes Agent | 対象外（[Hermes のフック](#hermes-のフック)に従って手動削除） |

---

## ファイルとデータ

すべてのデータは `~/.marimo`（環境変数 `MARIMO_HOME` 設定時はその配下）に保存される。

> [!NOTE]
> `MARIMO_HOME` は開発時の分離テスト向けである。フックとアプリの両方に同じ値が渡っている必要がある（ログイン自動起動時は渡らないため `~/.marimo` を参照する）。`CODEX_HOME` が設定されていれば `~/.codex` の代わりに使用する。

### `~/.marimo` 配下のファイル一覧

| パス | 用途 |
| --- | --- |
| `sessions/<session_id>.json` | Claude Code セッション状態（詳細は下記） |
| `sessions/<tool>-<ID>.json` | 他ツール（`codex-` / `hermes-` / `opencode-` / `antigravity-`）のセッション状態 |
| `rate_limits.json` | Claude Code の 5 時間・7 日間利用制限 |
| `statusline_responses.json` | セッションごとの `cost.total_api_duration_ms` と最終変化時刻（24 時間未変化で自動削除） |
| `codex_rate_limits.json` | Codex の利用制限（rollout または `codex app-server` 取得） |
| `antigravity_rate_limits.json` | Antigravity（Gemini モデル群）の利用制限（`agy -p /usage` 取得） |
| `display.json` | 表示・動作設定（スキーマは下記） |
| `window.json` | ウィンドウ位置と立ち絵の隅 |
| `acknowledged.json` | 既読済みの完了・エラーのトリガー記録 |
| `characters/<ID>/` | ユーザー追加キャラクター素材（marimo からは作成しない。`marimo-character` スキーム経由で配信） |
| `dialogue.json` | ユーザー定義セリフ上書き（未編集の旧既定ファイルは `dialogue.json.unused-default` へ退避） |
| `bin/marimo-hook` | `install` がコピーしたフック実体（Windows: `marimo-hook.exe`） |
| `logs/agy-usage.log` | `agy -p /usage` 実行ログ（毎回上書き） |
| `logs/record-<UTC日付>.jsonl` | 調査用 `marimo-hook record <ラベル>` の出力（手動登録時のみ生成、7 日超で自動削除） |
| `stats/<UTC日付>.jsonl` | 統計の元ログ（状態変化・プロンプト・ツール名・サブエージェント開始・compaction を追記。32 日超で自動削除） |
| `stats/active-days.json` | 毬藻の累計成長に使用する地方日ごとの作業ミリ秒（削除しない。統計表示時と 6 時間ごとに集計保存） |
| `.lock` | フック同時書き込み排他用ロックファイル |

<details>
<summary>各状態ファイル・レート制限ファイル・原子的書き込み（atomic write）の詳細</summary>

- セッションファイルのライフサイクル:
  - `SessionEnd` で削除されるが、完了・エラーは `reason` が `clear` / `resume` / `logout` / `prompt_input_exit` のときのみ削除（OpenCode の `session.deleted` は完了・エラーも削除）。
  - T3 Code が圧縮した複製へ乗り換えた会話の元のファイルは、複製の `UserPromptSubmit` で削除される（[起動元のアプリの見分け方](#起動元のアプリの見分け方)）。
  - 24 時間未更新・バックグラウンド移行元・プロセス終了済み待機セッションはアプリが自動削除（Antigravity は終了フックがないためアプリ側で削除）。
  - 全ツール共通で `provider`（未指定は `claude`、未知の `provider` は旧アプリがスキップ）と `host`（ターン実行プロセスの PID・起動時刻）を持つ。
  - ツール固有フィールド: Claude Code は `transcript_path`、Codex は `source: "codex-rollout"` / `side_chat_title`、Hermes は `source: "hermes-api"` / `turn_id` / `link`、OpenCode は `source: "opencode-step"`、Antigravity は `source: "antigravity-transcript"` / `transcript_path`。
- 利用制限ファイルの更新条件:
  - `rate_limits.json`: statusLine の `cost.total_api_duration_ms` 増加時、または `~/.claude.json` の `cachedUsageUtilization` が保存済み `updated_at` より新しい場合（`updated_at` は `fetchedAtMs`。Claude Code 2.1.316 形式準拠）に更新。
  - `codex_rate_limits.json`: `windows`（`window_minutes`, `used_percentage`, `resets_at`）、`plan_type`、`observed_at`（ミリ秒。これより古い値では上書きしない）、`updated_at`（ミリ秒）。
  - `antigravity_rate_limits.json`: `agy -p /usage --output-format json` の `gemini-5h` / `gemini-weekly` バケットの `remaining_fraction` を使用率へ換算（agy 1.5.8 出力準拠）。
- 統計ログの安全性: `stats/<日付>.jsonl` にはプロンプト本文やツール引数を記録せず、シェルコマンド名も `crates/marimo-core/src/stats.rs` の `COMMANDS` 掲載分のみ記録。追記専用のためロック待機失敗時も失われず、非表示会話（プログラム起動の Codex 等）は記録しない。
- Atomic write: `.<ファイル名>.<PID>.<連番>.tmp` へ書いてからリネームすることで途中読みを防止する。残存した 1 時間超の一時ファイルは起動時と 10 分ごとに削除する。Windows はウイルス対策ソフトの一時ロックに備え、間隔を倍増しながら最大約 0.5 秒リトライする。

</details>

### `display.json` のスキーマ

ファイル全体が不正な JSON の場合は既定値で読み込み、設定を破壊しないよう手動修復されるまで保存を抑止する。

| キー | 内容 | 既定値・不正時の扱い |
| --- | --- | --- |
| `language` | `"ja"` / `"en"`（フック・スクリプトも参照） | OS 言語追従（`"auto"` も同様） |
| `stage_scale` | 立ち絵倍率（0.6〜4.0） | 旧 `scale`（幅 180px 基準）を換算引き継ぎ、次回保存時に削除 |
| `show_character` | 立ち絵表示（真偽値） | `true` |
| `panel_style` | `"detail"`（表示）/ `"collapsed"`（非表示） | 旧 `"counts"` は `"collapsed"` に読み替え |
| `row_order` | `"started"` / `"status"` / `"updated"` | `"started"` |
| `panel_opacity` | パネル背景不透明度（0.2〜1.0） | `0.8`（範囲外はクランプ） |
| `panel_scale` | パネル文字・幅倍率（0.8〜1.3） | `1.0`（範囲外はクランプ） |
| `tint_strength` | 状態色の濃さ倍率（0.4〜2.0） | `1.0`（範囲外はクランプ） |
| `show_numbers` | `%` の常時表示 | `false` |
| `context_unit` | `"percent"` / `"tokens"` | `"percent"` |
| `hide_keeps_limits` | パネル非表示時に利用制限欄を残す | `false` |
| `show_projection` | 利用制限の予測線・見込み表示 | `true` |
| `show_system_usage` | CPU とメモリとディスクの負荷の表示 | `false` |
| `bubble_waiting` / `bubble_done` / `bubble_error` | 各状態の吹き出し表示 | すべて `true` |
| `bubble_seconds` | 自動消去秒数（0〜3600、0＝手動閉じまで） | `0`（上限超はクランプ） |
| `usage_refresh_minutes` | 利用制限再取得間隔（分、0〜1440、0＝しない） | `0`（上限超はクランプ） |
| `usage_tools` | `{ claude, codex, antigravity }` の真偽値 | 不足・不正値は `true` |
| `shortcuts` | `{ focus_urgent, toggle_visible }` の文字列 | 未設定 |
| `character` | 選択キャラクター ID | 先頭の組み込みキャラ |
| `stage_aspect` | 立ち絵領域の縦横比（0.25〜4.0。起動時レイアウトずれ防止） | `1.5` |

旧キー `panel_mode`（`"list"` / `"picture"` / `"counts"`）が残っている場合は、次回表示保存まで読み替えて使用する。トレイからの非表示状態は保存しない。

---

## プライバシーとセキュリティ

marimo の最優先原則は、対応ツールの作業を一切妨げないことである。

- フックは状態ファイルの書き込みのみを行い、何が失敗しても終了コード 0・標準出力なしで終了する（ツールの処理停止やプロンプトへの文脈注入を起こさない。agy 1.5.8 でも無出力フックが正常扱いされることを確認済）。
- OpenCode プラグインは `marimo-hook` の終了を待たず、出力・終了コードも読まない。
- marimo アプリが終了していても、どのツールの動作にも影響しない。

### marimo が読むもの

| 対象 | 読み取る内容（最小限のみ） |
| --- | --- |
| フック入力・環境変数 | セッション ID、作業フォルダ、イベント、ツール名と引数、応答末尾、通知・エラー種別、ログパス、`context_window_size`、起動元判別用の環境変数（`__CFBundleIdentifier`, `TERM_PROGRAM`, `CLAUDE_CODE_HOST_SESSION_ID`, `T3CODE_THREAD_ID`、T3 Code の `userdata/environment-id`）・祖先プロセス・コンソールハンドル |
| 作業フォルダの `.git` | リポジトリ名判定のため上位探索（worktree では `.git` ファイルの `gitdir:` 行のみ読み取り、git コマンドは実行しない） |
| 会話ログ / rollout / DB | タイトル・トークン数・利用制限・サブエージェント／承認状態の判定に必要な最小範囲のみ（資格情報・認証トークンは一切読まない） |
| `~/.claude.json` | 30 秒ごとに更新時刻を確認し、変化時のみ `cachedUsageUtilization` とアカウント照合用 `oauthAccount.accountUuid` を読み取り（アカウント ID は記録しない。トークンは読まない） |
| OS 言語・アプリアイコン | 未設定時の OS 言語、および起動時 1 回のみ OS 経由で取得する対応アプリの実アイコン（メモリ保持のみでファイル書き出しなし） |
| CPU・メモリ・ディスク | 設定がオンかつウィンドウ表示中のみ、パソコン全体の CPU 時間・メモリ量・ディスク転送量の累計を 2 秒ごとに OS から取得（プロセスごとの値は読まず、ファイルにも書き出さない） |

<details>
<summary>各ツールで読み取るファイルと範囲の詳細</summary>

- Claude Code 会話ログ: PostToolUse / Stop 時に末尾から最大 4 MB を読み、最終応答のトークン数とチャットタイトルのみ抽出（`CLAUDE_CODE_AUTO_COMPACT_WINDOW` も参照）。
- Codex: rollout 末尾最大 4 MB から最終 `token_count` と利用制限、先頭最大 64 KB から `originator` / `thread_source`、`session_index.jsonl` 末尾最大 512 KB からタイトルのみ抽出（`auth.json` / `config.toml` は読まない）。
- Hermes: ターン開始時に `sessions/sessions.json` からチャット種別・名前・Discord サーバー／チャンネル ID のみ取得（`.env` / `auth.json` / `state.db` は読まない）。
- OpenCode: プラグインが購読したイベントと、初回検出セッションの親・タイトル・作業フォルダ・モデル上限のみ取得（OpenCode のローカルファイルは読まない）。
- Antigravity: transcript 先頭 2 KB と末尾〜最終モデル応答からサブエージェント判定・応答文・入力トークン数を抽出。デスクトップアプリは `annotations/<ID>.pbtxt` からタイトルのみ。作業中・承認待ち中は会話 DB（`conversations/<ID>.db`）を毎秒読み取り専用で参照（資格情報・会話一覧 DB は読まない）。
- statusLine 入力: コンテキスト使用率・利用制限・`session_name`・`cost.total_api_duration_ms` を抽出（プロンプトキャッシュ期限切れ時の古い値を除外するため、`total_api_duration_ms` 増加時のみ利用制限を更新）。
- プロセス監視: ターン実行中の最寄り非シェル祖先プロセスの PID と起動時刻を記録（生死確認のみで引数は読まない）。
- アプリアイコン取得: macOS は `NSWorkspace`（`com.anthropic.claudefordesktop` / `com.openai.codex` / `ai.opencode.desktop` / `com.google.GeminiMacOS`）、Windows は `PackageManager` + `shell:AppsFolder`（`Claude_pzs8sxrjxfjjc` / `OpenAI.Codex_2p2nqsd0c76g0`、タイル余白の大きい `GetLogo` は不使用）および `%LOCALAPPDATA%\Google\Gemini\Gemini.exe` のシェルサムネイル。Hermes とフォールバック OpenCode は `app/src/assets/providers/` の同梱画像を使用。

</details>

### marimo が起動するもの

設定の「利用制限」→「再取得の間隔」が有効で、チェック済みツールの保存値が間隔より古く、かつそのツールから新値が届いていない場合のみ以下を起動する（いずれもモデルリクエスト・会話作成なし、タイムアウト 60 秒）。

- `codex app-server`: `initialize` → `account/rateLimits/read` を送って即終了（`auth.json` は読まない）
- `claude -p "/usage" --no-session-persistence --settings '{"disableAllHooks": true}'`（作業フォルダ `~/.marimo`）
- `agy -p /usage --output-format json --log-file ~/.marimo/logs/agy-usage.log`（作業フォルダ `~/.marimo`）

GUI アプリはターミナルの `PATH` を引き継がないため、`PATH` に加え `~/.local/bin`、macOS では `/opt/homebrew/bin`・`/usr/local/bin`（`codex` は ChatGPT.app 同梱の `Contents/Resources/codex-cli/bin`）も検索し、npm 導入 `codex` 用に検出先フォルダを子プロセスの `PATH` 先頭へ追加する。

### marimo が書き込むもの・外部送信するもの

- 書き込み: `~/.marimo` 配下のファイル（要約最大 500 文字、リポジトリ名・タイトル最大 200 文字）、`install` / `uninstall` 時の各ツール設定ファイルとバックアップ、自動起動有効時の LaunchAgent plist / レジストリ値。
- 外部送信: 会話内容・状態ファイルは一切外部送信しない（フックは無通信、セリフ生成に LLM は不使用）。アプリが通信するのは GitHub API / Releases（更新確認・リリース取得）のみで、marimo の状態は含まない。

---

## リポジトリ構成

| パス | 役割 |
| --- | --- |
| `crates/marimo-core` | 状態モデル・集約・ファイル I/O・各ツール入力変換とログ読取・プロセス生存確認・リポジトリ名判定・Windows ウィンドウ前面化／アイコン取得・CPU・メモリ・ディスクの負荷取得・言語判定（Windows API 呼出はすべてここ） |
| `crates/marimo-hook` | 各ツールから呼ばれる CLI。OpenCode プラグイン雛形 `src/opencode_plugin.js` を埋め込み |
| `app/src-tauri` | Tauri v2 バックエンド（Rust）。ファイル監視、利用制限取得、ウィンドウ制御、トレイアイコン、クリック透過、セッション移動、macOS アイコン取得 |
| `app/src` | UI（バニラ TypeScript、フレームワーク不使用） |
| `assets/character/` | 組み込みキャラ一覧 `index.json`、`koharu/`（32 PNG + manifest + 日英セリフ）、`clawd/`（22 PNG + manifest + 日英セリフ） |
| `art/koharu` | 小春の元画像 |
| `tools/` | キャラ素材生成 `character/`、アイコン生成 `tray_icon.py` / `app_icon.py`、リリース `release.sh`、更新 `update.sh` / `update.ps1` |

---

## テストと検査

### Rust（リポジトリ直下）

```bash
cargo test --workspace
cargo clippy --workspace --all-targets
cargo fmt --check
```

macOS から Windows API コードの型検査のみ実行する場合（要 `rustup target add x86_64-pc-windows-msvc`。アプリ本体は `llvm-rc` が必要なため除外）:

```bash
cargo clippy -p marimo-core -p marimo-hook --all-targets --target x86_64-pc-windows-msvc
```

### UI・開発サーバー（`app/`）

```bash
npx tsc --noEmit
npm test
npm run build
```

- ビジュアルテスト: `npm run test:visual`（初回のみ `npx playwright install chromium`）。headless Chromium + `@tauri-apps/api/mocks` で 4 隅配置・パネル非表示・スクロール・統計画面を検証し、`app/test-results/` にスクリーンショットを出力する（CI では未実行）。
- ウィンドウ配置テスト: `app/src-tauri/src/window_pos.rs` は `Screen` trait 経由で macOS の遅延反映を模した fake ウィンドウにより `cargo test` で検証している。
- 開発実行: `app/` で `npm run tauri -- dev`（UI 開発サーバー ポート 1420）。本番データを保護するため `MARIMO_HOME` の切り替えを推奨する。

### CI（`.github/workflows/ci.yml`）

`main` への push および PR ごとに macOS / Windows の両方で UI ビルド・テスト、`clippy`（警告をエラー扱い）、`cargo test --workspace`（`cargo fmt --check` は macOS のみ）を実行する。

<details>
<summary>CI のビルド公開・プレリリース整理・除外パス仕様</summary>

- `main` push 時のビルド公開: 両 OS 検査通過後、arm64 Mac（`marimo-macos-arm64.tar.gz`）と x64 Windows（`marimo-windows-x64.zip`）をビルドし、両方成功した場合のみ `SHA256SUMS` とともに `build-<コミット先頭12文字>` タグの GitHub プレリリースとして公開する（再実行時は差し替え）。公開後、`build-*` は最新 3 件を残して古いものをタグごと削除する（`v*` には触れない）。
- スキップ・ビルド除外: ドキュメント（`*.md`, `docs/`, `LICENSE-*`）のみの変更では CI 自体を起動しない（`v*` タグは除く）。さらに `tools/`, `art/`, `.gitignore`, `.github/` のみの変更では検査のみでビルドを省略し、`target` ジョブが直前のビルド対象コミットを参照する（除外リストは `target` ジョブと 2 つの更新スクリプトの 3 か所で同期管理）。
- 手動実行（`workflow_dispatch`）と同時実行: `main` での手動実行はビルド公開、`v*` タグでは正式リリース作成、その他ブランチは検査のみとする。連続 push 時も先行ビルドをキャンセルしない（`tools/release.sh` が待つビルドを消さないため）。リリース書込権限は公開ジョブのみに付与する。CI ビルドの `marimo.app` も ad-hoc 署名である。

</details>

---

## 動作確認の状況

必要バージョンは README の[動作環境](../README.ja.md#動作環境)を参照。

| ツール | 環境・使い方 | 状況 | 要点・制約 |
| --- | --- | :---: | --- |
| Claude Code | macOS ターミナル CLI | 確認済み | 全機能（フック・statusLine・移動・ローカル更新）。Terminal.app / Ghostty 実機確認済 |
| Claude Code | macOS デスクトップアプリ Code タブ | 確認済み | 承認待ち含め全フック確認。statusLine は非動作（[利用制限の表示](usage.ja.md#利用制限の表示)） |
| Claude Code | Windows 11 | 一部確認済み | ビルド・NSIS・フック・自動起動・透過・statusLine ラップ・各端末移動を確認 |
| Claude Code | VS Code 拡張 / Linux | 未確認 | statusLine 動作・Linux 全般は未確認 |
| Claude Code | クラウドセッション / Cowork | 対象外 | ローカルの `settings.json` フックが呼ばれない |
| Codex | macOS デスクトップアプリ / CLI | 確認済み | `/hooks` 信頼後に状態・タイトル・コンテキスト・移動・利用制限を確認 |
| Codex | macOS T3 Code 0.1.16 | 未確認 | `originator` が `T3 Code` の会話を表示する |
| Codex | Windows CLI | 一部確認済み | フック・状態更新・アイコン表示を確認（パス制約あり） |
| Hermes Agent | Windows Discord gateway | 一部確認済み | 手動登録後に作業中→完了・応答後の見直し処理の除外・Discord 移動を確認（承認待ち・エラー・CLI 未確認） |
| OpenCode | macOS ターミナル v2 | 一部確認済み | `--standalone` / TUI＋サービスで作業・許可・質問・中断・エラー・サブエージェント・Ghostty 移動を確認 |
| OpenCode | Windows v2 TUI / v1 アプリ | 未確認 / 対象外 | Windows は未確認、v1 はプラグイン仕組みが異なるため非対応 |
| Antigravity | macOS agy 1.5.8 CLI / Gemini アプリ | 一部確認済み | CLI・アプリとも状態遷移・要約・トークン数・移動・サブエージェント・委任除外を確認（中断・エラー未確認） |
| Antigravity | macOS T3 Code 0.1.16 | 未確認 | T3 Code のプロファイルの `hooks.json` に登録したフックで表示する |
| Antigravity | Windows | 未確認 | 未確認 |

<details>
<summary>各環境での詳細な確認メモ</summary>

- Claude Code（macOS）: Ghostty からの background session 移動を確認済。iTerm2・VS Code 統合ターミナルの識別は公式ドキュメント準拠。
- Claude Code（Windows 11）: Git Bash / PowerShell 両方での statusLine 登録・ラップ、Code タブ・Windows Terminal・conhost・VS Code 統合ターミナルへの移動を確認済。
- Antigravity（agy 1.5.8 CLI）: ワークスペース `.agents/hooks.json` および `~/.gemini/config/hooks.json` で確認。`-p` で承認が必要な操作が自動拒否された場合は PostToolUse / Stop が届かず、プロセス終了後の定期確認で待機へ戻る挙動を確認。Gemini デスクトップアプリではワークスペース未選択会話での動作を確認。

</details>

---

## リリース手順

正式リリースは `main` 上のコミットに `vX.Y.Z` タグを付けて公開する（最初の正式リリースは `v0.1.0`）。

### スクリプトで自動リリース（macOS 推奨・要 `gh` ログイン）

```bash
tools/release.sh 0.1.3-beta.2
```

1. `main`（プレリリース時は `feature/*` ブランチも可）で未コミット変更・重複タグがないことを確認し pull する。
2. 4 ファイルと `Cargo.lock` のバージョンを更新し、`Bump the version to <ver>` でコミット・push する（すでに同バージョンならコミット省略）。
3. `main` の CI 完了を待ってから `v<ver>` タグを push し、リリース公開完了後に URL を表示する。

通信途絶時はリトライし、10 回連続取得不能時は CI 失敗とは別メッセージで停止する。GitHub のランナーが割り当てられずジョブが打ち切られた場合に限り、失敗したジョブを最大 4 回まで自動で再実行する（テストやビルドの失敗では再実行しない）。`main` CI 失敗時はタグを打たずに止まるため、修正後に同じバージョンで再実行する。

### 手動リリース

1. 以下の 4 ファイル（＋ `Cargo.lock`）のバージョンを一致させる。
   - `Cargo.toml` の `[workspace.package].version`（更新後 `cargo build` で `Cargo.lock` も更新）
   - `app/src-tauri/tauri.conf.json` の `version`
   - `app/package.json` と `app/package-lock.json`（`app/` で `npm version X.Y.Z --no-git-tag-version`）
2. `main` へコミット・push し、CI 完了を待つ。
3. タグを付けて push する。
   ```bash
   git tag v0.1.0
   git push origin v0.1.0
   ```

<details>
<summary>タグ CI の検証・ビルド再利用・プレリリースのルール</summary>

- タグ検証: タグ名（先頭 `v` 除去）と 4 ファイルのバージョン一致、およびコミットが `main`（プレリリースは `main` または `feature/*`）に含まれることを検証する。失敗時は `git tag -d vX.Y.Z` と `git push origin :refs/tags/vX.Y.Z` で削除して付け直す。
- ビルド再利用: `main` push で生成済みの `build-*` プレリリースが揃っていれば再ビルドせず、`SHA256SUMS` 検証後にコピーして `marimo vX.Y.Z` として公開する（未完了・削除済みならタグ CI で再ビルド）。リリースノートは GitHub が自動生成する。
- 番号だけの変更の省略: プレリリースのビルド時に、同じ中身を正式版の番号でもビルドし、`formal-` で始まる名前で同じリリースに置く（更新スクリプトとアプリはこれを取得しない）。番号以外を変えずに正式版を出すと、CI は検査もビルドもせずこのファイルをコピーして公開する。番号だけを変えて別のプレリリースを出す場合などコピーできるファイルがないときは、検査だけを省く。文書、`tools/release.sh`、`art/`、`.gitignore`、`.github/` の差は無視し、それ以外に差があれば検査とビルドを行う。
- プレリリース（`-` を含む SemVer、例: `v0.2.0-beta.1`）: 4 ファイルにも `-beta.1` を含める。GitHub プレリリース（非 Latest）として公開され、`tools/update.sh --pre` 以外では自動更新対象にならない。対応する正式リリース公開時、同バージョン以下の `v*` プレリリースはタグごと自動削除される（例: `v0.2.0` 公開で `v0.2.0-beta.1` 削除、`v0.2.1-beta.1` は保持）。
- ブランチからのプレリリース: `feature/*` ブランチ上で `-` 付きバージョンを `tools/release.sh` に渡すと、そのブランチにバージョンコミットとタグを push し、タグ CI がビルド・公開する（正式リリースは `main` 限定）。

</details>

---

## アイコンを描き直す

[素材を作り直す](customize.ja.md#素材を作り直す)の Python 仮想環境を使用し、リポジトリ直下で実行する。ビルド時埋め込みのため、再生成後はアプリを再ビルドする。

```bash
.venv/bin/python tools/tray_icon.py
.venv/bin/python tools/app_icon.py
```

- `tools/tray_icon.py`: Pillow で `app/src-tauri/icons/` に 36×36px（18pt@2x）の 4 枚を生成（macOS 通常 `tray-template.png`、Windows 通常 `tray-color.png`、承認待ち `tray-waiting.png`、エラー `tray-error.png`）。
- `tools/app_icon.py`: 固定乱数シードで水槽のまりもを描画し、`icon.icns`（1024×1024 中央 824px 角丸、macOS Dock 基準）、`icon.ico`、`icon.png`、`32x32.png`、`128x128.png`、`128x128@2x.png`（Windows/Linux 用に角丸部を切り出し）を生成。

---

## 仕組みの概要

### データの流れ

1. フック書込: 各ツールが `marimo-hook` を起動し、標準入力 JSON を共通形式へ変換して状態ファイルを更新（同時に `stats/<日付>.jsonl` へ追記）。ツール停止を避けるためロック待機は最大 300ms。

   | 呼び出し元 | サブコマンド | 書き込み先 |
   | --- | --- | --- |
   | Claude Code フック | `marimo-hook hook` | `sessions/<session_id>.json` |
   | Codex フック | `marimo-hook codex-hook` | `sessions/codex-<session_id>.json`、`codex_rate_limits.json` |
   | Hermes フック | `marimo-hook hermes-hook` | `sessions/hermes-<session_id>.json` |
   | OpenCode プラグイン | `marimo-hook opencode-hook` | `sessions/opencode-<session_id>.json`（プラグイン内で直列実行） |
   | Antigravity（agy）フック | `marimo-hook antigravity-hook` | `sessions/antigravity-<conversationId>.json` |
   | Claude Code statusLine | `marimo-hook statusline` | コンテキスト使用率・名前をセッションファイルへ（変化時または 60 秒ごと）、新応答時は `rate_limits.json` |

2. 利用制限の定期確認: アプリが 30 秒ごとに `~/.claude.json` を確認し、再取得設定時は `codex app-server` / `agy -p /usage` の結果も保存。
3. ファイル監視: OS の file watcher で `sessions/` と `rate_limits.json` を監視。並列ツール呼出をまとめるため 120ms デバウンス（最大 500ms）後にスナップショットを読み込み。
4. トレイ更新・UI 通知: Rust 側がスナップショットからトレイアイコンを更新（ウィンドウ非表示時も止まらないように Rust 側担当。macOS 14+ では `backgroundThrottling: "disabled"`）し、`snapshot` イベントで UI へ送信。
5. UI は既読状態に応じて表情・吹き出し・パネルを描画し、トレイに表示するセッション一覧に変更があった場合のみ Rust 側へ送り返す。トレイでセッションを選択すると、UI は `tray-session` イベントを受け取り、パネルで同じセッションをクリックした場合と同様に移動する。

### 状態の決め方

Claude Code のフックイベントと状態の対応は以下のとおりである（他ツールはこの形式へ読み替える）。作業中のセッションを見守っているときに他セッション完了で表情が乱れないよう、完了は作業中より低優先度としている。

| 状態 | トリガーイベント |
| --- | --- |
| 承認待ち | `PermissionRequest`（サブエージェント含む）、`AskUserQuestion`、`ExitPlanMode`、`Elicitation`、承認待ち通知 |
| エラー | `StopFailure`（利用制限到達など） |
| 作業中 | `UserPromptSubmit`、`PreToolUse` / `PostToolUse`、`SubagentStart` |
| 完了 | `Stop`、最後の `SubagentStop` |
| 待機 | `SessionStart`、中断・承認拒否後の `idle_prompt` |

作業要約では各ツールのツール名を対応する Claude Code ツールへ正規化し、対応がないツールはツール名と引数を短く表示する。

<details>
<summary>Claude Code サブエージェントの識別とクリーンアップ規則</summary>

- 識別: サブエージェント内フックも同じ `session_id` で届くため、フック入力の `agent_id` の有無で判別する（`--agent` 起動時は親にも `agent_type` が入るため `agent_type` は不使用）。
- 親への反映: サブエージェントはパネル名や親の進捗を上書きしない（worktree 内でも親のリポジトリ名を維持）。`SubagentStart`〜`SubagentStop` で実行中を追跡し、1 件でも動作していれば親の応答後も「作業中」とし、最後の終了で「完了」とする（所要時間もそこまで計測）。承認待ち・質問は一時的に「承認待ち」へ昇格する。
- 取りこぼし対策:
  - 前景サブエージェントを途中停止すると `SubagentStop` が届かないため、親の `Stop` 入力にある `background_tasks` に含まれないものを除去する（`id` と `agent_id` の一致が 1 件も確認できない場合は安全側で除去しない）。
  - `Esc` で親ごと止めた場合は `idle_prompt` 受信時に全サブエージェント記録をクリアする（親が完了・エラーなら未読保持）。
  - 30 分間イベントが届かないサブエージェントは終了扱いとする。

</details>

### プロセスが異常終了したとき

クラッシュや強制終了時には終了イベントが届かない。このため、セッション開始時、プロンプト送信時、初回のフック呼び出し時に、シェルを除く最も近い祖先プロセスの PID と起動時刻を `host` に記録する。`--resume` で再開した場合は新しいプロセスの情報に更新する。

- アプリは起動時と以後 10 分ごとにプロセスの状態を確認する。
  - プロセス終了済みの作業中／承認待ち → 待機へ戻しサブエージェント記録を除去（親が完了・エラーでサブエージェントのみ実行中だった場合は親状態を維持）。
  - プロセス終了済みの待機 → セッションファイルを削除（`claude bg-spare` の使い捨て待機ファイル掃除）。
- PID 再利用誤認を防ぐため起動時刻も照合し、macOS のゾンビプロセスは終了扱い、権限不足で確認不能時は生存扱いとする。

<details>
<summary>ツール別のフック起動方式と記録対象プロセス</summary>

| ツール | フックの起動方式 | 記録するプロセス |
| --- | --- | --- |
| Claude Code | macOS: `/bin/sh` が exec で置換 / Windows: Git Bash `bash.exe` が親に残る | `claude` プロセス |
| Codex | macOS: `$SHELL -lc` / Windows: `$COMSPEC /C`（`codex-rs` `build_command`） | Codex プロセス |
| Hermes | シェル非経由 | Hermes プロセス自身 |
| OpenCode | プラグインがシェル非経由で起動 | OpenCode サービスプロセス |
| Antigravity | Unix: `sh -c` | ターミナルの `agy` プロセス |

シェル（`sh`, `bash`, `zsh`, `dash`, `ksh`, `fish`, `cmd`, `powershell`, `pwsh`, `$SHELL`, `$COMSPEC`）はフックと同時に終わるため飛ばす。

</details>

### バックグラウンドへ移した会話

Claude Code で会話をバックグラウンド移行すると新 `session_id` で続き、元セッションには終了イベントが届かない。アプリが起動時と 10 分ごとに記録済み `transcript_path` の末尾を確認し、最後の親会話行（`isSidechain != true` の `user` / `assistant`）より後に `continued-in` 行があれば元セッションを削除する（非公開形式、ローカルログ確認済）。

### ユーザーが止めた応答

Claude Code で `Esc` 中断や許可・質問拒否をすると `Stop` / `PermissionDenied` が届かない。CLI は約 60 秒後の `idle_prompt` で待機に戻るが、デスクトップアプリは通知を出さないため、アプリが 10 分ごとに会話ログの末尾を確認する。最終親行が `[Request interrupted by user]` または `[Request interrupted by user for tool use]` のみの `user` 行（かつ最新プロンプト送信時刻より後）であれば待機へ戻し、それ以前から動きのないサブエージェント記録を除去する（非公開形式）。

### タイトルとコンテキスト使用率の取得

Claude Code での取得方法は以下のとおりである（他ツールは各節参照）。

- コンテキスト使用率: statusLine 非動作環境（Code タブ・T3 Code）では、PostToolUse / Stop 時に会話ログから計算する。上限は PreToolUse / PermissionRequest 入力に含まれる `context_window.context_window_size`（非公開項目、サブエージェント分は除外）を状態ファイルへ保持して使用し、未取得時は直近の statusLine 上限、どちらもなければトークン数のみ記録する（モデル ID からの推定は行わない）。`CLAUDE_CODE_AUTO_COMPACT_WINDOW` 設定時は上限との小さい方を分母とする。
- タイトル: CLI は statusLine の `session_name`、Code タブは会話ログ末尾のタイトル行（非公開形式）から取得する。

---

### Codex のフックから記録するもの

- 状態: Claude Code と同様にマッピング。`request_user_input`・`request_permissions`（PreToolUse〜PostToolUse）は承認待ち、`Interrupt` は待機。
- 作業要約: `Bash`, `apply_patch`（対象ファイル名）, MCP, `spawn_agent`, `view_image`, `request_user_input`。
- コンテキスト使用率: セッション開始・PostToolUse・Stop 時に rollout 末尾の最終 `token_count` を読み、Codex 画面と同じ式（システムプロンプト等の固定 12,000 トークンを分子・分母から引いた残率を 100 から減算）で算出。
- タイトル: セッション開始・プロンプト送信・Stop 時に `~/.codex/session_index.jsonl` 末尾から `thread_name` を取得。プロジェクト未選択のデスクトップ会話（`~/Documents/Codex/<日付>/<仮名>`）ではフォルダ名の代わりにタイトルを表示名に使用。
- 利用制限: rollout の `token_count` から `~/.marimo/codex_rate_limits.json` へ保存（既存より新しい時点の値のみ更新）。

<details>
<summary>Codex の自動レビュー判定・プログラム起動会話の除外・サイドチャット処理</summary>

- 自動レビュー（`auto_review`）では、レビュー開始前に `PermissionRequest` が呼ばれる（codex-cli 0.177 で確認）。このため、rollout の最後の `turn_context` で `approvals_reviewer` が `auto_review` の場合は、承認待ちに切り替えず作業中の表示を維持する。画像の埋め込みで末尾 4 MB の範囲から外れる場合があるため、`UserPromptSubmit` 時にも設定を読み取り、状態ファイルの `auto_review` に保存する。個別の設定変更やユーザーに判断が委ねられた場合は識別できない。`request_permissions` は承認待ちとして表示する。
- クライアント判別と除外: rollout 先頭 `session_meta` の `originator` がユーザー操作クライアント（`Codex Desktop` / `codex-tui` / `codex_vscode` / `T3 Code`）かつ `thread_source` が `user` または未設定の会話のみ状態ファイルを作成する（未文書化、ローカル確認済）。
  - `codex_exec` / `codex-async-bridge` / `Claude Code`（委任元が表示済み）や rollout のない提案生成バックグラウンド会話（cwd `/`、`~/.codex/ambient-suggestions`）は除外。
  - T3 Code が内部で動かすレビューの会話も `originator` は `T3 Code` であるが、`thread_source` が `guardian_review` であるため除外される。
  - `tui_side_chat` / `subagent` / `guardian_review` は `thread_source`（0.177 確認、0.159.3 になし）で除外し、サイドチャットは `forked_from_id` の元会話へ `side_chat_title` として記録。
  - rollout 未作成・先頭 64 KB 超のフックでは作成を見送り、作成済みファイルは `transcript_path` を持たない `SessionEnd` 等では消さない。利用制限は除外会話からも記録する。

</details>

### Hermes のフックから記録するもの

Hermes フック入力は共通項目（`hook_event_name`, `tool_name`, `tool_input`, `session_id`, `cwd`）と `extra` を持つ（`agent/shell_hooks.py`）。

| Hermes イベント | 変換先 | 状態 |
| --- | --- | --- |
| `on_session_start`, `on_session_reset` | SessionStart | 待機（完了・エラーは保持） |
| `pre_llm_call` | UserPromptSubmit | 作業中 |
| `pre_tool_call`, `post_tool_call` | PreToolUse / PostToolUse | 作業中（`clarify` のみ承認待ち） |
| `pre_approval_request` | PermissionRequest | 承認待ち（`surface == "smart"` の自動承認は無視） |
| `post_approval_response` | PostToolUse / PermissionDenied | 作業中 |
| `post_llm_call`, `on_session_end`（`completed`） | Stop | 完了 |
| `on_session_end`（`interrupted`） | Interrupt | 待機 |
| `on_session_end`（`failed`）, `api_request_error`（非 retryable） | StopFailure | エラー |
| `on_session_finalize` | SessionEnd | 削除（完了・エラーは保持） |

<details>
<summary>Hermes の詳細仕様（応答後の処理の除外・ツール変換・Discord URL・制限事項）</summary>

- 応答後に同じ `session_id` で実行される記憶とスキルの見直しでは、`pre_llm_call` が呼ばれない。この処理を除外するため、`extra.turn_id` が一致しないイベントを破棄する。
- ツール変換: `terminal`→Bash、`read_file`/`write_file`/`patch`→Read/Write/Edit、`search_files`→Grep、`web_search`/`web_extract`→WebSearch/WebFetch、`delegate_task`→Agent、`clarify`→`request_user_input`。
- コンテキスト使用率: `post_api_request` の `usage.prompt_tokens` ÷ `context_length`。
- サブエージェント: `delegate_task` の子は `extra.platform` が `"subagent"` であり、親の会話の行が作業中を示しているため行を作成しない。ツールと承認のイベントは `platform` を持たないため、既存の行のみを更新する。ターンの途中で初めて届いた会話は、次のターンから表示される。
- タイトル・移動先・cwd: ターン開始時に `sessions/sessions.json`（`state.db` の legacy mirror）を検索。チャンネルは `#チャンネル名`、DM は `DM` をタイトルとし、`discord://-/channels/<server>/<channel>` を記録（Windows では Discord 前面化も実施）。gateway の `cwd`（Hermes フォルダ自体）は記録せずタイトルを表示名に使用。CLI 会話は起動フォルダを記録（タイトル・URL なし）。
- 利用制限は表示しない。cron ジョブの終了や異常終了は 10 分ごとの確認で検出する。gateway の `/stop` には `session_id` が付かないため、次のターンまで表示が残る場合がある。会話の圧縮で `session_id` が変わった場合、元のセッションは 24 時間後に削除する。

</details>

### OpenCode のプラグインから記録するもの

OpenCode v2 プラグイン（`plugins/marimo.js`）は、TUI ではなく会話を動かすサービス側（バックグラウンドサービス、`--standalone`、`opencode serve`）で `ctx.event.subscribe` により購読する（v1 非対応）。

| OpenCode イベント | 変換先 | 状態 |
| --- | --- | --- |
| `session.created` | SessionStart | 待機（タイトル・`location.directory` 記録） |
| `session.renamed` | なし | タイトルのみ更新 |
| `session.execution.started` | UserPromptSubmit | 作業中 |
| `session.tool.input.started`, `session.tool.called` | PreToolUse | 作業中（統計カウントは `called` のみ） |
| `session.tool.success`, `session.tool.failed` | PostToolUse / PostToolUseFailure | 作業中 |
| `permission.asked` | PermissionRequest | 承認待ち |
| `permission.replied` | PostToolUse / PermissionDenied（`reject`） | 作業中 |
| `form.created` | PreToolUse（AskUserQuestion） | 承認待ち（質問） |
| `form.replied`, `form.cancelled` | PostToolUse | 作業中 |
| `session.execution.succeeded` | Stop | 完了（最終応答文を要約に使用） |
| `session.execution.failed` | StopFailure | エラー（再試行される `step.failed` / `retry.scheduled` は無視） |
| `session.execution.interrupted`（`superseded` 以外） | Interrupt | 待機 |
| `session.deleted` | SessionEnd | 削除（完了・エラーも削除） |
| `session.step.ended` | なし | コンテキスト使用率のみ更新 |

<details>
<summary>OpenCode プラグインの詳細仕様（サブエージェント・委任除外・直列化・Ghostty 移動）</summary>

- 委任会話の除外: 非サービスプロセス（`--service` なし）で `CLAUDECODE=1` または `CODEX_THREAD_ID` がある場合は購読せず除外（共有サービス経由の `opencode run` は識別不能のため表示）。
- サブエージェント: 親を持つセッションは独自ファイルを作成せず、ターン開始／終了・許可・質問のみ最上位親の ID（`parent`）を付けて渡し、Claude Code サブエージェントと同等に処理。途中検出セッションは OpenCode へ親・タイトル・cwd を問い合わせ。
- ツール変換: `shell`/`bash`→Bash、`read`/`write`/`edit`→Read/Write/Edit、`patch`→`apply_patch`、`glob`/`grep`→Glob/Grep、`webfetch`/`websearch`→WebFetch/WebSearch、`subagent`/`task`→Agent。`session.tool.input.started` の名前を補完、許可要求は `action` / `resources` からマッピング、質問フォームは説明と選択肢見出しを表示。
- コンテキスト: ステップの input＋output＋reasoning＋cache の合計（累計 `session.usage.updated` は不使用）。上限はモデル一覧から取得（未取得時はトークン数）。利用制限は未記録。
- イベント順序と再接続: プラグイン内キューで `marimo-hook` を直列実行（OpenCode 本体はブロックせず、同一 ID 重複排除、切断時は 1 秒後再購読、終了時は残りイベントをフラッシュ）。
- 移動先: macOS Ghostty で `OC | <タイトル>`（UTF-16 40 文字超は 37 文字＋省略記号）または作業フォルダ一致（1 件のみ）を検索。Terminal.app / iTerm2 / Windows は移動なし。

</details>

### Antigravity のフックから記録するもの

`~/.gemini/config/hooks.json` から `marimo-hook antigravity-hook <イベント名>` を呼び出す（agy 同梱 `docs/hooks.md` 準拠）。Gemini デスクトップアプリ版は `hookEventName` / `cwd` を含まないため、イベント名は引数から、cwd は `workspacePaths[0]` から取得する（ワークスペース未選択時はタイトルを表示名に使用）。

| agy イベント | 変換先 | 状態 |
| --- | --- | --- |
| `PreInvocation`（`invocationNum == 0`） | UserPromptSubmit | 作業中（ターン初回呼出） |
| `PreInvocation`（作業中の `>= 1`、またはサブエージェント復帰の `0`） | PreInvocation | 作業中継続（最終フック時刻のみ更新） |
| `PreToolUse` / `PostToolUse` | PreToolUse / PostToolUse | 作業中（ツール名・引数を正規化） |
| `Stop`（正常終了かつ `fullyIdle == true`） | Stop | 完了（transcript 最終応答を要約に使用） |
| `Stop`（正常終了かつ `fullyIdle == false`） | PostToolUse | 作業中継続（サブエージェント待ち） |
| `Stop`（`USER_CANCELED`） | Interrupt | 待機 |
| `Stop`（`ERROR` / `MAX_INVOCATIONS` / `MAX_FORCED_INVOCATIONS` / `MAX_TOKEN_BUDGET_EXCEEDED`） | StopFailure | エラー（理由を小文字化してセリフ分類、`error` を要約） |

<details>
<summary>Antigravity の詳細仕様（会話 DB による承認待ち・中断検知、サブエージェント、タイトル・トークン）</summary>

- 承認待ちの検知（会話 DB の毎秒監視）: agy には承認待ちフックがなく、承認拒否時も PostToolUse / Stop が出ないため、作業中・承認待ちのセッションについて `<データフォルダ>/conversations/<ID>.db`（`-wal` 存在時のみ読み取り専用オープン、SQLite ロックによる `.pb` フォールバックを誘発しないため）の `steps` 表を毎秒確認する（最終モデル応答 `step_type == 15` 以降の WAITING 優先または最新 step）。

  | 最後の step | 現在状態 | 変換先 | 変化 |
  | --- | --- | --- | --- |
  | `WAITING (9)` | 作業中 | PermissionRequest | 承認待ち（protobuf field 4 のツール名・引数で要約） |
  | `ERROR (7)` / `CANCELED (6)` / `INTERRUPTED (12)` が 2 秒以上 | 承認待ち | Interrupt | 待機（ツール失敗時は即 PostToolUse が来るため 2 秒待機で区別） |
  | `RUNNING (2)` が 1 秒以上 | DB 由来で承認待ち | PostToolUse | 作業中（拒否・Esc は数 ms で ERROR/CANCELED になるため 1 秒待機で区別。質問ツール除外） |
  | サブエージェント会話の `WAITING` | 非承認待ち | PermissionRequest（サブ） | 親のサブエージェントを承認待ちへ |
  | サブエージェント会話の `DONE (3)` / 終了 | 承認待ち | PostToolUse（サブ） | サブエージェント承認待ち解除 |

  step 状態値、`metadata` protobuf（field 4: ツール、field 26: 遷移時刻）、質問ツール `ask_question` は agy 1.5.9 バイナリおよび実機検証に基づく非公開仕様である（`.pb` 形式へフォールバックした会話は承認待ち表示不可）。

- 応答待ち中の中断検知: 応答待ち中に Esc で止めるとフックも DB 変更も出ないため、毎秒監視で「作業中かつサブエージェントなし」「最終フックが `UserPromptSubmit` / `PreInvocation`」「現在ターンに `PENDING(1)` / `RUNNING(2)` / `GENERATING(8)` / `WAITING(9)` の step なし（DB 読取不能時はスキップ）」「最終フックから 10 分経過」をすべて満たせば `Interrupt` 扱いで待機に戻す（agy 1.5.9 実測最大待機 46 秒・思考 89 秒から十分な余裕を確保）。
- 委任除外: 環境変数 `CLAUDECODE` または `CODEX_THREAD_ID` があれば状態ファイルを作成せず既存分を削除。
- サブエージェント: transcript 先頭 2 KB の `SYSTEM_MESSAGE` に `sender=<親会話ID>` があればサブエージェントと判定し、最大 8 段たどって最上位親に記録（transcript 未作成かつ状態ファイルなしのイベントは破棄）。
- ツール変換: `run_command`→Bash（`toolSummary` 使用）、`read_file`/`view_file`→Read、`write_file`/`write_to_file`/`create_file`→Write、`edit_file`/`replace_file_content`/`multi_replace_file_content`→Edit、`grep_search`→Grep、`search_web`/`read_url_content`→WebSearch/WebFetch、`invoke_subagent`→Agent。
- コンテキスト・タイトル・終了・移動・利用制限:
  - コンテキスト: transcript 最終モデル応答の `input_tokens + cache_read_tokens` をトークン数表示（上限非出力のため `%` なし）。
  - タイトル: Gemini デスクトップアプリのみ `annotations/<ID>.pbtxt` の `title:"..."`（非公開形式）をターン開始・終了時に読み取り。
  - 終了・移動: 終了フックなし（祖先の `agy` プロセスの終了を監視し、完了・エラーは 24 時間後に削除）。Ghostty は TTY 一致、Gemini アプリは `com.google.GeminiMacOS` を前面表示。利用制限は `agy -p /usage` で別取得。

</details>

### 起動元のアプリの見分け方

- macOS 基本: 環境変数 `__CFBundleIdentifier` を使用。未設定時（Codex デスクトップアプリ等）は祖先プロセスをたどり、最外部アプリ（`LSBackgroundOnly` アプリは除外）の `Info.plist` から bundle id を取得。なお不明な Codex は rollout の `originator == "Codex Desktop"` から `com.openai.codex` と判定。
- Claude デスクトップ（Code タブ）: 環境変数 `CLAUDE_CODE_HOST_SESSION_ID`（`local_`＋英数字・ハイフン 64 文字以内）を `desktop_session` として記録し、`claude://code/continue?session=` で開く（非公開仕様、形式外は前面表示のみ）。
- T3 Code（Claude Code / agy / Codex のスレッド）: Claude Code と agy は、環境変数 `T3CODE_THREAD_ID`（`__CFBundleIdentifier=com.t3tools.t3code`、T3 Code 0.1.16〜0.1.17 確認）と `userdata/environment-id` を `t3_thread` として記録し、`t3code://threads/<env>/<thread>` で開く（非公開仕様。スレッド ID は UUID のほか `mcp:launch:…` や `import:…` の形もあるため `:` は `%3A` へ符号化する）。Codex は一つの app-server を複数のスレッドで使い回すため環境変数からはスレッドが決まらず、行を押したときに T3 Code の状態の DB（`userdata/statev2.sqlite`、非公開の表の形）を読み取り専用で開き、Codex の会話の id を持つスレッドを引く。
  - T3 Code が `delegate_task` などで作成した子のスレッドは、`T3CODE_THREAD_ID` が UUID ではなく `thread:delegated-task:…` や `thread:subagent:…` の形になる（非公開仕様）。子を任せた親のスレッドの行が作業中を示すため、Claude Code と agy では、この形の id を持つ会話の行を作成しない。Codex の子は rollout の `thread_source` が `subagent` であるため、元から除外される。
  - T3 Code がターンの裏で会話を圧縮する設定では、Claude Code の会話を複製して複製のほうを圧縮し、次のプロンプトから複製へ乗り換えるため、同じスレッドのまま `session_id` が変わる（T3 Code 0.1.18 で確認、非公開仕様）。`UserPromptSubmit` のときに会話ログの最初の行の `forkedFrom.sessionId` を読み、それが同じ `t3_thread` の行を指していれば、`started_at` を引き継いで元の行を削除する。スレッドの中から起動した別の `claude` も同じ `T3CODE_THREAD_ID` を引き継ぐため、スレッドの一致だけでは判定しない。

### クリックの透過

クリック透過中はマウス移動イベントも届かなくなるため、UI がクリック受付領域（パネル・吹き出しの矩形＋立ち絵アルファから作成した横 40 マス格子、小春は 40×60）を Rust 側へ送信し、Rust 側がカーソル位置を定期ポーリングして透過状態を切り替える。

- ポーリング周期: ウィンドウ上 40ms / ウィンドウ外 150ms / トレイ非表示中 500ms（再表示監視のみ）。立ち絵ホバー判定も同時に UI へ通知する。
