# Changelog

All notable changes to Antigravity Workflow Kit will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [3.0.3] - 2026-12-16

### Added
- **Optional Rust N-API v3 Accelerator (`rust/workflow-kit-fast`)**: fat-LTO native crate accelerating linear-time 20-rule `CodeReviewer` scanning (**6.92x**), banned-command checking (**2.66x**), whole-word/inflection task classification (**4.52x**), streaming response fingerprinting (**2.15x**), and batch memory search scoring (**2.19x**). Bridged via `src/utils/workflow-fast.ts` with 100%-parity pure-TS fallback (`WORKFLOW_KIT_FORCE_JS=1`), dual-mode unit tests (`tests/unit/workflow-fast.test.ts`), and reproducible benchmark (`benchmarks/bench_rust_accel.mjs`, `npm run build:rust`, `npm run bench`).
- **Release & Open VSX Hardening**: updated `.github/workflows/release.yml` to attach `SHA256SUMS.txt` alongside `.vsix`, check Open VSX before publishing, and support `secrets.OVSX_PAT` (with `OPENVSX_TOKEN` fallback); updated `README.md` with live `for-the-badge` Open VSX version & download badges and replaced the legacy Ko-fi sponsor link in `src/ui/styles.ts` and `src/ui/dashboard.ts` with Buy Me a Coffee (`https://buymeacoffee.com/muhib.karim`).

### Security & Hardening
- **Webview XSS & CSP**: HTML-escaped all dynamic values in the Code Review and Session Memory webviews (`src/utils/safe-io.ts`) and added strict `Content-Security-Policy` headers.
- **Git command injection**: replaced shell-interpolated `exec(...)` calls in `src/providers/project-manager.ts` (`createBranchFromTask`, `commitProgress`, `getCurrentBranch`) with argument-array `execFile('git', ...)` calls, sanitized branch prefixes, and enforced command timeouts.
- **ReDoS & hot-path fixes**: replaced the nested-quantifier `del`/`erase` regex in `main_scripts/banned-commands.js` with a linear token scan, fixed `CodeReviewer` multi-line enabled-rule filtering and O(1) `Set` lookup, precompiled `ExitDetector` global regexes once at module load, cached `CDPHandler.getComposedScript()`, and serialized `CDPClient.injectPrompt()` payloads with `JSON.stringify`.
- **HTTP timeouts, atomic persistence & clean disposal**: added `AbortSignal.timeout(15000)` to GitHub/Jira fetches, added explicit `'timeout'` socket teardown on `AntigravityUsageProvider` HTTPS/HTTP requests, switched `@fix_plan.md`, `project-manager.json` (`0600`), and session memory writes to atomic temp-file + rename (`writeAtomicFileSync`), bounded in-memory session entries/index terms, guarded async CDP startup chains with `.catch()`, disposed `DashboardPanel` listeners/timers on close & `deactivate()`, and rejected pending CDP commands on `disconnectAll()`.

