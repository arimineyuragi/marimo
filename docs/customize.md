# Customizing marimo

English | [日本語](customize.ja.md)

How to customize speech bubble dialogue, add your own characters, and rebuild the bundled artwork.  
For an overview and installation, see the [README](../README.md).

## Contents

- [Changing the dialogue](#changing-the-dialogue)
- [Making your own character](#making-your-own-character)
- [Rebuilding the assets](#rebuilding-the-assets)

---

## Changing the dialogue

By default, speech bubbles use the selected character's built-in lines for the active language (see [Language](usage.md#language)).  
To override them, create `~/.marimo/dialogue.json` and include **only the categories you want to replace**:

```json
{
  "done.long": [
    "{folder} took {duration}, but it's finished. Time for a cup of tea?"
  ],
  "waiting": [
    "{folder} could use your help.",
    "{folder} is waiting for your reply."
  ]
}
```

### Rules

- **Array of strings**: Each category takes an array of one or more strings; multiple entries are picked randomly.
- **Live reload**: Re-read whenever a new bubble appears—no restart needed.
- **Safe fallback**: Unreadable files or malformed categories are ignored, falling back to default lines.
- **Dot-separated hierarchy**: If a specific category (e.g., `waiting.permission`) is absent, marimo falls back to its parent (`waiting`).
- **Global override**: `~/.marimo/dialogue.json` applies across all characters and languages.

### Categories

| Category | When it is used |
| --- | --- |
| `waiting.permission` | Waiting for permission to run a command or modify a file |
| `waiting.question` | Waiting for an answer to a question |
| `waiting.plan` | Waiting for plan approval |
| `waiting` | Any other waiting state |
| `done.short` | Finished in under 2 minutes |
| `done` | Finished in 2–15 minutes, or duration unknown |
| `done.long` | Finished in 15 minutes or more |
| `error.rate_limit` | Stopped by a usage limit (Claude Code `rate_limit`, OpenCode `provider.rate_limit`) |
| `error.<reason>` | Tool-reported error reason (e.g., `error.overloaded`, `error.max_invocations`); falls back to `error` |
| `error` | Any other error |

### Placeholders

Completion duration is measured from sending the prompt to the end of the response.

| Placeholder | Replaced with |
| --- | --- |
| `{folder}` | Git repository name, or working directory name outside a repo |
| `{duration}` | Elapsed time (English: `25 min`, `1 hr 10 min`, `under a minute`; Japanese: `25 分`, etc.; empty if unknown) |

> [!TIP]
> Browse `assets/character/koharu/dialogue.json` (English: `dialogue.en.json`) or `assets/character/clawd/dialogue.json` as complete templates.

<details>
<summary>Automatic cleanup of old unedited dialogue.json files</summary>

At startup, if `~/.marimo/dialogue.json` matches the full default dialogue that an older version of marimo wrote out, marimo treats it as unedited and renames it to `dialogue.json.unused-default` so updates to built-in dialogue can take effect.

</details>

---

## Making your own character

Add a new character simply by dropping a folder of assets in place—no code changes or rebuilds required. Because user character folders live outside the app bundle, they survive updates.

### Steps

1. Create `~/.marimo/characters/<character-id>/`.  
   - Allowed ID characters: **lowercase letters, digits, `-`, and `_`**.
   - If `MARIMO_HOME` is set, place it under `$MARIMO_HOME/characters/`.
2. Add your **image files**, **`manifest.json`**, and **`dialogue.json`** (optional `dialogue.en.json` for English; if omitted, `dialogue.json` is used for English too).
3. Restart marimo. Your character appears in **Settings → Character** after the built-in characters, sorted alphabetically.

Folders missing `manifest.json` or sharing an ID with a built-in character are ignored.

### Image requirements

- **Format & canvas**: All images must be **transparent PNGs** with identical canvas dimensions.
- **Display size**: Width is fixed at **108 px** at 1.0× scale; height follows the canvas aspect ratio (e.g., Koharu 800×1200 → 108×162; Clawd 216×180 → 108×90). Window height adjusts automatically.
- **Top margin**: Speech bubbles appear right above the character area—keep top padding only as tall as any head decorations.
- **Hit testing**: Clickable regions are generated automatically from image alpha, so no hit-mask files are needed.

### `manifest.json` reference

`manifest.json` declares every expression and switching rule (see `assets/character/koharu/manifest.json` for a full example).

| Field | Meaning |
| --- | --- |
| `name` | Character ID (must match the folder name) |
| `display_name` | Name shown in Settings; supports locale maps like `{"ja": "小春", "en": "Koharu"}` (falls back to the other locale, or `name` if omitted) |
| `pixelated` | `true` disables smoothing on scaling and turns off breathing animation (for pixel art) |
| `mode` | Rendering mode. Only `"standing"` is implemented (`"sprite"` is a type stub only and cannot be displayed) |
| `canvas` | Asset `width` and `height` (sets the character area aspect ratio) |
| `expressions` | Maps each expression name to `image` and optional `blink` variant (only entries with `blink` blink) |
| `rules.status` | Base expression for each of the five states (`idle`, `working`, `waiting`, `done`, `error`) |
| `rules.variants` | Per-dialogue-category expression overrides (e.g., `"done.long": "idle_stretch"`). Takes priority over `rules.status` (no parent-category fallback) |
| `rules.working_tools` | Tool-specific working expressions (see details below) |
| `rules.working_no_tool` | Expression while working without a tool (default: `working_think`; falls back to `rules.status.working` if omitted) |
| `rules.min_switch_ms` | Minimum milliseconds between working expression changes to prevent flicker (default: `4000`) |
| `rules.idle_gestures` | Idle gesture schedule: `interval_ms` `[min, max]` and `gestures` list with `duration_ms` `[min, max]`. Never repeats the same gesture twice in a row |
| `rules.hover` | Per-state hover expression (default: `idle` while working) |
| `rules.hover_release_ms` | Delay in ms after mouse leave before restoring expression (default: `600`) |

#### `rules.working_tools` format & defaults

Each entry specifies `tools` (list of tool names), `expression`, and an optional `max_ms` cap before returning to the base working expression.

- A trailing `*` matches prefixes (e.g., `mcp__*` matches all `mcp__<server>__<tool>` MCP tools); exact matches take priority.
- `max_ms` prevents expressions like winking from holding indefinitely during long subagent runs (`working_delegate` defaults to `30000`).

<details>
<summary>Default rules.working_tools mapping (Koharu)</summary>

| Expression | Tools |
| --- | --- |
| `working_focus` | `Bash`, `PowerShell` |
| `working_write` | `Edit`, `Write`, `NotebookEdit`, `apply_patch` (Codex) |
| `working_read` | `Read`, `Grep`, `Glob` |
| `working_curious` | `WebSearch`, `WebFetch` |
| `working_plan` | `TodoWrite`, `update_plan` (Codex), `ToolSearch`, `Skill` |
| `working_listen` | `mcp__*` (MCP tools) |
| `working_delegate` | `Agent`, `Task`, `spawn_agent` (Codex) (`max_ms: 30000`) |

</details>

<details>
<summary>Built-in characters and error fallbacks</summary>

- **Built-in characters**: `koharu` (Akizuki Koharu) and `clawd` live in `assets/character/` and are bundled at build time. `assets/character/index.json` sets their Settings order, with the first entry as the default.
- **Load failures**:
  - If the saved character is missing (e.g., deleted) or its `manifest.json` fails to load at startup, marimo falls back to the default character.
  - If `index.json` itself cannot be read, marimo loads `koharu` and lists `koharu` plus user characters.
  - If switching fails in Settings (including selecting an unsupported `"sprite"` character), the previous character remains active.
- **Missing expression images**: Falls back to that state's base expression, then to `idle`. At minimum, a single `idle` image is enough.

</details>

---

## Rebuilding the assets

Rebuilding Koharu, Clawd, or the [app/tray icons](development.md#redrawing-the-icons) uses a Python virtual environment at the repository root (versions pinned in `tools/character/requirements.txt`):

```bash
python3 -m venv .venv
.venv/bin/pip install -r tools/character/requirements.txt
```

### Koharu's assets (`tools/character/build.py`)

Generates transparent PNGs from a base image and expression variants. Face-only variants composite only the face ellipse onto the base image so everything below the neck stays pixel-identical with zero flicker. Uses `rembg` (`isnet-anime`) for background removal and `pymatting` closed-form matting for clean hair edges.

```bash
# Export PNGs to assets/character/koharu
.venv/bin/python tools/character/build.py tools/character/koharu.json

# Also export a dark/light preview sheet to inspect hair edges
.venv/bin/python tools/character/build.py tools/character/koharu.json --preview preview.png
```

<details>
<summary>Configuration file (tools/character/koharu.json) and states format</summary>

| Field | Meaning |
| --- | --- |
| `base` | Base standing image |
| `out_dir` | Output directory |
| `canvas` | Output width and height |
| `rembg_model` | rembg model name (default: `isnet-anime`) |
| `face_ellipse` | Face cutout ellipse: center `cx`, `cy` and radii `rx`, `ry` |
| `states` | Per-output build recipes |

Each entry in `states` uses one of these forms:

| Form | Behavior |
| --- | --- |
| `{"source": "base"}` | Uses the base image directly |
| `{"face": "<image>"}` | Composites only the face ellipse onto the base image |
| `{"face": "<image>", "onto": "<state>"}` | Composites the face onto another state's output (e.g., blinks of working expressions) |
| `{"whole": "<image>"}` | Uses the full image without face compositing (e.g., waiting pose with raised arm or full-body gestures) |
| `{"whole": "<image>", "keep": [[x0, y0, x1, y1]]}` | Like `whole`, but preserves foreground inside the given rectangles (source coordinates) by color difference—keeps floating symbols like musical notes that rembg otherwise erases |

Place source images in `art/<character>/`. `build.py` writes only PNGs; update `manifest.json` manually when adding new expressions.

</details>

### Clawd's assets (`tools/character/clawd.py`)

Draws pixel-art PNGs into `assets/character/clawd/` using only Pillow, from character-grid strings in the script (each terminal logo pixel is drawn 2×4 to match terminal aspect ratio):

```bash
.venv/bin/python tools/character/clawd.py --preview preview.png
```

`clawd.py` also writes only PNGs—update `assets/character/clawd/manifest.json` manually when adding expressions.
