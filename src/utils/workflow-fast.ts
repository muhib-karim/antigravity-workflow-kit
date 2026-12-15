/**
 * Native Rust N-API v3 acceleration bridge (`rust/workflow-kit-fast`) with
 * 100%-parity pure-TypeScript fallback (`WORKFLOW_KIT_FORCE_JS=1`).
 *
 * Accelerates:
 *  - Linear-time 20-rule CodeReviewer static analysis & quick security scan
 *  - Linear-time banned-command normalization & built-in destructive detection
 *  - Single-pass streaming response fingerprinting (ExitDetector & ProgressTracker)
 *  - Whole-word + inflection task keyword classification (TaskAnalyzer)
 *  - Batch memory relevance scoring (MemoryManager)
 *
 * @module utils/workflow-fast
 */

import * as fs from 'fs';
import * as path from 'path';
import { TASK_KEYWORDS } from './constants';
import bannedCommands = require('../../main_scripts/banned-commands');

export interface FastReviewIssue {
    type: 'security' | 'quality' | 'performance' | 'style' | 'bug';
    severity: 'critical' | 'high' | 'medium' | 'low' | 'info';
    line?: number;
    message: string;
    suggestion?: string;
    rule: string;
}

export interface FastFingerprint {
    hash: string;
    fingerprint: string;
}

export interface FastTaskScores {
    reasoning: number;
    frontend: number;
    quick: number;
}

export interface FastBannedCheckOutcome {
    blocked: boolean;
    reason?: string;
    pattern?: string;
    pendingRegexIndices: number[];
    normalized: string;
}

interface NativeAddon {
    reviewCode(code: string, enabledRules: string[]): FastReviewIssue[];
    quickSecurityScan(code: string): FastReviewIssue[];
    normalizeCommand(command: string): string;
    matchBuiltinBanned(command: string): string | null;
    checkBannedFast(command: string, list: string[]): FastBannedCheckOutcome;
    fingerprintResponse(response: string): FastFingerprint;
    analyzeTaskScores(description: string): FastTaskScores;
    scoreMemoryBatch(query: string, contents: string[], tagsLists: string[][]): Uint32Array;
}

let nativeAddon: NativeAddon | null = null;
let loadAttempted = false;

/**
 * Load the optional Rust N-API v3 addon unless disabled via `WORKFLOW_KIT_FORCE_JS=1`.
 */
export function loadNative(): NativeAddon | null {
    if (process.env.WORKFLOW_KIT_FORCE_JS === '1') return null;
    if (loadAttempted) return nativeAddon;
    loadAttempted = true;

    const candidates = [
        path.join(__dirname, '..', '..', 'rust', 'workflow-kit-fast', 'workflow_kit_fast.node'),
        path.join(__dirname, '..', 'rust', 'workflow-kit-fast', 'workflow_kit_fast.node'),
    ];
    for (const candidate of candidates) {
        if (!fs.existsSync(candidate)) continue;
        try {
            // eslint-disable-next-line @typescript-eslint/no-require-imports -- optional native N-API v3 binary
            nativeAddon = require(candidate) as NativeAddon;
            return nativeAddon;
        } catch {
            // ABI mismatch or unsupported architecture -> fall back cleanly to pure TS
        }
    }
    return null;
}

/**
 * True when the compiled fat-LTO Rust N-API v3 addon is active.
 */
export function isNativeActive(): boolean {
    return loadNative() !== null;
}

// ---------------------------------------------------------------------------
// Pure-TS reference implementations (100% parity fallback)
// ---------------------------------------------------------------------------

export interface ReviewRuleDef {
    pattern: RegExp;
    type: FastReviewIssue['type'];
    severity: FastReviewIssue['severity'];
    message: string;
    rule: string;
}

