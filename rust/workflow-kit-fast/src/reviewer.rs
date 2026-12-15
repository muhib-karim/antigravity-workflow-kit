//! Linear-time (ReDoS-proof) CodeReviewer rule engine with 100% parity to `src/core/code-reviewer.ts`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeReviewIssue {
    pub issue_type: &'static str,
    pub severity: &'static str,
    pub line: Option<u32>,
    pub message: &'static str,
    pub rule: &'static str,
}

#[derive(Clone, Copy)]
struct RuleMeta {
    rule: &'static str,
    issue_type: &'static str,
    severity: &'static str,
    message: &'static str,
    bit: u32,
}

const RULES: [RuleMeta; 20] = [
    // Security (0..7)
    RuleMeta {
        rule: "sql-injection",
        issue_type: "security",
        severity: "critical",
        message: "Potential SQL injection vulnerability - use parameterized queries",
        bit: 1 << 0,
    },
    RuleMeta {
        rule: "command-injection",
        issue_type: "security",
        severity: "critical",
        message: "Potential command injection - avoid string interpolation in shell commands",
        bit: 1 << 1,
    },
    RuleMeta {
        rule: "hardcoded-secret",
        issue_type: "security",
        severity: "high",
        message: "Possible hardcoded secret detected - use environment variables",
        bit: 1 << 2,
    },
    RuleMeta {
        rule: "no-eval",
        issue_type: "security",
        severity: "high",
        message: "Avoid using eval() - it can execute arbitrary code",
        bit: 1 << 3,
    },
    RuleMeta {
        rule: "xss-innerhtml",
        issue_type: "security",
        severity: "high",
        message: "innerHTML assignment may lead to XSS - sanitize input or use textContent",
        bit: 1 << 4,
    },
    RuleMeta {
        rule: "insecure-http",
        issue_type: "security",
        severity: "medium",
        message: "Insecure HTTP URL detected - use HTTPS",
        bit: 1 << 5,
    },
    RuleMeta {
        rule: "weak-crypto",
        issue_type: "security",
        severity: "medium",
        message: "Weak hash algorithm detected - use SHA-256 or better",
        bit: 1 << 6,
    },
    // Quality (7..14)
    RuleMeta {
        rule: "no-console",
        issue_type: "quality",
        severity: "low",
        message: "Console statement found - remove before production",
        bit: 1 << 7,
    },
    RuleMeta {
        rule: "no-todo",
        issue_type: "quality",
        severity: "info",
        message: "Unresolved TODO/FIXME comment",
        bit: 1 << 8,
    },
    RuleMeta {
        rule: "no-magic-numbers",
        issue_type: "quality",
        severity: "low",
        message: "Magic number detected - consider using a named constant",
        bit: 1 << 9,
    },
    RuleMeta {
        rule: "no-empty-catch",
        issue_type: "quality",
        severity: "medium",
        message: "Empty catch block - errors should be handled or logged",
        bit: 1 << 10,
    },
    RuleMeta {
        rule: "max-line-length",
        issue_type: "style",
        severity: "low",
        message: "Line exceeds 200 characters - consider breaking up",
        bit: 1 << 11,
    },
    RuleMeta {
        rule: "no-callback-hell",
        issue_type: "quality",
        severity: "medium",
        message: "Deeply nested callbacks - consider async/await or Promise chains",
        bit: 1 << 12,
    },
    RuleMeta {
        rule: "eqeqeq",
        issue_type: "quality",
        severity: "low",
        message: "Use strict equality (===) instead of loose equality (==)",
        bit: 1 << 13,
    },
    // Performance (14..17)
    RuleMeta {
        rule: "no-sync-io",
        issue_type: "performance",
        severity: "medium",
        message: "Synchronous file operation - consider using async version",
        bit: 1 << 14,
    },
    RuleMeta {
        rule: "n-plus-one",
        issue_type: "performance",
        severity: "high",
        message: "Possible N+1 query pattern - batch database operations",
        bit: 1 << 15,
    },
    RuleMeta {
        rule: "prefer-regex-literal",
        issue_type: "performance",
        severity: "low",
        message: "Consider using regex literal instead of RegExp constructor if pattern is static",
        bit: 1 << 16,
    },
    // Bug (17..20)
    RuleMeta {
        rule: "no-cond-assign",
        issue_type: "bug",
        severity: "high",
        message: "Assignment in conditional - did you mean to use == or ===?",
        bit: 1 << 17,
    },
    RuleMeta {
        rule: "no-unreachable",
        issue_type: "bug",
        severity: "medium",
        message: "Possible unreachable code after return statement",
        bit: 1 << 18,
    },
    RuleMeta {
        rule: "no-dupe-keys",
        issue_type: "bug",
        severity: "high",
        message: "Duplicate object key detected",
        bit: 1 << 19,
    },
];

