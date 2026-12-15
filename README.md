# marimo

English | [日本語](README.ja.md)

**marimo** is a desktop widget that shows the status of your AI coding agent sessions right on your screen.  
It currently supports five tools: **Claude Code**, **Codex**, **Hermes Agent**, **OpenCode**, and **Antigravity**.

A character in the corner of your screen uses facial expressions and speech bubbles to let you know when a session is working, waiting for approval, or finished. The panel beside it displays each session's context usage along with your account usage limits—so you can track progress while doing other work without switching windows.

<p align="center">
  <img src="docs/images/screenshot-detail.png" width="509" alt="The marimo window. A speech bubble above the character announces a session waiting for approval, and the panel on the left lists four sessions and the usage limits">
</p>

In the screenshot above, `gaussian-scan` is waiting for permission to run a command, so the character waves and calls it out in a speech bubble.

- **Session list**: Rows are color-coded by state (orange = waiting, blue = working, green = done). Working sessions take a compact single line.
- **Usage limits bar (bottom)**: Shows account-wide 5-hour and 7-day usage limits. Click the gear icon on the right to open Settings.
- **Exact numbers**: Hover over any context usage or usage limit bar to view exact values.

> [!NOTE]
> - The screenshot shows the Japanese UI; marimo also includes a full English interface (see [Requirements](#requirements)).
> - marimo is an unofficial, volunteer-made tool and is not affiliated with or endorsed by Anthropic or any other tool vendor. Claude and Claude Code are trademarks of Anthropic. Codex, ChatGPT, Hermes Agent, OpenCode, Antigravity, Gemini, and other product names may be trademarks or registered trademarks of their respective owners.

## Documentation

| Document | What it covers |
| --- | --- |
| [Using marimo](docs/usage.md) | Starting and quitting, settings, reading the panel, jumping to sessions, expressions, usage limits, updating, troubleshooting, uninstalling |
| [Customizing marimo](docs/customize.md) | Editing dialogue, creating your own character, rebuilding assets |
| [Developing marimo](docs/development.md) | Building from source, what `install` modifies, files and data, privacy, tests and CI, testing status, architecture |

## Contents

- [What marimo shows](#what-marimo-shows)
- [Supported tools](#supported-tools)
- [Requirements](#requirements)
- [Installation](#installation)
- [Reporting bugs and contributing](#reporting-bugs-and-contributing)
- [License](#license)

## What marimo shows

### Character, speech bubble, and panel

The marimo window consists of three parts:

<p align="center">
  <img src="docs/images/expressions.jpg" width="640" alt="The default character's expressions: idle, nine working expressions, waiting, done, error, and nine idle gestures">
</p>

- **Character**: Shows the overall state at a glance, changing expressions based on activity and the tool in use (see [Character expressions](docs/usage.md#character-expressions)).
- **Speech bubble**: Appears above the character when a session is waiting, done, or hits an error, briefly naming the repository and what happened.
- **Panel**: Lists every non-idle session, one per row, showing the status color, tool icon, repository name and chat title, context usage, a short activity summary, and time since the last update (see [Reading the panel](docs/usage.md#reading-the-panel)).

Two built-in characters are included: **Koharu** and **Clawd** (the Claude Code mascot). Switch between them in [Settings](docs/usage.md#settings).

### States and priority

marimo classifies every session into five states. When multiple sessions are active, the character displays the **highest-priority** state (top of the table):

| Priority | State | Meaning |
| :---: | --- | --- |
| 1 | **Waiting** | The agent is waiting for your input or approval |
| 2 | **Error** | The response failed partway |
| 3 | **Working** | The agent is thinking, running a tool, or running a subagent |
| 4 | **Done** | The response finished and no subagent is running |
| 5 | **Idle** | Nothing is running |

- **Marking Done/Error as read**: Unread Done and Error sessions stay visible until you mark them as read, after which they collapse automatically (see [Marking Done and Error as read](docs/usage.md#marking-done-and-error-as-read)).
- **Event mapping**: See [How states are decided](docs/development.md#how-states-are-decided) for which events trigger each state.

## Supported tools

All five tools report state through the same `marimo-hook` command. Here is what each tool supports:

| Feature | Claude Code | Codex | Hermes Agent | OpenCode | Antigravity |
| --- | --- | --- | --- | --- | --- |
| Integration | Hooks + statusLine | Hooks | Shell hooks | Plugin | Hooks |
| Title | Session title | Session title | Discord channel name or `DM` | Session title | Session title (not in CLI) |
| Context usage | `%`<sup>*1</sup> | `%` | `%` (tokens if limit unknown) | `%` (tokens if limit unknown) | Token count |
| Waiting state | Yes | Yes | Yes | Yes | Yes |
| Usage limits | 5-hour / 7-day | Windows reported by Codex | Not shown | Not shown | 5-hour / 7-day |
| Click to jump | Terminal or desktop app conversation | Terminal or desktop app conversation | Discord channel | Terminal | Terminal or desktop app conversation |
| Subagents | Shown in main session | Shown in main session | Only the parent session is shown | Shown in main session | Shown in main session |

<sup>*1</sup> In the Claude desktop app's Code tab and T3 Code, context usage is shown as a token count until the first tool use (and always on older Claude Code versions).

<details>
<summary>What are hooks and statusLine?</summary>

- **Hooks**: External commands invoked by a tool when specific events occur.
- **statusLine**: An external command called by the Claude Code CLI to render the bottom status line. marimo reads context usage and usage limits from its input.

</details>

See [Reading the panel](docs/usage.md#reading-the-panel) for tool icons, [Jumping to a session](docs/usage.md#jumping-to-a-session) for click behavior, and [Usage limits](docs/usage.md#usage-limits) for quota details.

## Requirements

- **OS**: Tested on macOS; most features are also tested on Windows 11 (Linux is untested).
- **Language**: English and Japanese. Follows your OS language by default, and can be switched anytime in Settings (see [Language](docs/usage.md#language)).
- **Claude Code**: **2.1.139 or later** is required (marimo registers hooks using the exec form introduced in this version).
- **OpenCode**: Only **v2** terminal sessions are supported.

See [Testing status](docs/development.md#testing-status) for detailed per-tool compatibility notes.

## Installation

Follow steps **1–3** for your first installation. For future updates, use step **4** or the in-app **Updates** section. Run all commands from the repository root.

### 1. Build

Clone the repository and build from source. Check [Prerequisites](docs/development.md#prerequisites) for required tool versions.

First, build `marimo-hook`, the command called by each tool:

```bash
cargo build --release -p marimo-hook
```

Next, install UI dependencies and bundle the desktop app with Tauri (`npm run tauri -- build` builds both the UI and the Rust backend):

```bash
cd app
npm install
npm run tauri -- build
cd ..
```

### 2. Register with each tool

`marimo-hook install` automatically detects and registers installed tools:

- **Claude Code**: Registers hooks and statusLine
- **Codex**: Registers hooks if the Codex config folder exists
- **OpenCode**: Installs the plugin if the OpenCode config folder exists
- **Antigravity**: Registers hooks if `~/.gemini/config` exists

Preview the changes first with `--dry-run` (no files are modified):

```bash
./target/release/marimo-hook install --dry-run
```

If everything looks good, run without `--dry-run`. Existing settings files are backed up automatically before editing (see [Registering hooks and statusLine](docs/development.md#registering-hooks-and-statusline)):

```bash
./target/release/marimo-hook install
```

> [!IMPORTANT]
> After installation:
> - Restart any tools that are already running.
> - **Codex**: Run `/hooks` in the Codex CLI to trust marimo's hooks.
> - **Hermes Agent**: Not handled by `install`—register manually by following [Hermes hooks](docs/development.md#hermes-hooks).

### 3. Launch the app

- **macOS**: Copy `marimo.app` to `/Applications` and launch it. If macOS warns that the app cannot be opened on first launch, see [About the ad-hoc signature](docs/development.md#about-the-ad-hoc-signature).

  ```bash
  cp -R target/release/bundle/macos/marimo.app /Applications/
  open /Applications/marimo.app
  ```

- **Windows**: Run `target\release\bundle\nsis\marimo_<version>_x64-setup.exe`. This installs the app to `%LOCALAPPDATA%\marimo\marimo.exe` and adds a Start menu shortcut.

Once launched, the character appears in the lower-right corner of your screen, with an icon in the macOS menu bar or Windows notification area. To launch automatically at login, open **Settings…** from the right-click menu and enable **Launch at login** (see [Starting and quitting](docs/usage.md#starting-and-quitting)).

### 4. Update

Use the update script instead of manually overwriting the app with `cp`. It downloads the latest stable release built by GitHub Actions and replaces the app cleanly (you can also update from **Updates** in the settings window).

- **macOS**:

  ```bash
  tools/update.sh
  ```

- **Windows (PowerShell 7)**:

  ```powershell
  pwsh -ExecutionPolicy Bypass -File .\tools\update.ps1
  ```

See [Updating](docs/usage.md#updating) for options (prereleases, latest `main` builds, failure handling) and [Uninstalling](docs/usage.md#uninstalling) to remove marimo.

## Reporting bugs and contributing

Please report bugs or suggest improvements via GitHub Issues. Including the following helps us investigate faster:

- Steps to reproduce
- Your OS (macOS or Windows) and version
- Which tool (Claude Code, Codex, Hermes Agent, OpenCode, or Antigravity) and version you used
- Whether you were using the terminal or the desktop app

> [!CAUTION]
> - Before attaching state files or conversation logs, make sure they contain no personal or sensitive information.
> - Report **security issues** (such as modifying `settings.json`, placing the OpenCode plugin, or reading conversation logs) privately via **GitHub Security Advisories** rather than in a public issue.

Before opening a pull request, make sure all commands in [Tests and checks](docs/development.md#tests-and-checks) pass, and include tests for any behavior changes.

## License

- **Code**: Dual-licensed under your choice of the [MIT License](LICENSE-MIT) or [Apache License 2.0](LICENSE-APACHE).
- **Images and dialogue**: Published under [Creative Commons Attribution 4.0 International (CC BY 4.0)](https://creativecommons.org/licenses/by/4.0/) (covers `assets/` except `assets/character/clawd/`, plus `art/`, `docs/images/`, `app/src-tauri/icons/`, and `app/src-tauri/shipped-dialogue/`. See [LICENSE-ASSETS](LICENSE-ASSETS)).

<details>
<summary>Asset origins and attributions</summary>

- **Koharu artwork**: Based on images created with an OpenAI image generation model; `tools/character/build.py` composites expression variants and removes backgrounds.
- **Clawd pixel art (`assets/character/clawd/`)**: Unofficial fan art of Anthropic's Claude Code mascot, drawn by `tools/character/clawd.py` following the startup logo shape. Not covered by CC BY 4.0. marimo grants no rights to Anthropic's designs or trademarks, and this artwork does not imply endorsement or affiliation.
- **App and tray icons**: Original marimo ball illustrations drawn by `tools/tray_icon.py` (menu bar / notification area) and `tools/app_icon.py` (app icon).

</details>
