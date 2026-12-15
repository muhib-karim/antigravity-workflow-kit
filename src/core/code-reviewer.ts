/**
 * Antigravity Workflow Kit - AI Code Reviewer
 * Automated security and quality review for AI-generated code
 * @module core/code-reviewer
 */

import * as vscode from 'vscode';
import { createLogger } from '../utils/logger';
import {
    ALL_REVIEW_PATTERNS,
    checkBannedCommandFast,
    quickSecurityScanFast,
    reviewCode,
} from '../utils/workflow-fast';

const log = createLogger('CodeReviewer');

// ============ Types ============
export interface ReviewIssue {
    type: 'security' | 'quality' | 'performance' | 'style' | 'bug';
    severity: 'critical' | 'high' | 'medium' | 'low' | 'info';
    line?: number;
    message: string;
    suggestion?: string;
    rule: string;
}

export interface ReviewResult {
    passed: boolean;
    issues: ReviewIssue[];
    score: number; // 0-100
    summary: string;
    reviewedAt: number;
}

// ============ Code Reviewer Class ============
export class CodeReviewer {
    private allPatterns = ALL_REVIEW_PATTERNS;

    private enabledRules: Set<string> = new Set();
    private disabledRules: Set<string> = new Set();
    private minSeverityToBlock: ReviewIssue['severity'] = 'high';

    constructor() {
        // Enable all rules by default
        this.enabledRules = new Set(this.allPatterns.map(p => p.rule));
    }

    // ============ Configuration ============
    setMinBlockSeverity(severity: ReviewIssue['severity']): void {
        this.minSeverityToBlock = severity;
    }

    enableRule(rule: string): void {
        this.enabledRules.add(rule);
        this.disabledRules.delete(rule);
    }

    disableRule(rule: string): void {
        this.disabledRules.add(rule);
        this.enabledRules.delete(rule);
    }

    // ============ Main Review Function ============
    review(code: string, filename?: string): ReviewResult {
        const lineCount = code.split('\n').length;
        log.debug(`Reviewing ${filename ?? 'code'}: ${lineCount} lines`);

        const activeRules: string[] = [];
        for (const p of this.allPatterns) {
            if (!this.disabledRules.has(p.rule) && this.enabledRules.has(p.rule)) {
                activeRules.push(p.rule);
            }
        }

        const issues: ReviewIssue[] = reviewCode(code, activeRules);

        // Calculate score
        const score = this.calculateScore(issues);

        // Determine if review passes
        const sevOrder: ReviewIssue['severity'][] = ['critical', 'high', 'medium', 'low', 'info'];
        const blockThreshold = sevOrder.indexOf(this.minSeverityToBlock);
        const hasBlockingIssue = issues.some(i => sevOrder.indexOf(i.severity) <= blockThreshold);

        const passed = !hasBlockingIssue;

        // Generate summary
        const summary = this.generateSummary(issues, score, passed);

        log.info(`Review complete: ${passed ? 'PASSED' : 'FAILED'} (score: ${score})`);

        return {
            passed,
            issues,
            score,
            summary,
            reviewedAt: Date.now()
        };
    }

    // ============ Review Specific File Diff ============
    reviewDiff(oldCode: string, newCode: string): ReviewResult {
        // Only review the new code (what was added/changed)
        return this.review(newCode);
    }

    // ============ Quick Security Scan ============
    quickSecurityScan(code: string): { safe: boolean; criticalIssues: ReviewIssue[] } {
        const issues: ReviewIssue[] = quickSecurityScanFast(code);

        return {
            safe: issues.length === 0,
            criticalIssues: issues
        };
    }

    // ============ Scoring ============
    private calculateScore(issues: ReviewIssue[]): number {
        let score = 100;

        const deductions: Record<ReviewIssue['severity'], number> = {
            critical: 30,
            high: 15,
            medium: 8,
            low: 3,
            info: 1
        };

        for (const issue of issues) {
            score -= deductions[issue.severity];
        }

        return Math.max(0, score);
    }

    // ============ Summary Generation ============
    private generateSummary(issues: ReviewIssue[], score: number, passed: boolean): string {
        if (issues.length === 0) {
            return '✅ No issues found. Code looks clean!';
        }

        const byType: Record<string, number> = {};

        for (const issue of issues) {
            byType[issue.type] = (byType[issue.type] || 0) + 1;
        }

        const typeSummary = Object.entries(byType)
            .map(([t, c]) => `${c} ${t}`)
            .join(', ');

        const emoji = passed ? '✅' : '❌';
        const status = passed ? 'Passed' : 'Needs attention';

        return `${emoji} ${status} (Score: ${score}/100)\nIssues: ${typeSummary}`;
    }

    // ============ VS Code Integration ============
    showDiagnostics(document: vscode.TextDocument, issues: ReviewIssue[]): vscode.Diagnostic[] {
        const diagnostics: vscode.Diagnostic[] = [];

        const severityMap: Record<ReviewIssue['severity'], vscode.DiagnosticSeverity> = {
            critical: vscode.DiagnosticSeverity.Error,
            high: vscode.DiagnosticSeverity.Error,
            medium: vscode.DiagnosticSeverity.Warning,
            low: vscode.DiagnosticSeverity.Information,
            info: vscode.DiagnosticSeverity.Hint
        };

        for (const issue of issues) {
            const line = Math.max(0, (issue.line || 1) - 1);
            const range = new vscode.Range(line, 0, line, 1000);

            const diagnostic = new vscode.Diagnostic(
                range,
                `[Workflow Kit] ${issue.message}`,
                severityMap[issue.severity]
            );
            diagnostic.source = 'Workflow Kit CodeReviewer';
            diagnostic.code = issue.rule;

            diagnostics.push(diagnostic);
        }

        return diagnostics;
    }

    // ============ Banned Commands Check ============
    /**
     * Same matcher the injected auto-accept script uses (main_scripts/banned-commands.js):
     * the configured deny-list plus the built-in destructive patterns.
     */
    checkBannedCommands(command: string, bannedList: unknown): { blocked: boolean; reason?: string } {
        const verdict = checkBannedCommandFast(command, bannedList);
        return verdict.blocked ? { blocked: true, reason: verdict.reason } : { blocked: false };
    }
}

// Singleton export
export const codeReviewer = new CodeReviewer();
