# marimo

[English](README.md) | 日本語

**marimo** は、AI コーディングエージェントのセッション状況を画面上で知らせてくれるデスクトップウィジェットです。  
**Claude Code** / **Codex** / **Hermes Agent** / **OpenCode** / **Antigravity** の 5 ツールに対応しています。

画面の隅に立つキャラクターが、表情と吹き出しで「作業中」「承認待ち」「完了」などを伝えます。横のパネルでは、各セッションのコンテキスト使用率やアカウントの利用制限も確認できるため、別の作業をしながらでもエージェントのウィンドウを開かずに進捗を把握できます。

<p align="center">
  <img src="docs/images/screenshot-detail.png" width="509" alt="marimo の画面。立ち絵の頭の上に承認待ちを知らせる吹き出しが出て、左のパネルに四つのセッションと利用制限が並んでいる">
</p>

上の画面では、`gaussian-scan` がコマンドの実行許可を待っているため、立ち絵が手を振り吹き出しで知らせています。

- **セッション一覧**: 状態ごとに色分けされます（橙＝承認待ち、青＝作業中、緑＝完了）。作業中のセッションはコンパクトに 1 段表示です。
- **利用制限バー（最下段）**: アカウント全体の 5 時間・7 日間の利用枠を表示します。右端の歯車アイコンから設定ウィンドウを開けます。
- **数値の詳細**: コンテキスト使用率や利用制限のバーにマウスを載せると、具体的な数値が表示されます。

> [!NOTE]
> marimo は有志が開発した非公式ツールであり、Anthropic をはじめ対応ツールの開発元とは一切関係ありません。Claude および Claude Code は Anthropic の商標です。Codex、ChatGPT、Hermes Agent、OpenCode、Antigravity、Gemini などの製品名は、各社の商標または登録商標である場合があります。

## ドキュメント

| 文書 | 内容 |
| --- | --- |
| [marimo の使い方](docs/usage.ja.md) | 起動・終了、設定、パネルの見方、セッションへの移動、表情、利用制限、アップデート、トラブルシューティング、アンインストール |
| [表示を変更する](docs/customize.ja.md) | セリフの変更、オリジナルキャラクターの作成、素材の再生成 |
| [marimo の開発](docs/development.ja.md) | ビルド、`install` の動作、保存ファイル、プライバシー、テスト・CI、動作確認状況、内部の仕組み |

## 目次

