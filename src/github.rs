//! GitHub's release lists, kept. Without a sign-in GitHub
//! answers 60 requests an hour per PC, and every release check asks each runtime and added
//! build once, so a few checks and installs used the hour up (2026-12-08: "ReVIctory's
//! releases did not answer (403)"). Each list is kept in `%LOCALAPPDATA%\kira\github\`; a check
//! that is not the player's own "Check for updates" takes a copy younger than 15 minutes without
//! asking. A used-up limit keeps the last copy and says until when (GitHub's reset header).
//! Not built: asking again with the list's ETag. Measured 2026-12-08 without a sign-in: a
//! "304 Not Modified" answer still took one of the 60 (remaining 59 -> 58), so it saves nothing.

use crate::lang::{tr, trf};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How long a kept list is used without asking GitHub again.
pub const MAX_AGE: Duration = Duration::from_secs(15 * 60);

/// A release list (or why there is none) and, when GitHub's limit is used up, when it opens again.
#[derive(Debug, PartialEq)]
pub struct Fetched {
    pub json: Result<String, String>,
    pub limited_until: Option<u64>,
}

/// The last answer of curl's `--include` output (redirects come first): status, headers, body.
#[derive(Debug)]
pub struct Response<'a> {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: &'a str,
}

impl Response<'_> {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

/// Splits curl's `--include` output into the last answer's status, headers and body.
pub fn split(raw: &str) -> Option<Response<'_>> {
    let mut rest = raw;
    let mut last = None;
    while rest.starts_with("HTTP/") {
        let (block, after) = match rest.find("\r\n\r\n") {
            Some(i) => (&rest[..i], &rest[i + 4..]),
            None => match rest.find("\n\n") {
                Some(i) => (&rest[..i], &rest[i + 2..]),
                None => (rest, ""),
            },
        };
        last = Some(block);
        rest = after;
    }
    let mut lines = last?.lines();
    let status = lines.next()?.split_whitespace().nth(1)?.parse().ok()?;
    let headers = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_owned()))
        .collect();
    Some(Response { status, headers, body: rest })
}

/// When GitHub refused because this PC's limit is used up: the time (unix seconds) it opens again.
pub fn limit_reset(r: &Response, now: u64) -> Option<u64> {
    if !matches!(r.status, 403 | 429) {
        return None;
    }
    if let Some(wait) = r.header("retry-after").and_then(|v| v.parse::<u64>().ok()) {
        return Some(now + wait); // GitHub's short-term limit
    }
    if r.header("x-ratelimit-remaining") != Some("0") {
        return None;
    }
    r.header("x-ratelimit-reset")?.parse().ok()
}

/// What a check gets from GitHub's answer `raw` for `page`, with the kept list `kept`;
/// the second value is a new list to keep.
pub fn outcome(raw: &str, page: &str, kept: Option<String>, now: u64) -> (Fetched, Option<String>) {
    let Some(r) = split(raw) else {
        return (Fetched { json: Err(trf("gh.err.unreadable", &[("page", &page)])), limited_until: None }, None);
    };
    if r.status == 200 {
        if serde_json::from_str::<Vec<serde_json::Value>>(r.body).is_err() {
            return (Fetched { json: Err(trf("gh.err.no.list", &[("page", &page)])), limited_until: None }, None);
        }
        return (Fetched { json: Ok(r.body.to_owned()), limited_until: None }, Some(r.body.to_owned()));
    }
    if let Some(until) = limit_reset(&r, now) {
        let json = kept.ok_or_else(|| tr("gh.err.limit"));
        return (Fetched { json, limited_until: Some(until) }, None);
    }
    let said = serde_json::from_str::<serde_json::Value>(r.body)
        .ok()
        .and_then(|v| v.get("message").and_then(|m| m.as_str()).map(|m| format!(": {m}")))
        .unwrap_or_default();
    // update.rs reads "HTTP 404" back: every language keeps "HTTP {status}".
    let json = Err(trf("gh.err.http", &[("page", &page), ("status", &r.status), ("said", &said)]));
    (Fetched { json, limited_until: None }, None)
}

/// `owner-name.json` for a release list URL `https://api.github.com/repos/<owner>/<name>/releases...`.
pub fn file_name(api: &str) -> Option<String> {
    let path = api.strip_prefix("https://api.github.com/repos/")?;
    let repo = path.split("/releases").next()?;
    let (owner, name) = repo.split_once('/')?;
    let safe = |s: &str| s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)) && !s.is_empty() && !s.starts_with('.');
    (safe(owner) && safe(name)).then(|| format!("{}-{}.json", owner.to_ascii_lowercase(), name.to_ascii_lowercase()))
}

fn kept_file(api: &str) -> Option<PathBuf> {
    Some(crate::config::data_home()?.join("github").join(file_name(api)?))
}

