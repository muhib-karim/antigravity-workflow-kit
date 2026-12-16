<div align="center">
  <img src="docs/assets/brand/banner.png" alt="Antigravity Workflow Kit" width="100%" />

  

<!-- vet-brand-kit:start -->
<p align="center">
  <img src="docs/assets/brand/logo.svg" alt="Antigravity Workflow Kit logo" width="60" height="60">
</p>

<p align="center">
  <a href="https://open-vsx.org/extension/ai-dev-2024/antigravity-workflow-kit"><img src="docs/assets/brand/btn-openvsx.svg" alt="Open VSX Store"></a>
  <a href="#quickstart"><img src="docs/assets/brand/btn-quickstart.svg" alt="Install"></a>
  <a href="#security"><img src="docs/assets/brand/btn-safety.svg" alt="Safety Guards"></a>
  <a href="SECURITY.md"><img src="docs/assets/brand/btn-security.svg" alt="Security"></a>
</p>
<!-- vet-brand-kit:end -->
<p><strong>Auto-accept, autonomous loops and safety rails for the Antigravity IDE.</strong></p>

  [![License: MIT](https://img.shields.io/github/license/muhib-karim/antigravity-workflow-kit?style=flat-square&color=blue)](LICENSE)
  [![Top language](https://img.shields.io/github/languages/top/muhib-karim/antigravity-workflow-kit?style=flat-square)](https://github.com/muhib-karim/antigravity-workflow-kit)
  [![CI](https://github.com/muhib-karim/antigravity-workflow-kit/actions/workflows/ci.yml/badge.svg)](https://github.com/muhib-karim/antigravity-workflow-kit/actions/workflows/ci.yml)
  [![Open VSX](https://img.shields.io/open-vsx/v/ai-dev-2024/antigravity-workflow-kit?style=for-the-badge&color=22C55E&label=Open%20VSX)](https://open-vsx.org/extension/ai-dev-2024/antigravity-workflow-kit)
  [![Open VSX Downloads](https://img.shields.io/open-vsx/dt/ai-dev-2024/antigravity-workflow-kit?style=for-the-badge&color=38BDF8&label=Open%20VSX%20Downloads)](https://open-vsx.org/extension/ai-dev-2024/antigravity-workflow-kit)
  [![Total Downloads](https://img.shields.io/github/downloads/muhib-karim/antigravity-workflow-kit/total?style=for-the-badge&color=22C55E&label=Total%20Downloads)](https://github.com/muhib-karim/antigravity-workflow-kit/releases)
  [![Latest Release](https://img.shields.io/github/v/release/muhib-karim/antigravity-workflow-kit?style=for-the-badge&color=F6B13E&label=Release)](https://github.com/muhib-karim/antigravity-workflow-kit/releases/latest)
  [![GitHub Stars](https://img.shields.io/github/stars/muhib-karim/antigravity-workflow-kit?style=for-the-badge&color=FBBF24&label=Stars)](https://github.com/muhib-karim/antigravity-workflow-kit/stargazers)
  [![GitHub Forks](https://img.shields.io/github/forks/muhib-karim/antigravity-workflow-kit?style=for-the-badge&color=38BDF8&label=Forks)](https://github.com/muhib-karim/antigravity-workflow-kit/network/members)
  [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-Support-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=071222&labelColor=0B192E)](https://buymeacoffee.com/muhib.karim)

  [Quickstart](#quickstart) • [Features](#features) • [Safety model](#safety-model) • [Usage](#usage) • [Architecture](#architecture) • [Development](#development) • [Limitations](#limitations)
</div>

---


<!-- vet-poster:start -->
<p align="center">
  <img src="docs/assets/brand/poster.png" alt="Antigravity Workflow Kit architecture overview" width="100%">
</p>
<!-- vet-poster:end -->

## What it is

**Antigravity Workflow Kit** is a VS Code–compatible extension written in TypeScript for the
[Antigravity](https://antigravity.google/) AI editor. It connects to the editor's own UI over the
**Chrome DevTools Protocol (CDP)** and clicks the approval buttons (*Accept*, *Run*, *Apply*, …) on AI-proposed
file edits and terminal commands for you. An approval whose command matches a deny-list is left for you to click.
On top of that it adds an experimental **autonomous loop**: it sends the next unchecked item of a `@fix_plan.md`
checklist to the chat, waits for the response, and stops itself through a circuit breaker and an exit detector
when it stops making progress.

The extension is published on Open VSX as
[`ai-dev-2024.antigravity-workflow-kit`](https://open-vsx.org/extension/ai-dev-2024/antigravity-workflow-kit).

## Quickstart

1. **Install.** Search for **"Antigravity Workflow Kit"** in Antigravity's Extensions view, or open the
   [Open VSX page](https://open-vsx.org/extension/ai-dev-2024/antigravity-workflow-kit). A `.vsix` from
   [GitHub Releases](https://github.com/muhib-karim/antigravity-workflow-kit/releases) can be installed with
   `Ctrl/Cmd+Shift+P` → **Extensions: Install from VSIX…**
2. **Turn it on.** Click **Workflow Kit: OFF** in the status bar (or run *Workflow Kit: Toggle Extension ON/OFF*).
   Auto-accept needs the editor to run with a remote-debugging port. If it does not, the extension offers
   **Setup & Restart**, which adds `--remote-debugging-port=9000` to your Antigravity shortcut and relaunches it.
   Read the [safety model](#safety-model) before you accept.
3. **Check the deny-list.** Review `workflowKit.bannedCommands` in Settings and add what you never want auto-run.
4. **Optional: the autonomous loop (beta).** Put a checklist in `@fix_plan.md` at the workspace root (the one in
   this repository is an example) and run *Workflow Kit: Toggle Autonomous Loop*.

From source you need **Node.js 22.12 or newer**:

```bash
git clone https://github.com/muhib-karim/antigravity-workflow-kit.git
cd antigravity-workflow-kit
npm ci
npm run compile      # esbuild bundle -> dist/extension.js
npm run package      # antigravity-workflow-kit-<version>.vsix (uses docs/MARKETPLACE.md as its README)
```

## Features

| Area | What it does | Where |
|------|--------------|-------|
| **Auto-All** | Finds Antigravity's CDP endpoint on ports 9000–9010, offers to relaunch the editor with `--remote-debugging-port` if there is none, and injects a script that clicks approval buttons | `main_scripts/cdp-handler.js`, `main_scripts/relauncher.js`, `main_scripts/full_cdp_script.js`, `src/extension.ts` |
| **Banned commands** | Deny-list (`workflowKit.bannedCommands`) plus built-in destructive patterns, checked before any approval button is clicked. See [Safety model](#safety-model) | `main_scripts/banned-commands.js` (also used by `src/core/code-reviewer.ts`) |
| **Multi-Tab** | Rotates across conversation tabs, with a background overlay | `main_scripts/full_cdp_script.js` |
| **Autonomous loop** *(beta)* | Sends the first unchecked `- [ ]` item of `@fix_plan.md` (or a goal) to the chat each iteration, with a call limit per hour, a per-loop timeout and a maximum number of loops | `src/core/autonomous-loop.ts`, `rate-limiter.ts`, `src/providers/cdp-client.ts` |
| **Circuit breaker** | CLOSED → HALF_OPEN → OPEN after 3 loops without workspace changes, 5 consecutive errors or 5 repeated responses. The loop then tries up to 3 recovery strategies, resetting the breaker each time, and stops when they are used up | `src/core/circuit-breaker.ts`, `recovery-strategies.ts` |
| **Exit detection** | Stops on completion phrases, a response repeated 3 times, 3 consecutive failures, or several test-only loops in a row | `src/core/exit-detector.ts`, `test-loop-detector.ts` |
| **Model routing** | Keyword-based task classification (reasoning / frontend / quick / general) mapped to configurable preferred models. When the choice changes, the loop tries to select it in the editor's model picker and only announces a switch that worked | `src/core/task-analyzer.ts`, `model-selector.ts`, `src/providers/cdp-client.ts` |
| **Code review** | 20 regex rules (security, quality, performance, bug patterns) with a score, shown as diagnostics for the current file | `src/core/code-reviewer.ts` |
| **Test generator** | Writes a test-file skeleton for the current file | `src/core/test-generator.ts` |
| **Project sync** | Adds open GitHub issues or Jira tickets to the tasks already in `@fix_plan.md` (configured in `.workflow-kit/project-manager.json`). The file is rewritten as a plain checklist, and left untouched if a fetch fails | `src/providers/project-manager.ts` |
| **Dashboard** | Webview with the main toggles, model preferences, loop settings and session stats | `src/ui/dashboard.ts` |

**Scaffolds, not features yet.** These modules exist and have commands or dashboard switches (which only store a
setting), but nothing connects them to the agent or the loop: the MCP-style tool registry (`src/providers/mcp-server.ts`, in-process only), the
multi-agent orchestrator (`src/core/agent-orchestrator.ts`, task execution is a placeholder), voice commands
(`src/ui/voice-controller.ts`, a command parser without speech input), notifications
(`src/core/notification-manager.ts`), session memory (`src/core/memory-manager.ts`) and the custom model
providers (`src/providers/model-provider.ts`).

Background mode overlay showing progress per conversation tab (screenshot from an earlier release):

<img src="media/background-mode.png" alt="Background mode overlay in Antigravity" width="100%" />

## Safety model

Auto-accept means the AI's edits and terminal commands run without you reading them first. The deny-list is a
safety net, not a sandbox.

**What is checked.** Before clicking any approval button, the injected script reads the code block next to it and
skips the button when the text matches:

- an entry of `workflowKit.bannedCommands`. Entries match regardless of case, whitespace and quoting, anywhere in
  the text, so the default `rm -rf /` also stops `sudo rm  -rf "/tmp/x"`. An entry written as `/pattern/flags` is
  a regular expression;
- a built-in destructive pattern, which applies whatever the list contains: recursive `rm` of an absolute or home
  path in any flag spelling or order (`rm -fr /`, `rm -r -f ~`, `rm --recursive --force $HOME`), `dd` writing to
  `/dev/…`, `format X:`, `del` with `/s`, `/f` or `/q`, and redirects to a block device.

A skipped button stays on screen for you to decide. That includes a file edit whose code block contains a banned
string.

**What is not.**

- If no command text can be found next to a *Run* button (for example after an Antigravity UI change), the button
  **is still clicked**. This is logged and counted as `unverified` in the auto-accept stats.
- The matcher only sees the text shown in the editor. It cannot see through aliases, scripts, `eval`, encoded
  payloads or a destructive command it has no pattern for.
- Buttons are recognised by their label (`accept`, `run`, `retry`, `apply`, `execute`, `confirm`, `allow`), in
  every page the debugging port exposes on ports 9000–9010.
- The remote-debugging port is unauthenticated: while it is open, any local process can drive the editor.
  **Setup & Restart** changes your Antigravity shortcut so the port stays enabled on later launches.

**Turning it off.** *Workflow Kit: OFF* tells every page to stop and closes the connections. The clicking itself
runs inside the editor page, so the extension also signals it every 5 seconds; a page that hears nothing for 20
seconds (for example because the extension host crashed) stops clicking on its own.

See [SECURITY.md](SECURITY.md) for how to report a vulnerability and for the full list of things to know.

## Usage

The status bar has one **Workflow Kit: ON/OFF** item, which toggles auto-accept and shows the loop counter while
the autonomous loop runs, and a ⚙️ item that opens the dashboard. Everything is also in the Command Palette:

| Command | ID |
|---------|----|
| Workflow Kit: Toggle Extension ON/OFF | `workflowKit.toggleExtension` |
| Workflow Kit: Toggle Auto-All Mode | `workflowKit.toggleAutoAll` |
| Workflow Kit: Toggle Multi-Tab Mode | `workflowKit.toggleMultiTab` |
| Workflow Kit: Toggle Autonomous Loop | `workflowKit.toggleAutopilotMode` |
| Workflow Kit: Open Dashboard | `workflowKit.openSettings` |
| Workflow Kit: Run Code Review | `workflowKit.runCodeReview` |
| Workflow Kit: Generate Tests for Current File | `workflowKit.generateTests` |
| Workflow Kit: Sync Project Tasks (Jira/GitHub) | `workflowKit.syncProjectTasks` |
| Workflow Kit: Show Session Memory | `workflowKit.showMemory` |
| Workflow Kit: Toggle MCP Server *(scaffold)* | `workflowKit.toggleMcp` |
| Workflow Kit: Toggle Voice Control *(scaffold)* | `workflowKit.toggleVoice` |
| Workflow Kit: Start Multi-Agent Task *(scaffold)* | `workflowKit.startMultiAgent` |

**Autonomous loop.** Each iteration takes the first `- [ ]` item of `@fix_plan.md` and sends it as a prompt. The
loop does not tick items itself; the model is expected to check the box when the task is done. With no
`@fix_plan.md` and no goal, the loop stops immediately.

### Key settings

| Setting | Default | Description |
|---------|---------|-------------|
| `workflowKit.autoAllEnabled` | `false` | Auto-accept file edits and commands |
| `workflowKit.multiTabEnabled` | `false` | Work across all conversation tabs |
| `workflowKit.bannedCommands` | `rm -rf /`, `rm -rf ~`, `format c:`, `del /f /s /q` | Never auto-accepted (see [Safety model](#safety-model)) |
| `workflowKit.pollFrequency` | `1000` | Auto-accept polling interval in ms |
| `workflowKit.autopilotModeEnabled` | `false` | Autonomous loop |
| `workflowKit.maxLoopsPerSession` | `100` | The loop stops after this many iterations |
| `workflowKit.loopInterval` | `30` | Seconds between iterations |
| `workflowKit.maxCallsPerHour` | `100` | Prompts per hour before the loop asks whether to wait |
| `workflowKit.executionTimeout` | `15` | Minutes to wait for one response |
| `workflowKit.maxConsecutiveTestLoops` | `3` | Stop after this many test-only responses in a row |
| `workflowKit.autoGitCommit` | `false` | `git add -A && git commit` every 10 loops |
| `workflowKit.autoSwitchModels` | `true` | Classify each task and pick a preferred model |
| `workflowKit.preferredModelForReasoning` | `claude-opus-4.5-thinking` | Model for debugging / architecture tasks |
| `workflowKit.preferredModelForFrontend` | `gemini-3-pro-high` | Model for UI tasks |
| `workflowKit.preferredModelForQuick` | `gemini-3-flash` | Model for small tasks |

The full list is in `package.json` under `contributes.configuration`.

## Architecture

```mermaid
flowchart LR
    subgraph Ext["Extension host (dist/extension.js, bundled from src/)"]
        UI["Status bar + Dashboard<br/>src/ui"]
        Loop["Autonomous loop<br/>core/autonomous-loop"]
        Guard["Circuit breaker · Recovery<br/>Exit detector · Rate limiter"]
        Route["Task analyzer → Model selector"]
        Client["CDP client<br/>providers/cdp-client"]
        Tools["Code review · Test generator<br/>Project sync · scaffolds"]
    end
    subgraph Scripts["main_scripts (plain JS, loaded at runtime)"]
        Handler["cdp-handler.js"]
        Relaunch["relauncher.js"]
        Inject["banned-commands.js +<br/>full_cdp_script.js<br/>(injected into the editor UI)"]
    end
    Plan[("@fix_plan.md")]
    AG["Antigravity editor UI<br/>--remote-debugging-port 9000"]

    UI --> Loop
    UI --> Tools
    Plan --> Loop
    Loop --> Route
    Loop --> Guard
    Loop --> Client
    Client -- "prompt in, response out (WebSocket / CDP)" --> AG
    UI --> Handler
    Handler -- "WebSocket / CDP" --> AG
    Handler --> Inject
    Inject -- "click Accept / Run unless banned" --> AG
    Relaunch -. "restarts with the CDP flag" .-> AG
```

- **`src/`** is TypeScript, bundled by esbuild into `dist/extension.js`. `vscode` is kept external.
- **`main_scripts/`** holds plain JavaScript that the extension loads with `require()` at runtime:
  `cdp-handler.js` (finds the CDP endpoint, connects with [`ws`](https://github.com/websockets/ws), injects the
  auto-accept script), `relauncher.js` (restarts the editor with the debugging flag) and `banned-commands.js`
  (the deny-list matcher). The VSIX therefore ships `main_scripts/` and `node_modules/ws/` next to the bundle;
  `.vscodeignore` is an allow-list and `tests/unit/packaging.test.ts` checks the result.
- There are two CDP connections, both on ports 9000–9010: `cdp-handler.js` for auto-accept, and
  `src/providers/cdp-client.ts` for the autonomous loop, which types the prompt into the chat and reads the last
  response. The loop's connection is closed whenever the loop stops.
- Configuration is read through a typed singleton (`src/utils/config.ts`) backed by `DEFAULT_CONFIG` in
  `src/utils/constants.ts`.

## Development

Requires Node.js 22.12 or newer (the test runner and `vsce` need it).

```bash
npm ci
npm run lint            # ESLint (typescript-eslint recommended); warnings fail
npm run typecheck       # tsc --noEmit, strict mode
npm test                # vitest
npm run test:coverage   # vitest with a v8 coverage report
npm run compile         # esbuild bundle
npm run package         # VSIX
```

Tests live in `tests/`:

- `tests/unit/*.test.ts` run the real modules. The autonomous loop is driven end to end with a mocked editor and
  a mocked `git`; the injected auto-accept script runs in a `vm` context with a small fake DOM; the packaging test
  inspects what `vsce` would put in the VSIX; the manifest test keeps `package.json`, `src/extension.ts` and
  `DEFAULT_CONFIG` in step.
- `tests/mocks/vscode.ts` is a stateful mock of the `vscode` API. Like VS Code, it rejects updates to settings
  that `package.json` does not declare.
- `tests/helpers/` holds the harness for the injected script and a stub "installed extension" used to observe what
  `src/extension.ts` asks the CDP handler and relauncher to do.

CI (`.github/workflows/ci.yml`) runs lint, type check, tests with coverage, build, packaging, a smoke test that
loads the CDP handler from the built VSIX and a production-dependency audit on Node 22 and 24, plus a gitleaks
scan, for every push to `master` and every pull request. `release.yml` runs the same gates when a `v*` tag is
pushed, then creates the GitHub Release and publishes.

## Optional Rust N-API v3 Acceleration

CPU-heavy static analysis, command safety matching, task classification, response fingerprinting, and memory scoring
are accelerated by an optional fat-LTO Rust N-API v3 crate (`rust/workflow-kit-fast/`), bridged through
`src/utils/workflow-fast.ts` with a 100%-parity pure-TypeScript fallback (`WORKFLOW_KIT_FORCE_JS=1`). When the
native `.node` binary is absent or `WORKFLOW_KIT_FORCE_JS=1` is set, the extension falls back to pure TypeScript
transparently.

```bash
npm run build:rust                       # builds fat-LTO rust/workflow-kit-fast -> workflow_kit_fast.node
npm run bench                            # asserts 100% parity & runs median-of-25 benchmark
WORKFLOW_KIT_FORCE_JS=1 npm test         # run full Vitest suite on pure-TS fallback
cargo test --release --manifest-path rust/workflow-kit-fast/Cargo.toml
cargo clippy --all-targets --manifest-path rust/workflow-kit-fast/Cargo.toml -- -D warnings
```

Measured median timings (Node v22.23.5, `rustc 1.100.1`, fat-LTO release profile, 100% parity asserted before timing):

| Workload | Pure TS/JS (median ms) | Rust N-API v3 (median ms) | Speedup |
|---|---:|---:|---:|
| CodeReviewer 20-rule scan (2,000-line TS file) | 74.17 | 10.72 | **6.92x** |
| Banned-command safety check (2,000 commands) | 15.36 | 5.76 | **2.66x** |
| Task keyword classification (2,000 tasks) | 7.08 | 1.57 | **4.52x** |
| Response fingerprinting (282 KB response) | 6.38 | 2.98 | **2.15x** |
| Memory search batch scoring (1,000 entries) | 3.75 | 1.71 | **2.19x** |

## Project structure

```
├── src/
│   ├── extension.ts          # activation, command registration, CDP wiring
│   ├── core/                 # loop, circuit breaker, recovery, exit/test-loop detection, rate limiting,
│   │                         # task analysis, model selection, code review, test generator, scaffolds
│   ├── providers/            # CDP client, project sync, usage meters, scaffolds
│   ├── ui/                   # dashboard, status bar, styles, voice scaffold
│   └── utils/                # config, constants, logger, safe-io, workflow-fast Rust N-API bridge
├── main_scripts/             # runtime CDP handler, relauncher, deny-list matcher, injected auto-accept script
├── rust/workflow-kit-fast/   # optional fat-LTO Rust N-API v3 accelerator crate
├── benchmarks/               # reproducible Rust vs pure-TS parity benchmark
├── tests/                    # vitest suites, test helpers and the vscode mock
├── media/                    # icon and screenshots
├── docs/                     # banner, MARKETPLACE.md (the README packaged into the VSIX)
└── .github/                  # ci.yml, release.yml, dependabot.yml
```

## Limitations

- **Depends on Antigravity's internal UI.** Buttons, the chat input and responses are found through DOM selectors
  over CDP, so an Antigravity update can break auto-accept or the autonomous loop without warning.
- **The autonomous loop is beta.** It measures progress by comparing the git state of the workspace between
  loops (new commits, changed or new files), so it needs a git repository; without one every loop counts as no
  progress and the circuit breaker stops the session.
- **Use auto-accept with care.** See the [safety model](#safety-model).
- **Usage meters in the dashboard are Windows-only**; they are read from the local Antigravity language server
  with `wmic` and `netstat`.
- The scaffold modules listed under [Features](#features) have no automated tests and are not connected to the
  agent.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Please run `npm run lint && npm run typecheck && npm test` before opening
a PR, and add a regression test with every fix.

## Security

See [SECURITY.md](SECURITY.md).

## Tech stack

- **Language:** TypeScript, plain JavaScript for injected/runtime scripts, and optional Rust (N-API v3)
- **Tools:** esbuild, Vitest, ESLint, WebSocket (`ws`)
- **CI:** GitHub Actions

## License

[MIT](LICENSE)

---

## Support

<p align="center">
  If <strong>Antigravity Workflow Kit</strong> saves you time, consider supporting ongoing development:
</p>
<p align="center">
  <a href="https://buymeacoffee.com/muhib.karim" target="_blank" rel="noopener noreferrer">
    <img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" height="48">
  </a>
</p>
