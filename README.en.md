<p align="center">
  <img src="assets/readme/hero.svg" alt="Solace: the terminal for working with several AI agents at once" width="100%">
</p>

<p align="center">
  <a href="https://github.com/angeldqr/solace/releases/latest"><img alt="Última versión" src="https://img.shields.io/github/v/release/angeldqr/solace?style=for-the-badge&color=cba6f7&labelColor=1e1e2e"></a>
  <a href="LICENSE"><img alt="Licencia Apache-2.0" src="https://img.shields.io/badge/licencia-Apache--2.0-89b4fa?style=for-the-badge&labelColor=1e1e2e"></a>
  <img alt="Windows, macOS y Linux" src="https://img.shields.io/badge/platforms-Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-a6e3a1?style=for-the-badge&labelColor=1e1e2e">
  <a href="https://github.com/angeldqr/solace/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/angeldqr/solace/ci.yml?branch=main&style=for-the-badge&label=CI&labelColor=1e1e2e"></a>
  <img alt="In development" src="https://img.shields.io/badge/status-in%20development-f9e2af?style=for-the-badge&labelColor=1e1e2e">
</p>

<p align="center">
  <a href="README.md">Español</a> · <b>English</b>
</p>

<p align="center">
  <img src="assets/readme/hero.gif" alt="Solace showing Claude Code working, Codex asking for permission and other agents in the sidebar" width="900">
</p>

Solace is a desktop terminal for AI coding agents. It groups your terminals by project, **knows what each agent is doing** (working, needs you, done, how full its context is, how much of your usage limits is left) and lets one agent **fan work out to others in parallel**, each in its own git branch.

Works with Claude Code, Codex, Antigravity CLI, OpenCode, Kimi Code, Qwen Code, Copilot, Cursor Agent and Amp, on Windows, macOS (Apple Silicon) and Linux.

