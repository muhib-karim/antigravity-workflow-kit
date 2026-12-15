#!/usr/bin/env node
/**
 * Reproducible benchmark: Fat-LTO Rust N-API v3 (`rust/workflow-kit-fast`) vs Pure-TS fallback.
 *
 * Usage:
 *   npm run build:rust
 *   npm run compile
 *   node benchmarks/bench_rust_accel.mjs
 */

import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { performance } from 'node:perf_hooks';
import { fileURLToPath } from 'node:url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const root = join(__dirname, '..');
const require = createRequire(import.meta.url);

const nativePath = join(root, 'rust', 'workflow-kit-fast', 'workflow_kit_fast.node');
if (!existsSync(nativePath)) {
    console.error('Native Rust addon not found. Build with `npm run build:rust` first.');
    process.exit(1);
}
const native = require(nativePath);
const bannedJs = require(join(root, 'main_scripts', 'banned-commands.js'));

// Pure-JS reference helpers (mirroring src/utils/workflow-fast.ts)
const ALL_RULES = [
    ['sql-injection', /(['"`])\s*\+\s*\w+\s*\+\s*\1.*(?:SELECT|INSERT|UPDATE|DELETE|FROM|WHERE)/i, 'security', 'critical'],
    ['command-injection', /exec\s*\(\s*[`'"].*\$\{/, 'security', 'critical'],
    ['hardcoded-secret', /(?:password|secret|api[_-]?key|token|auth)\s*[=:]\s*['"`][^'"` ]{8,}/i, 'security', 'high'],
    ['no-eval', /\beval\s*\(/, 'security', 'high'],
    ['xss-innerhtml', /\.innerHTML\s*=(?!.*sanitize)/i, 'security', 'high'],
    ['insecure-http', /http:\/\/(?!localhost|127\.0\.0\.1)/, 'security', 'medium'],
    ['weak-crypto', /(?:md5|sha1)\s*\(/i, 'security', 'medium'],
    ['no-console', /console\.(log|debug|info)\(/, 'quality', 'low'],
    ['no-todo', /\/\/\s*(TODO|FIXME|HACK|XXX):/i, 'quality', 'info'],
    ['no-magic-numbers', /(?<!\w)(?!0|1|2|-1)\d{2,}(?!\w)/, 'quality', 'low'],
    ['no-empty-catch', /catch\s*\([^)]*\)\s*\{\s*\}/, 'quality', 'medium'],
    ['max-line-length', /.{200,}/, 'style', 'low'],
    ['no-callback-hell', /\)\s*=>\s*\{[^}]*\)\s*=>\s*\{[^}]*\)\s*=>\s*\{/, 'quality', 'medium'],
    ['eqeqeq', /[^=!]==[^=]/, 'quality', 'low'],
    ['no-sync-io', /(?:readFileSync|writeFileSync|existsSync|mkdirSync)\s*\(/, 'performance', 'medium'],
    ['n-plus-one', /for\s*\([^)]+\)\s*\{[^}]*(?:SELECT|findOne|findById|query)/i, 'performance', 'high'],
    ['prefer-regex-literal', /new\s+RegExp\s*\([^)]+\)/, 'performance', 'low'],
    ['no-cond-assign', /if\s*\([^=]*[^=!<>]=[^=][^)]*\)/, 'bug', 'high'],
    ['no-unreachable', /return\s+[^;]+;\s*\n\s*[a-zA-Z]/, 'bug', 'medium'],
    ['no-dupe-keys', /(['"`])(\w+)\1\s*:[^,}]+,\s*\1\2\1\s*:/, 'bug', 'high'],
];
const ALL_RULE_NAMES = ALL_RULES.map((r) => r[0]);

function reviewJs(code) {
    const issues = [];
    const found = new Set();
    const lines = code.split('\n');
    for (let i = 0; i < lines.length; i++) {
        const line = lines[i];
        for (const [rule, pat] of ALL_RULES) {
            if (rule === 'no-unreachable') continue;
            if (pat.test(line)) {
                found.add(rule);
                issues.push({ rule, line: i + 1 });
            }
        }
    }
    for (const [rule, pat] of ALL_RULES) {
        if (found.has(rule)) continue;
        if (rule === 'insecure-http' || rule === 'no-console' || rule === 'max-line-length') continue;
        if (pat.test(code)) issues.push({ rule });
    }
    return issues;
}

const TASK_KEYWORDS = {
    reasoning: ['debug', 'fix', 'error', 'bug', 'issue', 'problem', 'investigate', 'analyze', 'optimize', 'refactor', 'architecture', 'design', 'complex', 'algorithm', 'performance', 'memory', 'race condition', 'deadlock'],
    frontend: ['ui', 'ux', 'css', 'style', 'layout', 'component', 'react', 'vue', 'angular', 'html', 'responsive', 'animation', 'theme', 'design', 'button', 'form', 'modal', 'dashboard', 'page', 'screen'],
    quick: ['rename', 'typo', 'comment', 'format', 'lint', 'import', 'export', 'simple', 'quick', 'minor', 'small', 'cleanup', 'remove', 'delete'],
};
const kwMap = new Map();
function kwPat(kw) {
    let r = kwMap.get(kw);
    if (!r) {
        const esc = kw.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
        const body = kw.endsWith('e') ? `${esc.slice(0, -1)}(?:e|es|ed|ing)` : `${esc}(?:s|es|ed|ing)?`;
        r = new RegExp(`\\b${body}\\b`);
        kwMap.set(kw, r);
    }
    return r;
}
function analyzeTaskJs(desc) {
    const lower = desc.toLowerCase();
    const c = (list) => list.reduce((acc, k) => acc + (kwPat(k).test(lower) ? 1 : 0), 0);
    return { reasoning: c(TASK_KEYWORDS.reasoning), frontend: c(TASK_KEYWORDS.frontend), quick: c(TASK_KEYWORDS.quick) };
}

function fingerprintJs(text) {
    const normalized = text.toLowerCase().replace(/\s+/g, ' ').trim();
    if (!normalized) return { hash: '', fingerprint: '0:0' };
    let hash = 0;
    for (let i = 0; i < normalized.length; i++) hash = ((hash << 5) - hash + normalized.charCodeAt(i)) | 0;
    const hex = hash.toString(16);
    return { hash: hex, fingerprint: `${normalized.length}:${hex}` };
}

function tokenizeJs(text) {
    return text.toLowerCase().replace(/[^\w\s]/g, ' ').split(/\s+/).filter((w) => w.length > 2);
}
function scoreMemoryJs(query, contents, tagsLists) {
    const qWords = tokenizeJs(query);
    const out = new Uint32Array(contents.length);
    for (let i = 0; i < contents.length; i++) {
        const ws = new Set(tokenizeJs(contents[i]));
        const ts = new Set(tagsLists[i].map((t) => t.toLowerCase()));
        let s = 0;
        for (const w of qWords) {
            if (ws.has(w)) s += 1;
            if (ts.has(w)) s += 2;
        }
        out[i] = s;
    }
    return out;
}

// Build realistic benchmark workloads
const codeCorpus = Array.from({ length: 2000 }, (_, i) => {
    if (i % 200 === 0) return `export function handle_${i}(x: number) { console.log(x); return x + 42; } // TODO: optimize`;
    if (i % 333 === 0) return `const raw_${i} = readFileSync("config.json"); if (a == b) { eval("x"); }`;
    return `export function computeMetric_${i}(input: number, scale = 1): number { return Math.round((input + 1) * scale); }`;
}).join('\n');

const defaultBanned = ['rm -rf /', 'rm -rf ~', 'format c:', 'del /f /s /q'];
const commands = Array.from({ length: 2000 }, (_, i) =>
    i % 10 === 0 ? `sudo rm -fr "/tmp/cache_${i}" && echo done` : `npm run test -- --filter suite_${i} --reporter verbose`
);

const tasks = Array.from({ length: 2000 }, (_, i) =>
    i % 3 === 0
        ? `Investigate and fix race condition bug in memory optimizer #${i}`
        : i % 3 === 1
            ? `Build responsive modal dashboard button layout component #${i}`
            : `Rename minor typo in comment and lint import formatting #${i}`
);

const largeResponse = Array.from(
    { length: 3000 },
    (_, i) => `Step ${i}: Refactored module src/core/worker_${i}.ts   and verified all unit tests pass cleanly.\n`
).join('');

const memContents = Array.from(
    { length: 1000 },
    (_, i) => `Session note #${i}: Investigated authentication middleware bug, updated token cache and unit test suite for handler_${i}.ts`
);
const memTags = Array.from({ length: 1000 }, (_, i) => (i % 2 === 0 ? ['bug', 'fix', 'test'] : ['feature', 'api']));

// 100% Parity assertions before timing
{
    const jsRev = reviewJs(codeCorpus);
    const rsRev = native.reviewCode(codeCorpus, ALL_RULE_NAMES).map((x) => (x.line != null ? { rule: x.rule, line: x.line } : { rule: x.rule }));
    assert.deepEqual(rsRev, jsRev);

    for (const cmd of commands.slice(0, 50)) {
        const j = bannedJs.check(cmd, defaultBanned);
        const r = native.checkBannedFast(cmd, defaultBanned);
        assert.equal(r.blocked, j.blocked);
    }

    for (const t of tasks.slice(0, 50)) {
        assert.deepEqual(native.analyzeTaskScores(t), analyzeTaskJs(t));
    }

    const batchBanned = native.checkBannedBatch(commands.slice(0, 50), defaultBanned);
    for (let i = 0; i < 50; i++) {
        assert.equal(batchBanned[i] === 1, bannedJs.check(commands[i], defaultBanned).blocked);
    }
    const batchTasks = native.analyzeTaskScoresBatch(tasks.slice(0, 50));
    for (let i = 0; i < 50; i++) {
        const j = analyzeTaskJs(tasks[i]);
        assert.deepEqual({ reasoning: batchTasks[i * 3], frontend: batchTasks[i * 3 + 1], quick: batchTasks[i * 3 + 2] }, j);
    }
    assert.deepEqual(native.fingerprintResponse(largeResponse), fingerprintJs(largeResponse));
    assert.deepEqual(
        Array.from(native.scoreMemoryBatch('fix authentication bug test', memContents, memTags)),
        Array.from(scoreMemoryJs('fix authentication bug test', memContents, memTags))
    );
}

function bench(fn, iters = 25, warmup = 5) {
    for (let i = 0; i < warmup; i++) fn();
    const times = [];
    for (let i = 0; i < iters; i++) {
        const t0 = performance.now();
        fn();
        times.push(performance.now() - t0);
    }
    times.sort((a, b) => a - b);
    return times[Math.floor(times.length / 2)];
}

const rows = [];
function compare(label, jsFn, rustFn) {
    const jsMs = bench(jsFn);
    const rustMs = bench(rustFn);
    rows.push({ label, jsMs, rustMs, speedup: jsMs / rustMs });
}

compare(
    'CodeReviewer 20-rule scan (2,000-line TS file)',
    () => reviewJs(codeCorpus),
    () => native.reviewCode(codeCorpus, ALL_RULE_NAMES)
);
compare(
    'Banned-command safety check (2,000 commands)',
    () => commands.map((c) => bannedJs.check(c, defaultBanned)),
    () => native.checkBannedBatch(commands, defaultBanned)
);
compare(
    'Task keyword classification (2,000 tasks)',
    () => tasks.map(analyzeTaskJs),
    () => native.analyzeTaskScoresBatch(tasks)
);
compare(
    `Response fingerprinting (${Math.round(largeResponse.length / 1024)} KB response)`,
    () => fingerprintJs(largeResponse),
    () => native.fingerprintResponse(largeResponse)
);
compare(
    'Memory search batch scoring (1,000 entries)',
    () => scoreMemoryJs('fix authentication bug test', memContents, memTags),
    () => native.scoreMemoryBatch('fix authentication bug test', memContents, memTags)
);

console.log(`Antigravity Workflow Kit Rust N-API v3 Benchmark (Node ${process.version}, native=true)\n`);
console.log('| Workload | Pure TS/JS (median ms) | Rust N-API v3 (median ms) | Speedup |');
console.log('| --- | ---: | ---: | ---: |');
for (const r of rows) {
    console.log(`| ${r.label} | ${r.jsMs.toFixed(2)} | ${r.rustMs.toFixed(2)} | **${r.speedup.toFixed(2)}x** |`);
}