export const SECURITY_PATTERNS: ReviewRuleDef[] = [
    {
        pattern: /(['"`])\s*\+\s*\w+\s*\+\s*\1.*(?:SELECT|INSERT|UPDATE|DELETE|FROM|WHERE)/i,
        type: 'security',
        severity: 'critical',
        message: 'Potential SQL injection vulnerability - use parameterized queries',
        rule: 'sql-injection',
    },
    {
        pattern: /exec\s*\(\s*[`'"].*\$\{/,
        type: 'security',
        severity: 'critical',
        message: 'Potential command injection - avoid string interpolation in shell commands',
        rule: 'command-injection',
    },
    {
        pattern: /(?:password|secret|api[_-]?key|token|auth)\s*[=:]\s*['"`][^'"` ]{8,}/i,
        type: 'security',
        severity: 'high',
        message: 'Possible hardcoded secret detected - use environment variables',
        rule: 'hardcoded-secret',
    },
    {
        pattern: /\beval\s*\(/,
        type: 'security',
        severity: 'high',
        message: 'Avoid using eval() - it can execute arbitrary code',
        rule: 'no-eval',
    },
    {
        pattern: /\.innerHTML\s*=(?!.*sanitize)/i,
        type: 'security',
        severity: 'high',
        message: 'innerHTML assignment may lead to XSS - sanitize input or use textContent',
        rule: 'xss-innerhtml',
    },
    {
        pattern: /http:\/\/(?!localhost|127\.0\.0\.1)/,
        type: 'security',
        severity: 'medium',
        message: 'Insecure HTTP URL detected - use HTTPS',
        rule: 'insecure-http',
    },
    {
        pattern: /(?:md5|sha1)\s*\(/i,
        type: 'security',
        severity: 'medium',
        message: 'Weak hash algorithm detected - use SHA-256 or better',
        rule: 'weak-crypto',
    },
];

export const QUALITY_PATTERNS: ReviewRuleDef[] = [
    {
        pattern: /console\.(log|debug|info)\(/,
        type: 'quality',
        severity: 'low',
        message: 'Console statement found - remove before production',
        rule: 'no-console',
    },
    {
        pattern: /\/\/\s*(TODO|FIXME|HACK|XXX):/i,
        type: 'quality',
        severity: 'info',
        message: 'Unresolved TODO/FIXME comment',
        rule: 'no-todo',
    },
    {
        pattern: /(?<!\w)(?!0|1|2|-1)\d{2,}(?!\w)/,
        type: 'quality',
        severity: 'low',
        message: 'Magic number detected - consider using a named constant',
        rule: 'no-magic-numbers',
    },
    {
        pattern: /catch\s*\([^)]*\)\s*\{\s*\}/,
        type: 'quality',
        severity: 'medium',
        message: 'Empty catch block - errors should be handled or logged',
        rule: 'no-empty-catch',
    },
    {
        pattern: /.{200,}/,
        type: 'style',
        severity: 'low',
        message: 'Line exceeds 200 characters - consider breaking up',
        rule: 'max-line-length',
    },
    {
        pattern: /\)\s*=>\s*\{[^}]*\)\s*=>\s*\{[^}]*\)\s*=>\s*\{/,
        type: 'quality',
        severity: 'medium',
        message: 'Deeply nested callbacks - consider async/await or Promise chains',
        rule: 'no-callback-hell',
    },
    {
        pattern: /[^=!]==[^=]/,
        type: 'quality',
        severity: 'low',
        message: 'Use strict equality (===) instead of loose equality (==)',
        rule: 'eqeqeq',
    },
];

export const PERFORMANCE_PATTERNS: ReviewRuleDef[] = [
    {
        pattern: /(?:readFileSync|writeFileSync|existsSync|mkdirSync)\s*\(/,
        type: 'performance',
        severity: 'medium',
        message: 'Synchronous file operation - consider using async version',
        rule: 'no-sync-io',
    },
    {
        pattern: /for\s*\([^)]+\)\s*\{[^}]*(?:SELECT|findOne|findById|query)/i,
        type: 'performance',
        severity: 'high',
        message: 'Possible N+1 query pattern - batch database operations',
        rule: 'n-plus-one',
    },
    {
        pattern: /new\s+RegExp\s*\([^)]+\)/,
        type: 'performance',
        severity: 'low',
        message: 'Consider using regex literal instead of RegExp constructor if pattern is static',
        rule: 'prefer-regex-literal',
    },
];

export const BUG_PATTERNS: ReviewRuleDef[] = [
    {
        pattern: /if\s*\([^=]*[^=!<>]=[^=][^)]*\)/,
        type: 'bug',
        severity: 'high',
        message: 'Assignment in conditional - did you mean to use == or ===?',
        rule: 'no-cond-assign',
    },
    {
        pattern: /return\s+[^;]+;\s*\n\s*[a-zA-Z]/,
        type: 'bug',
        severity: 'medium',
        message: 'Possible unreachable code after return statement',
        rule: 'no-unreachable',
    },
    {
        pattern: /(['"`])(\w+)\1\s*:[^,}]+,\s*\1\2\1\s*:/,
        type: 'bug',
        severity: 'high',
        message: 'Duplicate object key detected',
        rule: 'no-dupe-keys',
    },
];

export const ALL_REVIEW_PATTERNS: ReviewRuleDef[] = [
    ...SECURITY_PATTERNS,
    ...QUALITY_PATTERNS,
    ...PERFORMANCE_PATTERNS,
    ...BUG_PATTERNS,
];

function matchCallbackHellLinear(text: string): boolean {
    let count = 0;
    for (let i = 0; i < text.length; i++) {
        const ch = text.charCodeAt(i);
        if (ch === 125 /* } */) {
            count = 0;
            continue;
        }
        if (ch === 41 /* ) */) {
            let j = i + 1;
            while (j < text.length && /\s/.test(text[j])) j++;
            if (text[j] === '=' && text[j + 1] === '>') {
                j += 2;
                while (j < text.length && /\s/.test(text[j])) j++;
                if (text[j] === '{') {
                    count++;
                    if (count >= 3) return true;
                    i = j;
                }
            }
        }
    }
    return false;
}

function testRuleJs(def: ReviewRuleDef, text: string): boolean {
    if (def.rule === 'max-line-length') {
        let run = 0;
        for (let i = 0; i < text.length; i++) {
            const c = text.charCodeAt(i);
            if (c === 10 || c === 13 || c === 0x2028 || c === 0x2029) {
                run = 0;
            } else {
                run++;
                if (run >= 200) return true;
            }
        }
        return false;
    }
    if (def.rule === 'no-callback-hell') {
        return matchCallbackHellLinear(text);
    }
    return def.pattern.test(text);
}

export function reviewCodeJs(code: string, enabledRules: Iterable<string>): FastReviewIssue[] {
    const enabledSet = enabledRules instanceof Set ? enabledRules : new Set(enabledRules);
    const activePatterns = ALL_REVIEW_PATTERNS.filter((p) => enabledSet.has(p.rule));
    const issues: FastReviewIssue[] = [];
    const foundRules = new Set<string>();
    const lines = code.split('\n');

    for (let i = 0; i < lines.length; i++) {
        const line = lines[i];
        for (const p of activePatterns) {
            if (p.rule === 'no-unreachable') continue;
            if (testRuleJs(p, line)) {
                foundRules.add(p.rule);
                issues.push({
                    type: p.type,
                    severity: p.severity,
                    line: i + 1,
                    message: p.message,
                    rule: p.rule,
                });
            }
        }
    }

    for (const p of activePatterns) {
        if (foundRules.has(p.rule)) continue;
        if (p.rule === 'insecure-http' || p.rule === 'no-console' || p.rule === 'max-line-length') continue;
        if (testRuleJs(p, code)) {
            issues.push({
                type: p.type,
                severity: p.severity,
                message: p.message,
                rule: p.rule,
            });
        }
    }

    return issues;
}

export function reviewCode(code: string, enabledRules: Iterable<string>): FastReviewIssue[] {
    const addon = loadNative();
    if (addon) {
        const list = Array.isArray(enabledRules) ? enabledRules : Array.from(enabledRules);
        const raw = addon.reviewCode(code, list);
        return raw.map((item) => {
            const issue: FastReviewIssue = {
                type: item.type,
                severity: item.severity,
                message: item.message,
                rule: item.rule,
            };
            if (item.line !== undefined && item.line !== null) {
                issue.line = item.line;
            }
            return issue;
        });
    }
    return reviewCodeJs(code, enabledRules);
}

export function quickSecurityScanJs(code: string): FastReviewIssue[] {
    const issues: FastReviewIssue[] = [];
    for (const p of SECURITY_PATTERNS) {
        if (p.severity !== 'critical' && p.severity !== 'high') continue;
        if (p.pattern.test(code)) {
            issues.push({
                type: p.type,
                severity: p.severity,
                message: p.message,
                rule: p.rule,
            });
        }
    }
    return issues;
}

export function quickSecurityScanFast(code: string): FastReviewIssue[] {
    const addon = loadNative();
    if (addon) {
        return addon.quickSecurityScan(code).map((item) => ({
            type: item.type,
            severity: item.severity,
            message: item.message,
            rule: item.rule,
        }));
    }
    return quickSecurityScanJs(code);
}

export function checkBannedCommandJs(command: string, bannedList: unknown): { blocked: boolean; reason?: string; pattern?: string } {
    return bannedCommands.check(command, bannedList);
}

export function checkBannedCommandFast(command: string, bannedList: unknown): { blocked: boolean; reason?: string; pattern?: string } {
    const addon = loadNative();
    if (!addon) {
        return bannedCommands.check(command, bannedList);
    }
    const raw = String(command ?? '');
    const list = bannedCommands.toList(bannedList);
    const res = addon.checkBannedFast(raw, list);
    if (res.pendingRegexIndices.length > 0) {
        return bannedCommands.check(raw, list);
    }
    if (res.blocked) {
        return {
            blocked: true,
            reason: res.reason ?? undefined,
            pattern: res.pattern ?? undefined,
        };
    }
    return { blocked: false };
}

export function fingerprintResponseJs(response: string): FastFingerprint {
    const normalized = (response || '').toLowerCase().replace(/\s+/g, ' ').trim();
    if (!normalized) {
        return { hash: '', fingerprint: '0:0' };
    }
    let hash = 0;
    for (let i = 0; i < normalized.length; i++) {
        hash = ((hash << 5) - hash + normalized.charCodeAt(i)) | 0;
    }
    const hex = hash.toString(16);
    return { hash: hex, fingerprint: `${normalized.length}:${hex}` };
}

export function fingerprintResponse(response: string): FastFingerprint {
    const addon = loadNative();
    if (addon) {
        return addon.fingerprintResponse(response || '');
    }
    return fingerprintResponseJs(response);
}

const keywordPatterns = new Map<string, RegExp>();
function keywordPattern(keyword: string): RegExp {
    let pattern = keywordPatterns.get(keyword);
    if (!pattern) {
        const escaped = keyword.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
        const body = keyword.endsWith('e')
            ? `${escaped.slice(0, -1)}(?:e|es|ed|ing)`
            : `${escaped}(?:s|es|ed|ing)?`;
        pattern = new RegExp(`\\b${body}\\b`);
        keywordPatterns.set(keyword, pattern);
    }
    return pattern;
}

export function analyzeTaskScoresJs(description: string): FastTaskScores {
    const lower = (description || '').toLowerCase();
    const count = (keywords: readonly string[]) => {
        let total = 0;
        for (const kw of keywords) {
            if (keywordPattern(kw).test(lower)) total++;
        }
        return total;
    };
    return {
        reasoning: count(TASK_KEYWORDS.reasoning),
        frontend: count(TASK_KEYWORDS.frontend),
        quick: count(TASK_KEYWORDS.quick),
    };
}

export function analyzeTaskScores(description: string): FastTaskScores {
    const addon = loadNative();
    if (addon) {
        return addon.analyzeTaskScores(description || '');
    }
    return analyzeTaskScoresJs(description);
}

function tokenizeMemoryJs(text: string): string[] {
    return text
        .toLowerCase()
        .replace(/[^\w\s]/g, ' ')
        .split(/\s+/)
        .filter((w) => w.length > 2);
}

export function scoreMemoryBatchJs(query: string, contents: string[], tagsLists: string[][]): Uint32Array {
    const queryWords = tokenizeMemoryJs(query);
    const out = new Uint32Array(contents.length);
    if (queryWords.length === 0) return out;

    for (let i = 0; i < contents.length; i++) {
        const entryWords = new Set(tokenizeMemoryJs(contents[i]));
        const entryTags = new Set((tagsLists[i] || []).map((t) => t.toLowerCase()));
        let score = 0;
        for (const w of queryWords) {
            if (entryWords.has(w)) score += 1;
            if (entryTags.has(w)) score += 2;
        }
        out[i] = score;
    }
    return out;
}

export function scoreMemoryBatch(query: string, contents: string[], tagsLists: string[][]): Uint32Array {
    const addon = loadNative();
    if (addon) {
        return addon.scoreMemoryBatch(query, contents, tagsLists);
    }
    return scoreMemoryBatchJs(query, contents, tagsLists);
}