### Fixed
- **Packaging:** the VSIX now includes the `ws` module that `main_scripts/cdp-handler.js` requires. Without it the handler failed to load (`Cannot find module 'ws'`) and Auto-All silently did nothing; the published 3.0.2 package has the same contents. `.vscodeignore` is now an allow-list, so coverage reports, source maps and local tool settings are no longer packaged.
- **Deny-list:** the injected auto-accept script and `CodeReviewer.checkBannedCommands` now share one matcher (`main_scripts/banned-commands.js`). Entries match regardless of case, whitespace and quoting, so `rm  -rf /`, `rm -rf "/"` and similar no longer slip past `rm -rf /`. The built-in destructive patterns the README described (recursive `rm` of `/`, `~` or `$HOME` in any flag spelling or order, `dd of=/dev/…`, `format X:`, `del /s /f /q`, redirects to a block device) are now applied on the live auto-accept path; before, they existed only in a function nothing called.
- The deny-list is now checked for every approval button (Accept, Allow, Confirm, Apply, Retry), not only buttons containing "run" or "execute".
- A `workflowKit.bannedCommands` value that is a single string, or that contains empty or non-string entries, no longer disables the deny-list or crashes the click loop.
- **Autonomous loop:** the circuit breaker now actually stops a loop that makes no progress. The recovery budget used to be handed back on the first loop after every recovery attempt, so a stuck loop cycled through "recovery" until it hit the max-loop limit. It now stops after three loops without progress followed by at most three recovery attempts.
- The loop now passes each response to the progress tracker. Before, every loop got the same placeholder hash, so the breaker opened with "Same error repeated 5 times" on the sixth loop of a healthy session.
- The breaker counts errors and repeated responses separately, resets the error count after a clean loop, and no longer counts one bad loop twice. It also keeps its `totalOpens` count across resets.
- Stopping the loop and starting it again while a response was pending no longer leaves two loops running; a loop that throws no longer stays "running" forever; stopping during the pause between loops no longer leaves the previous run hanging.
- A prompt that cannot be injected now counts as a failure, so the documented "3 consecutive failures" stop is reachable.
- Progress is now the difference in git state between two loops (a new commit, a file that became modified or untracked, further edits to a modified file). It used to be the number of dirty files, so a loop that committed its work looked stuck and a tree that was already dirty looked like permanent progress.
- Model routing now selects the model in the editor's model picker when the choice changes, and announces and counts a switch only when it worked. `switchModel` always failed before: the injected snippet contained a TypeScript cast (a syntax error in the page) and searched for the model id instead of its label.
- After one model hit a rate limit, every later loop marked another healthy model as rate limited until none were left. `setCurrentModel` now keeps the model in use.
- Rate-limit detection no longer fires on ordinary answers that mention "capacity", "overloaded" or a rate limiter; it looks for specific phrases in short messages.
- **Rate limiter:** cancelling "Wait for Reset" used to restore the full hourly quota a few seconds later; it now just ends the wait. The countdown notification reports real progress instead of adding the elapsed percentage again on every tick.
- **Exit detector:** a negated or conditional completion phrase ("not all tasks are completed yet", "once the implementation is complete, …") no longer ends the loop. Stagnation is detected on the whole response, so different answers that open with the same sentence are not mistaken for repeats.
- **Task analyzer:** keywords match whole words (no more "ui" in "build" or "fix" in "prefix"). Nested and `+` checklist items in `@fix_plan.md` are picked up, so the loop no longer reports "all tasks completed" while indented items are open; checkboxes inside fenced code blocks are ignored.
- **Auto-accept could stay on after being turned off.** A connection sync that was already in flight reconnected and re-sent the start signal after the stop, and nothing was left to stop it. `start()` now gives up as soon as auto-accept is disabled or a newer sync began, and turning Auto-All off while the relaunch prompt is open no longer starts it once the prompt closes.
- Turning auto-accept off now also reaches a page whose connection had dropped since the last poll, and waits for the pages to acknowledge before closing the sockets.
- The autonomous loop's CDP connection is now closed when the loop stops and when the extension is deactivated. Commands still waiting on a closed connection fail immediately (they used to hang), and waiting for a response ends as soon as the connection is lost instead of polling for the full timeout.
- `Run Code Review` created a new diagnostic collection on every run and never disposed one; it now reuses a single collection that is disposed with the extension. `deactivate()` returns a promise so the editor waits for the stop signal.
- **Settings:** seven settings the code writes (`mcpEnabled`, `memoryEnabled`, `codeReviewEnabled`, `voiceControlEnabled`, `notificationsEnabled`, `multiAgentEnabled`, `autoTestGeneration`) were not declared in `package.json`. VS Code rejects updates to undeclared settings, so *Toggle MCP Server*, *Toggle Voice Control* and *Start Multi-Agent Task* failed. They are declared now, described as the experimental scaffolds they are.
- **Dashboard:** the seven experimental switches did nothing; they now store their setting. Toggles are rendered from the live configuration, so a switch no longer flips back within 15 seconds while the setting stays changed. Usage text from the language server is HTML-escaped. The switches and notifications for scaffold modules no longer claim more than they do.
- **Project sync** no longer destroys `@fix_plan.md`: a failed GitHub or Jira fetch used to be treated as "no issues" and the plan was overwritten with an empty one. A failed fetch now aborts the sync, and fetched issues are merged into the existing tasks (ticked boxes stay ticked, no duplicates) instead of replacing them.
- Activating the extension no longer creates a `.workflow-kit/memory/` folder in every workspace; it is created when something is first saved.
- **Relauncher:** workspace folder paths were written into the macOS/Linux relaunch script inside double quotes, where the shell still expands `$(…)` and backticks. They are now single-quoted. The script is written to a fresh private directory instead of a fixed file name in the shared temp directory, and the setup prompt says what it changes.
- The packaging test now builds the bundle itself. It relied on a `dist/` directory from an earlier build, so it failed in CI, where the tests run before the build step.
- Tests for the CDP handler and client wait for the condition they check (a socket closing, a request arriving) instead of sleeping for a fixed time, which was too short on a cold or busy machine.
- A CDP handler that fails to load is now reported with an error notification instead of only a log line, and no longer prevents the rest of the extension from starting.
- Model IDs in `src/utils/constants.ts` now match the IDs declared in `package.json` settings (e.g. `claude-opus-4.5-thinking`), so display labels and rate-limit model fallback resolve the configured model.
- `npm run lint` now has an ESLint configuration; CI workflow now triggers on the `master` branch.
- `npm run package` uses `docs/MARKETPLACE.md` as the VSIX README; legacy `out/` and root `extension.js` are no longer packaged.

