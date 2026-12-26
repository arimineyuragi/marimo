# Using marimo

English | [日本語](usage.ja.md)

A practical guide to day-to-day use, settings, updates, and troubleshooting after installing marimo.  
For first-time setup, see [Installation](../README.md#installation) in the README.

## Contents

- **Basics**: [Starting and quitting](#starting-and-quitting) / [Launching at login](#launching-at-login) / [Menu bar and notification area icon](#menu-bar-and-notification-area-icon) / [Right-click menu](#right-click-menu)
- **Settings & display**: [Settings](#settings) / [Switching the display](#switching-the-display)
- **Reading & interacting**: [Reading the panel](#reading-the-panel) / [Jumping to a session](#jumping-to-a-session) / [Marking Done and Error as read](#marking-done-and-error-as-read) / [Speech bubbles](#speech-bubbles) / [Character expressions](#character-expressions) / [Interacting with the character](#interacting-with-the-character) / [Usage limits](#usage-limits) / [CPU, memory, and disk activity](#cpu-memory-and-disk-activity)
- **Maintenance**: [Updating](#updating) / [Troubleshooting](#troubleshooting) / [Uninstalling](#uninstalling)

---

## Starting and quitting

When marimo starts, the character appears in the lower-right corner of your screen, and a marimo-shaped icon appears in the macOS menu bar or Windows notification area.

- **Always on top**: The window stays in front of other windows.
- **Hidden from Dock / taskbar**: Does not appear in the macOS Dock, Cmd+Tab switcher, or Windows taskbar.
- **Single instance**: Launching marimo while it is already running exits the second instance immediately and unhides the existing window if it was hidden.
- **Quitting**: Choose **Quit** from the right-click menu or the tray icon menu.

## Launching at login

1. Launch the installed app (macOS: `/Applications/marimo.app`, Windows: `%LOCALAPPDATA%\marimo\marimo.exe`).
2. Open [Settings](#settings) → **General** and enable **Launch at login** (off by default).

<details>
<summary>Registration locations and automatic path updates</summary>

- **Where it registers**:
  - macOS: `~/Library/LaunchAgents/com.marimo.desktop.plist`
  - Windows: Registry key `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`
- Both point to the executable running when you enabled the option.
- Starting marimo while **Launch at login** is enabled re-registers the currently running executable path. If you moved `marimo.app` or enabled it while running `target\release\marimo.exe`, launching the installed app once fixes the path for future logins.
- Running from `target` inside the source tree does not overwrite the registration, so test runs will not break your login setup.

</details>

## Menu bar and notification area icon

Use the marimo icon in the macOS menu bar or Windows notification area to control visibility and check urgent sessions.

- **Left-click**: Toggles window visibility. State tracking continues while hidden, and showing the window again displays current state (without stealing keyboard focus on macOS). Hidden state is not persisted across restarts.
- **Right-click**: Opens the menu. Sessions needing attention are listed at the top so you can jump to them even while the window is hidden.

> [!TIP]
> On Windows, the icon may appear in the overflow area (click `^` on the taskbar).

### Icon states

The icon is colored only when a session needs your attention. Waiting takes priority over Error (read errors do not affect the icon).

| Icon | Meaning |
| --- | --- |
| Green marimo + orange "!" | At least one session is Waiting |
| Green marimo + red "!" | No Waiting session; at least one unread Error |
| macOS: solid black / Windows: green marimo | Neither |

### Icon menu items

| Item | What it does |
| --- | --- |
| Attention session list | Lists Waiting → unread Error → unread Done (newest update first within each state), up to 10 items. Clicking [jumps to the session](#jumping-to-a-session) and marks it read |
| N More | Count of additional sessions beyond 10 (not clickable) |
| Hide marimo / Show marimo | Hides or shows the window |
| Reset Position | Clears saved position and moves window back to lower-right of main monitor (shows it if hidden) |
| Show Character | Toggles character and speech bubbles ([Switching the display](#switching-the-display)) |
| Hide Panel | Toggles panel visibility ([Switching the display](#switching-the-display)) |
| Show CPU, Memory, and Disk Activity | Toggles the CPU, memory, and disk row ([CPU, memory, and disk activity](#cpu-memory-and-disk-activity)) |
| Sort Order | Picks **Start Time**, **Status**, or **Last Update** ([Sort order](#sort-order)) |
| Mark All as Read | Marks all unread Done and Error sessions as read (disabled when none exist) |
| Update Available: X | Shown only when a newer stable version exists; opens **Updates** in Settings |
| Statistics… / Today: N turns, Xh Ym | Shows today's summary when data exists; opens **Statistics** in Settings |
| Settings… | Opens the [Settings](#settings) window |
| Help | Opens this guide on GitHub (`main` branch) in your display language (requires internet) |
| Quit | Quits marimo |

## Right-click menu

Right-clicking the character or panel opens the same menu as the tray icon, minus **Hide/Show marimo**, **Reset Position**, and **Update Available: X**. Even when the panel is hidden, you can right-click the character to jump to sessions needing attention.

The top items adapt to where you right-click:

- **On a session row**: Replaces the session list with session actions:
  - **Mark as Read** (unread Done/Error only) or **Mark as Unread** (read Done/Error only)
  - **Copy Working Directory** (when known)
  - **Remove from List**
- **On the usage limits row**: Replaces the session list with **Refresh Usage Limits Now**.

## Settings

Open **marimo Settings** from **Settings…** in either menu, or via the gear button at the right end of the usage limits row. Close it with `Esc` or the close button.

All changes take effect and save immediately (see [Files and data](development.md#files-and-data)), and changes made from menus or character clicks stay in sync with the Settings window.

| Section | Setting | What it does |
| --- | --- | --- |
| **Display** | Show character / Hide panel | Toggles each independently ([Switching the display](#switching-the-display)) |
| **Display** | Keep usage limits when hiding the panel | Keeps the usage limits row visible even when the panel is hidden (default: off) |
| **Display** | Always show numbers | Displays percentages beside context and usage limit bars (default: off—tooltip on hover) |
| **Display** | Context usage | **Percentage** (bar, or tokens if limit unknown) or **Token count** (default: Percentage) |
| **Display** | Show projected usage limits | Displays projected usage at reset on bars and tooltips (default: on) |
| **Display** | Show CPU, memory, and disk activity | Shows a CPU, memory, and disk row above the usage limits (default: off; [CPU, memory, and disk activity](#cpu-memory-and-disk-activity)) |
| **Display** | Sort order | **Start time** / **Status** / **Last update** ([Sort order](#sort-order)) |
| **Display** | Background opacity / Panel size / Status color strength | Sliders to tune appearance (details below) |
| **Display** | Window position | **Reset to Default Position** returns window to lower-right of main monitor |
| **Bubbles** | Show for (Waiting, Done, Error) / Display time | Controls which states show bubbles and auto-dismiss duration ([Speech bubbles](#speech-bubbles)) |
| **Character** | Character / Size | Switches character and scales it (keeps previous character if switching fails) |
| **Usage limits** | Claude Code / Codex / Antigravity | Selects tools to show and refresh (default: all on); shows last update or error beside each |
| **Usage limits** | Refresh interval / Refresh Now | Auto-refresh cadence (default: **Never**) and manual refresh ([Usage limits](#usage-limits)) |
| **Statistics** | Today / 7 days / 30 days | Activity totals, active time, and tool call breakdowns ([Statistics](#statistics)) |
| **Shortcuts** | Jump to next session needing attention / Show or hide marimo | Optional global shortcuts (default: unset; details below) |
| **Updates** | Current version / latest release / last checked | Checks for updates, runs updates, opens release notes ([Checking for updates](#checking-for-updates)) |
| **General** | Launch at login | Enables/disables login launch (default: off) |
| **General** | Language | **日本語** / **English** (follows OS language until explicitly chosen) |

<details>
<summary>Global shortcut rules</summary>

- Click a shortcut box and press a combination including `Ctrl`, `Alt`, or `Cmd` (Windows key) to register it.
- Click **Clear** or press `Backspace`/`Delete` to remove it; press `Esc` to cancel.
- Shift-only combinations are disallowed because they block typing characters in other apps (entries written by hand into `display.json` are also ignored at startup).

</details>

### Language

Until you pick a language explicitly, marimo uses Japanese if your OS language is Japanese (macOS: top preferred language under Language & Region; Windows: display language) and English otherwise. Picking **日本語** or **English** applies immediately and saves `language` in `display.json`.

- **Scope**: UI text, default speech bubble dialogue, second-line activity summaries, `marimo-hook install`/`uninstall` output, and update script output.
- **Activity summaries**: Written in the active language when a hook runs, so older summaries keep their previous language until the next hook arrives for that session.
- **Returning to OS auto-detection**: Quit marimo, remove `language` from `display.json`, and restart.

<details>
<summary>When OS language changes take effect</summary>

If no explicit language is saved and you change your OS language, the app UI switches on its next launch. Hooks, `marimo-hook`, and the update scripts read the OS language on every invocation.

</details>

### Checking for updates

marimo checks GitHub for newer stable releases 3 seconds after launch and once daily thereafter. When an update is available, an entry such as **Update Available: 0.1.7** appears above **Statistics…** in the tray menu and under **Updates** in Settings.

In **Updates**, you can:

- **Check for Updates**: Re-check immediately (any error reason is displayed here).
- **Update to X.Y.Z**: Appears when an update is available; opens a confirmation dialog, downloads and installs the update, and restarts marimo (see [Updating from the settings window](#updating-from-the-settings-window)).
- **Release Notes**: Opens the GitHub release page.

If an even newer stable release is published after you open the confirmation dialog, marimo asks you to check again instead of updating.

### Statistics

**Statistics** aggregates recorded session activity over **Today**, **7 days**, or **30 days** (day boundaries use OS midnight; reloads every minute while open).

| Metric | How it is counted |
| --- | --- |
| Sessions | Sessions that received a prompt, worked, or waited during the period |
| Turns | Prompts you sent (excludes subagent instructions and turns triggered by background notifications or reports) |
| Active time | Wall-clock time during which any session was working (excludes waiting; overlapping sessions counted once) |
| Sum over sessions | Sum of each session's working time (overlaps added together) |
| Longest turn | Maximum working time in a single turn (excludes waits; turns starting before the period are compared by full length) |
| Waiting for you | Number of times a session waited for approval and total wait time |
| Errors / Subagents / Compactions | Occurrence counts for each |

Below the summary, bar charts show active time by hour and by day (7 and 30 days only), tool calls by tool name, and working time by agent and repository (sorted highest first).

<details>
<summary>Statistics details (shell command grouping, marimo jar growth, retention)</summary>

- **Shell command grouping**: Grouped by the first command executed, such as **Bash: git** (skipping `cd` and variable assignments). Unlisted commands and pre-split records appear simply as **Bash**.
- **Overnight turns & charts**: Only the portion inside the chosen period counts toward time. Tool and repository lists scroll when long; hover hourly/daily bars to see exact values.
- **Marimo in the jar**: Grows in proportion to cumulative active time since recording began, filling the jar at ~10,000 hours (independent of selected period; hover for minute precision).
- **Retention**: Raw daily record files are purged after 32 days, so completed days are rolled up into a separate file (saved whenever Statistics opens and every 6 hours while running). Stretches of 30+ days without launching marimo may not be captured in the lifetime total. No records exist from versions prior to this feature.

</details>

### Appearance sliders

| Setting | Range & step | Default | Notes |
| --- | --- | :---: | --- |
| <a id="background-opacity"></a>**Background opacity** | 20%–100% (5% steps) | 80% | Affects only the panel background and top-edge grip (text, icons, status colors, and bubbles stay opaque) |
| <a id="size"></a>**Size** | 0.6×–4.0× (0.1 steps) | 1.0× | Also adjustable via `Cmd` (Windows: `Ctrl`) + mouse wheel over the character. Anchored to the character's corner and clamped on screen. Does not scale panel or bubble text (base dimensions in [Making your own character](customize.md#making-your-own-character)) |
| <a id="panel-size"></a>**Panel size** | 0.8×–1.3× (0.05 steps) | 1.0× | Scales panel text, width, and max height together (visible row count stays constant). Does not affect character or bubbles |
| <a id="status-color-strength"></a>**Status color strength** | 40%–200% (10% steps) | 100% | Scales status row tint intensity uniformly while preserving relative differences between states |

All sliders preview live while dragging and save on mouse release.

---

## Switching the display

By default, both the character and the panel are visible. **Show Character** is on and **Hide Panel** is off. You can change either setting independently. Changes made in either menu or in Settings are saved and kept in sync.

- **Hide Panel** (also toggled by clicking the character):
  - Hides the entire panel (including the usage limits row and the CPU, memory, and disk row), leaving only the character. Expressions and speech bubbles continue normally.
  - Enable **Keep usage limits when hiding the panel** in Settings to keep just the usage limits row visible.
  - If the character is also hidden, the usage limits row (or a faint "Panel hidden" line if no limits exist) stays visible so you still have something to drag.
- **Show Character off**:
  - Hides the character and bubbles, shrinking the window to panel width so it sits flush against either screen edge.
  - Drag empty panel space or the upper-right grip to move; right-click the panel for the menu.
  - Bubbles do not appear while the character is hidden (if the state still holds when re-shown, the bubble appears). Change character size in Settings since wheel resizing is unavailable.

> [!TIP]
> Because the panel displays chat titles, filenames, and command snippets, hide the panel—or left-click the tray icon to hide the entire window—before sharing your screen.

## Reading the panel

The panel lists every non-idle session, one per row (newest first by default). When no sessions are active, it shows a faint "No active sessions" line.

Each row has a left-to-right gradient tinted by its state—stronger for states that need your attention so you can read the situation at a glance:

- **Orange**: Waiting / **Red**: Error / **Blue**: Working (subtle) / **Green**: Done

### Row anatomy

**Waiting, Error, and Done** sessions use two lines; **Working** sessions use a compact single line.

- **Line 1**: **Name** (git repo name—even inside a worktree—or folder name outside git), **chat title** (shortened first if space is tight), and **context usage**.
- **Line 2** (Waiting / Error / Done):
  - Left: **Tool icon** (see table below)
  - Middle: **Activity summary** (command description or command text, relative file path, or start of response). Shows `Sub 3` prefix while subagents run, and `PJ` for local Claude desktop Code-tab project threads.
  - Right: **Time since last update** (`now`, `5m ago`, `2h ago`; redraws every 30s; hover for exact timestamp).
- **Working (single line)**: Shows name, activity summary, time since last update (only if ≥ 1 minute stale), and context usage. Chat title and tool icon remain visible in the tooltip.
- **Tooltip**: Hover any row to view the tool name, full chat title, working directory path, full summary, and raw command/arguments.

### Tool icons

marimo uses the installed desktop app icons for Claude Code, Codex, and Antigravity, and a bundled icon for Hermes Agent. For OpenCode, marimo uses the desktop app icon on macOS when available. It uses the bundled icon on Windows and as a fallback on macOS (see [What marimo reads](development.md#what-marimo-reads) and `LICENSE-ASSETS`).

| Tool | Icon | Fallback mark |
| --- | --- | :---: |
| Claude Code | Claude desktop app | `CC` |
| Codex | Codex desktop app (may show ChatGPT icon on macOS) | `CX` |
| Hermes Agent | Bundled icon | Always icon |
| OpenCode | OpenCode desktop app on macOS (bundled fallback); bundled on Windows | Always icon |
| Antigravity | Gemini desktop app (bundles Antigravity) | `AG` |

### Context usage display

- When the context limit is known, a small bar is shown and changes color at **≥ 80%**. Hover the bar (or the row) for exact percentage and token counts (e.g., `84,123 / 200,000 tokens`).
- When the limit is unknown, a boxed token count (e.g., `45.2k`) is shown—marimo never guesses limits from model names.
- Use **Always show numbers** to show `%` beside the bar, or **Context usage → Token count** to always show tokens.

<details>
<summary>Panel details (Code tab / T3 Code limits, scrolling, "Read today", subagents)</summary>

- **Code tab & T3 Code**: Because statusLine does not run there, sessions show tokens until Claude Code passes the limit on the first tool use, then switch to percentages (older Claude Code versions always show tokens).
- **`CLAUDE_CODE_AUTO_COMPACT_WINDOW`**: When set, percentages are relative to this value (matching statusLine), so they may differ from `tokens / model_limit` in the tooltip.
- **Last-update timer**: statusLine updates do not reset this timestamp.
- **Subagents & cloud threads**: A subagent whose `SubagentStop` never arrives remains counted for 30 minutes or until idle. Cloud-hosted Claude Code threads run no local hooks and do not appear.
- **Scrolling**: No session count cap. The panel grows upward (stopping below the speech bubble area) in the lower half of the screen, or downward in the upper half, then scrolls smoothly with a thin scrollbar (preserving scroll position on redraw).
- **Read today**: Appears faintly above usage limits (e.g., "Read today: 3") when Done/Error sessions were marked read today. Click to expand/collapse them (newest first, clickable to jump, hover for a **↩** button that [marks them unread](#marking-done-and-error-as-read); always starts collapsed). Hidden when count is 0.
- **Title caveat**: See [How titles and context usage are read](development.md#how-titles-and-context-usage-are-read). Code tab titles come from an undocumented format and may break across Claude Code updates.

</details>

### Sort order

Choose from **Sort Order** in either menu or Settings:

| Order | Rule | Characteristics |
| --- | --- | --- |
| **Start Time** (default) | Most recently started on top | Rows never jump around when states change (existing rows stay fixed in upward-growing layouts) |
| **Status** | Priority order ([States and priority](../README.md#states-and-priority)), newest update first within same state | Reorders on state/update changes; faint read rows stay in place until mouse leaves |
| **Last Update** | Most recently updated on top | Always surfaces the most recent activity |

Sessions without a recorded start time sit at the bottom until their next event. Tied sessions never swap order across redraws.

---

## Jumping to a session

Click any session row in the panel to switch directly to its window or tab.

### macOS (Claude Code / Codex / Antigravity)

| Where it runs | How marimo jumps |
| --- | --- |
| Terminal.app / iTerm2 | Finds the matching TTY tab via AppleScript and brings it to front |
| Ghostty | Matches by TTY → conversation title → unique working folder via AppleScript |
| VS Code integrated terminal | Focuses the window with that working folder (derived editors focus the recorded app) |
| Claude desktop app (Code tab) | Opens `claude://code/continue?session=<id>` |
| ChatGPT desktop app (Codex) | Opens `codex://threads/<id>` |
| T3 Code (Claude Code, Codex, or agy thread) | Opens `t3code://threads/<env-id>/<thread-id>` |
| Gemini desktop app | Brings Gemini to front |
| Anything else | Brings the recorded app to front (no-op if unknown) |

> [!NOTE]
> Selecting tabs in Terminal.app, iTerm2, or Ghostty triggers a one-time macOS Automation permission prompt. If denied, marimo only brings the app to front.

<details>
<summary>macOS jumping details (Ghostty fallbacks and deep-link caveats)</summary>

- **Ghostty fallbacks**: When TTY matching fails (older Ghostty, Ghostty-launched Claude Code background sessions, Codex CLI running inside shared `app-server`), marimo matches terminal titles against the conversation title—including Codex's `<title> | <project>` format and last-opened side chat title—and finally falls back to a single tab matching the working directory. Also tested with Antigravity `agy`.
- **Deep links**: The `claude://`, `codex://`, and `t3code://` URLs are undocumented internal routes. If an app update breaks them, marimo falls back to focusing the app. Claude deep links require being signed in with deep links allowed by your organization (archived conversations open the Code tab home screen).

</details>

### Windows (Claude Code / Codex / Antigravity)

Claude Code desktop Code-tab sessions jump by URL just like on macOS (falling back to "Anything else" if `CLAUDE_CODE_HOST_SESSION_ID` is absent; T3 Code also uses "Anything else").

| Where it runs | How marimo jumps |
| --- | --- |
| Windows Terminal | Brings the window containing the tab to front (Windows Terminal has no public tab-selection API) |
| Classic console (`conhost`) | Brings that console window to front |
| VS Code & derivatives (Cursor, VSCodium, Windsurf, etc.) | Passes the working folder to focus the matching window |
| Anything else | Walks ancestor processes upward (stopping at File Explorer) and focuses the first app window found |

<details>
<summary>Windows focus notes</summary>

- Console handles and ancestor processes are recorded at session start, prompt submission, and first sight; closed or replaced handles/processes are ignored.
- Windows restricts focus stealing, so the taskbar button may flash instead of raising the window.
- Elevated (administrator) target apps cannot be focused by marimo (see [Clicking a session on Windows does not switch to it](#clicking-a-session-on-windows-does-not-switch-to-it)).

</details>

### Hermes Agent & OpenCode

- **Hermes Agent (all OSes)**: Opens the Discord channel or DM in the Discord app (and raises Discord on Windows). Sessions without a target (such as CLI) are simply marked as read ([What the Hermes hooks record](development.md#what-the-hermes-hooks-record)).
- **OpenCode (macOS / Ghostty only)**: Searches Ghostty for title `OC | <title>`, or a single terminal matching the working folder (requires one-time Automation permission). Other terminals and Windows simply mark the session as read ([What the OpenCode plugin records](development.md#what-the-opencode-plugin-records)).

---

## Marking Done and Error as read

Done and Error sessions are marked as read and collapsed by any of the following (and then count as Idle for character expressions and bubbles):

- Click the session row in the panel (jumps + marks read)
- Click its speech bubble (jumps + marks read)
- Choose **Mark All as Read** from either menu (no jump)
- Hover the row and click the **✓** button at the right edge (no jump; temporarily hides context usage and elapsed time)
- `Option`-click (Windows: `Alt`-click) the row or bubble (no jump)

**Waiting** sessions stay visible until approved or their state changes (`Option`/`Alt`-click only dismisses the bubble).

A read row can be marked unread again from the "Read today" list, or while it is still faintly in place, by any of the following (no jump). The row, character expression, and menu bar (or notification area) icon return to their unread state, but the bubble does not reappear.

- Hover the row and click the **↩** button at the right edge
- `Option`-click (Windows: `Alt`-click) the row
- Right-click the row and choose **Mark as Unread**

<details>
<summary>Read-state details (hover delay, persistence, SessionEnd retention)</summary>

- **No-shift hover behavior**: Sessions marked read while your pointer is over the panel stay faintly in place until the pointer leaves, preventing rows from shifting under your cursor when clicking multiple `✓` buttons. Marking read while outside the panel collapses them immediately.
- **Read today**: Collapsed Done/Error sessions from today remain accessible under the "Read today" line at the bottom of the panel (earlier days are omitted).
- **Persistence**: Saved in `~/.marimo/acknowledged.json` so restarts do not re-notify already-read results. Records apply only to that exact trigger (session, timestamp, state); a subsequent Done or Error appears unread again.
- **SessionEnd retention**: Normally `SessionEnd` removes sessions, but Done/Error sessions are kept unless you explicitly ended them (e.g., `/exit`, `/clear`, or deleting a conversation in OpenCode) so background cleanup by the Claude desktop app never silently drops unread results.

</details>

## Speech bubbles

By default, bubbles stay visible while the announced state remains the overall state (keeping the same line throughout that trigger).

- **Click**: Jumps to the session and dismisses the bubble (does not reappear for the same trigger).
- **`Option` / `Alt` + click**: Dismisses without jumping.
- **Multiple sessions**: Displays the top-priority session with a badge like `+2` when other equal-priority sessions also need attention, advancing automatically as each is resolved.

Configure under **Settings → Bubbles** (customize lines in [Changing the dialogue](customize.md#changing-the-dialogue)):

| Setting | What it does |
| --- | --- |
| Show for (Waiting / Done / Error) | Unchecked states hide bubbles without changing the panel or expressions (default: all on). Unchecked kinds are not marked read, so re-enabling shows any still-active state |
| Display time | Auto-dismiss timer: **Until dismissed** (default), **10 sec**, **30 sec**, **1 min**, or **5 min** (custom values from `display.json` also appear). Timer-dismissed bubbles are not marked read, and the timer pauses while the character is hidden |

For short characters like Clawd, long bubbles are lifted above the panel top only when they would otherwise overlap it.

## Character expressions

Expressions track the overall state ([States and priority](../README.md#states-and-priority)) using smooth crossfades, with subtle blinking and breathing while Idle or Working.

- **Koharu**:
  - **Working**: Expression adapts to the active tool (focused, smiling, reading with glasses, curious, checking steps, listening, winking, thinking, or holding a document). See `rules.working_tools` in [Making your own character](customize.md#making-your-own-character).
  - **State variants**: Stretches with closed eyes after ≥ 15 min tasks (`done.long`) and takes a mug break on usage limit errors (`error.rate_limit`) via `rules.variants`.
  - **Idle gestures**: Every 20–60s, performs a gesture for 5–8s (looking away, tucking hair, yawning, mug break, resting chin, stretching, humming) or 8–12s (reading a paperback, dozing off).
- **Clawd**:
  - Same tool-aware switching. Raises one hand with "!" when Waiting, both hands with sparkles when Done, and looks around, hops, sleeps, or stretches while Idle.
  - Crisp pixel-art rendering with breathing animation disabled.

## Interacting with the character

- **Click**: Toggles **Hide Panel** (persisted).
- **Hover**: Looks at you while Working (returns after a brief pause when the pointer leaves).
- **Drag**: Moves the window. Position saves to `~/.marimo/window.json` and resets to lower-right if a monitor change leaves it off screen.

### Layout by screen position

About 0.4 seconds after dragging stops, marimo anchors the character to the matching corner and flips the panel toward the inside of the screen (keeping the character in place):

| Character quadrant | Panel placement & growth |
| --- | --- |
| Lower right (default) | Left of character, bottom-aligned, grows upward |
| Lower left | Right of character, bottom-aligned, grows upward |
| Upper right | Left of character, top-aligned, grows downward |
| Upper left | Right of character, top-aligned, grows downward |

Speech bubbles also extend toward the panel side. Clicks on transparent window areas pass straight through to windows underneath (only opaque character pixels, the panel, and bubbles capture clicks).

---

## Usage limits

The bottom row of the panel displays account usage limits for **Claude Code**, **Codex**, and **Antigravity**. Toggle individual tools under **Settings → Usage limits** (all on by default).

| Tool | Source | When it updates |
| --- | --- | --- |
| Claude Code | statusLine input, `/usage` output | New CLI response, running `/usage`, or refresh |
| Codex | Codex rollout files | Codex hook run or refresh |
| Antigravity | `agy -p /usage` (Gemini model group: 5-hour & weekly) | Refresh only |

### Automatic refresh

Set **Refresh interval** under **Settings → Usage limits** (default: **Never**) to periodically refresh stale values in the background. Refreshing sends no model requests, creates no conversations, and skips tools currently receiving fresh values (see [What marimo runs](development.md#what-marimo-runs)).

> [!TIP]
> - The Claude desktop app's **Code tab** does not run statusLine—set a **Refresh interval** if you primarily use the Code tab.
> - **Antigravity** updates only via refresh, so values will not appear while set to **Never**.

### The usage limits row

Shows stacked thin bars (5-hour above 7-day), changing color at ≥ 80%. Shown even when all sessions are idle; hidden only when no values exist.

- **Tooltips**: Hover any bar for percentages (e.g., `5h 12% · 7d 30%`), reset times, and last update time. Enable **Always show numbers** to show `%` beside the bars.
- **Projected usage**: A vertical line marks projected usage at reset (warning color at right edge + projected hit time in tooltip if ≥ 100%). Toggle via **Show projected usage limits**.
- **Staleness & expiry**: Values ≥ 30 minutes old fade visually; windows past their reset time are hidden.
- **Manual refresh**: Right-click the row → **Refresh Usage Limits Now**, or click **Refresh Now** in Settings.

<details>
<summary>Usage limits row details (multi-tool layout, Codex window names, projections)</summary>

- **Multi-tool layout**: When Codex or Antigravity values exist, tools appear left-to-right as Claude Code → Codex → Antigravity, each prefixed by its app icon (or `CC` / `CX` / `AG`), wrapping between tools if needed. When only Claude Code is shown, no icon is added.
- **Codex window names**: Named from the reported duration (`7d` if divisible by days, `5h` if by hours, else minutes like `90m`; unnamed percentage if duration missing).
- **Projection formula**: Extrapolates the burn rate from window start (`reset - length`) to the last update time. Hidden during the first 10% of the window or when window length/reset time is unknown.
- **Antigravity staleness**: Setting a refresh interval longer than 30 minutes causes Antigravity values to appear faded during the latter part of each interval.

</details>

---

## CPU, memory, and disk activity

Turn on **Show CPU, memory, and disk activity** in Settings, or the same item in either menu (default: off), to show the CPU usage, memory usage, and disk speed of the whole computer above the usage limits row. Each shows its current value over a graph of roughly the last minute, updated every 2 seconds.

- **CPU**: 100% means all cores are fully busy. Changes color at 90% or above.
- **Memory**: Hover to see the amount used and installed (e.g. `12.7 / 24 GB`).
  - **macOS**: Counts app, wired, and compressed memory as used, like **Memory Used** in Activity Monitor. Changes color when memory pressure reaches the warning level.
  - **Windows**: Counts installed minus available memory as used, like Task Manager. Changes color at 90% or above.
- **Disk**: Shows reads and writes combined, per second, across all connected disks. The graph stacks writes (light blue) and reads (gray). Hover to see each.
  - The top of the graph is the highest speed in the last minute, but never below 50 MB/s.
  - On macOS, mounted disk images are not counted, since their reads and writes already count toward the disk that holds the image file.
- Hiding the panel also hides this row. Measurement continues while the panel is hidden so the recent graph stays intact when shown again; nothing is measured while the window is hidden.
- On Linux the values are unavailable and shown as `–`.

---

## Updating

Update either from **Settings → Updates** or with the **update scripts**. Both fetch prebuilt artifacts from GitHub Releases, so neither Rust nor Node.js is required.

> [!NOTE]
> CI builds only for **Apple Silicon (arm64) Macs** and **x64 Windows**. On Intel Macs, build locally with `--build`.

### Update script commands & options

- **macOS**: `tools/update.sh`
- **Windows (PowerShell 7)**: `pwsh -ExecutionPolicy Bypass -File .\tools\update.ps1`  
  (Windows PowerShell 5.1 `powershell` also works; `-ExecutionPolicy Bypass` relaxes execution policy for this command only.)

By default, the script installs the latest stable release. Available options:

| Target | macOS | Windows |
| --- | --- | --- |
| Latest `v*` including prereleases | `--pre` | `-Pre` |
| CI build of latest `main` commit | `--main` | `-Main` |
| Same, waiting up to 30 min for CI | `--main --wait` | `-Main -Wait` |
| CI build of currently checked-out commit | `--no-pull` | `-NoPull` |
| Build locally instead of downloading | `--build` | `-Build` |

Option constraints: `--pre` cannot combine with `--main`, `--no-pull`, or `--build`; `--main` cannot combine with `--no-pull`; `--wait` only combines with `--main` or `--no-pull`.

<details>
<summary>How the update script works and handles failures</summary>

**Steps**:
1. **Pick release**: Default fetches latest stable `vX.Y.Z` via GitHub API without pulling or checking git state (suggests `--main` if none exist). `--pre` picks the newest `v*` including prereleases. `--main` checks you are on `main` with no uncommitted tracked changes, runs `git pull --ff-only`, and targets `build-<12-char-sha>` (`--no-pull` skips checks/pull; doc-only commits resolve to the last build-eligible commit).
2. **Download & verify**: Downloads `marimo-macos-arm64.tar.gz` (or `marimo-windows-x64.zip`) plus `SHA256SUMS` to a temp folder and verifies checksums (uses your GitHub `origin` if present, supporting forks).
3. **Quit & swap**: Quits marimo (macOS aborts if not closed within ~10s; Windows hands off closing to the NSIS installer), then replaces the app (macOS swaps atomically in `/Applications`; Windows runs NSIS silently with `/S`).
4. **Update hooks & relaunch**: Runs `marimo-hook install` from the downloaded binary to update `~/.marimo/bin/marimo-hook`, relaunches marimo, and removes the temp folder.

**Failure handling**:
- Retries download every 10s for up to 1 min (`--wait` checks every 30s for up to 30 min). On Windows, dropped connections retry up to 3 times (5s apart).
- Failed downloads never quit or touch the app. Failed swaps after quitting relaunch whichever app remains. If `install` fails, the app is still replaced and relaunched, then the script exits non-zero.

</details>

### Updating from the settings window

**Settings → Updates** installs the latest stable release, matching a no-argument script run (never targets prereleases—use `--pre` for those).

Clicking update downloads, verifies, and extracts the release, then quits so a helper script swaps the app, runs `marimo-hook install`, and relaunches marimo.

- On macOS, replaces the currently running `marimo.app` wherever it lives.
- Post-quit helper progress and errors are appended to `~/.marimo/update.log` (or under `MARIMO_HOME`). If swapping fails, the original app restarts.
- Development executables run from `target` can check for updates, but the update button refuses to overwrite them.

### Building and updating locally

Use `--build` (`-Build` on Windows) when offline or testing non-`main` branches (requires [Prerequisites](development.md#prerequisites)):

- `tools/update.sh --build`: Pulls `main` and builds locally (`npm ci`, macOS `.app` or Windows NSIS only).
- `tools/update.sh --no-pull --build`: Builds whatever is currently checked out.
- Respects `CARGO_TARGET_DIR` if set. On Windows, you can also run a locally built NSIS installer directly, then rerun `marimo-hook install`.

### After updating

- **Codex & Hermes**: Existing registrations are untouched—no need to re-trust `/hooks` in Codex or edit Hermes `config.yaml` unless `marimo-hook`'s path changed.
- **OpenCode**: `install` rewrites the plugin only when its content changes, and prints a restart notice (in the terminal or `update.log`). Restart OpenCode including its background service when prompted ([OpenCode plugin](development.md#opencode-plugin)).

---

## Troubleshooting

### Usage limits are missing or not updating

1. Check the update timing table under [Usage limits](#usage-limits). With **Refresh interval** set to **Never**, values stay unchanged while idle locally and fade after 30 minutes.
2. If an interval is set but values do not update, check the error beside each tool in **Settings → Usage limits** (or stderr when running from a terminal). See [What marimo runs](development.md#what-marimo-runs) for where `claude`, `codex`, and `agy` are searched.
3. If Claude Code CLI values do not update, run `install --dry-run` to see whether statusLine wrapping failed (you can still set a **Refresh interval** as a fallback; see [How statusLine is wrapped](development.md#how-statusline-is-wrapped)).

### A session's state does not appear

Idle sessions are intentionally hidden. If an active session is missing, check in order:

1. **Verify registration** (check Hermes separately with `hermes hooks list`):
   ```bash
   ~/.marimo/bin/marimo-hook install --dry-run
   ```
   T3 Code gives agy its own settings folder, so if that folder was created after you ran `install` (for example, when you first used Antigravity in T3 Code), run `install` again to register the hooks there too ([Antigravity hooks](development.md#antigravity-hooks)).
2. **Claude Code version**: Run `claude --version` and confirm it meets [Requirements](../README.md#requirements).
3. **Custom settings path**: If using `CLAUDE_CONFIG_DIR` or another file, re-register with `--settings` ([Subcommands and settings file location](development.md#subcommands-and-settings-file-location)).
4. **State files**: Check if files appear in `~/.marimo/sessions/`. If they do, restart marimo.
5. **Restart tools & trust**: Restart tools that were running before registration (including OpenCode's background service) and verify Codex `/hooks` trust.
6. **Delegated sessions & side chats**: Sub-tool sessions delegated by Claude Code or Codex, plus Codex side chats, are excluded intentionally to prevent duplicates.
7. **Compatibility**: Verify your environment is not listed as unsupported in [Testing status](development.md#testing-status).

### A finished session stays on the panel

Sessions that never sent an end event clear automatically after the times below. To dismiss one immediately, right-click it → **Remove from List**.

| Situation | Time until cleared / idle |
| --- | --- |
| Process crash / kill / OpenCode service stop / Hermes gateway restart | Working & Waiting return to Idle in ~10 min (unread Done/Error kept; [details](development.md#when-a-process-exits-abnormally)) |
| Stopped Claude Code response or declined permission/question | CLI: ~60s; desktop app: ~10 min ([details](development.md#responses-stopped-by-the-user)) |
| Stopped Antigravity while waiting for model response | ~10 min ([details](development.md#what-antigravity-hooks-record)) |
| Moved Claude Code conversation to background | Original session removed in ~10 min ([details](development.md#conversations-moved-to-the-background)) |
| Missing `SubagentStart` / `SubagentStop` hooks in Claude Code | Stays Working ~30 min after subagent ends (re-run `install` to add missing hooks) |
| Everything else (including Antigravity Done/Error) | Deleted after 24 hours without updates (stale temp files removed after 1 hour) |

A session kept Working by subagents returns to Done if the parent finished, or stays Error if the parent errored. Cleared sessions return automatically on the next hook.

### Clicking a session on Windows does not switch to it

If the target app (e.g., Discord or VS Code) runs **as administrator**, normal-privilege marimo cannot pass URLs/folders to it or raise its window (the taskbar button only flashes).

Check which executables have `RUNASADMIN` set in PowerShell:

```powershell
Get-ItemProperty 'HKCU:\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers' | Format-List
```

Open the executable's Properties → **Compatibility**, uncheck **Run this program as an administrator**, quit the app completely (including from the tray), and relaunch it. For Discord, check `%LOCALAPPDATA%\Discord\Update.exe` as well as `Discord.exe`. Any app triggering a UAC prompt on every launch likely has this enabled.

### The window is off screen

Right-click the tray icon → **Reset Position**, or click **Reset to Default Position** under **Settings → Display**. Alternatively, quit marimo, delete `~/.marimo/window.json`, and restart.

### Resetting all state

Quit marimo and delete any of the files below (all recreate automatically):

| File to delete | What resets |
| --- | --- |
| Files in `~/.marimo/sessions/` | Active session list |
| `~/.marimo/acknowledged.json` | Read records |
| `~/.marimo/window.json` | Window position and anchored corner |
| `~/.marimo/display.json` | Display, bubble, usage limits, character, language, and shortcut settings |
| `~/.marimo/rate_limits.json`, `codex_rate_limits.json`, `antigravity_rate_limits.json` | Cached usage limit values |
| `~/.marimo/update.log` | In-app update log |

> [!WARNING]
> Do **not** delete `~/.marimo/bin/`—tool hooks point there. If deleted, run `marimo-hook install` again to restore it.

---

## Uninstalling

1. Uncheck **Settings → General → Launch at login** if enabled (removes the macOS LaunchAgent or Windows registry entry).
2. Quit marimo via **Quit** in either menu.
3. Unregister hooks, statusLine, and plugins (see [What uninstall does](development.md#what-uninstall-does)):
   ```bash
   ~/.marimo/bin/marimo-hook uninstall
   ```
   Restart any running tools afterward. For Hermes Agent, remove the entries from `config.yaml` manually ([Hermes hooks](development.md#hermes-hooks)).
4. Remove the application:
   - **macOS**: Delete `/Applications/marimo.app`
   - **Windows**: Uninstall marimo from Windows **Settings → Apps**
5. Delete `~/.marimo` manually if you no longer need your data (`uninstall` prints safe-to-delete paths). Also remove any `settings.json.marimo-backup-*` files when no longer needed.
