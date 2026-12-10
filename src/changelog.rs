//! "What's new": the last releases of the public repository for the changelog window. The list is
//! GitHub's own release list, read and kept like the update check's (`github.rs`, so opening the
//! window costs no request while a copy is younger than 15 minutes). Without the list the window
//! shows the notes of this version, which are built into the exe (`whats-new.md`). A release link
//! opens only on this repository's release pages.

use serde::{Deserialize, Serialize};

/// How many releases the window shows.
const SHOWN: usize = 10;
/// Release pages of the public repository; the only links the window opens.
const PAGES: &str = "https://github.com/realBritakee/Kira-Launcher/releases/";
/// The notes of this version, shipped in the exe. First line `# <version>`, then the notes.
const SHIPPED: &str = include_str!("../whats-new.md");
/// The public roadmap, shipped in the exe (the window's Roadmap tab). First line `# Roadmap`.
const ROADMAP: &str = include_str!("../ROADMAP.md");
/// ROADMAP.md on GitHub: the Roadmap tab's link.
pub const ROADMAP_PAGE: &str = "https://github.com/realBritakee/Kira-Launcher/blob/main/ROADMAP.md";

#[derive(Debug, PartialEq, Serialize)]
pub struct Entry {
    pub tag: String,
    pub version: String,
    /// GitHub's publishing time, empty for the shipped notes.
    pub published: String,
    pub notes: String,
    /// The release's page on GitHub.
    pub url: String,
    /// The version this launcher is.
    pub current: bool,
}

#[derive(Debug, Serialize)]
pub struct View {
    pub entries: Vec<Entry>,
    /// Why the list is not GitHub's (no answer, limit used up), else nothing.
    pub note: Option<String>,
    /// GitHub's limit is used up until then (unix seconds); the list is the last kept copy.
    pub limited_until: Option<u64>,
    /// The roadmap's Markdown without its title line.
    pub roadmap: String,
}

/// The shipped roadmap without its `# Roadmap` title line.
pub fn roadmap() -> String {
    ROADMAP.split_once('\n').map_or("", |(_, rest)| rest).replace("\r\n", "\n").trim().to_owned()
}

#[derive(Deserialize)]
struct Answer {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    body: Option<String>,
}

/// The release page of `tag`, only for a tag made of digits, dots and a leading `v`.
fn page(tag: &str) -> Option<String> {
    let plain = !tag.is_empty() && tag.chars().all(|c| c.is_ascii_digit() || c == '.' || c == 'v');
    plain.then(|| format!("{PAGES}tag/{tag}"))
}

/// The newest `SHOWN` published releases in `json`, newest first; `running` is marked.
pub fn parse(json: &str, running: &str) -> Result<Vec<Entry>, String> {
    let list: Vec<Answer> = serde_json::from_str(json).map_err(|e| format!("GitHub's answer was not understood: {e}"))?;
    let mut found: Vec<((u32, u32, u32), Entry)> = list
        .into_iter()
        .filter(|a| !a.draft && !a.prerelease)
        .filter_map(|a| {
            let v = crate::update::version(&a.tag_name)?;
            let url = page(&a.tag_name)?;
            let version = format!("{}.{}.{}", v.0, v.1, v.2);
            let entry = Entry {
                current: version == running,
                tag: a.tag_name,
                version,
                published: a.published_at.unwrap_or_default(),
                notes: a.body.unwrap_or_default().replace("\r\n", "\n").trim().to_owned(),
                url,
            };
            Some((v, entry))
        })
        .collect();
    found.sort_by_key(|(v, _)| std::cmp::Reverse(*v));
    Ok(found.into_iter().take(SHOWN).map(|(_, e)| e).collect())
}

/// This version's own notes, from the exe.
pub fn shipped(running: &str) -> Entry {
    let notes = SHIPPED.split_once('\n').map_or("", |(_, rest)| rest).replace("\r\n", "\n").trim().to_owned();
    let tag = format!("v{running}");
    Entry { url: page(&tag).unwrap_or_else(|| PAGES.to_owned()), tag, version: running.to_owned(), published: String::new(), notes, current: true }
}

/// The window's content. `ask`: the player's own refresh, never the kept copy.
pub fn view(ask: bool) -> View {
    let running = env!("CARGO_PKG_VERSION");
    let fetched = crate::github::releases(crate::update::API, crate::update::REPO, ask);
    let offline = |why: String| View {
        entries: vec![shipped(running)],
        note: Some(format!("{why} Showing the notes of this version only.")),
        limited_until: None,
        roadmap: roadmap(),
    };
    let json = match fetched.json {
        Ok(json) => json,
        Err(e) => return offline(e),
    };
    match parse(&json, running) {
        Ok(entries) if !entries.is_empty() => View { entries, note: None, limited_until: fetched.limited_until, roadmap: roadmap() },
        Ok(_) => offline("No release has been published yet.".into()),
        Err(e) => offline(e),
    }
}