### Changed
- **CI:** `ci.yml` is now the single gating workflow (lint, type check, tests with coverage, build, package, a smoke test that loads the CDP handler from the built VSIX, and a production-dependency audit, on Node 22 and 24) plus a gitleaks job. The duplicate `ci-cd.yml`, which let lint and test failures pass, is removed; its publish steps moved to `release.yml`, which runs the same gates first, checks that the tag matches `package.json`, and reads tokens from the environment. All actions are pinned to commit SHAs, jobs have timeouts, and Dependabot watches npm and GitHub Actions.
- Both CDP connections now use ports 9000–9010; the autonomous loop's client used to scan up to 9030 while auto-accept and the README used 9010. The unused, deny-list-free `clickAcceptButtons` helper is removed from the loop's client.
- `npm run lint` now fails on warnings (`--max-warnings 0`); the 38 existing warnings are fixed. The scaffold modules that nothing used (`mcp-server`, `model-provider`, `notification-manager`) are no longer imported by the entry point, so they are no longer bundled.
- Lockfile: `npm audit fix` applied (clears the two high-severity advisories in the packaging toolchain). Seven moderate, development-only `minimatch` advisories remain; fixing them needs major upgrades of the lint and packaging tools.
- An approval whose nearby code block matches the deny-list is left for you to click, including file edits. A Run/Execute button with no readable command text next to it is still clicked, and is now logged and counted as `unverified` in the auto-accept stats.

### Removed
- The stale committed build output (`out/` and the root `extension.js`). It referenced commands that no longer exist, had no matching sources, and was neither loaded nor packaged.
- Unreferenced modules `src/settings-panel.ts`, `src/providers/auto-accept-bundle.ts` and `src/providers/model-scraper.ts` (the second contained an auto-clicker with no deny-list), the unused `VERSION` constant, and the three "specification-style" test suites that tested inline copies of the logic instead of `src/`. The test-loop detector now has a test against the real module.

### Added
- **Dead-man switch for auto-accept:** the script injected into the editor now stops clicking by itself when it has not received a signal from the extension for 20 seconds (the extension signals every 5), so it cannot outlive a crashed or killed extension host.
- `SECURITY.md`: how to report a vulnerability, and what the remote-debugging port, auto-accept, the deny-list, the autonomous loop and project sync mean for your machine.
- README: quickstart, a safety-model section that says exactly what the deny-list matches and what it does not, an updated architecture diagram, and corrections (Node.js 22.12+ rather than 20+, one status-bar toggle rather than three, how the circuit breaker and recovery interact, which modules are scaffolds that are not connected to the agent). `docs/MARKETPLACE.md` and `CONTRIBUTING.md` are corrected the same way. The stale test-run image is removed.
- Unit tests against the real `src/core` modules and a manifest consistency test (54 tests total).

---

## [3.0.2] - 2026-09-24

### Changed
- Renamed to Antigravity Workflow Kit (new extension ID ai-dev-2024.antigravity-workflow-kit). Commands and settings now use the workflowKit.* prefix; the autonomous loop mode is now called Autopilot Mode.

---

## [3.0.1] - 2024-12-30

### Added
- **Enable All / Disable All Buttons**: One-click batch toggling of all 12 features from the dashboard
- All toggles now auto-save immediately (no need to click Save button)

### Fixed
- **CDP Auto-Prompt**: Now automatically prompts for relaunch when Auto-All is enabled but CDP is not available
- Users will see "Setup & Restart" dialog on first use to enable auto-accept

