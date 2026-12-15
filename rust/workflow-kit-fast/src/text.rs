//! Linear-time response fingerprinting, task keyword scoring, and memory search scoring.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FingerprintOutcome {
    pub hash: String,
    pub fingerprint: String,
}

/// Single-pass streaming JS-compatible UTF-16 hash over lowercased, whitespace-collapsed text.
/// Zero intermediate string allocation!
/// Matches:
///   const normalized = text.toLowerCase().replace(/\s+/g, ' ').trim();
///   let hash = 0;
///   for (let i = 0; i < normalized.length; i++) {
///       hash = ((hash << 5) - hash + normalized.charCodeAt(i)) | 0;
///   }
pub fn fingerprint_response(text: &str) -> FingerprintOutcome {
    let mut hash: i32 = 0;
    let mut len: usize = 0;
    let mut pending_space = false;

    for ch in text.chars() {
        if ch.is_whitespace() {
            if len > 0 {
                pending_space = true;
            }
            continue;
        }
        if pending_space {
            hash = hash.wrapping_shl(5).wrapping_sub(hash).wrapping_add(32);
            len += 1;
            pending_space = false;
        }
        for lc in ch.to_lowercase() {
            let mut buf = [0u16; 2];
            for unit in lc.encode_utf16(&mut buf).iter().copied() {
                hash = hash
                    .wrapping_shl(5)
                    .wrapping_sub(hash)
                    .wrapping_add(unit as i32);
                len += 1;
            }
        }
    }

    if len == 0 {
        return FingerprintOutcome {
            hash: String::new(),
            fingerprint: "0:0".to_string(),
        };
    }

    let hex = format_js_signed_hex(hash);
    let fingerprint = format!("{len}:{hex}");
    FingerprintOutcome {
        hash: hex,
        fingerprint,
    }
}

/// Exact match with JS `(n | 0).toString(16)` for negative signed 32-bit integers (`"-..."`).
fn format_js_signed_hex(v: i32) -> String {
    if v < 0 {
        let mag = (v as i64).unsigned_abs();
        format!("-{mag:x}")
    } else {
        format!("{v:x}")
    }
}

const REASONING_SINGLE: [&str; 17] = [
    "debug",
    "fix",
    "error",
    "bug",
    "issue",
    "problem",
    "investigate",
    "analyze",
    "optimize",
    "refactor",
    "architecture",
    "design",
    "complex",
    "algorithm",
    "performance",
    "memory",
    "deadlock",
];

const FRONTEND_SINGLE: [&str; 20] = [
    "ui",
    "ux",
    "css",
    "style",
    "layout",
    "component",
    "react",
    "vue",
    "angular",
    "html",
    "responsive",
    "animation",
    "theme",
    "design",
    "button",
    "form",
    "modal",
    "dashboard",
    "page",
    "screen",
];

const QUICK_SINGLE: [&str; 14] = [
    "rename",
    "typo",
    "comment",
    "format",
    "lint",
    "import",
    "export",
    "simple",
    "quick",
    "minor",
    "small",
    "cleanup",
    "remove",
    "delete",
];

