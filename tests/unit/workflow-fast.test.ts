/**
 * Dual-mode parity & hardening tests for rust/workflow-kit-fast (N-API v3 vs pure-TS fallback)
 * and Ponytail audit fixes (atomic writes, HTML escaping, ReDoS linearity).
 */
import { describe, it, expect } from 'vitest';
import * as fs from 'fs';
import * as os from 'os';
import * as path from 'path';
import {
    ALL_REVIEW_PATTERNS,
    analyzeTaskScores,
    analyzeTaskScoresJs,
    checkBannedCommandFast,
    checkBannedCommandJs,
    fingerprintResponse,
    fingerprintResponseJs,
    isNativeActive,
    quickSecurityScanFast,
    quickSecurityScanJs,
    reviewCode,
    reviewCodeJs,
    scoreMemoryBatch,
    scoreMemoryBatchJs,
} from '../../src/utils/workflow-fast';
import { escapeHtml, writeAtomicFileSync } from '../../src/utils/safe-io';

const ALL_RULES = ALL_REVIEW_PATTERNS.map((p) => p.rule);

describe('workflow-fast native/TS parity', () => {
    it('honors WORKFLOW_KIT_FORCE_JS=1 toggle', () => {
        if (process.env.WORKFLOW_KIT_FORCE_JS === '1') {
            expect(isNativeActive()).toBe(false);
        } else {
            expect(typeof isNativeActive()).toBe('boolean');
        }
    });

    it('matches reviewCodeJs and quickSecurityScanJs across all 20 rules (single-line and multi-line)', () => {
        const longLine = 'const pad = "' + 'x'.repeat(210) + '";';
        const sample = [
            'const q = "x" + userId + " SELECT * FROM users";',
            'exec(`rm ${userArg}`);',
            'const apiKey = "synth_token_123456";',
            'const out = eval(expr);',
            'el.innerHTML = userHtml;',
            'el.innerHTML = sanitize(userHtml);',
            'const url = "http://example.com/api";',
            'const local = "http://localhost:3000";',
            'const h = md5(data);',
            'console.log("debug");',
            '// TODO: clean up',
            'const small = 10; const magic = 42;',
            'try { run(); } catch (e) {}',
            longLine,
            'a(() => { b(() => { c(() => { return 1; }); }); });',
            'if (a == b) {}',
            'const raw = readFileSync("a.txt");',
            'for (let i = 0; i < n; i++) { db.findOne(i); }',
            'const re = new RegExp("abc");',
            'if (flag = true) {}',
            'function dead() {',
            '  return 1;',
            '  const unreachable = 2;',
            '}',
            'const obj = { "dup": 1, "dup": 2 };',
        ].join('\n');

        expect(reviewCode(sample, ALL_RULES)).toEqual(reviewCodeJs(sample, ALL_RULES));
        expect(quickSecurityScanFast(sample)).toEqual(quickSecurityScanJs(sample));

        // Partial enabled subset (disabled rules must not leak in multi-line pass)
        const subset = ALL_RULES.filter((r) => r !== 'no-eval' && r !== 'no-unreachable');
        expect(reviewCode(sample, subset)).toEqual(reviewCodeJs(sample, subset));
        expect(reviewCode(sample, subset).some((i) => i.rule === 'no-unreachable')).toBe(false);
    });

    it('matches checkBannedCommandJs on literals, built-ins, regex entries, and long del inputs (ReDoS-free)', () => {
        const list = ['rm -rf /', 'format c:', '/drop\\s+table/i'];
        const cmds = [
            'npm test',
            'RM   -rf "/"',
            'rm -fr ~',
            'dd of=/dev/sda if=/dev/zero',
            'cat x > /dev/nvme0n1',
            'DROP TABLE users;',
            'del ' + 'file.txt '.repeat(2000),
            'del ' + 'file.txt '.repeat(2000) + '/q',
        ];
        for (const cmd of cmds) {
            expect(checkBannedCommandFast(cmd, list)).toEqual(checkBannedCommandJs(cmd, list));
        }
    });

    it('matches fingerprintResponseJs on ASCII, whitespace variants, and Unicode/emoji', () => {
        const inputs = [
            '',
            '   \n\t  ',
            'Working on   the refactor.',
            ' WORKING on the\nrefactor. ',
            'Multi-lingual: café 日本語 🚀 response text!',
        ];
        for (const s of inputs) {
            expect(fingerprintResponse(s)).toEqual(fingerprintResponseJs(s));
        }
    });

    it('matches analyzeTaskScoresJs across inflections, multi-word keywords, and non-matches', () => {
        const inputs = [
            '',
            'Build the release pipeline',
            'Add a prefix to every log line',
            'Debug and fix the race condition bug',
            'Optimizing buttons, modals, and renaming comments',
            'Investigating deadlocks and memory performance issues in dashboard layout',
        ];
        for (const s of inputs) {
            expect(analyzeTaskScores(s)).toEqual(analyzeTaskScoresJs(s));
        }
    });

    it('matches scoreMemoryBatchJs including duplicate query terms and tags', () => {
        const contents = [
            'Fixed authentication bug in token refresh handler',
            'Styled responsive dashboard component button layout',
            'Renamed quick lint comments and removed unused import',
        ];
        const tags = [['bug', 'fix'], ['ui', 'component'], ['cleanup']];
        for (const q of ['fix bug auth', 'bug bug fix', 'component layout', 'zz']) {
            expect(Array.from(scoreMemoryBatch(q, contents, tags))).toEqual(
                Array.from(scoreMemoryBatchJs(q, contents, tags))
            );
        }
    });
});

describe('safe-io hardening helpers', () => {
    it('escapes HTML special characters against XSS', () => {
        expect(escapeHtml('<script>alert("x" & \'y\')</script>')).toBe(
            '&lt;script&gt;alert(&quot;x&quot; &amp; &#39;y&#39;)&lt;/script&gt;'
        );
    });

    it('writes files atomically without leaving temporary files behind', () => {
        const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'awk-atomic-'));
        try {
            const target = path.join(dir, 'state.json');
            writeAtomicFileSync(target, '{"ok":true}', 0o600);
            expect(fs.readFileSync(target, 'utf-8')).toBe('{"ok":true}');
            expect(fs.readdirSync(dir)).toEqual(['state.json']);
        } finally {
            fs.rmSync(dir, { recursive: true, force: true });
        }
    });
});