> [!NOTE]
> Solace is under active development. It is used daily, but it can have bugs. If you find one, [tell us](#report-a-bug-or-suggest-something).

<p align="center">
  <img src="assets/readme/shot-main.png" alt="Solace with three agents on a project: Claude Code working, Codex asking for permission and Antigravity done" width="900">
</p>

## Features

- **Every agent's state at a glance.** The sidebar groups agents into *Needs you*, *Done*, *Working* and *Idle*, with a ring showing how much context each one has used. When an agent you are not looking at needs you, you get a notification and a sound.
- **Many agents, one terminal.** Spaces per project, tabs and split panes. The **+** menu opens any agent in one click.
- **Solace Tasks.** Your agent splits the work into N tasks and starts one agent per task, each with its own branch and folder. Tests, lint and typecheck run before a task counts as done, and you are warned early when two tasks touch the same files.
- **Cross-review.** Agents can then review each other's branches: Codex reviews Claude's work and vice versa. Nothing is merged until you say so.
- **Handoff between CLIs.** Running out of Claude? The ⇄ button hands the work to another agent in the same folder, with a note on where it stands.
- **Usage and context.** Your Claude 5-hour and weekly limits, Codex's, today's tokens and each session's context.
- **Files and changes.** A built-in viewer for Markdown, code and images; colored diffs and *Before / After* for images.
- **No telemetry.** Solace sends no usage data. Its only own requests are update checks on GitHub (you can turn them off).

<p align="center">
  <img src="assets/readme/shot-cambios.png" alt="The changes panel showing a file diff in colors" width="900">
</p>

## Solace Tasks

Tell your agent, in your own words, something like:

> *"I have these 4 tasks: (1) fix the login redirect, (2) improve the error messages, (3) add tests to the date parser, (4) update the README. Split them in parallel with Solace."*

Your agent starts one agent per task, and you watch them work in the sidebar:

<p align="center">
  <img src="assets/readme/flow-tasks.svg" alt="A lead agent hands tasks to several agents, each with its own branch; Solace checks them and the agents review each other; you decide the merge" width="100%">
</p>

<p align="center">
  <img src="assets/readme/shot-tasks.png" alt="Four parallel tasks: two done with passing checks, one with failing checks and one running; two flagged for touching the same files" width="900">
</p>

The command behind it is used by your agent (or you) from any Solace terminal:

```sh
solace tasks start <<'EOF'
[
  {"title": "Fix the login redirect", "prompt": "In src/auth/login.ts the redirect ignores ?next=. Fix it and add a test."},
  {"title": "Date parser tests", "prompt": "Add tests to src/date.ts.", "kind": "codex"}
]
EOF
solace tasks wait
```

> [!TIP]
> Press **F1** inside Solace for the full guide, with every command explained and example phrases to ask your agent for things.

## Integrations

One switch per CLI in *Settings > Agents*. With it, each agent tells Solace exactly what it is doing and learns to use the `solace` command:

| CLI | How it reports to Solace | What you get |
| --- | --- | --- |
| Claude Code | Hooks and status line | Exact state, context, and your 5-hour and weekly limits |
| Codex | Hooks | Exact state, including approval prompts |
| Antigravity CLI | Status line | Exact state and context |
| Kimi Code | Hooks | Exact state, including permissions |
| OpenCode | Its screen | State and context read from the screen |

Your configuration is respected: Solace adds only its own entries, keeps a backup before the first change and puts everything back when you switch the integration off.

<p align="center">
  <img src="assets/readme/shot-integraciones.png" alt="Agent settings with one switch per CLI" width="900">
</p>

<p align="center">
  <img src="assets/readme/discord-card.svg" alt="Illustration of the Discord activity: Playing Solace, Programando con Claude Code" width="460">
</p>

The optional **Discord** activity shows which agent you use, for example *"Coding with Claude Code"*, and never folders or project names.

## Personalization

Thirteen theme families, each with its own terminal palette: Solace, Graphite, Grove, Ember, **Catppuccin**, **Rosé Pine**, Tokyo Night, Kanagawa, Everforest, Flexoki, GitHub, Nord and Dracula. Accent color, fonts (Inter and JetBrains Mono), custom CSS and a theme editor, or import one from VS Code.

<p align="center">
  <img src="assets/readme/shot-temas.png" alt="Appearance settings with the available themes" width="900">
</p>

## Install

Download the installer from [GitHub Releases](https://github.com/angeldqr/solace/releases/latest):

| System | File |
| --- | --- |
| Windows 10/11 | `.exe` or `.msi` |
| macOS 11+ (Apple Silicon) | `.dmg` |
| Linux (x86_64) | `.AppImage` or `.deb` |

First steps:

1. Open your project with **+** next to *Spaces*.
2. Open an agent with the arrow next to the tabs' **+**.
3. In *Settings > Agents*, turn on the integration for the CLIs you use.

> [!NOTE]
> The macOS app is not notarized: the first time, right-click it and choose **Open**, or run `xattr -dr com.apple.quarantine /Applications/Solace.app`. On Linux only the AppImage updates itself. Windows installers are not signed yet ([details](docs/code-signing.md)).

<details>
<summary><b>Build from source</b></summary>

Requirements: Rust (stable, pinned in `rust-toolchain.toml`; MSVC on Windows), Node 24+, pnpm 10 and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev      # run the app
pnpm tauri build    # build installers
pnpm test           # frontend tests
cargo test --workspace
pnpm lint
```

The code is split into `crates/solace-core` (domain), `crates/solace-infra`, `crates/solace-cli` (the `solace` command), `src-tauri` (the desktop shell) and `src` (the React UI).

</details>

## Project status

> [!IMPORTANT]
> **Solace is in development.** New versions ship often and some things are still rough. The integrations with each CLI are tested, but those CLIs update often and one may stop working. Your feedback is what helps most.

Release notes are in [CHANGELOG.md](CHANGELOG.md) (in Spanish).

## Report a bug or suggest something

Something broken, or a better idea? Tell us with a GitHub form (a GitHub account is needed; the forms are in Spanish, English is welcome too):

<p align="center">
  <a href="https://github.com/angeldqr/solace/issues/new?template=bug.yml"><img alt="Report a bug" src="https://img.shields.io/badge/Report%20a%20bug-f38ba8?style=for-the-badge&labelColor=1e1e2e"></a>
  <a href="https://github.com/angeldqr/solace/issues/new?template=mejora.yml"><img alt="Suggest an improvement" src="https://img.shields.io/badge/Suggest%20an%20improvement-a6e3a1?style=for-the-badge&labelColor=1e1e2e"></a>
</p>

- Check the [issues](https://github.com/angeldqr/solace/issues) first in case it already exists.
- Include your Solace version (*Settings > About*), your system and the steps to reproduce it. Logs are in *Settings > About > Open log folder*.
- **Do not paste** keys, tokens, emails or personal paths in a public issue.
- Want to propose a code change? Open a *pull request* against `develop`.

## Privacy and license

Solace has no telemetry. Its only own network requests are update checks and downloads from GitHub Releases (can be turned off in *Settings > About*). Discord Rich Presence talks to Discord only while Discord is open. Agents you run follow their own privacy policies.

Licensed under [Apache-2.0](LICENSE).
