//! Linear-time command normalizer and built-in destructive pattern detector.
//! Maintains 100% behavioral parity with `main_scripts/banned-commands.js`.

pub fn unquote(text: &str) -> String {
    let lower = text.to_lowercase();
    let bytes = lower.as_bytes();
    let mut out = String::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\\' {
            if i + 1 < bytes.len() {
                if bytes[i + 1] == b'\n' {
                    out.push(' ');
                    i += 2;
                    continue;
                }
                if bytes[i + 1] == b'\r' && i + 2 < bytes.len() && bytes[i + 2] == b'\n' {
                    out.push(' ');
                    i += 3;
                    continue;
                }
                // Match JS `/\\(?=\S)/g`: drop backslash when followed by non-whitespace char
                let rest = &lower[i + 1..];
                if let Some(ch) = rest.chars().next() {
                    if !ch.is_whitespace() {
                        i += 1;
                        continue;
                    }
                }
            }
            out.push('\\');
            i += 1;
            continue;
        }
        if b == b'"' || b == b'\'' || b == b'`' {
            i += 1;
            continue;
        }
        // Copy next full UTF-8 char
        let ch = lower[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

pub fn collapse(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_ws = false;
    for ch in text.chars() {
        if ch.is_whitespace() {
            if !out.is_empty() {
                in_ws = true;
            }
        } else {
            if in_ws {
                out.push(' ');
                in_ws = false;
            }
            out.push(ch);
        }
    }
    out
}

pub fn normalize(text: &str) -> String {
    collapse(&unquote(text))
}

pub fn segments(text: &str) -> Vec<String> {
    let unq = unquote(text);
    let b = unq.as_bytes();
    let mut result = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < b.len() {
        let is_sep = matches!(b[i], b';' | b'|' | b'&' | b'\n' | b'\r');
        if is_sep {
            let part = collapse(&unq[start..i]);
            if !part.is_empty() {
                result.push(part);
            }
            if (b[i] == b'&' && i + 1 < b.len() && b[i + 1] == b'&')
                || (b[i] == b'|' && i + 1 < b.len() && b[i + 1] == b'|')
            {
                i += 2;
            } else {
                i += 1;
            }
            start = i;
        } else {
            i += 1;
        }
    }
    if start < b.len() {
        let part = collapse(&unq[start..]);
        if !part.is_empty() {
            result.push(part);
        }
    }
    result
}

fn strip_token_wrappers(mut s: &str) -> &str {
    loop {
        if let Some(rest) = s.strip_prefix("$(") {
            s = rest;
        } else if let Some(rest) = s.strip_prefix('(') {
            s = rest;
        } else if let Some(rest) = s.strip_prefix('{') {
            s = rest;
        } else {
            break;
        }
    }
    loop {
        if let Some(rest) = s.strip_suffix(')') {
            s = rest;
        } else if let Some(rest) = s.strip_suffix('}') {
            s = rest;
        } else {
            break;
        }
    }
    s
}

fn tokens(segment: &str) -> Vec<&str> {
    segment
        .split(' ')
        .map(strip_token_wrappers)
        .filter(|t| !t.is_empty())
        .collect()
}

fn is_recursive_flag(token: &str) -> bool {
    if token == "--recursive" {
        return true;
    }
    let b = token.as_bytes();
    if b.len() < 2 || b[0] != b'-' {
        return false;
    }
    let mut has_r = false;
    for &c in &b[1..] {
        if !c.is_ascii_lowercase() {
            return false;
        }
        if c == b'r' {
            has_r = true;
        }
    }
    has_r
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn is_root_like_target(token: &str) -> bool {
    let b = token.as_bytes();
    if b.is_empty() {
        return false;
    }
    if b[0] == b'/' || b[0] == b'~' {
        return true;
    }
    if b[0] == b'$' {
        let rest = if b.len() > 1 && b[1] == b'{' {
            &b[2..]
        } else {
            &b[1..]
        };
        if rest.starts_with(b"home") && (rest.len() == 4 || !is_word_byte(rest[4])) {
            return true;
        }
    }
    false
}

fn is_destructive_rm(toks: &[&str]) -> bool {
    for (i, &token) in toks.iter().enumerate() {
        if token != "rm" && !token.ends_with("/rm") {
            continue;
        }
        if i > 0 && toks[i - 1] == "git" {
            continue;
        }
        let mut recursive = false;
        let mut no_preserve_root = false;
        let mut root_like = false;
        let mut operands_only = false;
        for &arg in &toks[i + 1..] {
            if !operands_only && arg == "--" {
                operands_only = true;
                continue;
            }
            if !operands_only && arg.starts_with('-') {
                if is_recursive_flag(arg) {
                    recursive = true;
                }
                if arg == "--no-preserve-root" {
                    no_preserve_root = true;
                }
                continue;
            }
            if is_root_like_target(arg) {
                root_like = true;
            }
        }
        if recursive && (root_like || no_preserve_root) {
            return true;
        }
    }
    false
}

fn is_destructive_dd(toks: &[&str]) -> bool {
    for (i, &token) in toks.iter().enumerate() {
        if token != "dd" && !token.ends_with("/dd") {
            continue;
        }
        for &arg in &toks[i + 1..] {
            if arg.starts_with("of=/dev/") {
                return true;
            }
        }
    }
    false
}

fn is_destructive_format(segment: &str) -> bool {
    let toks: Vec<&str> = segment.split(' ').collect();
    for i in 0..toks.len().saturating_sub(1) {
        if toks[i] == "format" || toks[i] == "format.com" {
            let next = toks[i + 1].as_bytes();
            if next.len() >= 2 && next[0].is_ascii_lowercase() && next[1] == b':' {
                return true;
            }
        }
    }
    false
}

fn is_destructive_del(segment: &str) -> bool {
    let toks: Vec<&str> = segment.split(' ').collect();
    for (i, &tok) in toks.iter().enumerate() {
        if tok == "del" || tok == "erase" {
            for &arg in &toks[i + 1..] {
                if arg == "/s" || arg == "/f" || arg == "/q" {
                    return true;
                }
            }
        }
    }
    false
}

fn is_redirect_block_device(segment: &str) -> bool {
    let b = segment.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'>' {
            let mut j = i + 1;
            while j < b.len() && b[j].is_ascii_whitespace() {
                j += 1;
            }
            if b[j..].starts_with(b"/dev/") {
                let dev = &b[j + 5..];
                if (dev.len() >= 3
                    && (dev.starts_with(b"sd") || dev.starts_with(b"hd") || dev.starts_with(b"vd"))
                    && dev[2].is_ascii_lowercase())
                    || (dev.len() >= 5 && dev.starts_with(b"nvme") && dev[4].is_ascii_digit())
                    || (dev.len() >= 7 && dev.starts_with(b"mmcblk") && dev[6].is_ascii_digit())
                    || (dev.len() >= 5 && dev.starts_with(b"disk") && dev[4].is_ascii_digit())
                {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

pub fn match_builtin(command: &str) -> Option<&'static str> {
    for segment in segments(command) {
        let toks = tokens(&segment);
        if is_destructive_rm(&toks) {
            return Some("recursive rm of an absolute or home path");
        }
        if is_destructive_dd(&toks) {
            return Some("dd to a device");
        }
        if is_destructive_format(&segment) {
            return Some("format of a drive");
        }
        if is_destructive_del(&segment) {
            return Some("del with /s, /f or /q");
        }
        if is_redirect_block_device(&segment) {
            return Some("redirect to a block device");
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BannedCheckOutcome {
    pub blocked: bool,
    pub reason: Option<String>,
    pub pattern: Option<String>,
    /// Indices of `/pattern/flags` entries that were not matched as literals and require JS RegExp evaluation
    pub pending_regex_indices: Vec<u32>,
    pub normalized: String,
}

fn looks_like_regex_entry(entry: &str) -> bool {
    let b = entry.as_bytes();
    if b.len() < 3 || b[0] != b'/' {
        return false;
    }
    // Find last '/'
    if let Some(last_slash) = entry.rfind('/') {
        if last_slash == 0 {
            return false;
        }
        b[last_slash + 1..].iter().all(|c| c.is_ascii_lowercase())
    } else {
        false
    }
}

/// Fast-path banned command check:
/// - Normalizes command once
/// - Checks literal entries in order; if a `/regex/flags` entry appears BEFORE a literal hit,
///   we record it so the caller can preserve exact list-order semantics if any regex entry exists.
/// - When no regex entries are present (the 99% common case), also evaluates built-in destructive rules.
pub fn check_fast(command: &str, list: &[String]) -> BannedCheckOutcome {
    let normalized = normalize(command);
    if normalized.is_empty() {
        return BannedCheckOutcome {
            blocked: false,
            reason: None,
            pattern: None,
            pending_regex_indices: Vec::new(),
            normalized,
        };
    }

    let mut pending_regex = Vec::new();
    for (idx, raw_entry) in list.iter().enumerate() {
        let entry = raw_entry.trim();
        if entry.is_empty() {
            continue;
        }
        let literal = normalize(entry);
        if !literal.is_empty() && normalized.contains(&literal) {
            if pending_regex.is_empty() {
                return BannedCheckOutcome {
                    blocked: true,
                    reason: Some(format!("Command contains banned pattern: {entry}")),
                    pattern: Some(entry.to_string()),
                    pending_regex_indices: Vec::new(),
                    normalized,
                };
            }
            // Earlier regex entries exist; still return this literal hit index via caller fallback
            return BannedCheckOutcome {
                blocked: false,
                reason: Some(format!("Command contains banned pattern: {entry}")),
                pattern: Some(entry.to_string()),
                pending_regex_indices: pending_regex,
                normalized,
            };
        }
        if looks_like_regex_entry(entry) {
            pending_regex.push(idx as u32);
        }
    }

    if !pending_regex.is_empty() {
        return BannedCheckOutcome {
            blocked: false,
            reason: None,
            pattern: None,
            pending_regex_indices: pending_regex,
            normalized,
        };
    }

    if let Some(builtin) = match_builtin(command) {
        return BannedCheckOutcome {
            blocked: true,
            reason: Some(format!("Potentially destructive command detected: {builtin}")),
            pattern: Some(builtin.to_string()),
            pending_regex_indices: Vec::new(),
            normalized,
        };
    }

    BannedCheckOutcome {
        blocked: false,
        reason: None,
        pattern: None,
        pending_regex_indices: Vec::new(),
        normalized,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_destructive_variants() {
        for cmd in [
            "rm -rf /",
            "RM -RF /",
            "rm -fr /",
            "rm -r -f /",
            "rm --recursive --force /",
            "rm -rf \"/\"",
            "r\\m -rf /",
            "rm -rf --no-preserve-root /",
            "rm -rf $HOME",
            "rm -rf ~/projects",
            "echo ok && rm -rf /tmp/build",
            "dd of=/dev/sda if=/dev/zero",
            "cat image.bin > /dev/sda",
            "FORMAT D: /q",
            "del c:\\temp /s /q",
        ] {
            assert!(match_builtin(cmd).is_some(), "should block: {cmd}");
        }
        for safe in [
            "npm test",
            "rm -rf node_modules",
            "rm -rf ./dist",
            "rm /tmp/file.txt",
            "git rm -r --cached /abs/path",
            "dd if=disk.img of=copy.img",
            "npm run format",
            "docker rm -f web",
        ] {
            assert!(match_builtin(safe).is_none(), "should allow: {safe}");
        }
    }

    #[test]
    fn test_long_del_is_linear() {
        let mut s = String::from("del ");
        for _ in 0..5000 {
            s.push_str("file.txt ");
        }
        assert!(match_builtin(&s).is_none());
        s.push_str("/q");
        assert_eq!(match_builtin(&s), Some("del with /s, /f or /q"));
    }
}