#[inline]
fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

#[inline]
fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n' | 0x0b | 0x0c)
}

#[inline]
fn skip_ws(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && is_ws(b[i]) {
        i += 1;
    }
    i
}

#[inline]
fn starts_with_ignore_ascii_case(hay: &[u8], needle: &[u8]) -> bool {
    hay.len() >= needle.len() && hay[..needle.len()].eq_ignore_ascii_case(needle)
}

fn contains_ignore_ascii_case_on_same_line(hay: &[u8], needle: &[u8]) -> bool {
    let end = hay
        .iter()
        .position(|&c| c == b'\n' || c == b'\r')
        .unwrap_or(hay.len());
    let slice = &hay[..end];
    if needle.len() > slice.len() {
        return false;
    }
    for i in 0..=slice.len() - needle.len() {
        if slice[i..i + needle.len()].eq_ignore_ascii_case(needle) {
            return true;
        }
    }
    false
}

/// 0. `(['"`])\s*\+\s*\w+\s*\+\s*\1.*(?:SELECT|INSERT|UPDATE|DELETE|FROM|WHERE)` (i)
fn match_sql_injection(b: &[u8]) -> bool {
    let mut i = 0;
    while i < b.len() {
        let q = b[i];
        if q == b'\'' || q == b'"' || q == b'`' {
            let mut j = skip_ws(b, i + 1);
            if j < b.len() && b[j] == b'+' {
                j = skip_ws(b, j + 1);
                let w_start = j;
                while j < b.len() && is_word(b[j]) {
                    j += 1;
                }
                if j > w_start {
                    j = skip_ws(b, j);
                    if j < b.len() && b[j] == b'+' {
                        j = skip_ws(b, j + 1);
                        if j < b.len() && b[j] == q {
                            let rest = &b[j + 1..];
                            if contains_ignore_ascii_case_on_same_line(rest, b"SELECT")
                                || contains_ignore_ascii_case_on_same_line(rest, b"INSERT")
                                || contains_ignore_ascii_case_on_same_line(rest, b"UPDATE")
                                || contains_ignore_ascii_case_on_same_line(rest, b"DELETE")
                                || contains_ignore_ascii_case_on_same_line(rest, b"FROM")
                                || contains_ignore_ascii_case_on_same_line(rest, b"WHERE")
                            {
                                return true;
                            }
                        }
                    }
                }
            }
        }
        i += 1;
    }
    false
}

/// 1. `exec\s*\(\s*[`'"].*\$\{`
fn match_command_injection(b: &[u8]) -> bool {
    let mut i = 0;
    while i + 4 <= b.len() {
        if &b[i..i + 4] == b"exec" {
            let mut j = skip_ws(b, i + 4);
            if j < b.len() && b[j] == b'(' {
                j = skip_ws(b, j + 1);
                if j < b.len() && matches!(b[j], b'`' | b'\'' | b'"') {
                    // Check same line for `${`
                    let rest = &b[j + 1..];
                    let line_end = rest
                        .iter()
                        .position(|&c| c == b'\n' || c == b'\r')
                        .unwrap_or(rest.len());
                    if rest[..line_end].windows(2).any(|w| w == b"${") {
                        return true;
                    }
                }
            }
        }
        i += 1;
    }
    false
}