/// Whether `url` is a release page of the public repository (what "Open on GitHub" may open).
pub fn is_release_page(url: &str) -> bool {
    let Some(rest) = url.strip_prefix(PAGES) else { return false };
    let tag = rest.strip_prefix("tag/").unwrap_or(rest);
    tag.is_empty() || (page(tag).is_some() && !tag.contains('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    // GitHub's list shape (fields as in the update check's tests), shortened; two drafts and a pre-release.
    fn list() -> String {
        let one = |tag: &str, draft: bool, pre: bool, body: &str| {
            format!(
                r#"{{"tag_name":"{tag}","name":"Kira","draft":{draft},"prerelease":{pre},"published_at":"2026-12-08T19:23:34Z","body":{body},"assets":[]}}"#
            )
        };
        format!(
            "[{},{},{},{},{},{}]",
            one("v1.0.0", false, false, r#""First.\r\n\r\n- one""#),
            one("v1.2.0", true, false, r#""draft""#),
            one("v1.1.0", false, false, r###""## CNF\n\n- built""###),
            one("v1.3.0-beta", false, true, "null"),
            one("v1.10.0", false, false, "null"),
            one("../evil", false, false, r#""x""#),
        )
    }

    #[test]
    fn the_newest_published_releases_come_first() {
        let entries = parse(&list(), "1.1.0").unwrap();
        let versions: Vec<_> = entries.iter().map(|e| e.version.as_str()).collect();
        assert_eq!(versions, ["1.10.0", "1.1.0", "1.0.0"], "drafts, pre-releases and odd tags are left out; 1.10 is above 1.9");
        let current: Vec<_> = entries.iter().filter(|e| e.current).map(|e| e.version.as_str()).collect();
        assert_eq!(current, ["1.1.0"]);
        assert_eq!(entries[2].notes, "First.\n\n- one", "line ends are normal");
        assert_eq!(entries[0].notes, "", "a release without notes has none");
        assert_eq!(entries[1].url, "https://github.com/realBritakee/Kira-Launcher/releases/tag/v1.1.0");
    }

    #[test]
    fn only_ten_are_shown() {
        let many: Vec<String> = (0..14).map(|i| format!(r#"{{"tag_name":"v1.{i}.0","body":"n"}}"#)).collect();
        let entries = parse(&format!("[{}]", many.join(",")), "9.9.9").unwrap();
        assert_eq!(entries.len(), SHOWN);
        assert_eq!(entries[0].version, "1.13.0");
        assert!(entries.iter().all(|e| !e.current));
    }

    #[test]
    fn an_answer_that_is_no_list_is_an_error() {
        assert!(parse("{\"message\":\"Not Found\"}", "1.0.0").is_err());
        assert!(parse("[]", "1.0.0").unwrap().is_empty());
    }

    #[test]
    fn the_shipped_notes_belong_to_this_version() {
        let first = SHIPPED.lines().next().unwrap_or("");
        assert_eq!(first, format!("# {}", env!("CARGO_PKG_VERSION")), "whats-new.md must start with this version: write its notes before a release");
        let e = shipped(env!("CARGO_PKG_VERSION"));
        assert!(e.current && e.notes.starts_with("## ") && !e.notes.contains("# 1."), "{}", e.notes);
        assert!(e.url.starts_with(PAGES));
    }

    #[test]
    fn the_roadmap_is_built_in() {
        assert_eq!(ROADMAP.lines().next(), Some("# Roadmap"), "ROADMAP.md must start with its title");
        let text = roadmap();
        assert!(text.contains("## Next") && text.contains("\n- **"), "the roadmap lists what comes next: {text}");
        assert!(!text.contains("# Roadmap"));
        assert!(ROADMAP_PAGE.starts_with("https://github.com/realBritakee/Kira-Launcher/"));
    }

    #[test]
    fn only_release_pages_of_the_repository_open() {
        assert!(is_release_page("https://github.com/realBritakee/Kira-Launcher/releases/tag/v1.1.0"));
        assert!(is_release_page("https://github.com/realBritakee/Kira-Launcher/releases/"));
        assert!(!is_release_page("https://github.com/realBritakee/Kira-Launcher/releases/tag/v1.1.0/../../x"));
        assert!(!is_release_page("https://github.com/realBritakee/Kira-Launcher/releases/tag/<script>"));
        assert!(!is_release_page("https://github.com/someone/else/releases/tag/v1.1.0"));
        assert!(!is_release_page("http://github.com/realBritakee/Kira-Launcher/releases/"));
        assert!(!is_release_page("file:///C:/Windows/notepad.exe"));
    }
}
