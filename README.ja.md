# marimo

[English](README.md) | 日本語

marimo は、AI コーディングエージェントの作業状況をセッションごとに表示するデスクトップウィジェットである。Claude Code、Codex、Hermes Agent、OpenCode、Antigravity の 5 ツールに対応する。

複数のエージェントに並行して作業を依頼した場合、個々のウィンドウを開かずに、どの作業が完了し、どの作業が承認待ちであるかを把握できるようにした。画面の隅に表示した立ち絵の表情と吹き出しで作業状況を示し、その横のパネルに各セッションのコンテキスト使用率とアカウントの利用制限を表示する。

<p align="center">
  <img src="docs/images/screenshot-detail.png" width="509" alt="marimo の画面。立ち絵の頭の上に承認待ちを知らせる吹き出しが出て、左のパネルに四つのセッションと利用制限が並んでいる">
</p>

上図では、`gaussian-scan` がコマンドの実行許可を待っているため、立ち絵が手を振り、吹き出しで通知している。

- セッションの状態を色で区別する（橙は承認待ち、青は作業中、緑は完了）。作業中のセッションは 1 段で表示する。
- 最下段のバーはアカウント全体の 5 時間・7 日間の利用枠を示す。右端の歯車アイコンから設定ウィンドウを開く。
- コンテキスト使用率と利用制限の数値は、各バーにマウスを合わせると表示される。

> [!NOTE]
> marimo は有志が開発した非公式ツールであり、Anthropic をはじめ対応ツールの開発元とは一切関係がない。Claude および Claude Code は Anthropic の商標である。Codex、ChatGPT、Hermes Agent、OpenCode、Antigravity、Gemini などの製品名は、各社の商標または登録商標である場合がある。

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

marimo のウィンドウは 3 つの要素で構成される。

<p align="center">
  <img src="docs/images/expressions.jpg" width="640" alt="既定のキャラクターの表情の一覧。待機、作業中の九種類、承認待ち、完了、エラー、待機中の九つの仕草">
</p>

