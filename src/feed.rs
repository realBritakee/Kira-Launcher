//! PLAY's update feed: PortWatch's news and Kira's own releases in one row of cards, newest first.
//! Both lists come from sources Kira already keeps (`portwatch.rs`, `changelog.rs`), so the feed costs
//! no new request. Without GitHub's list (only this version's shipped notes, which have no date) the
//! row shows PortWatch's news only; without PortWatch it shows Kira's releases only.

use serde::Serialize;

use crate::changelog::Entry;
use crate::portwatch::News;

/// How many cards the row gets (the strip shows as many as fit).
pub const SHOWN: usize = 6;

#[derive(Debug, PartialEq, Serialize)]
pub struct Item {
    /// "news" (opens the article on WATCHER) or "kira" (opens the "What's new" window).
    pub kind: &'static str,
    /// The news id, or Kira's version.
    pub id: String,
    /// ISO date or time, as the source wrote it.
    pub date: String,
    /// The card's band: the news category, or "Kira".
    pub tag: String,
    pub title: String,
    /// Kira's first note line; empty for news.
    pub line: String,
}

/// The first line of release notes with text, without Markdown marks (`## Title`, `- point`, `**bold**`).
fn first_line(notes: &str) -> String {
    notes
        .lines()
        .map(|l| l.trim().trim_start_matches('#').trim().trim_start_matches("- ").trim_start_matches("* ").trim())
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .replace("**", "")
        .replace('`', "")
}

/// News and published releases together, newest first, at most `SHOWN`.
pub fn merge(news: &[News], releases: &[Entry]) -> Vec<Item> {
    let news = news.iter().map(|n| Item {
        kind: "news",
        id: n.id.clone(),
        date: n.date.clone(),
        tag: n.category.clone(),
        title: n.title.clone(),
        line: String::new(),
    });
    let kira = releases.iter().filter(|e| !e.published.is_empty()).map(|e| Item {
        kind: "kira",
        id: e.version.clone(),
        date: e.published.clone(),
        tag: "Kira".into(),
        title: format!("Kira {}", e.version),
        line: first_line(&e.notes),
    });
    let mut all: Vec<Item> = news.chain(kira).collect();
    all.sort_by(|a, b| b.date.cmp(&a.date)); // ISO dates sort as text
    all.truncate(SHOWN);
    all
}

/// The feed from the kept copies. A source that fails adds nothing: the other one still shows.
pub fn feed() -> Vec<Item> {
    let news = match crate::portwatch::board(false) {
        Ok(board) => board.news,
        Err(e) => {
            eprintln!("Update feed without PortWatch: {e}");
            Vec::new()
        }
    };
    merge(&news, &crate::changelog::view(false).entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn news(id: &str, date: &str) -> News {
        News { id: id.into(), date: date.into(), category: "Takedown".into(), title: format!("News {id}"), ..News::default() }
    }

    fn release(version: &str, published: &str, notes: &str) -> Entry {
        Entry {
            tag: format!("v{version}"),
            version: version.into(),
            published: published.into(),
            notes: notes.into(),
            url: String::new(),
            current: false,
        }
    }

    #[test]
    fn news_and_releases_come_newest_first() {
        let news = [news("a", "2026-12-09T10:00:00.000Z"), news("b", "2026-12-07")];
        let kira = [release("1.3.1", "2026-12-10T18:00:00Z", "## Every window looks like Kira\n\n- bar"), release("1.2.0", "2026-12-08T12:00:00Z", "- **Mods** page")];
        let feed = merge(&news, &kira);
        let ids: Vec<_> = feed.iter().map(|i| (i.kind, i.id.as_str())).collect();
        assert_eq!(ids, [("kira", "1.3.1"), ("news", "a"), ("kira", "1.2.0"), ("news", "b")]);
        assert_eq!(feed[0].title, "Kira 1.3.1");
        assert_eq!(feed[0].tag, "Kira");
        assert_eq!(feed[0].line, "Every window looks like Kira", "the first note line, without its heading mark");
        assert_eq!(feed[2].line, "Mods page", "list and bold marks go");
        assert_eq!(feed[1].line, "", "news cards have no line");
    }

    #[test]
    fn the_row_keeps_its_number_of_cards() {
        let news: Vec<News> = (0..5).map(|i| news(&i.to_string(), &format!("2026-12-0{}", i + 1))).collect();
        let kira = [release("1.3.0", "2026-12-04T12:00:00Z", "x"), release("1.2.0", "2026-12-02T12:00:00Z", "y")];
        let feed = merge(&news, &kira);
        assert_eq!(feed.len(), SHOWN);
        let ids: Vec<_> = feed.iter().map(|i| i.id.as_str()).collect();
        // News "3" and "1" are dates only: a release later the same day comes first.
        assert_eq!(ids, ["4", "1.3.0", "3", "2", "1.2.0", "1"], "the oldest news falls out");
    }

    #[test]
    fn without_githubs_list_only_news_shows() {
        // changelog::view gives only the shipped notes (no date) when GitHub did not answer.
        let shipped = crate::changelog::shipped(env!("CARGO_PKG_VERSION"));
        let feed = merge(&[news("a", "2026-12-09")], &[shipped]);
        assert_eq!(feed.iter().map(|i| i.kind).collect::<Vec<_>>(), ["news"]);
        let only_kira = merge(&[], &[release("1.3.1", "2026-12-10T18:00:00Z", "n")]);
        assert_eq!(only_kira.iter().map(|i| i.kind).collect::<Vec<_>>(), ["kira"], "without PortWatch Kira's releases still show");
    }
}
