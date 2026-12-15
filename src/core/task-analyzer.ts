/**
 * Antigravity Workflow Kit - Task Analyzer
 * Analyzes task descriptions to determine optimal model selection
 * @module core/task-analyzer
 */

import { TaskType, TaskTypeValue } from '../utils/constants';
import { createLogger } from '../utils/logger';
import { analyzeTaskScores } from '../utils/workflow-fast';

const log = createLogger('TaskAnalyzer');

const UNCHECKED_ITEM = /^\s*[-*+]\s*\[\s*\]\s*/;

export class TaskAnalyzer {
    /**
     * Analyzes a task description and returns the most appropriate task type
     */
    analyze(taskDescription: string): TaskTypeValue {
        if (!taskDescription || taskDescription.trim() === '') {
            log.debug('Empty task description, defaulting to GENERAL');
            return TaskType.GENERAL;
        }

        const scores = analyzeTaskScores(taskDescription);

        log.debug('Task analysis scores', { ...scores });

        // Return type with highest score, defaulting to GENERAL
        const maxScore = Math.max(scores.reasoning, scores.frontend, scores.quick);

        if (maxScore === 0) {
            return TaskType.GENERAL;
        }

        if (scores.reasoning === maxScore) return TaskType.REASONING;
        if (scores.frontend === maxScore) return TaskType.FRONTEND;
        if (scores.quick === maxScore) return TaskType.QUICK;

        return TaskType.GENERAL;
    }

    /**
     * Extracts the current uncompleted task from @fix_plan.md content
     */
    extractCurrentTask(content: string): string | null {
        const lines = content.split('\n');
        let inCodeBlock = false;

        for (const line of lines) {
            // A checkbox inside a fenced code block is an example, not a task
            if (/^\s*(```|~~~)/.test(line)) {
                inCodeBlock = !inCodeBlock;
                continue;
            }
            if (inCodeBlock) continue;

            // Match uncompleted task: - [ ], * [ ] or + [ ], at any indentation (nested items count)
            if (UNCHECKED_ITEM.test(line)) {
                const task = line.replace(UNCHECKED_ITEM, '').trim();
                log.info('Found current task', { task });
                return task;
            }
        }

        log.info('No uncompleted tasks found');
        return null;
    }

    /**
     * Marks a task as completed in the fix plan content
     */
    markTaskComplete(content: string, task: string): string {
        const escapedTask = task.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
        const pattern = new RegExp(`^(\\s*[-*+]\\s*)\\[\\s*\\](\\s*${escapedTask})`, 'mi');

        const updated = content.replace(pattern, '$1[x]$2');
        log.info('Marked task complete', { task });

        return updated;
    }
}

export const taskAnalyzer = new TaskAnalyzer();