### Published
- ✅ Open VSX: https://open-vsx.org/extension/ai-dev-2024/antigravity-workflow-kit
- ✅ GitHub: https://github.com/muhib-karim/antigravity-workflow-kit/releases

---

## [3.0.0] - 2024-12-30 🚀 Major Feature Release

### 🆕 New Features (9 Modules Added)

#### 🔴 P0 — Near-Term Priority
- **MCP Server Integration**: Model Context Protocol with 10 AI-callable tools for file operations, terminal commands, workspace info, diagnostics, and git
- **Persistent Session Memory**: Context tracking across sessions with semantic search and automatic summarization
- **AI Code Review**: Security scanning with 15+ vulnerability patterns (SQL injection, XSS, hardcoded secrets, etc.) and VS Code diagnostics integration
- **Project Management Integration**: Jira & GitHub Issues sync, @fix_plan.md automation, branch and PR generation

#### 🟡 P1/P2 — Medium-Term Priority
- **Voice Control**: Natural language commands ("Workflow Kit start autonomous", "switch to Claude") with VS Code Speech API integration
- **Multi-Agent Orchestration**: 5 specialized agents (Researcher, Implementer, Reviewer, Tester, Planner) with parallel task execution

#### 🟢 P3 — Experimental
- **Autonomous Test Generator**: Multi-framework support (Vitest, Jest, Mocha), edge case detection, coverage parsing
- **Custom Model Provider**: BYOM support for Anthropic, Google, OpenAI, Ollama with unified API and cost tracking
- **Smart Notifications**: Slack, Discord, webhook integrations with quiet hours and daily summaries

### 📦 New Commands
- `workflowKit.toggleMcp` — Toggle MCP Server
- `workflowKit.toggleVoice` — Toggle Voice Control
- `workflowKit.generateTests` — Generate Tests for Current File
- `workflowKit.runCodeReview` — Run Code Review
- `workflowKit.startMultiAgent` — Start Multi-Agent Task
- `workflowKit.showMemory` — Show Session Memory
- `workflowKit.syncProjectTasks` — Sync Project Tasks (Jira/GitHub)

### ⚙️ New Configuration Settings
- `workflowKit.mcpEnabled` — MCP server toggle
- `workflowKit.memoryEnabled` — Persistent memory toggle
- `workflowKit.codeReviewEnabled` — Code review toggle
- `workflowKit.voiceControlEnabled` — Voice control toggle
- `workflowKit.notificationsEnabled` — Notifications toggle
- `workflowKit.multiAgentEnabled` — Multi-agent toggle
- `workflowKit.autoTestGeneration` — Auto test generation toggle

### 📊 Technical
- Bundle size: 293.6kb (up from 221.9kb)
- ~3,550 lines of new code across 9 modules
- Full TypeScript strict mode compliance

---

## [2.15.0] - 2024-12-30

### Fixed
- **CRITICAL: Auto-Accept Not Working in Non-Background Mode**: The static poll loop was using generic selectors that missed Antigravity's `.bg-ide-button-background` accept buttons. Now uses IDE-specific selectors.

### Changed
- **Simplified Status Bar**: Removed clutter (Auto-All, Multi-Tab items). Now shows single toggle + settings gear.
- Removed VS Code Marketplace references (Open VSX only)

---

## [2.14.0] - 2024-12-30

### Added
- **Dashboard Screenshot**: Updated dashboard preview for marketplace and GitHub
- **Verified Release**: Full functionality verification of all autonomous features

### Fixed
- **CRITICAL: Auto-All Not Working**: Fixed path resolution bug in `cdp-handler.js` that prevented the auto-accept script from loading. The `getComposedScript()` function was using incorrect relative path `../main_scripts/full_cdp_script.js` instead of just `full_cdp_script.js` in the same directory.

### Verified Working
- ✅ AI Autonomous Mode with intelligent model selection
- ✅ Test-loop detector for feature completeness detection
- ✅ Circuit breaker and recovery strategies
- ✅ Rate limiting and API quota management
- ✅ Auto-All and Multi-Tab modes

### Technical
- Code quality improvements and cleanup
- Build verification with TypeScript strict mode

---

## [2.11.0] - 2024-12-30

### Added
- **Model Quota Logging**: Track which operations consume which model quotas with delta logging between fetches
- **Professional Publishing**: Complete GitHub repository with banners, screenshots, and documentation