- 立ち絵の表情は、使用中のツールと作業状況に応じて切り替わる（[立ち絵の表情](docs/usage.ja.md#立ち絵の表情)）。
- 承認待ち・完了・エラーの際には、立ち絵の上の吹き出しにリポジトリ名と通知内容を表示する。
- パネルには待機中以外のセッションを 1 行ずつ並べる。状態の色、ツールアイコン、リポジトリ名とチャットタイトル、コンテキスト使用率、作業の要約、最終更新からの経過時間を表示する（[パネルの見方](docs/usage.ja.md#パネルの見方)）。

標準キャラクターとして小春（こはる）と、Claude Code マスコットの Clawd の 2 体を用意している（[設定](docs/usage.ja.md#設定)）。

### 状態の種類と優先度

セッションの状態は以下の 5 種類である。複数のセッションがある場合、最も優先度の高い状態に応じて立ち絵の表情が決まる。

| 優先度 | 状態 | 意味 |
| :---: | --- | --- |
| 1 | 承認待ち | ユーザーの操作・許可を待っている |
| 2 | エラー | 応答が途中で失敗した |
| 3 | 作業中 | 思考中、ツール実行中、またはサブエージェント実行中 |
| 4 | 完了 | 応答が終わり、実行中のサブエージェントもない |
| 5 | 待機 | 何も実行していない |

完了・エラーの表示は既読にするまで維持され、既読にすると自動的に折りたたまれる（[完了とエラーの既読](docs/usage.ja.md#完了とエラーの既読)）。
各イベントと状態の対応は[状態の決め方](docs/development.ja.md#状態の決め方)を参照。

## 対応しているツール

すべてのツールで共通のコマンド `marimo-hook` が状態を受け取る。ツールごとの対応内容は以下のとおりである。

| 項目 | Claude Code | Codex | Hermes Agent | OpenCode | Antigravity |
| --- | --- | --- | --- | --- | --- |
| 連携の仕組み | フック + statusLine | フック | シェルフック | プラグイン | フック |
| タイトル | セッションタイトル | セッションタイトル | Discord チャンネル名 / `DM` | セッションタイトル | セッションタイトル（CLI 非対応） |
| コンテキスト使用率 | `%`<sup>*1</sup> | `%` | `%`（上限不明時はトークン数） | `%`（上限不明時はトークン数） | トークン数 |
| 承認待ち表示 | 対応 | 対応 | 対応 | 対応 | 対応 |
| 利用制限 | 5 時間 / 7 日 | Codex が返すウィンドウ | 非表示 | 非表示 | 5 時間 / 7 日 |
| クリック時の移動先 | ターミナル / デスクトップアプリの会話 | ターミナル / デスクトップアプリの会話 | Discord チャンネル | ターミナル | ターミナル / デスクトップアプリの会話 |
| サブエージェント | メインの作業として表示 | メインの作業として表示 | 親の会話のみ表示 | メインの作業として表示 | メインの作業として表示 |

<sup>*1</sup> Claude Code デスクトップアプリの Code タブと T3 Code では、最初にツールを使用するまで（古い Claude Code では常に）トークン数で表示される。

<details>
<summary>フックと statusLine について</summary>

- フック: 特定のイベントが発生した際にツールが呼び出す外部コマンドである。
- statusLine: Claude Code CLI が画面下部の 1 行を描画するために呼び出す外部コマンドである。marimo はここからコンテキスト使用率と利用制限を取得する。

</details>

アイコンによるツール判別は[パネルの見方](docs/usage.ja.md#パネルの見方)、クリック時の移動先は[セッションへ移動する](docs/usage.ja.md#セッションへ移動する)、利用制限の詳細は[利用制限の表示](docs/usage.ja.md#利用制限の表示)を参照。

## 動作環境

- OS: macOS で動作確認済。Windows 11 でも大半の機能を確認済（Linux は未確認）。
- 言語: 日本語・英語に対応。既定では OS の言語に従い、設定ウィンドウから切り替える（[言語](docs/usage.ja.md#言語)）。
- Claude Code: 2.1.139 以降が必要である（marimo がフックの登録に exec form を使用するため）。
- OpenCode: v2 のターミナルセッションのみ対応する。

各ツール・環境ごとの確認状況は[動作確認の状況](docs/development.ja.md#動作確認の状況)を参照。

## インストール

初回導入は 1〜3 の手順で行う。以降のバージョン更新は 4 のスクリプトまたは設定ウィンドウから行う。コマンドはいずれもリポジトリ直下で実行する。

### 1. ビルドする

リポジトリを clone し、ローカルでビルドする。必要なツールとバージョンは[必要なもの](docs/development.ja.md#必要なもの)を参照。

まず、各ツールから呼ばれる `marimo-hook` をビルドする。

```bash
cargo build --release -p marimo-hook
```

次に、UI の依存関係をインストールし、Tauri でアプリ本体をビルドする（`npm run tauri -- build` が UI と Rust 側をまとめてビルドする）。

```bash
cd app
npm install
npm run tauri -- build
cd ..
```

### 2. 各ツールに登録する

`marimo-hook install` は、以下のツールを自動検出して登録する。

- Claude Code: フックと statusLine を登録
- Codex: Codex の設定フォルダがあればフックを登録
- OpenCode: OpenCode の設定フォルダがあればプラグインを配置
- Antigravity: `~/.gemini/config` があればフックを登録

まず `--dry-run` を付けて実行し、ファイルを書き換えずに変更内容を確認する。

```bash
./target/release/marimo-hook install --dry-run
```

問題がなければ `--dry-run` を外して実行する。書き換え前に設定ファイルのバックアップが自動で作成される（[フックと statusLine の登録](docs/development.ja.md#フックと-statusline-の登録)）。

```bash
./target/release/marimo-hook install
```

> [!IMPORTANT]
> 登録後は以下の作業を行う。
> - 起動中の各ツールを再起動する
> - Codex: Codex CLI で `/hooks` を実行し、marimo のフックを信頼する
> - Hermes Agent: `install` の対象外であるため、[Hermes のフック](docs/development.ja.md#hermes-のフック)に従って手動で登録する

### 3. アプリを起動する

- macOS: `marimo.app` を `/Applications` にコピーして起動する。初回起動時に「開けません」と警告が表示された場合は、[ad-hoc 署名について](docs/development.ja.md#ad-hoc-署名について)を参照。

  ```bash
  cp -R target/release/bundle/macos/marimo.app /Applications/
  open /Applications/marimo.app
  ```

- Windows: `target\release\bundle\nsis\marimo_<バージョン>_x64-setup.exe` を実行する。`%LOCALAPPDATA%\marimo\marimo.exe` にインストールされ、スタートメニューにショートカットが作成される。

起動すると画面右下に立ち絵が現れ、macOS のメニューバー（Windows では通知領域）にアイコンが表示される。ログイン時に自動起動する場合は、右クリックメニューの「設定…」から「ログイン時に起動」をオンにする（[起動と終了](docs/usage.ja.md#起動と終了)）。

### 4. アップデートする

バージョン更新には、`cp` による手動上書きではなく更新スクリプトを使用する。GitHub Actions がビルドした最新の正式リリースを取得して本アプリを入れ替える（設定ウィンドウの「更新」からも同じ操作を行える）。

- macOS:

  ```bash
  tools/update.sh
  ```

- Windows（PowerShell 7）:

  ```powershell
  pwsh -ExecutionPolicy Bypass -File .\tools\update.ps1
  ```

プレリリースや `main` の最新ビルドを導入するオプションと失敗時の挙動は[アップデート](docs/usage.ja.md#アップデート)を参照。削除する手順は[アンインストール](docs/usage.ja.md#アンインストール)に記載する。

## 不具合の報告と貢献

不具合の報告や改善の提案は GitHub の Issue で受け付ける。以下の情報を添えると調査しやすい。

- 再現手順
- OS（macOS / Windows）とバージョン
- 発生したツール（Claude Code / Codex / Hermes Agent / OpenCode / Antigravity）とバージョン
- ターミナルとデスクトップアプリのどちらを使用しているか

> [!CAUTION]
> - 状態ファイルや会話ログを添付する際は、個人情報や機密情報が含まれていないかを事前に確認する。
> - `settings.json` の書き換え、OpenCode プラグインの配置、会話ログの読み取りなどセキュリティに関わる問題は、公開 Issue ではなく GitHub Security Advisories から非公開で報告する。

プルリクエストを送る際は、[テストと検査](docs/development.ja.md#テストと検査)のコマンドがすべて通ることを確認し、挙動を変更する修正にはテストを追加する。

## ライセンス

- コード: [MIT License](LICENSE-MIT) または [Apache License 2.0](LICENSE-APACHE) のデュアルライセンス（いずれかを選択可能）。
- 画像・セリフ: [クリエイティブ・コモンズ 表示 4.0 国際ライセンス（CC BY 4.0）](https://creativecommons.org/licenses/by/4.0/deed.ja)（対象: `assets/character/clawd/` を除く `assets/`、`art/`、`docs/images/`、`app/src-tauri/icons/`、`app/src-tauri/shipped-dialogue/`。詳細は [LICENSE-ASSETS](LICENSE-ASSETS)）。

<details>
<summary>各アセットの生成元と権利表記</summary>

- 小春の立ち絵: OpenAI の画像生成モデルで作成した画像を元に、`tools/character/build.py` で表情差分の合成と背景除去を行っている。
- Clawd のドット絵（`assets/character/clawd/`）: Anthropic の Claude Code マスコットを描いた非公式ファンアートである（起動時ロゴの形に合わせて `tools/character/clawd.py` で描画）。このフォルダは CC BY 4.0 の対象外である。marimo は Anthropic の意匠・商標に関する権利を付与せず、Anthropic による承認や提携を意味するものでもない。
- アプリアイコン・トレイアイコン: メニューバー／通知領域アイコンは `tools/tray_icon.py`、アプリアイコンは `tools/app_icon.py` で描画した marimo 独自のまりものイラストである。

</details>