fn matches_inflection(word: &str, keyword: &str) -> bool {
    if let Some(stem) = keyword.strip_suffix('e') {
        if let Some(suf) = word.strip_prefix(stem) {
            return matches!(suf, "e" | "es" | "ed" | "ing");
        }
        false
    } else if let Some(suf) = word.strip_prefix(keyword) {
        matches!(suf, "" | "s" | "es" | "ed" | "ing")
    } else {
        false
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskScores {
    pub reasoning: u32,
    pub frontend: u32,
    pub quick: u32,
}

#[inline]
fn classify_word_ascii_lower(
    word: &str,
    reasoning_bits: &mut u32,
    frontend_bits: &mut u32,
    quick_bits: &mut u32,
) {
    let b = word.as_bytes();
    if b.len() < 2 || b.len() > 20 {
        return;
    }
    match b[0] {
        b'a' => {
            if (*reasoning_bits & (1 << 7)) == 0 && matches_inflection(word, REASONING_SINGLE[7]) { *reasoning_bits |= 1 << 7; }
            if (*reasoning_bits & (1 << 10)) == 0 && matches_inflection(word, REASONING_SINGLE[10]) { *reasoning_bits |= 1 << 10; }
            if (*reasoning_bits & (1 << 13)) == 0 && matches_inflection(word, REASONING_SINGLE[13]) { *reasoning_bits |= 1 << 13; }
            if (*frontend_bits & (1 << 8)) == 0 && matches_inflection(word, FRONTEND_SINGLE[8]) { *frontend_bits |= 1 << 8; }
            if (*frontend_bits & (1 << 11)) == 0 && matches_inflection(word, FRONTEND_SINGLE[11]) { *frontend_bits |= 1 << 11; }
        }
        b'b' => {
            if (*reasoning_bits & (1 << 3)) == 0 && matches_inflection(word, REASONING_SINGLE[3]) { *reasoning_bits |= 1 << 3; }
            if (*frontend_bits & (1 << 14)) == 0 && matches_inflection(word, FRONTEND_SINGLE[14]) { *frontend_bits |= 1 << 14; }
        }
        b'c' => {
            if (*reasoning_bits & (1 << 12)) == 0 && matches_inflection(word, REASONING_SINGLE[12]) { *reasoning_bits |= 1 << 12; }
            if (*frontend_bits & (1 << 2)) == 0 && matches_inflection(word, FRONTEND_SINGLE[2]) { *frontend_bits |= 1 << 2; }
            if (*frontend_bits & (1 << 5)) == 0 && matches_inflection(word, FRONTEND_SINGLE[5]) { *frontend_bits |= 1 << 5; }
            if (*quick_bits & (1 << 2)) == 0 && matches_inflection(word, QUICK_SINGLE[2]) { *quick_bits |= 1 << 2; }
            if (*quick_bits & (1 << 11)) == 0 && matches_inflection(word, QUICK_SINGLE[11]) { *quick_bits |= 1 << 11; }
        }
        b'd' => {
            if (*reasoning_bits & (1 << 0)) == 0 && matches_inflection(word, REASONING_SINGLE[0]) { *reasoning_bits |= 1 << 0; }
            if (*reasoning_bits & (1 << 11)) == 0 && matches_inflection(word, REASONING_SINGLE[11]) { *reasoning_bits |= 1 << 11; }
            if (*reasoning_bits & (1 << 16)) == 0 && matches_inflection(word, REASONING_SINGLE[16]) { *reasoning_bits |= 1 << 16; }
            if (*frontend_bits & (1 << 13)) == 0 && matches_inflection(word, FRONTEND_SINGLE[13]) { *frontend_bits |= 1 << 13; }
            if (*frontend_bits & (1 << 17)) == 0 && matches_inflection(word, FRONTEND_SINGLE[17]) { *frontend_bits |= 1 << 17; }
            if (*quick_bits & (1 << 13)) == 0 && matches_inflection(word, QUICK_SINGLE[13]) { *quick_bits |= 1 << 13; }
        }
        b'e' => {
            if (*reasoning_bits & (1 << 2)) == 0 && matches_inflection(word, REASONING_SINGLE[2]) { *reasoning_bits |= 1 << 2; }
            if (*quick_bits & (1 << 6)) == 0 && matches_inflection(word, QUICK_SINGLE[6]) { *quick_bits |= 1 << 6; }
        }
        b'f' => {
            if (*reasoning_bits & (1 << 1)) == 0 && matches_inflection(word, REASONING_SINGLE[1]) { *reasoning_bits |= 1 << 1; }
            if (*frontend_bits & (1 << 15)) == 0 && matches_inflection(word, FRONTEND_SINGLE[15]) { *frontend_bits |= 1 << 15; }
            if (*quick_bits & (1 << 3)) == 0 && matches_inflection(word, QUICK_SINGLE[3]) { *quick_bits |= 1 << 3; }
        }
        b'h' if (*frontend_bits & (1 << 9)) == 0 && matches_inflection(word, FRONTEND_SINGLE[9]) => {
            *frontend_bits |= 1 << 9;
        }
        b'i' => {
            if (*reasoning_bits & (1 << 4)) == 0 && matches_inflection(word, REASONING_SINGLE[4]) { *reasoning_bits |= 1 << 4; }
            if (*reasoning_bits & (1 << 6)) == 0 && matches_inflection(word, REASONING_SINGLE[6]) { *reasoning_bits |= 1 << 6; }
            if (*quick_bits & (1 << 5)) == 0 && matches_inflection(word, QUICK_SINGLE[5]) { *quick_bits |= 1 << 5; }
        }
        b'l' => {
            if (*frontend_bits & (1 << 4)) == 0 && matches_inflection(word, FRONTEND_SINGLE[4]) { *frontend_bits |= 1 << 4; }
            if (*quick_bits & (1 << 4)) == 0 && matches_inflection(word, QUICK_SINGLE[4]) { *quick_bits |= 1 << 4; }
        }
        b'm' => {
            if (*reasoning_bits & (1 << 15)) == 0 && matches_inflection(word, REASONING_SINGLE[15]) { *reasoning_bits |= 1 << 15; }
            if (*frontend_bits & (1 << 16)) == 0 && matches_inflection(word, FRONTEND_SINGLE[16]) { *frontend_bits |= 1 << 16; }
            if (*quick_bits & (1 << 9)) == 0 && matches_inflection(word, QUICK_SINGLE[9]) { *quick_bits |= 1 << 9; }
        }
        b'o' if (*reasoning_bits & (1 << 8)) == 0 && matches_inflection(word, REASONING_SINGLE[8]) => {
            *reasoning_bits |= 1 << 8;
        }
        b'p' => {
            if (*reasoning_bits & (1 << 5)) == 0 && matches_inflection(word, REASONING_SINGLE[5]) { *reasoning_bits |= 1 << 5; }
            if (*reasoning_bits & (1 << 14)) == 0 && matches_inflection(word, REASONING_SINGLE[14]) { *reasoning_bits |= 1 << 14; }
            if (*frontend_bits & (1 << 18)) == 0 && matches_inflection(word, FRONTEND_SINGLE[18]) { *frontend_bits |= 1 << 18; }
        }
        b'q' if (*quick_bits & (1 << 8)) == 0 && matches_inflection(word, QUICK_SINGLE[8]) => {
            *quick_bits |= 1 << 8;
        }
        b'r' => {
            if (*reasoning_bits & (1 << 9)) == 0 && matches_inflection(word, REASONING_SINGLE[9]) { *reasoning_bits |= 1 << 9; }
            if (*frontend_bits & (1 << 6)) == 0 && matches_inflection(word, FRONTEND_SINGLE[6]) { *frontend_bits |= 1 << 6; }
            if (*frontend_bits & (1 << 10)) == 0 && matches_inflection(word, FRONTEND_SINGLE[10]) { *frontend_bits |= 1 << 10; }
            if (*quick_bits & (1 << 0)) == 0 && matches_inflection(word, QUICK_SINGLE[0]) { *quick_bits |= 1 << 0; }
            if (*quick_bits & (1 << 12)) == 0 && matches_inflection(word, QUICK_SINGLE[12]) { *quick_bits |= 1 << 12; }
        }
        b's' => {
            if (*frontend_bits & (1 << 3)) == 0 && matches_inflection(word, FRONTEND_SINGLE[3]) { *frontend_bits |= 1 << 3; }
            if (*frontend_bits & (1 << 19)) == 0 && matches_inflection(word, FRONTEND_SINGLE[19]) { *frontend_bits |= 1 << 19; }
            if (*quick_bits & (1 << 7)) == 0 && matches_inflection(word, QUICK_SINGLE[7]) { *quick_bits |= 1 << 7; }
            if (*quick_bits & (1 << 10)) == 0 && matches_inflection(word, QUICK_SINGLE[10]) { *quick_bits |= 1 << 10; }
        }
        b't' => {
            if (*frontend_bits & (1 << 12)) == 0 && matches_inflection(word, FRONTEND_SINGLE[12]) { *frontend_bits |= 1 << 12; }
            if (*quick_bits & (1 << 1)) == 0 && matches_inflection(word, QUICK_SINGLE[1]) { *quick_bits |= 1 << 1; }
        }
        b'u' => {
            if (*frontend_bits & (1 << 0)) == 0 && matches_inflection(word, FRONTEND_SINGLE[0]) { *frontend_bits |= 1 << 0; }
            if (*frontend_bits & (1 << 1)) == 0 && matches_inflection(word, FRONTEND_SINGLE[1]) { *frontend_bits |= 1 << 1; }
        }
        b'v' if (*frontend_bits & (1 << 7)) == 0 && matches_inflection(word, FRONTEND_SINGLE[7]) => {
            *frontend_bits |= 1 << 7;
        }
        _ => {}
    }
}

/// Exact parity with `TaskAnalyzer.calculateScores(text.toLowerCase())` — zero heap allocations!
pub fn analyze_task_scores(description: &str) -> TaskScores {
    let b = description.as_bytes();
    let mut reasoning_bits: u32 = 0;
    let mut frontend_bits: u32 = 0;
    let mut quick_bits: u32 = 0;
    let mut has_race_condition = false;

    let mut stack_buf = [0u8; 32];
    let mut i = 0;
    let mut prev_was_race_followed_by_single_space = false;

    while i < b.len() {
        if b[i].is_ascii_alphanumeric() || b[i] == b'_' {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            let wlen = i - start;
            if wlen <= stack_buf.len() {
                for (dst, &src) in stack_buf[..wlen].iter_mut().zip(&b[start..i]) {
                    *dst = src.to_ascii_lowercase();
                }
                // All bytes are ASCII alphanumeric or '_' -> guaranteed valid UTF-8
                let Ok(word) = std::str::from_utf8(&stack_buf[..wlen]) else { prev_was_race_followed_by_single_space = false; continue; };

                if prev_was_race_followed_by_single_space && matches_inflection(word, "condition") {
                    has_race_condition = true;
                }
                prev_was_race_followed_by_single_space = word == "race"
                    && i < b.len()
                    && b[i] == b' '
                    && i + 1 < b.len()
                    && (b[i + 1].is_ascii_alphanumeric() || b[i + 1] == b'_');

                classify_word_ascii_lower(
                    word,
                    &mut reasoning_bits,
                    &mut frontend_bits,
                    &mut quick_bits,
                );
            } else {
                prev_was_race_followed_by_single_space = false;
            }
        } else {
            if b[i] != b' ' {
                prev_was_race_followed_by_single_space = false;
            }
            i += 1;
        }
    }

    TaskScores {
        reasoning: reasoning_bits.count_ones() + u32::from(has_race_condition),
        frontend: frontend_bits.count_ones(),
        quick: quick_bits.count_ones(),
    }
}

fn tokenize_words_into<'a>(lower: &'a str, out: &mut Vec<&'a str>) {
    out.clear();
    let b = lower.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_alphanumeric() || b[i] == b'_' {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            if i - start > 2 {
                out.push(&lower[start..i]);
            }
        } else {
            i += 1;
        }
    }
}