fn keep(file: &Path, json: &str) {
    let Some(folder) = file.parent() else { return };
    let new = file.with_extension("json.new");
    let written = std::fs::create_dir_all(folder).and_then(|_| std::fs::write(&new, json)).and_then(|_| std::fs::rename(&new, file));
    if written.is_err() {
        let _ = std::fs::remove_file(&new); // the next check asks GitHub again
    }
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The release list at `api` (`page` names it in messages): the kept copy when it is younger than
/// 15 minutes and `ask` is false, else GitHub's answer (kept for the next check).
pub fn releases(api: &str, page: &str, ask: bool) -> Fetched {
    let file = kept_file(api);
    let kept = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok());
    let made = file.as_ref().and_then(|f| std::fs::metadata(f).and_then(|m| m.modified()).ok());
    if !ask && kept.is_some() && crate::portwatch::fresh(made, SystemTime::now(), MAX_AGE) {
        return Fetched { json: Ok(kept.unwrap_or_default()), limited_until: None };
    }
    let out = crate::runtimes::curl_any()
        .args(["--max-time", "30", "--include", "--header", "Accept: application/vnd.github+json", api])
        .output();
    let out = match out {
        Ok(o) if o.status.success() => o,
        Ok(o) => {
            let said = String::from_utf8_lossy(&o.stderr).trim().to_owned();
            return Fetched { json: Err(trf("gh.err.no.answer", &[("page", &page), ("said", &said)])), limited_until: None };
        }
        Err(e) => return Fetched { json: Err(trf("err.curl", &[("error", &e)])), limited_until: None },
    };
    let (fetched, new) = outcome(&String::from_utf8_lossy(&out.stdout), page, kept, now_secs());
    if let (Some(file), Some(json)) = (file, new) {
        keep(&file, &json);
    }
    fetched
}

#[cfg(test)]
mod tests {
    use super::*;

    // Headers as GitHub sent them on 2026-12-08 for larpcity/larp's list (curl --include).
    const OK: &str = "HTTP/1.1 200 OK\r\nDate: Tue, 08 Dec 2026 13:40:00 GMT\r\nContent-Type: application/json; charset=utf-8\r\nETag: W/\"e70bfa69\"\r\nX-RateLimit-Limit: 60\r\nX-RateLimit-Remaining: 59\r\nX-RateLimit-Used: 1\r\nX-RateLimit-Resource: core\r\nX-RateLimit-Reset: 1796740283\r\n\r\n[{\"tag_name\":\"v1.2.4\"}]";
    // The 403 GitHub gives when the hour is used up (its documented headers and message).
    const LIMIT: &str = "HTTP/1.1 403 rate limit exceeded\r\nContent-Type: application/json; charset=utf-8\r\nX-RateLimit-Limit: 60\r\nX-RateLimit-Remaining: 0\r\nX-RateLimit-Used: 60\r\nX-RateLimit-Resource: core\r\nX-RateLimit-Reset: 1796740283\r\n\r\n{\"message\":\"API rate limit exceeded for 1.2.3.4.\",\"documentation_url\":\"https://docs.github.com/rest/overview/resources-in-the-rest-api#rate-limiting\"}";

    #[test]
    fn a_list_is_read_and_kept() {
        let (f, new) = outcome(OK, "github.com/larpcity/larp", None, 0);
        assert_eq!(f.json.as_deref(), Ok("[{\"tag_name\":\"v1.2.4\"}]"));
        assert_eq!(f.limited_until, None);
        assert_eq!(new.as_deref(), Some("[{\"tag_name\":\"v1.2.4\"}]"));
    }

    #[test]
    fn the_last_answer_after_a_redirect_counts() {
        let raw = format!("HTTP/1.1 301 Moved Permanently\r\nLocation: https://api.github.com/repositories/1/releases\r\n\r\n{OK}");
        let r = split(&raw).unwrap();
        assert_eq!(r.status, 200);
        assert_eq!(r.header("x-ratelimit-remaining"), Some("59"));
    }

    #[test]
    fn a_used_up_limit_keeps_the_last_list_and_says_until_when() {
        let (f, new) = outcome(LIMIT, "github.com/x/y", Some("[1]".into()), 0);
        assert_eq!(f.json.as_deref(), Ok("[1]"));
        assert_eq!(f.limited_until, Some(1_796_740_283));
        assert!(new.is_none());
        let (f, _) = outcome(LIMIT, "github.com/x/y", None, 0);
        assert!(f.json.is_err() && f.limited_until == Some(1_796_740_283));
    }

    #[test]
    fn a_short_term_limit_waits_retry_after() {
        let raw = "HTTP/2 429\r\nretry-after: 60\r\n\r\n{}";
        assert_eq!(limit_reset(&split(raw).unwrap(), 1000), Some(1060));
    }

    #[test]
    fn other_refusals_are_errors_with_githubs_message() {
        let raw = "HTTP/1.1 404 Not Found\r\nX-RateLimit-Remaining: 40\r\n\r\n{\"message\":\"Not Found\"}";
        let (f, new) = outcome(raw, "github.com/a/b", Some("[1]".into()), 0);
        assert_eq!(f.json, Err("github.com/a/b did not answer (HTTP 404: Not Found).".into()));
        assert!(f.limited_until.is_none() && new.is_none());
        let forbidden = "HTTP/1.1 403 Forbidden\r\nX-RateLimit-Remaining: 12\r\n\r\n{\"message\":\"Repository access blocked\"}";
        assert!(outcome(forbidden, "p", None, 0).0.limited_until.is_none());
        assert!(outcome("HTTP/1.1 200 OK\r\n\r\n<html>", "p", None, 0).0.json.is_err());
        assert!(outcome("garbage", "p", None, 0).0.json.is_err());
    }

    #[test]
    fn file_names_come_from_the_repository() {
        assert_eq!(file_name("https://api.github.com/repos/ReTerryDavis/ReVIctory/releases?per_page=10").as_deref(), Some("reterrydavis-revictory.json"));
        assert!(file_name("https://api.github.com/repos/../x/releases").is_none());
        assert!(file_name("https://example.com/repos/a/b/releases").is_none());
    }
}