- [marimo でできること](#marimo-でできること)
- [対応しているツール](#対応しているツール)
- [動作環境](#動作環境)
- [インストール](#インストール)
- [不具合の報告と貢献](#不具合の報告と貢献)
- [ライセンス](#ライセンス)

## marimo でできること

### 立ち絵・吹き出し・パネル

marimo のウィンドウは、3 つの要素で構成されます。

<p align="center">
  <img src="docs/images/expressions.jpg" width="640" alt="既定のキャラクターの表情の一覧。待機、作業中の九種類、承認待ち、完了、エラー、待機中の九つの仕草">
</p>

- **立ち絵**: 全体の状態をひと目で伝えます。使用中のツールや状況に合わせて表情が変化します（[立ち絵の表情](docs/usage.ja.md#立ち絵の表情)）。
- **吹き出し**: 承認待ち・完了・エラーのときに立ち絵の上に現れ、「どのリポジトリで何が起きたか」を短く知らせます。
- **パネル**: 待機中以外のセッションを 1 行ずつ並べます。状態の色、ツールアイコン、リポジトリ名・チャットタイトル、コンテキスト使用率、作業の要約、最終更新からの経過時間を確認できます（[パネルの見方](docs/usage.ja.md#パネルの見方)）。

標準キャラクターとして **小春（こはる）** と、Claude Code マスコットの **Clawd** の 2 体を用意しています（[設定](docs/usage.ja.md#設定)）。

### 状態の種類と優先度

marimo は各セッションを次の 5 つの状態に分類します。複数セッションが動いている場合、立ち絵には**表の上にある（優先度の高い）状態**が表示されます。

| 優先度 | 状態 | 意味 |
| :---: | --- | --- |
| 1 | **承認待ち** | ユーザーの操作・許可を待っている |
| 2 | **エラー** | 応答が途中で失敗した |
| 3 | **作業中** | 思考中、ツール実行中、またはサブエージェント実行中 |
| 4 | **完了** | 応答が終わり、実行中のサブエージェントもない |
| 5 | **待機** | 何も実行していない |

- **完了・エラーの既読**: 未読のあいだは表示され続け、既読にすると自動的に折りたたまれます（[完了とエラーの既読](docs/usage.ja.md#完了とエラーの既読)）。
- **イベントとの対応**: どのイベントでどの状態になるかは、[状態の決め方](docs/development.ja.md#状態の決め方)にまとめています。

## 対応しているツール

すべてのツールで共通のコマンド `marimo-hook` が状態を受け取ります。ツールごとの対応内容は以下のとおりです。

| 項目 | Claude Code | Codex | Hermes Agent | OpenCode | Antigravity |
| --- | --- | --- | --- | --- | --- |
| 連携の仕組み | フック + statusLine | フック | シェルフック | プラグイン | フック |
| タイトル | セッションタイトル | セッションタイトル | Discord チャンネル名 / `DM` | セッションタイトル | セッションタイトル（CLI 非対応） |
| コンテキスト使用率 | `%`<sup>*1</sup> | `%` | `%`（上限不明時はトークン数） | `%`（上限不明時はトークン数） | トークン数 |
| 承認待ち表示 | 対応 | 対応 | 対応 | 対応 | 対応 |
| 利用制限 | 5 時間 / 7 日 | Codex が返すウィンドウ | 非表示 | 非表示 | 5 時間 / 7 日 |
| クリック時の移動先 | ターミナル / デスクトップアプリの会話 | ターミナル / デスクトップアプリの会話 | Discord チャンネル | ターミナル | ターミナル / デスクトップアプリの会話 |
| サブエージェント | メインの作業として表示 | メインの作業として表示 | 別の作業として表示 | メインの作業として表示 | メインの作業として表示 |

<sup>*1</sup> Claude Code デスクトップアプリの Code タブと T3 Code では、最初にツールを使うまで（古い Claude Code では常に）トークン数で表示されます。

<details>
<summary>フックと statusLine について</summary>

- **フック**: 特定のイベントが起きたときにツールが呼び出す外部コマンドです。
- **statusLine**: Claude Code CLI が画面下部の 1 行を描画するために呼ぶ外部コマンドです。marimo はここからコンテキスト使用率と利用制限を取得します。

</details>

アイコンでのツール判別は[パネルの見方](docs/usage.ja.md#パネルの見方)、クリック時の移動動作は[セッションへ移動する](docs/usage.ja.md#セッションへ移動する)、利用制限の詳細は[利用制限の表示](docs/usage.ja.md#利用制限の表示)を参照してください。

## 動作環境

- **OS**: macOS で動作確認済み。Windows 11 でも大半の機能を確認済み（Linux は未確認）。
- **言語**: 日本語・英語に対応。既定では OS の言語に従い、設定ウィンドウからいつでも切り替えられます（[言語](docs/usage.ja.md#言語)）。
- **Claude Code**: **2.1.139 以降**が必要です（marimo がフックの登録に exec form を使用するため）。
- **OpenCode**: **v2** のターミナルセッションのみ対応します。

各ツール・環境ごとの詳しい確認状況は[動作確認の状況](docs/development.ja.md#動作確認の状況)を参照してください。

## インストール

初回導入は **1〜3** の手順で行います。以降のバージョン更新は **4** のスクリプトまたは設定ウィンドウから行えます。コマンドはすべてリポジトリ直下で実行してください。

### 1. ビルドする

リポジトリを clone してローカルでビルドします。必要なツールとバージョンは[必要なもの](docs/development.ja.md#必要なもの)を確認してください。

まず、各ツールから呼ばれる `marimo-hook` をビルドします。

```bash
cargo build --release -p marimo-hook
```

次に、UI の依存関係をインストールし、Tauri でアプリ本体をビルドします（`npm run tauri -- build` が UI と Rust 側をまとめてビルドします）。

```bash
cd app
npm install
npm run tauri -- build
cd ..
```

### 2. 各ツールに登録する

`marimo-hook install` は、以下のツールを自動検出して登録します。

- **Claude Code**: フックと statusLine を登録
- **Codex**: Codex の設定フォルダがあればフックを登録
- **OpenCode**: OpenCode の設定フォルダがあればプラグインを配置
- **Antigravity**: `~/.gemini/config` があればフックを登録

まず `--dry-run` を付けて実行し、ファイルを書き換えずに変更内容を確認します。

```bash
./target/release/marimo-hook install --dry-run
```

問題なければ `--dry-run` を外して実行します。書き換え前に設定ファイルのバックアップが自動作成されます（[フックと statusLine の登録](docs/development.ja.md#フックと-statusline-の登録)）。

```bash
./target/release/marimo-hook install
```

> [!IMPORTANT]
> 登録後は次の作業を行ってください。
> - 起動中の各ツールを再起動する
> - **Codex**: Codex CLI で `/hooks` を実行し、marimo のフックを信頼する
> - **Hermes Agent**: `install` の対象外のため、[Hermes のフック](docs/development.ja.md#hermes-のフック)に従って手動登録する

### 3. アプリを起動する

- **macOS**: `marimo.app` を `/Applications` にコピーして起動します。初回起動時に「開けません」と警告が出た場合は、[ad-hoc 署名について](docs/development.ja.md#ad-hoc-署名について)を参照してください。

  ```bash
  cp -R target/release/bundle/macos/marimo.app /Applications/
  open /Applications/marimo.app
  ```

- **Windows**: `target\release\bundle\nsis\marimo_<バージョン>_x64-setup.exe` を実行します。`%LOCALAPPDATA%\marimo\marimo.exe` にインストールされ、スタートメニューにショートカットが作成されます。

起動すると画面右下に立ち絵が現れ、macOS のメニューバー（Windows では通知領域）にアイコンが表示されます。ログイン時に自動起動したい場合は、右クリックメニューの「設定…」から「ログイン時に起動」をオンにしてください（[起動と終了](docs/usage.ja.md#起動と終了)）。

### 4. アップデートする

バージョン更新には、`cp` による手動上書きではなく更新スクリプトを使ってください。GitHub Actions がビルドした最新の正式リリースを取得してアプリを入れ替えます（設定ウィンドウの「更新」からも同じ操作が可能です）。

- **macOS**:

  ```bash
  tools/update.sh
  ```

- **Windows（PowerShell 7）**:

  ```powershell
  pwsh -ExecutionPolicy Bypass -File .\tools\update.ps1
  ```

プレリリースや `main` の最新ビルドを入れるオプション、失敗時の挙動は[アップデート](docs/usage.ja.md#アップデート)を参照してください。削除したいときは[アンインストール](docs/usage.ja.md#アンインストール)を確認してください。

## 不具合の報告と貢献

不具合の報告や改善の提案は GitHub の Issue へお寄せください。次の情報を添えていただけると調査しやすくなります。

- 再現手順
- OS（macOS / Windows）とバージョン
- 発生したツール（Claude Code / Codex / Hermes Agent / OpenCode / Antigravity）とバージョン
- ターミナルとデスクトップアプリのどちらを使っているか

> [!CAUTION]
> - 状態ファイルや会話ログを添付する際は、個人情報や機密情報が含まれていないか必ず確認してください。
> - `settings.json` の書き換え、OpenCode プラグインの配置、会話ログの読み取りなど**セキュリティに関わる問題**は、公開 Issue ではなく **GitHub Security Advisories** から非公開で報告してください。

プルリクエストを送る際は、[テストと検査](docs/development.ja.md#テストと検査)のコマンドがすべて通ることを確認し、挙動を変更する修正にはテストを追加してください。

## ライセンス

- **コード**: [MIT License](LICENSE-MIT) または [Apache License 2.0](LICENSE-APACHE) のデュアルライセンス（好きな方を選択できます）。
- **画像・セリフ**: [クリエイティブ・コモンズ 表示 4.0 国際ライセンス（CC BY 4.0）](https://creativecommons.org/licenses/by/4.0/deed.ja)（対象: `assets/character/clawd/` を除く `assets/`、`art/`、`docs/images/`、`app/src-tauri/icons/`、`app/src-tauri/shipped-dialogue/`。詳細は [LICENSE-ASSETS](LICENSE-ASSETS)）。

<details>
<summary>各アセットの生成元と権利表記</summary>

- **小春の立ち絵**: OpenAI の画像生成モデルで作成した画像を元に、`tools/character/build.py` で表情差分の合成と背景除去を行っています。
- **Clawd のドット絵（`assets/character/clawd/`）**: Anthropic の Claude Code マスコットを描いた非公式ファンアートです（起動時ロゴの形に合わせて `tools/character/clawd.py` で描画）。このフォルダは CC BY 4.0 の対象外です。marimo は Anthropic の意匠・商標に関する権利を付与せず、Anthropic による承認や提携を意味するものでもありません。
- **アプリアイコン・トレイアイコン**: メニューバー／通知領域アイコンは `tools/tray_icon.py`、アプリアイコンは `tools/app_icon.py` で描画した marimo 独自のまりものイラストです。

</details>
