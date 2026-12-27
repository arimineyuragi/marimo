# Developing marimo

English | [日本語](development.ja.md)

Technical reference for building marimo from source, hook registration, data files, privacy, testing/CI, and internal architecture.  
For an overview and user installation steps, see the [README](../README.md).

## Contents

- **Build & registration**: [Building from source](#building-from-source) / [Registering hooks and statusLine](#registering-hooks-and-statusline)
- **Data & safety**: [Files and data](#files-and-data) / [Privacy and security](#privacy-and-security)
- **Workflow & releases**: [Repository layout](#repository-layout) / [Tests and checks](#tests-and-checks) / [Testing status](#testing-status) / [Making a release](#making-a-release) / [Redrawing the icons](#redrawing-the-icons)
- **Architecture**: [How it works](#how-it-works) ([Data flow](#data-flow) / [How states are decided](#how-states-are-decided) / [Failure & interrupt detection](#when-a-process-exits-abnormally) / [Per-tool details](#what-codex-hooks-record))

---

## Building from source

See [1. Build](../README.md#1-build) in the README for build commands. The desktop app is built with Tauri v2.

### Prerequisites

| Tool | Version | Purpose |
| --- | --- | --- |
| Rust (`rustc` / `cargo`) | 1.90+ (`rust-version` in `Cargo.toml`), edition 2024 | Building `marimo-hook` and the desktop app |
| Node.js / npm | 22.12+ (22.x), 24.x, or 26+ (23.x and 25.x are unsupported by Vitest) | Building and testing the UI (Vite / Vitest requirements) |

### Build outputs

`cargo build --release -p marimo-hook` produces `target/release/marimo-hook` (`marimo-hook.exe` on Windows).  
`npm run tauri -- build` runs `npm run build` first (via `beforeBuildCommand`) and writes outputs into `target/` at the repository root:

| OS | Outputs |
| --- | --- |
| macOS | `target/release/bundle/macos/marimo.app` |
| Windows | `target/release/marimo.exe`, NSIS installer `target/release/bundle/nsis/marimo_<ver>_x64-setup.exe`, MSI installer `target/release/bundle/msi/marimo_<ver>_x64_en-US.msi` |

Avoid running `target\release\marimo.exe` for daily use—Windows locks running binaries, blocking rebuilds. The MSI installer installs into Program Files for all users and requires administrator privileges.

### About the ad-hoc signature

`marimo.app` is ad-hoc signed (no Apple Developer certificate or notarization), so macOS may block it on first launch. Control-click `marimo.app` in Finder → **Open**, or click **Open Anyway** in **System Settings → Privacy & Security**.

---

## Registering hooks and statusLine

See [2. Register with each tool](../README.md#2-register-with-each-tool) in the README for registration commands.

### What `install` does

1. **Copies binary**: Copies itself to `~/.marimo/bin/marimo-hook` (`marimo-hook.exe` on Windows). Tool configs point here so deleting or rebuilding `target/` never breaks hooks.  
   On Windows, if a running `marimo-hook.exe` cannot be overwritten, it is renamed to `.marimo-hook.old.<PID>.exe` and cleaned up on the next `install`.
2. **Registers Claude Code hooks**: Adds 16 hook events (5-second timeout) in exec form.  
   Skipped (with a message) if `--settings` is omitted and `~/.claude` (or `CLAUDE_CONFIG_DIR`) does not exist.
3. **Registers Claude Code statusLine**: Wraps any existing statusLine transparently ([How statusLine is wrapped](#how-statusline-is-wrapped)).
4. **Auto-registers other tools**: Processes each tool below only if its settings folder exists (otherwise skipped silently). Hermes Agent requires manual setup ([Hermes hooks](#hermes-hooks)).

| Tool | Detected config folder | Target file |
| --- | --- | --- |
| Codex | `CODEX_HOME` (default: `~/.codex`) | `hooks.json` |
| OpenCode | `$XDG_CONFIG_HOME/opencode` (default: `~/.config/opencode`, all OSes) | `plugins/marimo.js` |
| Antigravity | `~/.gemini/config`, T3 Code's agy profiles (`<T3CODE_HOME>/userdata/providers/antigravity/*/config`; `T3CODE_HOME` defaults to `~/.t3`) | `hooks.json` |

<details>
<summary>Claude Code 16 events and exec-form details</summary>

**Registered events (16)**:  
`SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PermissionRequest`, `PermissionDenied`, `PostToolUse`, `PostToolUseFailure`, `Notification`, `Elicitation`, `ElicitationResult`, `Stop`, `StopFailure`, `SessionEnd`, `MessageDisplay`, `SubagentStart`, `SubagentStop`

**Format (macOS example; Windows uses `\`-separated absolute paths)**:

```json
{
  "type": "command",
  "command": "/Users/user/.marimo/bin/marimo-hook",
  "args": ["hook"],
  "timeout": 5
}
```

- **Exec form** (`args`) launches the binary directly without a shell, avoiding space-quoting pitfalls and shell startup output noise (required Claude Code version: [Requirements](../README.md#requirements)).
- Any hook whose executable filename is `marimo-hook` (`marimo-hook.exe` on Windows) is recognized as marimo's (entries with leading commands or variable assignments are treated as user-owned and left alone).
- Legacy shell-form hooks or entries pointing to another `marimo-hook` path are consolidated into a single exec-form hook pointing to the current path.

</details>

### How statusLine is wrapped

- **None configured**: Registers `marimo-hook statusline`.
- **Existing command statusLine**: Wraps as `marimo-hook statusline -- sh -c '<original>'`, forwarding stdin, stdout, and exit code unchanged (non-command statusLines are untouched).
- **Unwrapping & normalization**: Re-wraps cleanly if previously wrapped by another path or double-wrapped (`uninstall` restores the original command).

<details>
<summary>Windows statusLine shell-compatibility rules</summary>

On Windows, Claude Code runs statusLine in Git Bash if present, else PowerShell—two shells with conflicting quoting rules. marimo therefore writes only unquoted forms interpreted identically by both:

- `marimo-hook` is written as `~/.marimo/bin/marimo-hook.exe statusline` under the home directory, or a `/`-separated absolute path otherwise (skipped if spaces or unsafe characters prevent this).
- An existing statusLine is wrapped only if it is space-separated words free of quotes, symbols (`$`, `|`, `;`, `\`, etc.), and `~`-prefixed words (e.g., `bash C:/Users/user/.claude/statusline.sh`), appended directly without `sh -c`. If a `~` path blocks wrapping, expand `~` to `C:/Users/user` and re-run `install`.
- When the wrapped command starts with a bare name like `bash`, `marimo-hook` searches `PATH` in order rather than Rust's default lookup (which finds WSL's `System32\bash.exe` first).

</details>

### How existing settings are preserved

`install` and `uninstall` follow strict safety rules for `settings.json` and Codex/Antigravity `hooks.json`:

- **Backups**: Creates `<file>.marimo-backup-<UTC YYYYMMDD-HHMMSS>` (appending `-1`, etc. on collision) before editing (omitted when creating a new file).
- **Non-destructive**: Preserves unrelated keys, key order, and file permissions (for `settings.json`); follows symlinks to update targets in place.
- **Idempotent**: Prints "nothing changed" without touching files or backups when already up to date (after a rebuild, only `~/.marimo/bin/marimo-hook` is updated; update scripts invoke this too).
- **Per-tool isolation**: If one file is malformed JSON, reports the reason, continues processing remaining tools, and exits non-zero at the end.
- **Safe `--dry-run`**: Prints only the diff of hooks/statusLine—never dumps full settings files that may contain tokens under `env`.

### Subcommands and settings file location

- **Subcommands (9)**: `install` and `uninstall` are user-facing; `hook`, `codex-hook`, `hermes-hook`, `opencode-hook`, `antigravity-hook`, `statusline`, and `record` are called by tools or used for debugging. Use `help` / `--help` / `-h` for usage.
- **Unknown subcommands**: Exits non-zero with usage in a terminal; exits 0 with a one-line error when called as a hook (non-TTY) so tools are never disrupted.
- **Custom path**: Pass `--settings <path>` to target a specific Claude Code `settings.json` (defaults to `CLAUDE_CONFIG_DIR/settings.json` or `~/.claude/settings.json`).

### Codex hooks

Registers 10 events in `hooks.json` (5-second timeout):  
`SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PermissionRequest`, `PostToolUse`, `Stop`, `Interrupt`, `SessionEnd`, `SubagentStart`, `SubagentStop`

```json
{
  "type": "command",
  "command": "/Users/user/.marimo/bin/marimo-hook codex-hook",
  "timeout": 5
}
```

- Codex has no exec form and runs hooks via shell (single-quoted on macOS as needed; on Windows, registered only if the `\`-separated path has no spaces or shell-sensitive symbols).
- **Trust required**: Review and trust marimo's hooks via `/hooks` in the Codex CLI (marimo never edits `config.toml`). Re-running `install` with the same binary path requires no re-trust.

### Hermes hooks

Because Hermes's `config.yaml` contains comments and user hooks under the same `hooks` key, `install`/`uninstall` do not touch it. Set it up manually:

1. Add the 12 events below to `config.yaml` in your Hermes folder (`HERMES_HOME`, or `%LOCALAPPDATA%\hermes` on Windows / `~/.hermes` elsewhere). Quote paths containing spaces with double quotes, and omit `fail_closed`:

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

   If an event already has hooks, append an entry instead of using `*marimo`.
2. Launch `hermes` in a terminal to approve each event/command pair (or `hermes --accept-hooks` to approve all; check with `hermes hooks list`). Unapproved hooks are skipped by the gateway.
3. Restart the Hermes gateway.

To remove, delete the entries from `config.yaml` and run `hermes hooks revoke '<command string>'`.

### OpenCode plugin

OpenCode v2 auto-loads JS files in `<config>/plugins/`, so `install` writes `plugins/marimo.js` without modifying `opencode.jsonc` (generated from `crates/marimo-hook/src/opencode_plugin.js` with the `marimo-hook` path embedded as a JSON string, launched without a shell).

- Managed files are identified by `// marimo-opencode-plugin` on line 1; files without that marker are never touched.
- Skips unchanged files, restores manual edits on next `install`, follows symlinks, and updates atomically without backups.
- Prints a reminder to restart OpenCode and its background service (`opencode service restart`) when created or removed.

### Antigravity hooks

Writes a single top-level `marimo` entry in `~/.gemini/config/hooks.json` without touching other entries.

T3 Code starts agy as `agy acp --gemini-dir <profile>` and links only `AGENTS.md`, `GEMINI.md`, `config/skills.json`, `config/mcp_config.json`, and the skill folders into that profile, so `~/.gemini/config/hooks.json` is never read (confirmed in T3 Code 0.1.16's code). `install` therefore writes the same `marimo` entry into `hooks.json` of every profile that has a `config/` folder. A profile created after `install` has no hooks until you run `install` again. A profile `hooks.json` that is a symlink is left alone, since T3 Code may manage it. T3 Code stops using Antigravity text generation for a profile that has hooks or MCP configuration.

 Because agy blocks on hooks, only the 4 events needed for state tracking are registered (10-second timeout), passing the event name as an argument:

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
<summary>Antigravity registration details</summary>

- agy passes `command` to `sh -c` on Unix and `cmd /c` on Windows, so the same quoting and Windows path restrictions as Codex apply.
- Any entry whose handlers all invoke `marimo-hook` `antigravity-hook` is treated as marimo's and migrated to the new `marimo` entry regardless of old name or path.
- If a non-marimo entry named `marimo` exists, `install` aborts with an error without modifying the file.
- Prompts to restart the agy CLI and Gemini desktop app after updates (the Gemini desktop app's Hub has also been observed reloading hooks without restarting).

</details>

### What `uninstall` does

Supports `--dry-run` and `--settings <path>`, creates backups, and removes only marimo-managed entries (including legacy shell-form or alternate-path hooks), leaving other hooks intact and pruning empty groups/events.

| Tool | What is removed / restored |
| --- | --- |
| Claude Code | Removes marimo hooks; deletes marimo-only statusLine or unwraps back to the original command |
| Codex | Removes marimo hooks from `hooks.json` |
| OpenCode | Deletes marimo-managed `plugins/marimo.js` (keeps `plugins/`) |
| Antigravity | Removes the `marimo` entry from `hooks.json` |
| Hermes Agent | Not handled (remove manually per [Hermes hooks](#hermes-hooks)) |

---

## Files and data

All marimo data lives in `~/.marimo` (or `$MARIMO_HOME` if set).

> [!NOTE]
> `MARIMO_HOME` is intended for isolated development testing; both hooks and the app must see the same value (login launch does not pass `MARIMO_HOME`, so it reads `~/.marimo`). `CODEX_HOME` overrides `~/.codex`.

### Layout of `~/.marimo`

| Path | Purpose |
| --- | --- |
| `sessions/<session_id>.json` | Claude Code session state |
| `sessions/<tool>-<ID>.json` | Other tool session state (`codex-`, `hermes-`, `opencode-`, `antigravity-`) |
| `rate_limits.json` | Claude Code 5-hour & 7-day usage limits |
| `statusline_responses.json` | Per-session `cost.total_api_duration_ms` and last change time (pruned after 24h unchanged) |
| `codex_rate_limits.json` | Codex usage limits (from rollout or `codex app-server`) |
| `antigravity_rate_limits.json` | Antigravity Gemini usage limits (from `agy -p /usage`) |
| `display.json` | Display and behavior settings (schema below) |
| `window.json` | Saved window position and anchored corner |
| `acknowledged.json` | Read Done/Error trigger records |
| `characters/<ID>/` | User character assets (never created by marimo; served via `marimo-character` URL scheme) |
| `dialogue.json` | User dialogue overrides (unedited legacy defaults renamed to `dialogue.json.unused-default`) |
| `bin/marimo-hook` | Installed hook binary (`marimo-hook.exe` on Windows) |
| `logs/agy-usage.log` | `agy -p /usage` log (overwritten each run) |
| `logs/record-<UTC-date>.jsonl` | Debug log written by `marimo-hook record <label>` (only if registered manually; purged after 7 days) |
| `stats/<UTC-date>.jsonl` | Raw statistics events (`status`, `prompt`, `tool`, `agent`, `compact`; purged after 32 days) |
| `stats/active-days.json` | Per-local-day active milliseconds for the lifetime marimo jar (never deleted; rolled up on Statistics open and every 6h) |
| `.lock` | Lock file preventing concurrent hook write collisions |

<details>
<summary>Session lifecycle, rate-limit files, stats privacy, and atomic writes</summary>

- **Session lifecycle**:
  - `SessionEnd` deletes sessions, except Done/Error sessions are kept unless `reason` is `clear`, `resume`, `logout`, or `prompt_input_exit` (OpenCode `session.deleted` removes Done/Error too).
  - When T3 Code switches a conversation to its compacted copy, the copy's `UserPromptSubmit` deletes the original file ([details](#how-the-launching-app-is-identified)).
  - The app cleans up 24h-stale files, original files of backgrounded conversations, idle sessions whose process exited, and Antigravity sessions (no end hook).
  - Every file carries `provider` (absent = `claude`; unknown providers skipped by older apps) and `host` (turn-driving PID + start time).
  - Tool-specific fields: Claude Code (`transcript_path`), Codex (`source: "codex-rollout"`, `side_chat_title`), Hermes (`source: "hermes-api"`, `turn_id`, `link`), OpenCode (`source: "opencode-step"`), Antigravity (`source: "antigravity-transcript"`, `transcript_path`).
- **Usage limit files**:
  - `rate_limits.json`: Updated on `cost.total_api_duration_ms` increase, or from newer `~/.claude.json` `cachedUsageUtilization` (`updated_at` = `fetchedAtMs`; matches Claude Code 2.1.316).
  - `codex_rate_limits.json`: `windows` (`window_minutes`, `used_percentage`, `resets_at`), `plan_type`, `observed_at` (ms; older values never overwrite), `updated_at` (ms).
  - `antigravity_rate_limits.json`: Converts `remaining_fraction` of `gemini-5h` and `gemini-weekly` buckets from `agy -p /usage --output-format json` (matches agy 1.5.8).
- **Statistics logging**: Never stores prompt text or tool arguments; shell command names are restricted to `COMMANDS` in `crates/marimo-core/src/stats.rs`. Append-only so lock timeouts never lose events; excluded conversations (e.g., programmatic Codex) are not recorded.
- **Atomic writes**: Writes to `.<name>.<PID>.<seq>.tmp` then renames. Stale temp files older than 1 hour are removed at startup and every 10 minutes. Windows retries renames with exponential backoff up to ~0.5s to tolerate transient antivirus locks.

</details>

### `display.json` schema

If the entire file is invalid JSON, marimo falls back to defaults and refuses to save changes until fixed manually so no existing settings are lost.

| Field | Description | Default / invalid fallback |
| --- | --- | --- |
| `language` | `"ja"` or `"en"` (also read by hooks and scripts) | OS language (`"auto"` behaves identically) |
| `stage_scale` | Character scale (0.6–4.0) | Migrates legacy `scale` (180px base), removed on next save |
| `show_character` | Show character (boolean) | `true` |
| `panel_style` | `"detail"` (shown) or `"collapsed"` (hidden) | Legacy `"counts"` maps to `"collapsed"` |
| `row_order` | `"started"`, `"status"`, or `"updated"` | `"started"` |
| `panel_opacity` | Panel background opacity (0.2–1.0) | `0.8` (clamped) |
| `panel_scale` | Panel text/width scale (0.8–1.3) | `1.0` (clamped) |
| `tint_strength` | Row tint multiplier (0.4–2.0) | `1.0` (clamped) |
| `show_numbers` | Always show `%` beside bars | `false` |
| `context_unit` | `"percent"` or `"tokens"` | `"percent"` |
| `hide_keeps_limits` | Keep usage limits row when panel hidden | `false` |
| `show_projection` | Show projected usage at reset | `true` |
| `show_system_usage` | Show CPU, memory, and disk activity | `false` |
| `bubble_waiting` / `bubble_done` / `bubble_error` | Per-state bubble toggles | `true` |
| `bubble_seconds` | Auto-dismiss seconds (0–3600; 0 = until clicked) | `0` (clamped) |
| `usage_refresh_minutes` | Refresh interval in minutes (0–1440; 0 = never) | `0` (clamped) |
| `usage_tools` | `{ claude, codex, antigravity }` booleans | Missing/invalid values default to `true` |
| `shortcuts` | `{ focus_urgent, toggle_visible }` strings | Unset |
| `character` | Selected character ID | First built-in character |
| `stage_aspect` | Character aspect ratio (0.25–4.0; avoids startup shift) | `1.5` |

Legacy `panel_mode` (`"list"` / `"picture"` / `"counts"`) is honored until display settings are next saved. Tray-hidden state is never persisted.

---

## Privacy and security

marimo's top priority is **never interfering with any supported tool**:

- Hooks only update state files and **always exit 0 with empty stdout**, regardless of errors—never blocking operations or injecting context (confirmed safe on agy 1.5.8 as well).
- The OpenCode plugin does not block OpenCode waiting for `marimo-hook` and ignores its output/exit code.
- If the marimo app is closed, no tool is affected.

### What marimo reads

| Source | Minimal data extracted |
| --- | --- |
| Hook input & environment | Session ID, cwd, event, tool name/args, response tail, notification/error type, log path, `context_window_size`, origin env vars (`__CFBundleIdentifier`, `TERM_PROGRAM`, `CLAUDE_CODE_HOST_SESSION_ID`, `T3CODE_THREAD_ID`, T3 Code `userdata/environment-id`), ancestor processes, console handles |
| `.git` in working folder | Walks upward for repo name (in worktrees, reads only `gitdir:` line; never invokes `git`) |
| Logs / rollouts / DBs | Only minimal slices needed for titles, token counts, usage limits, subagents, or approval detection—never credentials or auth tokens |
| `~/.claude.json` | Checks mtime every 30s; when changed, reads only `cachedUsageUtilization` and `oauthAccount.accountUuid` for account matching (account ID is never stored; tokens never read) |
| OS language & app icons | OS language when unset; app icons fetched once at startup via OS APIs (kept in memory only, never written to disk) |
| CPU, memory & disk | System-wide CPU time, memory amounts, and disk transfer totals from the OS every 2s, only while enabled and the window is visible (no per-process data, never written to disk) |

<details>
<summary>Per-tool read details</summary>

- **Claude Code logs**: Reads up to 4 MB from end on PostToolUse/Stop for last response tokens and chat title (plus `CLAUDE_CODE_AUTO_COMPACT_WINDOW`).
- **Codex**: Up to 4 MB from rollout end for `token_count` and usage limits, 64 KB from start for `originator`/`thread_source`, and 512 KB from `session_index.jsonl` end for title (never reads `auth.json` or `config.toml`).
- **Hermes**: Looks up `sessions/sessions.json` at turn start for chat type/name and Discord server/channel IDs (never reads `.env`, `auth.json`, or `state.db`).
- **OpenCode**: Consumes subscribed events plus parent/title/cwd/model-limit queries via plugin API (reads no OpenCode files).
- **Antigravity**: Reads first 2 KB + tail back to last model response of transcript; reads `annotations/<ID>.pbtxt` title for desktop app; opens `conversations/<ID>.db` read-only every second while active (never reads credentials or conversation list DB).
- **statusLine input**: Extracts context usage, usage limits, `session_name`, and `cost.total_api_duration_ms` (ignores stale limits fired on prompt-cache expiry by gating on `total_api_duration_ms` increase).
- **Process liveness**: Records nearest non-shell ancestor PID and start time (only checks alive status, never reads arguments).
- **App icons**: macOS uses `NSWorkspace` (`com.anthropic.claudefordesktop`, `com.openai.codex`, `ai.opencode.desktop`, `com.google.GeminiMacOS`); Windows uses `PackageManager` + `shell:AppsFolder` (`Claude_pzs8sxrjxfjjc`, `OpenAI.Codex_2p2nqsd0c76g0`, avoiding padded tile logos from `GetLogo`) and shell thumbnail of `%LOCALAPPDATA%\Google\Gemini\Gemini.exe`. Hermes and fallback OpenCode use bundled `app/src/assets/providers/` images.

</details>

### What marimo runs

Only when **Refresh interval** is enabled, the tool is checked, cached values are older than the interval, and the tool is not actively delivering fresh values (no model requests, no conversations created, 60s timeout):

- `codex app-server`: Sends `initialize` → `account/rateLimits/read`, then closes stdin (never reads `auth.json`)
- `claude -p "/usage" --no-session-persistence --settings '{"disableAllHooks": true}'` (cwd `~/.marimo`)
- `agy -p /usage --output-format json --log-file ~/.marimo/logs/agy-usage.log` (cwd `~/.marimo`)

Because GUI apps do not inherit terminal `PATH`, marimo also searches `~/.local/bin`, macOS `/opt/homebrew/bin` and `/usr/local/bin` (and ChatGPT.app's `Contents/Resources/codex-cli/bin` for `codex`), prepending the found folder to the child process's `PATH` so npm-installed `codex` finds `node`.

### What marimo writes & sends

- **Writes**: Files in `~/.marimo` (summaries capped at 500 chars; repo/title at 200 chars), tool config files and backups during `install`/`uninstall`, and LaunchAgent plist / Windows registry entry when **Launch at login** is enabled.
- **Network**: Never sends state files or conversation data off-machine (hooks make zero network calls; bubbles use no LLM). The app talks only to **GitHub API / Releases** to check for and download updates, sending no marimo state.

---

## Repository layout

| Path | Role |
| --- | --- |
| `crates/marimo-core` | State model, aggregation, file I/O, per-tool parsers/log readers, process liveness, repo detection, Windows window focusing & icon extraction, CPU, memory, and disk activity, language resolution (all Windows API code lives here) |
| `crates/marimo-hook` | CLI invoked by tools; embeds `src/opencode_plugin.js` at build time |
| `app/src-tauri` | Tauri v2 Rust backend: file watching, usage limit polling, window management, tray icon, click-through, session jumping, macOS icon lookup |
| `app/src` | UI in vanilla TypeScript (no framework) |
| `assets/character/` | Built-in list `index.json`, `koharu/` (32 PNGs + manifest + ja/en dialogue), `clawd/` (22 PNGs + manifest + ja/en dialogue) |
| `art/koharu` | Source artwork for Koharu |
| `tools/` | Character builders `character/`, icon drawers `tray_icon.py` / `app_icon.py`, `release.sh`, `update.sh` / `update.ps1` |

---

## Tests and checks

### Rust (from repository root)

```bash
cargo test --workspace
cargo clippy --workspace --all-targets
cargo fmt --check
```

Cross-check Windows API code from macOS (requires `rustup target add x86_64-pc-windows-msvc`; app crate excluded due to `llvm-rc`):

```bash
cargo clippy -p marimo-core -p marimo-hook --all-targets --target x86_64-pc-windows-msvc
```

### UI & dev server (from `app/`)

```bash
npx tsc --noEmit
npm test
npm run build
```

- **Visual tests**: `npm run test:visual` (first time: `npx playwright install chromium`). Uses headless Chromium + `@tauri-apps/api/mocks` to verify four-corner layouts, click-to-hide panel, scrolling, and Statistics charts, saving screenshots in `app/test-results/` (not run in CI).
- **Window positioning tests**: `app/src-tauri/src/window_pos.rs` abstracts window operations behind a `Screen` trait with a fake simulating macOS's deferred geometry updates in `cargo test`.
- **Dev mode**: Run `npm run tauri -- dev` in `app/` (UI dev server on port 1420); set `MARIMO_HOME` to protect your real `~/.marimo`.

### CI (`.github/workflows/ci.yml`)

Runs UI build/tests, `clippy` (warnings denied), and `cargo test --workspace` on both macOS and Windows for every `main` push and PR (`cargo fmt --check` on macOS only).

<details>
<summary>CI publishing, pruning, and path-filter details</summary>

- **Publishing `main` builds**: After checks pass on both OSes, builds arm64 Mac (`marimo-macos-arm64.tar.gz`) and x64 Windows (`marimo-windows-x64.zip`). When both succeed, publishes them with `SHA256SUMS` as a GitHub prerelease tagged `build-<12-char-sha>` (reruns replace assets), then keeps only the newest 3 `build-*` prereleases and deletes older ones with their tags (`v*` releases are untouched).
- **Skipped/non-build commits**: Doc-only pushes/PRs (`*.md`, `docs/`, `LICENSE-*`) skip CI (except `v*` tags). Pushes touching only `tools/`, `art/`, `.gitignore`, or `.github/` run checks without building; the `target` job resolves the last build-eligible commit (keep the exclusion list synced across `target` and both update scripts).
- **Manual runs & concurrency**: `workflow_dispatch` builds/publishes on `main`, releases on `v*` tags, and runs checks only elsewhere. Consecutive `main` builds are never canceled so `tools/release.sh` never loses its target build. Only the publish job holds write permission. CI-built `marimo.app` is also ad-hoc signed.

</details>

---

## Testing status

See [Requirements](../README.md#requirements) for minimum tool versions.

| Tool | Environment | Status | Summary & constraints |
| --- | --- | :---: | --- |
| **Claude Code** | macOS terminal CLI | Tested | All features (hooks, statusLine, jumping, local updates); verified on Terminal.app & Ghostty |
| Claude Code | macOS desktop Code tab | Tested | All hooks including Waiting; statusLine does not run ([Usage limits](usage.md#usage-limits)) |
| Claude Code | Windows 11 | Partly tested | Build, NSIS, hooks, login launch, click-through, statusLine wrap, and jumping verified |
| Claude Code | VS Code extension / Linux | Not tested | statusLine behavior and Linux untested |
| Claude Code | Cloud sessions / Cowork | Unsupported | Local `settings.json` hooks do not fire |
| **Codex** | macOS desktop app / CLI | Tested | State, titles, context, jumping, and usage limits verified after `/hooks` trust |
| Codex | macOS T3 Code 0.1.16 | Not tested | Shows conversations whose `originator` is `T3 Code` |
| Codex | Windows CLI | Partly tested | Hooks, state updates, and app icon verified (subject to path rules) |
| **Hermes Agent** | Windows Discord gateway | Partly tested | Working→Done, background-review filtering, and Discord jumping verified (Waiting/Error/CLI untested) |
| **OpenCode** | macOS terminal v2 | Partly tested | `--standalone` and TUI+service flows, permissions, questions, interrupts, errors, subagents, Ghostty jump verified |
| OpenCode | Windows v2 TUI / v1 app | Not tested / Unsupported | Windows untested; v1 lacks v2 plugin API |
| **Antigravity** | macOS agy 1.5.8 CLI / Gemini app | Partly tested | State transitions, summaries, token counts, jumping, subagents, delegation filtering verified (interrupts/errors untested) |
| Antigravity | macOS T3 Code 0.1.16 | Not tested | Shows sessions through hooks registered in T3 Code's profile `hooks.json` |
| Antigravity | Windows | Not tested | Untested |

<details>
<summary>Detailed verification notes</summary>

- **Claude Code (macOS)**: Background session jumping confirmed in Ghostty; iTerm2 and VS Code terminal matching follow official docs.
- **Claude Code (Windows 11)**: statusLine registration/wrapping verified in both Git Bash and PowerShell; jumping verified for Code tab, Windows Terminal, conhost, and VS Code integrated terminal.
- **Antigravity (agy 1.5.8 CLI)**: Verified with both workspace `.agents/hooks.json` and `~/.gemini/config/hooks.json`. Auto-denied approvals under `-p` emit neither PostToolUse nor Stop and clear after agy exits. Gemini desktop app verified with no-workspace conversations.

</details>

---

## Making a release

Stable releases are published by tagging a `main` commit with `vX.Y.Z` (first stable release: `v0.1.0`).

### Automated script (macOS, requires signed-in `gh` CLI)

```bash
tools/release.sh 0.1.3-beta.2
```

1. Verifies clean `main` (or `feature/*` for prereleases) and unused tag, then pulls.
2. Updates versions in 4 files plus `Cargo.lock`, commits `Bump the version to <ver>`, and pushes (skips commit if already matching).
3. Waits for `main` CI to pass, pushes `v<ver>`, waits for release publication, and prints the URL.

Retries dropped connections (stops with a distinct message after 10 consecutive poll errors). Reruns the failed jobs automatically, up to 4 times, only when GitHub never assigned them a runner; test and build failures are not rerun. If `main` CI fails, stops without tagging—fix, push, and re-run with the same version.

### Manual release

1. Update all four files (plus `Cargo.lock`) to the same version:
   - `Cargo.toml` `[workspace.package].version` (then run `cargo build` to update `Cargo.lock`)
   - `app/src-tauri/tauri.conf.json` `version`
   - `app/package.json` and `app/package-lock.json` (`npm version X.Y.Z --no-git-tag-version` inside `app/`)
2. Commit and push to `main`, and wait for CI to finish.
3. Tag and push:
   ```bash
   git tag v0.1.0
   git push origin v0.1.0
   ```

<details>
<summary>Tag CI validation, build reuse, and prerelease rules</summary>

- **Validation**: Confirms tag (minus leading `v`) matches all 4 files and commit is on `main` (`main` or `feature/*` for prereleases). On failure, delete with `git tag -d vX.Y.Z` and `git push origin :refs/tags/vX.Y.Z` and retag.
- **Build reuse**: Copies and checksum-verifies existing `build-*` assets from `main` into `marimo vX.Y.Z` without rebuilding (falls back to building if missing/unfinished). Release notes are auto-generated by GitHub.
- **Version-only changes**: A prerelease build also builds the same content under its stable version and attaches it to the same release with a `formal-` prefix (the update scripts and the app never download these). When a stable release differs from that prerelease only in its version, CI copies these files instead of running checks and builds. When no such files fit, such as renumbering a prerelease, CI skips only the checks. Differences in docs, `tools/release.sh`, `art/`, `.gitignore`, and `.github/` are ignored; any other difference runs checks and builds.
- **Prereleases (SemVer with `-`, e.g., `v0.2.0-beta.1`)**: Write the suffix into all 4 files. Published as GitHub prereleases (not Latest; only installed via `tools/update.sh --pre`). Publishing a stable release deletes all `v*` prereleases of equal or lower base version with their tags (e.g., `v0.2.0` deletes `v0.2.0-beta.1` while keeping `v0.2.1-beta.1`).
- **Branch prereleases**: Run `tools/release.sh` with a `-` version on a `feature/*` branch; the tag CI builds and publishes directly (stable releases require `main`).

</details>

---

## Redrawing the icons

Run from the repository root using the Python venv from [Rebuilding the assets](customize.md#rebuilding-the-assets), then rebuild the app (icons are embedded at build time):

```bash
.venv/bin/python tools/tray_icon.py
.venv/bin/python tools/app_icon.py
```

- **`tools/tray_icon.py`**: Uses Pillow to write four 36×36 px (18 pt @2×) PNGs into `app/src-tauri/icons/`: `tray-template.png` (macOS normal), `tray-color.png` (Windows normal), `tray-waiting.png`, and `tray-error.png`.
- **`tools/app_icon.py`**: Uses a fixed random seed to draw the marimo-in-a-tank icon into `icon.icns` (824 px rounded square inside 1024×1024 for macOS Dock sizing), `icon.ico`, `icon.png`, `32x32.png`, `128x128.png`, and `128x128@2x.png` (cropped full-bleed for Windows/Linux).

---

## How it works

### Data flow

1. **Hook write**: Each tool invokes `marimo-hook`, which translates stdin JSON into the common model, updates the session file, and appends to `stats/<date>.jsonl` (lock wait capped at 300ms so tools never stall).

   | Caller | Subcommand | Writes to |
   | --- | --- | --- |
   | Claude Code hooks | `marimo-hook hook` | `sessions/<session_id>.json` |
   | Codex hooks | `marimo-hook codex-hook` | `sessions/codex-<session_id>.json`, `codex_rate_limits.json` |
   | Hermes hooks | `marimo-hook hermes-hook` | `sessions/hermes-<session_id>.json` |
   | OpenCode plugin | `marimo-hook opencode-hook` | `sessions/opencode-<session_id>.json` (serialized in plugin queue) |
   | Antigravity (`agy`) hooks | `marimo-hook antigravity-hook` | `sessions/antigravity-<conversationId>.json` |
   | Claude Code statusLine | `marimo-hook statusline` | Context usage & name to session file (on change or every 60s); `rate_limits.json` on new responses |

2. **Usage limit polling**: Every 30s, the app checks `~/.claude.json`; when refresh intervals are enabled, it also polls `codex app-server` and `agy -p /usage`.
3. **File watching**: OS file watcher monitors `sessions/` and `rate_limits.json`, debouncing 120ms (max 500ms) across parallel tool calls before reading a full snapshot.
4. **Tray & UI dispatch**: Rust updates the tray icon directly (so it stays responsive when hidden; macOS 14+ also sets `backgroundThrottling: "disabled"`) and emits `snapshot` to the UI.
5. **UI render & feedback**: UI applies read records, renders expressions/bubbles/panel, and sends the tray session list back to Rust only on change. Selecting a tray session emits `tray-session` back to the UI to run the same jump logic.

### How states are decided

Claude Code event-to-state mapping (other tools translate into this model). Done ranks below Working so finishing background sessions do not interrupt expressions while watching an active session.

| State | Triggering events |
| --- | --- |
| **Waiting** | `PermissionRequest` (including subagents), `AskUserQuestion`, `ExitPlanMode`, `Elicitation`, waiting notification |
| **Error** | `StopFailure` (e.g., usage limit reached) |
| **Working** | `UserPromptSubmit`, `PreToolUse` / `PostToolUse`, `SubagentStart` |
| **Done** | `Stop`, final `SubagentStop` |
| **Idle** | `SessionStart`, `idle_prompt` after interrupt or declined approval |

Activity summaries normalize each tool's tool names to their Claude Code equivalents; unmapped tools show their raw name and brief arguments.

<details>
<summary>Claude Code subagent tracking and cleanup rules</summary>

- **Detection**: Subagent hooks share the parent `session_id` and are distinguished by `agent_id` (`agent_type` is not used because `--agent` sessions include it on the parent).
- **Behavior**: Subagents never overwrite the panel name (even from worktrees) or parent progress. Tracked via `SubagentStart`/`SubagentStop`; while any subagent runs, the parent stays Working even after its own response ends, finishing only when the last subagent stops. Subagent permissions/questions surface as Waiting.
- **Cleanup**:
  - On parent `Stop`, subagents absent from `background_tasks` are cleared (if none match—since ID equivalence is undocumented—none are removed).
  - On `idle_prompt` (after Esc interrupt), all subagent records are cleared (unread Done/Error parent states are preserved).
  - Any subagent silent for 30 minutes is treated as ended.

</details>

### When a process exits abnormally

Crashed or killed processes never emit `SessionEnd` or `idle_prompt`. Hooks therefore record the nearest non-shell ancestor PID and start time in `host` at session start, prompt submission, and first sight (updated on `--resume`).

- **App sweep (startup + every 10 min)**:
  - Dead **Working / Waiting** → returns to Idle and clears subagents (if parent was Done/Error with subagents running, preserves parent state).
  - Dead **Idle** → deletes the session file (cleans up unused `claude bg-spare` files).
- Start times prevent PID-reuse false positives; macOS zombies count as exited; permission errors assume alive.

<details>
<summary>Per-tool hook launch mechanism and recorded process</summary>

| Tool | How hooks launch | Recorded process |
| --- | --- | --- |
| Claude Code | macOS: `/bin/sh` exec-replaced / Windows: Git Bash `bash.exe` stays parent | `claude` |
| Codex | macOS: `$SHELL -lc` / Windows: `$COMSPEC /C` (`codex-rs` `build_command`) | Codex |
| Hermes | Direct (no shell) | Hermes |
| OpenCode | Plugin spawns directly (no shell) | OpenCode service |
| Antigravity | Unix: `sh -c` | Terminal `agy` |

Shells (`sh`, `bash`, `zsh`, `dash`, `ksh`, `fish`, `cmd`, `powershell`, `pwsh`, `$SHELL`, `$COMSPEC`) are skipped because they exit with the hook.

</details>

### Conversations moved to the background

Backgrounding a Claude Code conversation creates a new `session_id` while leaving the original process alive without `Stop`/`SessionEnd`. At startup and every 10 minutes, the app checks the tail of `transcript_path` and removes the original session if a `continued-in` line appears after the last parent conversation line (`user`/`assistant` with `isSidechain != true`; undocumented, verified locally).

### Responses stopped by the user

Stopping with `Esc` or declining a permission/question emits neither `Stop` nor `PermissionDenied`. The CLI recovers via `idle_prompt` (~60s), while the desktop app does not—so the 10-minute sweep checks the transcript tail for a final parent `user` line containing only `[Request interrupted by user]` or `[Request interrupted by user for tool use]` (newer than any prompt sent) and returns the session to Idle while keeping active background subagents (undocumented, verified locally).

### How titles and context usage are read

Covers Claude Code (see per-tool sections below for others):

- **Context usage**: Where statusLine does not run (Code tab, T3 Code), computed from the conversation transcript on PostToolUse/Stop. Context limit comes from `context_window.context_window_size` in PreToolUse/PermissionRequest input (undocumented, ignoring subagents), falling back to the last statusLine limit, or showing tokens only (never guessed from model ID). `CLAUDE_CODE_AUTO_COMPACT_WINDOW` caps the percentage denominator to match statusLine.
- **Title**: CLI reads `session_name` from statusLine; Code tab scans the transcript tail for an undocumented title line on PostToolUse/Stop.

---

### What Codex hooks record

- **State**: Maps to Claude Code states; `request_user_input` and `request_permissions` (PreToolUse→PostToolUse) set Waiting; `Interrupt` sets Idle.
- **Activity summary**: `Bash`, `apply_patch` (patched filenames), MCP tools, `spawn_agent`, `view_image`, `request_user_input`.
- **Context usage**: Reads final `token_count` from the rollout at session start, PostToolUse, and Stop, subtracting 12,000 fixed tokens from both usage and limit to match Codex's UI percentage.
- **Title**: Reads final `thread_name` from `~/.codex/session_index.jsonl` at start, prompt submit, and Stop. Replaces auto-generated desktop app folder names (`~/Documents/Codex/<date>/<slug>`) with the title in panel/bubbles.
- **Usage limits**: Writes rollout `token_count` limits to `~/.marimo/codex_rate_limits.json` only when newer than recorded.

<details>
<summary>Codex auto-review handling, client filtering, and side chats</summary>

- **`auto_review`**: When the rollout's last `turn_context` has `approvals_reviewer: "auto_review"`, `PermissionRequest` keeps the session Working (confirmed pre-review firing in codex-cli 0.177). Also cached on `UserPromptSubmit` in `auto_review` in case embedded images push `turn_context` past the 4 MB tail window (`request_permissions` remains Waiting).
- **Client filtering**: Creates state files only when rollout `session_meta.originator` is a user client (`Codex Desktop`, `codex-tui`, `codex_vscode`, `T3 Code`) and `thread_source` is `user` or absent (undocumented, verified locally).
  - T3 Code's internal review conversations also have the `T3 Code` originator, but are excluded because their `thread_source` is `guardian_review`.
  - Excludes programmatic runs (`codex_exec`, `codex-async-bridge`, `Claude Code`) and rollout-less background suggestion tasks (`cwd: /`, `~/.codex/ambient-suggestions`).
  - Excludes `tui_side_chat`, `subagent`, and `guardian_review` via `thread_source` (0.177; absent in 0.159.3), storing side chat titles as `side_chat_title` on the `forked_from_id` parent.
  - Hooks arriving before rollout creation or >64 KB header do not create files; existing files survive `SessionEnd` lacking `transcript_path`. Account-wide usage limits are still recorded from excluded rollouts.

</details>

### What the Hermes hooks record

All Hermes hooks pass `hook_event_name`, `tool_name`, `tool_input`, `session_id`, `cwd`, and `extra` (`agent/shell_hooks.py`).

| Hermes event | Translated to | State |
| --- | --- | --- |
| `on_session_start`, `on_session_reset` | SessionStart | Idle (keeps Done/Error) |
| `pre_llm_call` | UserPromptSubmit | Working |
| `pre_tool_call`, `post_tool_call` | PreToolUse / PostToolUse | Working (`clarify` sets Waiting) |
| `pre_approval_request` | PermissionRequest | Waiting (`surface: "smart"` ignored) |
| `post_approval_response` | PostToolUse / PermissionDenied | Working |
| `post_llm_call`, `on_session_end` (`completed`) | Stop | Done |
| `on_session_end` (`interrupted`) | Interrupt | Idle |
| `on_session_end` (`failed`), `api_request_error` (`retryable: false`) | StopFailure | Error |
| `on_session_finalize` | SessionEnd | Deletes session (keeps Done/Error) |

<details>
<summary>Hermes details (background reviews, tool mapping, Discord URLs, limitations)</summary>

- **Background review filtering**: Post-response memory/skill reviews share `session_id` without emitting `pre_llm_call`; events whose `extra.turn_id` does not match are discarded.
- **Tool mapping**: `terminal`→Bash, `read_file`/`write_file`/`patch`→Read/Write/Edit, `search_files`→Grep, `web_search`/`web_extract`→WebSearch/WebFetch, `delegate_task`→Agent, `clarify`→`request_user_input`.
- **Context usage**: `usage.prompt_tokens / context_length` from `post_api_request`.
- **Subagents**: `delegate_task` children carry `extra.platform: "subagent"` and get no row, since the parent conversation's row already shows the work. Tool and approval events carry no `platform`, so they only update rows that already exist; a conversation first seen mid-turn appears at its next turn.
- **Title, URL, and cwd**: Looks up `sessions/sessions.json` (`state.db` legacy mirror) at turn start. Uses `#channel` or `DM` as title, constructs `discord://-/channels/<server>/<channel>` (and raises Discord on Windows), and omits gateway's Hermes-home `cwd` in favor of title (CLI records launch folder, no title/URL).
- **Limitations**: No usage limits. Cron jobs and crashes clear via the 10-minute process sweep. Gateway `/stop` lacks `session_id` and may linger until next turn. Compression-renamed old sessions expire after 24h.

</details>

### What the OpenCode plugin records

The v2 plugin (`plugins/marimo.js`) subscribes via `ctx.event.subscribe` inside the OpenCode service (background service, `--standalone`, or `opencode serve`; v1 unsupported).

| OpenCode event | Translated to | State |
| --- | --- | --- |
| `session.created` | SessionStart | Idle (records title & `location.directory`) |
| `session.renamed` | None | Updates title only |
| `session.execution.started` | UserPromptSubmit | Working |
| `session.tool.input.started`, `session.tool.called` | PreToolUse | Working (stats count `called` only) |
| `session.tool.success`, `session.tool.failed` | PostToolUse / PostToolUseFailure | Working |
| `permission.asked` | PermissionRequest | Waiting |
| `permission.replied` | PostToolUse / PermissionDenied (`reject`) | Working |
| `form.created` | PreToolUse (`AskUserQuestion`) | Waiting (question) |
| `form.replied`, `form.cancelled` | PostToolUse | Working |
| `session.execution.succeeded` | Stop | Done (uses last turn text as summary) |
| `session.execution.failed` | StopFailure | Error (`step.failed` / `retry.scheduled` ignored) |
| `session.execution.interrupted` (`reason != "superseded"`) | Interrupt | Idle |
| `session.deleted` | SessionEnd | Deletes session (including Done/Error) |
| `session.step.ended` | None | Updates context usage only |

<details>
<summary>OpenCode plugin details (subagents, delegation filtering, ordering, Ghostty jump)</summary>

- **Delegated sessions**: Non-service processes (`--service` absent) with `CLAUDECODE=1` or `CODEX_THREAD_ID` skip subscription (service-backed `opencode run` without `--standalone` cannot be distinguished and appears in the panel).
- **Subagents**: Sessions with a parent skip creating their own state file; only turn start/end, permissions, and questions forward with topmost ancestor `parent` and behave like Claude Code subagents. Mid-stream sessions query OpenCode for parent/title/cwd.
- **Tool mapping**: `shell`/`bash`→Bash, `read`/`write`/`edit`→Read/Write/Edit, `patch`→`apply_patch`, `glob`/`grep`→Glob/Grep, `webfetch`/`websearch`→WebFetch/WebSearch, `subagent`/`task`→Agent. Supplements tool name from `input.started`, maps permission `action`/`resources`, and renders form field descriptions/labels.
- **Context**: Sums step input + output + reasoning + cache tokens (ignores cumulative `session.usage.updated`), fetching limits from OpenCode's model list (token count fallback). No usage limits recorded.
- **Ordering & lifecycle**: Internal queue serializes `marimo-hook` without blocking OpenCode, deduplicates event IDs, reconnects after 1s on drop, and flushes remaining events on unload.
- **Jumping**: Matches macOS Ghostty title `OC | <title>` (truncated at 37 UTF-16 chars + ellipsis if >40) or unique working directory; no-op on Terminal.app, iTerm2, and Windows.

</details>

### What Antigravity hooks record

Registered hooks in `~/.gemini/config/hooks.json` invoke `marimo-hook antigravity-hook <event>` (following agy's bundled `docs/hooks.md`). The Gemini desktop app omits `hookEventName` and `cwd`, so marimo takes the event from the CLI arg and cwd from `workspacePaths[0]` (no-workspace conversations use the title as panel name).

| agy event | Translated to | State |
| --- | --- | --- |
| `PreInvocation` (`invocationNum == 0`) | UserPromptSubmit | Working (first model call of turn) |
| `PreInvocation` (`>= 1` while Working, or `0` resuming after subagent) | PreInvocation | Stays Working (updates last hook time only) |
| `PreToolUse` / `PostToolUse` | PreToolUse / PostToolUse | Working (normalizes tool names/args) |
| `Stop` (normal end, `fullyIdle == true`) | Stop | Done (uses last transcript response as summary) |
| `Stop` (normal end, `fullyIdle == false`) | PostToolUse | Stays Working (waiting for subagent reply) |
| `Stop` (`USER_CANCELED`) | Interrupt | Idle |
| `Stop` (`ERROR`, `MAX_INVOCATIONS`, `MAX_FORCED_INVOCATIONS`, `MAX_TOKEN_BUDGET_EXCEEDED`) | StopFailure | Error (lowercased reason as dialogue category, `error` as summary) |

<details>
<summary>Antigravity details (conversation DB approval & cancel detection, subagents, titles, tokens)</summary>

- **Approval detection (1s conversation DB polling)**: Because agy has no waiting hook and emits no PostToolUse/Stop on declined approval, the app reads `<data>/conversations/<ID>.db` read-only every second (only when `-wal` exists, avoiding SQLite lock fallbacks to `.pb` format) for the `WAITING` or newest step after the last model response (`step_type == 15`):

  | Last step | Current state | Translated to | State change |
  | --- | --- | --- | --- |
  | `WAITING (9)` | Working | PermissionRequest | Waiting (summary from protobuf field 4 tool/args) |
  | `ERROR (7)` / `CANCELED (6)` / `INTERRUPTED (12)` for ≥ 2s | Waiting | Interrupt | Idle (2s delay separates declined approvals from failed tools that emit immediate PostToolUse) |
  | `RUNNING (2)` for ≥ 1s | DB-set Waiting | PostToolUse | Working (1s delay filters transient RUNNING on decline/Esc; skips question tools) |
  | Subagent `WAITING` | Subagent not waiting | PermissionRequest (subagent) | Marks parent subagent Waiting |
  | Subagent `DONE (3)` / end | Subagent waiting | PostToolUse (subagent) | Clears subagent Waiting |

  Step state codes, `metadata` protobuf fields (4: tool/args, 26: transition time), and `ask_question` were confirmed against agy 1.5.9 (undocumented; `.pb`-fallback conversations cannot show Waiting).

- **Interrupt detection while awaiting response**: Stopping during model wait emits no hooks or DB steps. The 1s check therefore returns a session to Idle if all hold: Working with no subagents, last hook is `UserPromptSubmit`/`PreInvocation`, current turn has no `PENDING(1)`/`RUNNING(2)`/`GENERATING(8)`/`WAITING(9)` step (skipped if DB unread), and 10 minutes elapsed since last hook (observed max wait 46s / think 89s in agy 1.5.9).
- **Delegated conversations**: `CLAUDECODE` or `CODEX_THREAD_ID` in env suppresses creation and removes any existing file.
- **Subagents**: Detected when the first 2 KB of the transcript starts with a `SYSTEM_MESSAGE` containing `sender=<parent-id>`, walking up to 8 levels to the root session (unreadable transcript with no existing file is discarded).
- **Tool mapping**: `run_command`→Bash (`toolSummary`), `read_file`/`view_file`→Read, `write_file`/`write_to_file`/`create_file`→Write, `edit_file`/`replace_file_content`/`multi_replace_file_content`→Edit, `grep_search`→Grep, `search_web`/`read_url_content`→WebSearch/WebFetch, `invoke_subagent`→Agent.
- **Context, titles, lifecycle, jumping, limits**:
  - Context: `input_tokens + cache_read_tokens` from last transcript model response (token count only; no limit reported).
  - Title: Gemini desktop app reads `title:"..."` from `annotations/<ID>.pbtxt` at turn start/end (undocumented).
  - End & jump: No end hook (cleaned by process sweep; Done/Error expire after 24h). Ghostty matches TTY; Gemini desktop focuses `com.google.GeminiMacOS`. Usage limits fetched separately via `agy -p /usage`.

</details>

### How the launching app is identified

- **macOS general**: Reads `__CFBundleIdentifier`; if absent (e.g., Codex desktop app), walks ancestor processes to the outermost non-`LSBackgroundOnly` app's `Info.plist`. Remaining unknown Codex sessions with `originator == "Codex Desktop"` map to `com.openai.codex`.
- **Claude desktop (Code tab)**: Records `CLAUDE_CODE_HOST_SESSION_ID` (`local_` + up to 64 alphanumerics/hyphens) as `desktop_session` for `claude://code/continue?session=` (undocumented; falls back to focusing app).
- **T3 Code (Claude Code, agy, and Codex threads)**: For Claude Code and agy, records `T3CODE_THREAD_ID` (`__CFBundleIdentifier=com.t3tools.t3code`, confirmed on T3 Code 0.1.16–0.1.17) and `userdata/environment-id` as `t3_thread` for `t3code://threads/<env>/<thread>` (undocumented; thread IDs can also be `mcp:launch:…` or `import:…`, with `:` percent-encoded as `%3A`). Codex shares one app-server across threads, so the environment cannot tell its thread; when the row is clicked, marimo opens T3 Code's state database (`userdata/statev2.sqlite`, undocumented schema) read-only and looks up the thread holding the Codex conversation id.
  - Child threads that T3 Code creates (for example with `delegate_task`) get a `T3CODE_THREAD_ID` shaped like `thread:delegated-task:…` or `thread:subagent:…` instead of a UUID (undocumented). Because the parent thread's row already shows it is working, Claude Code and agy conversations with such an id get no row. Codex children are already excluded because their rollout's `thread_source` is `subagent`.
  - When T3 Code is set to compact context beside the turn, it copies the Claude Code conversation, compacts the copy, and switches to it at the next prompt, so the `session_id` changes within one thread (confirmed on T3 Code 0.1.18, undocumented). On `UserPromptSubmit`, marimo reads `forkedFrom.sessionId` from the first transcript line; if it names a row with the same `t3_thread`, the new row takes over its `started_at` and the old row is deleted. A matching thread alone is not enough, because another `claude` started inside the thread inherits the same `T3CODE_THREAD_ID`.

### Click-through

Transparent click-through windows stop receiving mouse-move events, so the UI sends its hit regions to Rust—rectangles for the panel and bubble, plus a 40-column alpha grid for the character (40×60 for Koharu)—and Rust polls the cursor to toggle click-through dynamically:

- Poll intervals: **40ms** over window / **150ms** outside / **500ms** while tray-hidden (visibility check only). Character hover state is reported to the UI in the same pass.