### Changed
- Updated feature status: All core features now operational
- Improved documentation with usage explanation

---

## [2.10.1] - 2024-12-30

### Fixed
- **Exit Detection**: Loop now properly stops when all tasks in `@fix_plan.md` are complete
- **No More Loop Forever**: Removed generic prompt fallback that kept loop running indefinitely
- **Cleaner Exit**: Returns null and stops when no goal or tasks exist

## [2.10.0] - 2024-12-30

### Added (Ralph Claude Code Features)
- **Test Loop Detection**: Automatically exits after 3 consecutive test-only loops (configurable via `workflowKit.maxConsecutiveTestLoops`)
- **Hourly Rate Limiting**: Configurable max calls per hour (`workflowKit.maxCallsPerHour`, default: 100)
- **API Limit Handling**: User prompt to wait or exit when rate limit reached (with countdown timer)
- **Execution Timeout**: Configurable timeout per loop (`workflowKit.executionTimeout`, default: 15 minutes)

### Changed
- Renamed project to "Antigravity Workflow Kit" (capital A and G)

## [2.9.2] - 2024-12-30

### Brand & Documentation
- **New Logo**: Modern, abstract design symbolizing the 'Workflow Kit' concept.
- **Documentation Overhaul**: Complete rewrite of README.md with visual badges, star history, and improved layout.
- **Visual Identity**: Added new banner images and consistent styling.

## [2.9.1] - 2024-12-30

### Fixed
- **Critical**: Fixed CDP port mismatch in autonomous loop - changed from 9222-9232 to 9000-9030 to match working Auto-All handler
- Autonomous Mode should now properly connect to Antigravity browser
- Minor stability improvements

### Known Issues
- **Autonomous Mode (Workflow Kit)**: Not triggering due to CDP port mismatch between Auto-All handler (ports 9000-9030) and autonomous loop client (ports 9222-9232)
- **Model Switching**: Not executing because autonomous loop never starts
- **Usage Dashboard**: May show null values

---

## [2.9.0] - 2024-12-29

### Added
- Auto-enable prerequisites when enabling Autonomous Mode or Smart Model Switching
- Enhanced model switching notifications with model names and reasoning

### Fixed
- Circuit breaker reset functionality
- Recovery strategy improvements

---

## [2.8.x] - 2024-12-28

### Added
- Circuit breaker pattern to prevent runaway loops
- Recovery strategies for error handling
- Rate limit detection and automatic model fallback
- Progress tracker for session statistics

---

## [2.7.x] - 2024-12-27

### Added
- Task analyzer for intelligent model selection
- Exit detection patterns
- Auto git commit feature

### Changed
- Improved model selection algorithm

---

## [2.6.0] - 2024-12-26

### Added
- Dashboard panel with feature toggles
- Model preference configuration per task type
- Session statistics display

---

## [2.5.0] - 2024-12-25

### Added
- Smart Model Switching based on task type
- Model labels matching Antigravity UI

---

## [2.0.0] - 2024-12-20

### Added
- Complete rewrite with TypeScript
- Workflow Kit Autonomous Mode concept
- Status bar with multiple toggles
- Multi-tab mode for parallel development

### Changed
- Separated concerns into modular architecture
- CDP handling split between working legacy handler and new TypeScript client

---

## [1.x.x] - Earlier Versions

### Initial Features
- Auto-All mode for accepting file edits and commands
- Basic CDP integration
- Banned command filtering

---

## Feature Status Summary

| Feature | Status | Notes |
|---------|--------|-------|
| Auto-All Mode | ✅ Working | Uses main_scripts/cdp-handler.js |
| Multi-Tab Mode | ✅ Working | Requires Auto-All enabled |
| Status Bar | ✅ Working | 4 items: Auto-All, Multi-Tab, Workflow Kit, Settings |
| Dashboard | ✅ Working | UI functional, usage display, settings persist |
| Autonomous Loop | ✅ Working | Continuous AI development with model switching |
| Model Switching | ✅ Working | Task-based automatic selection |
| Usage Display | ✅ Working | Real-time quota from AntiGravity API |
| Circuit Breaker | ✅ Working | Error recovery and loop protection |
| Rate Limiting | ✅ Working | Configurable hourly limits |
| Quota Logging | ✅ New | Track which operations consume quota |