/// Computes integer keyword + tag relevance scores (2 * tag hits + 1 * content word hits)
/// matching `MemoryManager.calculateRelevance` (without the timestamp recency bonus).
/// Exact parity even when query repeats a word (each occurrence of a matching query word counts).
pub fn score_memory_batch(query: &str, contents: &[String], tags_lists: &[Vec<String>]) -> Vec<u32> {
    let q_lower = query.to_lowercase();
    let mut q_words = Vec::new();
    tokenize_words_into(&q_lower, &mut q_words);
    if q_words.is_empty() {
        return vec![0; contents.len()];
    }

    // Deduplicate query terms while storing multiplicity so duplicate query words preserve JS parity
    let mut q_index: HashMap<&str, (usize, u32)> = HashMap::new();
    let mut unique_count = 0usize;
    for &qw in &q_words {
        q_index
            .entry(qw)
            .and_modify(|(_, mult)| *mult += 1)
            .or_insert_with(|| {
                let id = unique_count;
                unique_count += 1;
                (id, 1)
            });
    }

    let mut out = Vec::with_capacity(contents.len());
    let mut seen_content = vec![false; unique_count];
    let mut seen_tag = vec![false; unique_count];

    for (idx, content) in contents.iter().enumerate() {
        seen_content.fill(false);
        seen_tag.fill(false);

        let c_lower = content.to_lowercase();
        let b = c_lower.as_bytes();
        let mut i = 0;
        let mut score = 0u32;

        while i < b.len() {
            if b[i].is_ascii_alphanumeric() || b[i] == b'_' {
                let start = i;
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                    i += 1;
                }
                if i - start > 2 {
                    if let Some(&(qid, mult)) = q_index.get(&c_lower[start..i]) {
                        if !seen_content[qid] {
                            seen_content[qid] = true;
                            score += mult;
                        }
                    }
                }
            } else {
                i += 1;
            }
        }

        if let Some(tags) = tags_lists.get(idx) {
            for t in tags {
                let t_lower = t.to_lowercase();
                if let Some(&(qid, mult)) = q_index.get(t_lower.as_str()) {
                    if !seen_tag[qid] {
                        seen_tag[qid] = true;
                        score += mult * 2;
                    }
                }
            }
        }
        out.push(score);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fingerprint_and_hash() {
        let a = fingerprint_response("Working on   the refactor.");
        let b = fingerprint_response(" WORKING on the\nrefactor. ");
        assert_eq!(a, b);
        assert!(!a.hash.is_empty());

        let empty = fingerprint_response("   \n\t  ");
        assert_eq!(empty.hash, "");
        assert_eq!(empty.fingerprint, "0:0");
    }

    #[test]
    fn test_task_scores_whole_word_and_inflections() {
        let s1 = analyze_task_scores("Build the release pipeline");
        assert_eq!((s1.reasoning, s1.frontend, s1.quick), (0, 0, 0));

        let s2 = analyze_task_scores("Debug and fix the race condition bug");
        assert_eq!(s2.reasoning, 4); // debug, fix, race condition, bug

        let s3 = analyze_task_scores("Optimizing buttons and renaming comments");
        assert_eq!((s3.reasoning, s3.frontend, s3.quick), (1, 1, 2));
    }

    #[test]
    fn test_memory_scoring() {
        let scores = score_memory_batch(
            "fix auth bug",
            &[
                "Fixed auth middleware bug in server".to_string(),
                "Unrelated UI style update".to_string(),
            ],
            &[vec!["bug".to_string(), "fix".to_string()], vec!["ui".to_string()]],
        );
        // "fix" (tag +2), "auth" (content +1), "bug" (content +1, tag +2) => 6
        assert_eq!(scores, vec![6, 0]);
    }
}
