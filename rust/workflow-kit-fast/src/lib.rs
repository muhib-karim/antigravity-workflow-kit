pub mod banned;
pub mod reviewer;
pub mod text;

#[cfg(not(test))]
mod bindings {
    use napi::bindgen_prelude::Uint32Array;
    use napi_derive::napi;

    use crate::{banned, reviewer, text};

    #[napi(object)]
    pub struct JsReviewIssue {
        #[napi(js_name = "type")]
        pub issue_type: String,
        pub severity: String,
        pub line: Option<u32>,
        pub message: String,
        pub rule: String,
    }

    #[napi(object)]
    pub struct JsBannedCheckOutcome {
        pub blocked: bool,
        pub reason: Option<String>,
        pub pattern: Option<String>,
        pub pending_regex_indices: Vec<u32>,
        pub normalized: String,
    }

    #[napi(object)]
    pub struct JsFingerprintOutcome {
        pub hash: String,
        pub fingerprint: String,
    }

    #[napi(object)]
    pub struct JsTaskScores {
        pub reasoning: u32,
        pub frontend: u32,
        pub quick: u32,
    }

    fn convert_issue(i: reviewer::NativeReviewIssue) -> JsReviewIssue {
        JsReviewIssue {
            issue_type: i.issue_type.to_string(),
            severity: i.severity.to_string(),
            line: i.line,
            message: i.message.to_string(),
            rule: i.rule.to_string(),
        }
    }

    #[napi]
    pub fn review_code(code: String, enabled_rules: Vec<String>) -> Vec<JsReviewIssue> {
        let mask = reviewer::enabled_mask_from_names(&enabled_rules);
        reviewer::review_code(&code, mask)
            .into_iter()
            .map(convert_issue)
            .collect()
    }

    #[napi]
    pub fn quick_security_scan(code: String) -> Vec<JsReviewIssue> {
        reviewer::quick_security_scan(&code)
            .into_iter()
            .map(convert_issue)
            .collect()
    }

    #[napi]
    pub fn normalize_command(command: String) -> String {
        banned::normalize(&command)
    }

    #[napi]
    pub fn match_builtin_banned(command: String) -> Option<String> {
        banned::match_builtin(&command).map(str::to_string)
    }

    #[napi]
    pub fn check_banned_fast(command: String, list: Vec<String>) -> JsBannedCheckOutcome {
        let res = banned::check_fast(&command, &list);
        JsBannedCheckOutcome {
            blocked: res.blocked,
            reason: res.reason,
            pattern: res.pattern,
            pending_regex_indices: res.pending_regex_indices,
            normalized: res.normalized,
        }
    }

    #[napi]
    pub fn fingerprint_response(response: String) -> JsFingerprintOutcome {
        let res = text::fingerprint_response(&response);
        JsFingerprintOutcome {
            hash: res.hash,
            fingerprint: res.fingerprint,
        }
    }

    #[napi]
    pub fn analyze_task_scores(description: String) -> JsTaskScores {
        let res = text::analyze_task_scores(&description);
        JsTaskScores {
            reasoning: res.reasoning,
            frontend: res.frontend,
            quick: res.quick,
        }
    }

    #[napi]
    pub fn score_memory_batch(
        query: String,
        contents: Vec<String>,
        tags_lists: Vec<Vec<String>>,
    ) -> Uint32Array {
        Uint32Array::new(text::score_memory_batch(&query, &contents, &tags_lists))
    }

    #[napi]
    pub fn analyze_task_scores_batch(descriptions: Vec<String>) -> Uint32Array {
        let mut out = Vec::with_capacity(descriptions.len() * 3);
        for d in &descriptions {
            let s = text::analyze_task_scores(d);
            out.push(s.reasoning);
            out.push(s.frontend);
            out.push(s.quick);
        }
        Uint32Array::new(out)
    }

    #[napi]
    pub fn check_banned_batch(commands: Vec<String>, list: Vec<String>) -> Uint32Array {
        // Returns per-command status: 0 = safe, 1 = blocked, 2 = needs JS regex check
        let mut out = Vec::with_capacity(commands.len());
        for cmd in &commands {
            let res = banned::check_fast(cmd, &list);
            let code = if !res.pending_regex_indices.is_empty() {
                2
            } else if res.blocked {
                1
            } else {
                0
            };
            out.push(code);
        }
        Uint32Array::new(out)
    }
}