/// 2. `(?:password|secret|api[_-]?key|token|auth)\s*[=:]\s*['"`][^'"` ]{8,}` (i)
fn match_hardcoded_secret(b: &[u8]) -> bool {
    let mut i = 0;
    while i < b.len() {
        let kw_len = if starts_with_ignore_ascii_case(&b[i..], b"password") {
            8
        } else if starts_with_ignore_ascii_case(&b[i..], b"secret") {
            6
        } else if starts_with_ignore_ascii_case(&b[i..], b"api_key")
            || starts_with_ignore_ascii_case(&b[i..], b"api-key")
        {
            7
        } else if starts_with_ignore_ascii_case(&b[i..], b"apikey") {
            6
        } else if starts_with_ignore_ascii_case(&b[i..], b"token") {
            5
        } else if starts_with_ignore_ascii_case(&b[i..], b"auth") {
            4
        } else {
            0
        };
        if kw_len > 0 {
            let mut j = skip_ws(b, i + kw_len);
            if j < b.len() && (b[j] == b'=' || b[j] == b':') {
                j = skip_ws(b, j + 1);
                if j < b.len() && matches!(b[j], b'\'' | b'"' | b'`') {
                    // Count non-quote, non-space chars (in UTF-8 chars, matching JS `[^'"` ]{8,}`)
                    let rest = &b[j + 1..];
                    let mut count = 0usize;
                    let mut k = 0;
                    while k < rest.len() {
                        let c = rest[k];
                        if c == b'\'' || c == b'"' || c == b'`' || c == b' ' {
                            break;
                        }
                        // Advance by UTF-8 codepoint
                        if c < 0x80 {
                            count += 1;
                            k += 1;
                        } else {
                            let s = std::str::from_utf8(&rest[k..]).unwrap_or("");
                            if let Some(ch) = s.chars().next() {
                                count += ch.len_utf16();
                                k += ch.len_utf8();
                            } else {
                                break;
                            }
                        }
                        if count >= 8 {
                            return true;
                        }
                    }
                }
            }
        }
        i += 1;
    }
    false
}

/// 3. `\beval\s*\(`
fn match_no_eval(b: &[u8]) -> bool {
    let mut i = 0;
    while i + 4 <= b.len() {
        if &b[i..i + 4] == b"eval" && (i == 0 || !is_word(b[i - 1])) {
            let j = skip_ws(b, i + 4);
            if j < b.len() && b[j] == b'(' {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// 4. `\.innerHTML\s*=(?!.*sanitize)` (i)
fn match_xss_innerhtml(b: &[u8]) -> bool {
    let mut i = 0;
    while i + 10 <= b.len() {
        if b[i] == b'.' && starts_with_ignore_ascii_case(&b[i + 1..], b"innerHTML") {
            let j = skip_ws(b, i + 10);
            if j < b.len()
                && b[j] == b'='
                && !contains_ignore_ascii_case_on_same_line(&b[j + 1..], b"sanitize")
            {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// 5. `http:\/\/(?!localhost|127\.0\.0\.1)`
fn match_insecure_http(b: &[u8]) -> bool {
    let mut i = 0;
    while i + 7 <= b.len() {
        if &b[i..i + 7] == b"http://" {
            let rest = &b[i + 7..];
            if !rest.starts_with(b"localhost") && !rest.starts_with(b"127.0.0.1") {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// 6. `(?:md5|sha1)\s*\(` (i)
fn match_weak_crypto(b: &[u8]) -> bool {
    let mut i = 0;
    while i + 3 <= b.len() {
        let len = if starts_with_ignore_ascii_case(&b[i..], b"md5") {
            3
        } else if starts_with_ignore_ascii_case(&b[i..], b"sha1") {
            4
        } else {
            0
        };
        if len > 0 {
            let j = skip_ws(b, i + len);
            if j < b.len() && b[j] == b'(' {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// 7. `console\.(log|debug|info)\(`
fn match_no_console(b: &[u8]) -> bool {
    let mut i = 0;
    while i + 12 <= b.len() {
        if b[i..].starts_with(b"console.") {
            let rest = &b[i + 8..];
            if rest.starts_with(b"log(") || rest.starts_with(b"debug(") || rest.starts_with(b"info(")
            {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// 8. `\/\/\s*(TODO|FIXME|HACK|XXX):` (i)
fn match_no_todo(b: &[u8]) -> bool {
    let mut i = 0;
    while i + 2 <= b.len() {
        if b[i] == b'/' && b[i + 1] == b'/' {
            let j = skip_ws(b, i + 2);
            let rest = &b[j..];
            if starts_with_ignore_ascii_case(rest, b"TODO:")
                || starts_with_ignore_ascii_case(rest, b"FIXME:")
                || starts_with_ignore_ascii_case(rest, b"HACK:")
                || starts_with_ignore_ascii_case(rest, b"XXX:")
            {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// Rule 9: `(?<!\w)(?!0|1|2|-1)\d{2,}(?!\w)`
///
/// Note: in JS, `(?!0|1|2|-1)` at the start of a digit sequence rejects numbers starting with '0', '1', or '2'.
fn match_no_magic_numbers(b: &[u8]) -> bool {
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            let start = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            let len = i - start;
            if len >= 2
                && (start == 0 || !is_word(b[start - 1]))
                && (i == b.len() || !is_word(b[i]))
                && b[start] >= b'3'
            {
                return true;
            }
        } else {
            i += 1;
        }
    }
    false
}

/// 10. `catch\s*\([^)]*\)\s*\{\s*\}`
fn match_no_empty_catch(b: &[u8]) -> bool {
    let mut i = 0;
    while i + 5 <= b.len() {
        if &b[i..i + 5] == b"catch" {
            let mut j = skip_ws(b, i + 5);
            if j < b.len() && b[j] == b'(' {
                j += 1;
                while j < b.len() && b[j] != b')' {
                    j += 1;
                }
                if j < b.len() && b[j] == b')' {
                    j = skip_ws(b, j + 1);
                    if j < b.len() && b[j] == b'{' {
                        j = skip_ws(b, j + 1);
                        if j < b.len() && b[j] == b'}' {
                            return true;
                        }
                    }
                }
            }
        }
        i += 1;
    }
    false
}

/// 11. `/.{200,}/` — checks whether any line (non-\r/\n UTF-16 code units) has >= 200 units.
fn match_max_line_length_str(s: &str) -> bool {
    let mut run = 0usize;
    for ch in s.chars() {
        if ch == '\n' || ch == '\r' || ch == '\u{2028}' || ch == '\u{2029}' {
            run = 0;
        } else {
            run += ch.len_utf16();
            if run >= 200 {
                return true;
            }
        }
    }
    false
}

/// 12. `\)\s*=>\s*\{[^}]*\)\s*=>\s*\{[^}]*\)\s*=>\s*\{` (O(n) state counter!)
fn match_no_callback_hell(b: &[u8]) -> bool {
    let mut count = 0u8;
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'}' {
            count = 0;
            i += 1;
            continue;
        }
        if b[i] == b')' {
            let mut j = skip_ws(b, i + 1);
            if j + 1 < b.len() && b[j] == b'=' && b[j + 1] == b'>' {
                j = skip_ws(b, j + 2);
                if j < b.len() && b[j] == b'{' {
                    count += 1;
                    if count >= 3 {
                        return true;
                    }
                    i = j + 1;
                    continue;
                }
            }
        }
        i += 1;
    }
    false
}

/// 13. `[^=!]==[^=]` (in JS `[^=!]` matches any char except `=` and `!`, including spaces/newlines)
fn match_eqeqeq(b: &[u8]) -> bool {
    if b.len() < 4 {
        return false;
    }
    for i in 1..b.len() - 2 {
        if b[i] == b'='
            && b[i + 1] == b'='
            && b[i - 1] != b'='
            && b[i - 1] != b'!'
            && b[i + 2] != b'='
        {
            return true;
        }
    }
    false
}

/// 14. `(?:readFileSync|writeFileSync|existsSync|mkdirSync)\s*\(`
fn match_no_sync_io(b: &[u8]) -> bool {
    let mut i = 0;
    while i + 9 <= b.len() {
        let len = if b[i..].starts_with(b"readFileSync") {
            12
        } else if b[i..].starts_with(b"writeFileSync") {
            13
        } else if b[i..].starts_with(b"existsSync") {
            10
        } else if b[i..].starts_with(b"mkdirSync") {
            9
        } else {
            0
        };
        if len > 0 {
            let j = skip_ws(b, i + len);
            if j < b.len() && b[j] == b'(' {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// 15. `for\s*\([^)]+\)\s*\{[^}]*(?:SELECT|findOne|findById|query)` (i)
fn match_n_plus_one(b: &[u8]) -> bool {
    let mut i = 0;
    while i + 3 <= b.len() {
        if starts_with_ignore_ascii_case(&b[i..], b"for") {
            let mut j = skip_ws(b, i + 3);
            if j < b.len() && b[j] == b'(' {
                j += 1;
                let inner_start = j;
                while j < b.len() && b[j] != b')' {
                    j += 1;
                }
                if j > inner_start && j < b.len() && b[j] == b')' {
                    j = skip_ws(b, j + 1);
                    if j < b.len() && b[j] == b'{' {
                        j += 1;
                        while j < b.len() && b[j] != b'}' {
                            if starts_with_ignore_ascii_case(&b[j..], b"SELECT")
                                || starts_with_ignore_ascii_case(&b[j..], b"findOne")
                                || starts_with_ignore_ascii_case(&b[j..], b"findById")
                                || starts_with_ignore_ascii_case(&b[j..], b"query")
                            {
                                return true;
                            }
                            j += 1;
                        }
                    }
                }
            }
        }
        i += 1;
    }
    false
}

/// 16. `new\s+RegExp\s*\([^)]+\)`
fn match_prefer_regex_literal(b: &[u8]) -> bool {
    let mut i = 0;
    while i + 3 <= b.len() {
        if &b[i..i + 3] == b"new" {
            let mut j = i + 3;
            let ws_start = j;
            j = skip_ws(b, j);
            if j > ws_start && b[j..].starts_with(b"RegExp") {
                j = skip_ws(b, j + 6);
                if j < b.len() && b[j] == b'(' {
                    j += 1;
                    let inner_start = j;
                    while j < b.len() && b[j] != b')' {
                        j += 1;
                    }
                    if j > inner_start && j < b.len() && b[j] == b')' {
                        return true;
                    }
                }
            }
        }
        i += 1;
    }
    false
}

/// 17. `if\s*\([^=]*[^=!<>]=[^=][^)]*\)`
fn match_no_cond_assign(b: &[u8]) -> bool {
    let mut i = 0;
    while i + 2 <= b.len() {
        if &b[i..i + 2] == b"if" {
            let mut j = skip_ws(b, i + 2);
            if j < b.len() && b[j] == b'(' {
                j += 1;
                // Scan until first '=' or end of slice (JS `[^=]*` can cross `)` ONLY if later `)` exists,
                // wait: `[^=]*` CAN match `)` in JS! Let's match exact semantics of `[^=]*[^=!<>]=[^=][^)]*\)` safely:
                // Actually check within the parens first — wait, if `[^=]*` is scanned linearly up to first `=`:
                let scan_start = j;
                while j < b.len() && b[j] != b'=' {
                    j += 1;
                }
                if j > scan_start && j + 1 < b.len() && b[j] == b'=' {
                    let prev = b[j - 1];
                    let next = b[j + 1];
                    if !matches!(prev, b'=' | b'!' | b'<' | b'>') && next != b'=' {
                        // Need a closing `)` after `next`
                        if b[j + 2..].contains(&b')') {
                            return true;
                        }
                    }
                }
            }
        }
        i += 1;
    }
    false
}

/// 18. `return\s+[^;]+;\s*\n\s*[a-zA-Z]`
fn match_no_unreachable(b: &[u8]) -> bool {
    let mut i = 0;
    while i + 6 <= b.len() {
        if &b[i..i + 6] == b"return" {
            let mut j = i + 6;
            let ws_start = j;
            j = skip_ws(b, j);
            if j > ws_start {
                let expr_start = j;
                while j < b.len() && b[j] != b';' {
                    j += 1;
                }
                if j > expr_start && j < b.len() && b[j] == b';' {
                    j += 1;
                    let mut saw_nl = false;
                    while j < b.len() && is_ws(b[j]) {
                        if b[j] == b'\n' {
                            saw_nl = true;
                        }
                        j += 1;
                    }
                    if saw_nl && j < b.len() && b[j].is_ascii_alphabetic() {
                        return true;
                    }
                }
            }
        }
        i += 1;
    }
    false
}

/// 19. `(['"`])(\w+)\1\s*:[^,}]+,\s*\1\2\1\s*:`
fn match_no_dupe_keys(b: &[u8]) -> bool {
    let mut i = 0;
    while i < b.len() {
        let q = b[i];
        if q == b'\'' || q == b'"' || q == b'`' {
            let key_start = i + 1;
            let mut j = key_start;
            while j < b.len() && is_word(b[j]) {
                j += 1;
            }
            if j > key_start && j < b.len() && b[j] == q {
                let key = &b[key_start..j];
                j = skip_ws(b, j + 1);
                if j < b.len() && b[j] == b':' {
                    j += 1;
                    let val_start = j;
                    while j < b.len() && b[j] != b',' && b[j] != b'}' {
                        j += 1;
                    }
                    if j > val_start && j < b.len() && b[j] == b',' {
                        j = skip_ws(b, j + 1);
                        if j + key.len() + 2 <= b.len()
                            && b[j] == q
                            && &b[j + 1..j + 1 + key.len()] == key
                            && b[j + 1 + key.len()] == q
                        {
                            let k = skip_ws(b, j + 2 + key.len());
                            if k < b.len() && b[k] == b':' {
                                return true;
                            }
                        }
                    }
                }
            }
        }
        i += 1;
    }
    false
}

fn match_rule(idx: usize, s: &str) -> bool {
    let b = s.as_bytes();
    match idx {
        0 => match_sql_injection(b),
        1 => match_command_injection(b),
        2 => match_hardcoded_secret(b),
        3 => match_no_eval(b),
        4 => match_xss_innerhtml(b),
        5 => match_insecure_http(b),
        6 => match_weak_crypto(b),
        7 => match_no_console(b),
        8 => match_no_todo(b),
        9 => match_no_magic_numbers(b),
        10 => match_no_empty_catch(b),
        11 => match_max_line_length_str(s),
        12 => match_no_callback_hell(b),
        13 => match_eqeqeq(b),
        14 => match_no_sync_io(b),
        15 => match_n_plus_one(b),
        16 => match_prefer_regex_literal(b),
        17 => match_no_cond_assign(b),
        18 => match_no_unreachable(b),
        19 => match_no_dupe_keys(b),
        _ => false,
    }
}

pub fn enabled_mask_from_names(enabled_rules: &[String]) -> u32 {
    let mut mask = 0u32;
    for name in enabled_rules {
        for r in &RULES {
            if r.rule == name {
                mask |= r.bit;
                break;
            }
        }
    }
    mask
}

#[inline]
fn line_trigger_mask(b: &[u8]) -> u32 {
    const HAS_QUOTE: u32 = 1 << 0;
    const HAS_PLUS: u32 = 1 << 1;
    const HAS_LPAREN: u32 = 1 << 2;
    const HAS_EQ: u32 = 1 << 3;
    const HAS_COLON: u32 = 1 << 4;
    const HAS_DOT: u32 = 1 << 5;
    const HAS_SLASH: u32 = 1 << 6;
    const HAS_DIGIT: u32 = 1 << 7;
    const HAS_LBRACE: u32 = 1 << 8;
    const HAS_GT: u32 = 1 << 9;
    const HAS_DOLLAR: u32 = 1 << 10;

    let mut m = 0u32;
    for &c in b {
        match c {
            b'\'' | b'"' | b'`' => m |= HAS_QUOTE,
            b'+' => m |= HAS_PLUS,
            b'(' => m |= HAS_LPAREN,
            b'=' => m |= HAS_EQ,
            b':' => m |= HAS_COLON,
            b'.' => m |= HAS_DOT,
            b'/' => m |= HAS_SLASH,
            b'0'..=b'9' => m |= HAS_DIGIT,
            b'{' => m |= HAS_LBRACE,
            b'>' => m |= HAS_GT,
            b'$' => m |= HAS_DOLLAR,
            _ => {}
        }
    }
    // Map character presence bits to the 20 rule candidate bits
    let mut cand = 0u32;
    if (m & (HAS_QUOTE | HAS_PLUS)) == (HAS_QUOTE | HAS_PLUS) { cand |= 1 << 0; } // sql-injection
    if (m & (HAS_LPAREN | HAS_QUOTE | HAS_DOLLAR | HAS_LBRACE)) == (HAS_LPAREN | HAS_QUOTE | HAS_DOLLAR | HAS_LBRACE) { cand |= 1 << 1; } // command-injection
    if (m & HAS_QUOTE) != 0 && (m & (HAS_EQ | HAS_COLON)) != 0 { cand |= 1 << 2; } // hardcoded-secret
    if (m & HAS_LPAREN) != 0 {
        cand |= (1 << 3) | (1 << 6) | (1 << 14) | (1 << 16); // no-eval, weak-crypto, no-sync-io, prefer-regex-literal
        if (m & HAS_DOT) != 0 { cand |= 1 << 7; } // no-console
        if (m & HAS_LBRACE) != 0 { cand |= (1 << 10) | (1 << 15); } // no-empty-catch, n-plus-one
        if (m & HAS_EQ) != 0 { cand |= 1 << 17; } // no-cond-assign
    }
    if (m & (HAS_DOT | HAS_EQ)) == (HAS_DOT | HAS_EQ) { cand |= 1 << 4; } // xss-innerhtml
    if (m & (HAS_COLON | HAS_SLASH)) == (HAS_COLON | HAS_SLASH) { cand |= (1 << 5) | (1 << 8); } // insecure-http, no-todo
    if (m & HAS_DIGIT) != 0 { cand |= 1 << 9; } // no-magic-numbers
    if b.len() >= 200 { cand |= 1 << 11; } // max-line-length (UTF-8 len >= UTF-16 len)
    if (m & (HAS_EQ | HAS_GT | HAS_LBRACE)) == (HAS_EQ | HAS_GT | HAS_LBRACE) { cand |= 1 << 12; } // no-callback-hell
    if (m & HAS_EQ) != 0 { cand |= 1 << 13; } // eqeqeq
    if (m & (HAS_QUOTE | HAS_COLON)) == (HAS_QUOTE | HAS_COLON) { cand |= 1 << 19; } // no-dupe-keys
    cand
}

pub fn review_code(code: &str, enabled_mask: u32) -> Vec<NativeReviewIssue> {
    let mut issues = Vec::new();
    let mut found_mask = 0u32;

    // 1. Line-by-line pass (exact match with JS `code.split('\n')`)
    for (idx, line) in code.split('\n').enumerate() {
        let mut active = enabled_mask & line_trigger_mask(line.as_bytes());
        if active == 0 {
            continue;
        }
        let line_no = (idx + 1) as u32;
        while active != 0 {
            let rule_idx = active.trailing_zeros() as usize;
            active &= active - 1;
            let meta = &RULES[rule_idx];
            if match_rule(rule_idx, line) {
                found_mask |= meta.bit;
                issues.push(NativeReviewIssue {
                    issue_type: meta.issue_type,
                    severity: meta.severity,
                    line: Some(line_no),
                    message: meta.message,
                    rule: meta.rule,
                });
            }
        }
    }

    // 2. Full-code pass for multi-line patterns not yet found
    let remaining = enabled_mask & !found_mask;
    if remaining != 0 {
        for (rule_idx, meta) in RULES.iter().enumerate() {
            if (remaining & meta.bit) == 0 {
                continue;
            }
            // Rules that cannot span across newlines (already checked on every single line)
            if matches!(rule_idx, 5 | 7 | 11) {
                continue;
            }
            if match_rule(rule_idx, code) {
                issues.push(NativeReviewIssue {
                    issue_type: meta.issue_type,
                    severity: meta.severity,
                    line: None,
                    message: meta.message,
                    rule: meta.rule,
                });
            }
        }
    }

    issues
}

pub fn quick_security_scan(code: &str) -> Vec<NativeReviewIssue> {
    let mut issues = Vec::new();
    // Only security rules with severity critical or high (indices 0..5)
    for (rule_idx, meta) in RULES.iter().enumerate().take(5) {
        if match_rule(rule_idx, code) {
            issues.push(NativeReviewIssue {
                issue_type: meta.issue_type,
                severity: meta.severity,
                line: None,
                message: meta.message,
                rule: meta.rule,
            });
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_MASK: u32 = (1 << 20) - 1;

    #[test]
    fn test_security_and_quality_rules() {
        let issues = review_code("const x = eval(userInput);", ALL_MASK);
        assert!(issues.iter().any(|i| i.rule == "no-eval" && i.line == Some(1)));

        let sec = quick_security_scan("const apiKey = \"abcdef1234567890\";");
        assert_eq!(sec.len(), 1);
        assert_eq!(sec[0].rule, "hardcoded-secret");

        let clean = review_code("export const add = (a: number, b: number): number => a + b;", ALL_MASK);
        assert!(clean.is_empty());

        let multi = review_code("function f() {\n  return 1;\n  const dead = 2;\n}", ALL_MASK);
        assert!(multi.iter().any(|i| i.rule == "no-unreachable" && i.line.is_none()));
    }

    #[test]
    fn test_magic_numbers_parity() {
        // 10, 25 start with 1/2 so JS (?!0|1|2|-1)\d{2,} does NOT match them; 42 DOES match.
        let r1 = review_code("const a = 10; const b = 25;", 1 << 9);
        assert!(r1.is_empty());
        let r2 = review_code("const a = 42;", 1 << 9);
        assert_eq!(r2.len(), 1);
    }
}
