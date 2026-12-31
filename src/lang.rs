//! The language Kira shows its texts in (LN). The texts live in `ui/lang/<code>.json` (English is the
//! source; a key missing in another language shows the English text). The first time Kira follows the
//! Windows display language; the setup window and Settings > Launcher > Language change it.

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::{OnceLock, RwLock};

use serde_json::Value;

/// The languages Kira has a text file for, as `ui/lang/<code>.json`. English first.
pub const CODES: &[&str] = &["en", "de", "es", "fr", "pt-BR", "pt-PT", "pl", "tr", "ru", "uk", "zh-Hans"];

/// The same files, built into the exe for the texts Rust makes (tray, window titles, messages), as `CODES`.
const FILES: &[(&str, &str)] = &[
    ("en", include_str!("../ui/lang/en.json")),
    ("de", include_str!("../ui/lang/de.json")),
    ("es", include_str!("../ui/lang/es.json")),
    ("fr", include_str!("../ui/lang/fr.json")),
    ("pt-BR", include_str!("../ui/lang/pt-BR.json")),
    ("pt-PT", include_str!("../ui/lang/pt-PT.json")),
    ("pl", include_str!("../ui/lang/pl.json")),
    ("tr", include_str!("../ui/lang/tr.json")),
    ("ru", include_str!("../ui/lang/ru.json")),
    ("uk", include_str!("../ui/lang/uk.json")),
    ("zh-Hans", include_str!("../ui/lang/zh-Hans.json")),
];

/// The language of the texts Rust makes from now on (`set_current`).
static CURRENT: RwLock<&'static str> = RwLock::new("en");

/// Sent to every window after the language changed; the payload is the new code.
pub const CHANGED: &str = "language-changed";

/// Whether `code` is one of `CODES`.
pub fn known(code: &str) -> bool {
    CODES.contains(&code)
}

/// The codes `tag` (a Windows language tag such as "de-DE", "pt-BR" or "zh-Hans-CN") can stand for, best first.
fn candidates(tag: &str) -> Vec<String> {
    let parts: Vec<String> = tag.split(['-', '_']).map(|p| p.to_ascii_lowercase()).collect();
    let Some(main) = parts.first().filter(|m| !m.is_empty()) else { return Vec::new() };
    let has = |p: &str| parts.iter().skip(1).any(|x| x == p);
    match main.as_str() {
        "pt" if has("br") => vec!["pt-BR".into()],
        "pt" => vec!["pt-PT".into()],
        // Traditional Chinese (Taiwan, Hong Kong, Macao) is not in the list; everything else is Simplified.
        "zh" if has("hant") || has("tw") || has("hk") || has("mo") => Vec::new(),
        "zh" => vec!["zh-Hans".into()],
        _ => vec![main.clone()],
    }
}

/// The first of `tags` (the player's languages, preferred first) Kira has, else English.
pub fn pick(tags: &[String]) -> &'static str {
    for tag in tags {
        for code in candidates(tag) {
            if let Some(found) = CODES.iter().find(|c| **c == code) {
                return found;
            }
        }
    }
    CODES[0]
}

/// The Windows display languages of this user, preferred first
/// (`HKCU\Control Panel\International\User Profile`, value `Languages`).
#[cfg(windows)]
pub fn windows_tags() -> Vec<String> {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_MULTI_SZ, RegGetValueW};
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let key = wide(r"Control Panel\International\User Profile");
    let value = wide("Languages"); // i18n: a registry value name
    let mut buf = vec![0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    // SAFETY: the key and value names end with 0, and `size` is the byte size of `buf`.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_MULTI_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if status != 0 {
        return Vec::new();
    }
    buf.truncate(size as usize / 2);
    String::from_utf16_lossy(&buf).split('\0').filter(|t| !t.is_empty()).map(str::to_owned).collect()
}

#[cfg(not(windows))]
pub fn windows_tags() -> Vec<String> {
    Vec::new()
}

/// Every language file, read once. A file that cannot be read counts as empty, so its texts show in English;
/// the tests read every file, so a shipped one always parses.
fn files() -> &'static HashMap<&'static str, HashMap<String, Value>> {
    static ALL: OnceLock<HashMap<&'static str, HashMap<String, Value>>> = OnceLock::new();
    ALL.get_or_init(|| FILES.iter().map(|(code, text)| (*code, serde_json::from_str(text).unwrap_or_default())).collect())
}

/// Kira's language for the texts Rust makes from now on (at the start and after `set_language`); an unknown
/// code changes nothing.
pub fn set_current(code: &str) {
    let Some(found) = CODES.iter().find(|c| **c == code) else { return };
    *CURRENT.write().unwrap_or_else(|e| e.into_inner()) = found;
}

thread_local! {
    /// The language `english` sets for the texts made on this thread while it runs.
    static FORCED: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

fn current() -> &'static str {
    FORCED.get().unwrap_or_else(|| *CURRENT.read().unwrap_or_else(|e| e.into_inner()))
}

/// Whether the texts Rust makes on this thread are English now.
pub fn is_english() -> bool {
    current() == "en"
}

/// `f`'s result with every text it makes on this thread in English, whatever Kira's language: for text other
/// code reads back (the analyzer reads the PC details) and for reports meant for whoever fixes a bug.
pub fn english<T>(f: impl FnOnce() -> T) -> T {
    within("en", f)
}

/// `f`'s result with every text it makes on this thread in `code` (one of `CODES`).
pub(crate) fn within<T>(code: &'static str, f: impl FnOnce() -> T) -> T {
    struct Restore(Option<&'static str>);
    impl Drop for Restore {
        fn drop(&mut self) {
            FORCED.set(self.0);
        }
    }
    let _restore = Restore(FORCED.replace(Some(code)));
    f()
}

/// `n` with the language's thousands mark (`num.group`: "2,970" in English, "2.970" in German).
pub fn grouped(n: u64) -> String {
    let mark = tr("num.group");
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(&mark);
        }
        out.push(c);
    }
    out
}

/// `x` with `places` decimals and the language's decimal mark (`num.decimal`: "3.00" in English, "3,00" in German).
pub fn decimal(x: f64, places: usize) -> String {
    format!("{x:.places$}").replace('.', &tr("num.decimal"))
}

/// The text of `key` in Kira's language.
pub fn tr(key: &str) -> String {
    text_in(current(), key, &[])
}

/// The text of `key` in Kira's language with its `{name}` placeholders filled from `vars`; a `count` value
/// chooses the plural form.
pub fn trf(key: &str, vars: &[(&str, &dyn Display)]) -> String {
    text_in(current(), key, vars)
}

/// A file error in Kira's language: `key` (`err.write` and the like) with `{path}` and `{error}`.
pub fn file_error(key: &str, path: &std::path::Path, error: impl Display) -> String {
    trf(key, &[("path", &path.display()), ("error", &error)])
}

/// The text of `key` in `code`, else in English, else the key itself (as i18n.js).
fn text_in(code: &str, key: &str, vars: &[(&str, &dyn Display)]) -> String {
    let all = files();
    let own = all.get(code).and_then(|texts| texts.get(key)).map(|v| (code, v));
    let Some((lang, value)) = own.or_else(|| all.get("en").and_then(|texts| texts.get(key)).map(|v| ("en", v))) else {
        return key.to_owned();
    };
    let raw = match value {
        Value::String(text) => text.as_str(),
        Value::Object(forms) => {
            let count = vars.iter().find(|(name, _)| *name == "count").and_then(|(_, v)| v.to_string().parse::<u64>().ok());
            let form = plural(lang, count.unwrap_or(0));
            forms.get(form).or_else(|| forms.get("other")).and_then(Value::as_str).unwrap_or(key)
        }
        _ => key,
    };
    fill(raw, vars)
}

/// `text` with every `{name}` of `vars` filled in; other braces stay as they are.
fn fill(text: &str, vars: &[(&str, &dyn Display)]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        rest = &rest[open..];
        let found = rest.find('}').and_then(|close| {
            let name = &rest[1..close];
            vars.iter().find(|(n, _)| *n == name).map(|(_, v)| (close, v.to_string()))
        });
        match found {
            Some((close, value)) => {
                out.push_str(&value);
                rest = &rest[close + 1..];
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The plural form of the whole number `n` in `code`, as Intl.PluralRules picks it in the windows
/// (Russian, Ukrainian and Polish have "few" and "many"; French and Brazilian Portuguese count 0 as "one").
fn plural(code: &str, n: u64) -> &'static str {
    let few = (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100));
    match code {
        "ru" | "uk" if n % 10 == 1 && n % 100 != 11 => "one",
        "ru" | "uk" if few => "few",
        "ru" | "uk" => "many",
        "pl" if n == 1 => "one",
        "pl" if few => "few",
        "pl" => "many",
        "fr" | "pt-BR" if n <= 1 => "one",
        "zh-Hans" => "other",
        _ if n == 1 => "one",
        _ => "other",
    }
}

#[cfg(test)]
mod tests {
    use super::{CODES, FILES, fill, pick, plural, text_in};
    use serde_json::Value;
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::{Path, PathBuf};

    fn tags(list: &[&str]) -> Vec<String> {
        list.iter().map(|t| (*t).to_owned()).collect()
    }

    #[test]
    fn the_first_windows_language_kira_has_wins() {
        assert_eq!(pick(&tags(&["de-DE", "en-US"])), "de");
        assert_eq!(pick(&tags(&["en-GB", "de-DE"])), "en");
        assert_eq!(pick(&tags(&["sv-SE", "de-AT"])), "de");
        assert_eq!(pick(&tags(&["sv-SE"])), "en");
        assert_eq!(pick(&[]), "en");
        assert_eq!(pick(&tags(&["", "DE"])), "de");
    }

    #[test]
    fn portuguese_and_chinese_tags_map_to_their_variants() {
        assert_eq!(super::candidates("pt-BR"), ["pt-BR"]);
        assert_eq!(super::candidates("pt-PT"), ["pt-PT"]);
        assert_eq!(super::candidates("pt"), ["pt-PT"]);
        assert_eq!(super::candidates("zh-CN"), ["zh-Hans"]);
        assert_eq!(super::candidates("zh-Hans-SG"), ["zh-Hans"]);
        assert!(super::candidates("zh-TW").is_empty());
        assert!(super::candidates("zh-Hant-HK").is_empty());
    }

    fn ui() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("ui")
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    fn texts(code: &str) -> BTreeMap<String, Value> {
        let path = ui().join("lang").join(format!("{code}.json"));
        let Value::Object(map) = serde_json::from_str(&read(&path)).unwrap_or_else(|e| panic!("{code}.json: {e}")) else {
            panic!("{code}.json is not an object");
        };
        map.into_iter().collect()
    }

    /// The `{name}` placeholders of a text.
    fn holes(text: &str) -> BTreeSet<String> {
        let mut found = BTreeSet::new();
        let mut rest = text;
        while let Some(open) = rest.find('{') {
            let Some(close) = rest[open..].find('}') else { break };
            found.insert(rest[open + 1..open + close].to_owned());
            rest = &rest[open + close + 1..];
        }
        found
    }

    /// The forms of a value: one text, or a plural object ("one", "few", "many", "other").
    fn forms(code: &str, key: &str, value: &Value) -> Vec<String> {
        match value {
            Value::String(s) => vec![s.clone()],
            Value::Object(map) => {
                assert!(map.contains_key("other"), "{code}.json {key}: a plural needs \"other\"");
                map.iter()
                    .map(|(form, text)| {
                        assert!(["zero", "one", "two", "few", "many", "other"].contains(&form.as_str()), "{code}.json {key}: {form}");
                        text.as_str().unwrap_or_else(|| panic!("{code}.json {key}.{form} is not text")).to_owned()
                    })
                    .collect()
            }
            _ => panic!("{code}.json {key}: neither text nor a plural"),
        }
    }

    #[test]
    fn every_language_has_the_keys_and_placeholders_of_english() {
        let en = texts("en");
        assert!(en.len() > 50, "en.json holds {} keys", en.len());
        for code in CODES {
            let other = texts(code);
            let missing: Vec<_> = en.keys().filter(|k| !other.contains_key(*k)).collect();
            let extra: Vec<_> = other.keys().filter(|k| !en.contains_key(*k)).collect();
            assert!(missing.is_empty() && extra.is_empty(), "{code}.json: missing {missing:?}, unknown {extra:?}");
            for (key, value) in &en {
                let want: BTreeSet<String> = forms("en", key, value).iter().flat_map(|t| holes(t)).collect();
                assert_eq!(value.is_object(), other[key].is_object(), "{code}.json {key}: plural in one file only");
                // A plural's "one" form may leave the number out ("The last release."); "other" has every placeholder.
                for text in forms(code, key, &other[key]) {
                    // A thousands separator may be a space (French, Russian, Polish ...).
                    assert!(key == "num.group" || !text.trim().is_empty(), "{code}.json {key} is empty");
                    assert!(holes(&text).is_subset(&want), "{code}.json {key}: a placeholder English does not have");
                }
                let full = match &other[key] {
                    Value::Object(map) => map["other"].as_str().unwrap_or_default().to_owned(),
                    text => text.as_str().unwrap_or_default().to_owned(),
                };
                assert_eq!(holes(&full), want, "{code}.json {key}: placeholders differ from English");
            }
        }
    }

    /// Every quoted key after `call` in `text` (`t('key'` or `data-i18n="key"`); `call` must start a word,
    /// so `act('` or `split('` are not read as `t('`.
    fn keys_after(text: &str, call: &str, quote: char) -> Vec<String> {
        text.match_indices(call)
            .filter(|(at, _)| !text[..*at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$'))
            .filter_map(|(at, _)| {
                let rest = &text[at + call.len()..];
                Some(rest[..rest.find(quote)?].to_owned())
            })
            .collect()
    }

    const PAGES: &[&str] = &["setup.html", "index.html", "changelog.html", "console.html"];
    const SCRIPTS: &[&str] = &["setup.js", "app.js", "datafolder.js", "fps.js", "keys.js", "servers.js", "i18n.js", "changelog.js", "console.js"];

    #[test]
    fn every_key_the_pages_use_is_in_english() {
        let en = texts("en");
        let mut used = Vec::new();
        for page in PAGES {
            let text = read(&ui().join(page));
            for attr in ["data-i18n=\"", "data-i18n-label=\"", "data-i18n-title=\"", "data-i18n-ph=\"", "data-i18n-alt=\""] {
                used.extend(keys_after(&text, attr, '"'));
            }
        }
        for script in SCRIPTS {
            let text = read(&ui().join(script));
            for call in ["t('", "parts('"] {
                used.extend(keys_after(&text, call, '\''));
            }
        }
        assert!(used.len() > 50, "{used:?}");
        let unknown: Vec<_> = used.iter().filter(|k| !en.contains_key(*k)).collect();
        assert!(unknown.is_empty(), "keys missing in en.json: {unknown:?}");
        // A key no page or script names is left over (keys built at run time are named in full somewhere).
        let mut all: String = PAGES.iter().chain(SCRIPTS).map(|f| read(&ui().join(f))).collect();
        all.extend(rust_files().iter().map(|f| read(f)));
        let unused: Vec<_> = en.keys().filter(|k| !all.contains(&format!("'{k}'")) && !all.contains(&format!("\"{k}\""))).collect();
        assert!(unused.is_empty(), "keys in en.json that nothing uses: {unused:?}");
    }

    /// The English text an element with `data-i18n="key"` holds in the page (shown before the
    /// language file is read) must be en.json's text, so nothing changes once English is applied.
    #[test]
    fn the_pages_hold_the_english_texts() {
        let en = texts("en");
        for page in PAGES {
            let text = read(&ui().join(page));
            for (at, _) in text.match_indices("data-i18n=\"") {
                let rest = &text[at + "data-i18n=\"".len()..];
                let key = &rest[..rest.find('"').unwrap()];
                let after = &rest[rest.find('>').unwrap() + 1..];
                let end = after.find('<').unwrap();
                // i18n.js sets the element's whole text: a child element (an icon, a count) would be lost.
                assert!(after[end..].starts_with("</"), "{page}: the element of {key} holds another element");
                let inner = after[..end].replace("&amp;", "&").replace("&#39;", "'");
                let want = en[key].as_str().unwrap_or_else(|| panic!("{key} is a plural"));
                assert_eq!(inner, want, "{page}: the text of {key} differs from en.json");
            }
        }
    }

    /// WP1: the unfinished pages carry the "Work in progress" tag and line; the finished ones do not.
    #[test]
    fn unfinished_pages_say_work_in_progress() {
        let text = read(&ui().join("index.html"));
        let page = |id: &str| {
            let at = text.find(&format!("id=\"{id}\"")).unwrap_or_else(|| panic!("no {id}"));
            let rest = &text[at..];
            rest[..rest[1..].find("<div class=\"page ").map_or(rest.len(), |end| end + 1)].to_owned()
        };
        for id in ["page-watcher", "page-mods", "page-crash", "page-stats"] {
            let body = page(id);
            assert!(body.contains("data-i18n=\"wip.tag\"") && body.contains("data-i18n=\"wip.line\""), "{id} has no work-in-progress note");
        }
        for id in ["page-play", "page-runtimes", "page-settings"] {
            assert!(!page(id).contains("wip."), "{id} is finished but says work in progress");
        }
    }

    /// i18n.js reads `lang/<code>.json` with fetch: the window's content rules must allow Kira's own files.
    #[test]
    fn the_windows_may_read_the_language_files() {
        let conf = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json"));
        let csp = &conf[conf.find("\"csp\"").expect("csp in tauri.conf.json")..];
        let connect = &csp[csp.find("connect-src").expect("connect-src in the csp")..];
        let connect = &connect[..connect.find([';', '"']).unwrap_or(connect.len())];
        assert!(connect.contains("'self'"), "connect-src must allow 'self': {connect}");
    }

    /// Names and codes that stay as they are in every language (brands, products, examples).
    const AS_IS: &[&str] = &[
        "Kira", "PortWatch", "BuildWatch", "LarpCity", "Darner", "ReVIctory", "Windows", "Linux", "Xbox Series X", "Xbox Series S",
        "Grand Theft Auto VI", "Escape", "Enter", "Tab", "Node", "Intl", "English", "Deutsch", "Polski", "0xC0000005",
    ];

    /// Page texts without a key: text between tags whose element has no `data-i18n`, and an
    /// aria-label, title, placeholder or alt without its `data-i18n-*` twin. Answers "page:line: text".
    fn english_in_page(page: &str, text: &str) -> Vec<String> {
        let mut found = Vec::new();
        let line_of = |at: usize| text[..at].matches('\n').count() + 1;
        let skip = ["<script", "<style", "<title"];
        for (at, _) in text.match_indices('>') {
            let rest = &text[at + 1..];
            let inner = rest[..rest.find('<').unwrap_or(rest.len())].trim();
            if !inner.chars().any(|c| c.is_ascii_lowercase()) || AS_IS.contains(&inner) {
                continue;
            }
            let tag = &text[text[..at].rfind('<').unwrap_or(0)..at];
            if skip.iter().any(|s| tag.starts_with(s)) || tag.starts_with("<!") {
                continue;
            }
            if tag.starts_with("</") || !tag.contains("data-i18n=\"") {
                found.push(format!("{page}:{}: {inner}", line_of(at)));
            }
        }
        for (attr, twin) in [("aria-label=\"", "data-i18n-label=\""), ("title=\"", "data-i18n-title=\""), ("placeholder=\"", "data-i18n-ph=\""), ("alt=\"", "data-i18n-alt=\"")] {
            for (at, _) in text.match_indices(attr) {
                if text[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '-') {
                    continue; // data-i18n-label=" itself
                }
                let value = &text[at + attr.len()..];
                let value = &value[..value.find('"').unwrap_or(0)];
                if !value.chars().any(|c| c.is_ascii_lowercase()) || AS_IS.contains(&value) {
                    continue;
                }
                let start = text[..at].rfind('<').unwrap_or(0);
                let tag = &text[start..start + text[start..].find('>').unwrap_or(0)];
                if !tag.contains(twin) {
                    found.push(format!("{page}:{}: {attr}{value}\"", line_of(at)));
                }
            }
        }
        found
    }

    /// Script texts without a key: a quoted English sentence ("Install from file", "${n}. Check again")
    /// or a quoted capitalised word ('Play', 'Checking...') outside comments and console lines.
    fn english_in_script(script: &str, text: &str) -> Vec<String> {
        let mut found = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let code = line.trim_start();
            // "i18n: data" marks texts that are data to compare with, never shown (the Lab's step names).
            if code.starts_with("//") || code.starts_with('*') || code.starts_with("/*") || line.contains("console.") || line.contains("i18n: data") {
                continue;
            }
            let code = code.split(" // ").next().unwrap_or(code);
            if !code.contains(['\'', '"', '`']) {
                continue;
            }
            let chars: Vec<char> = code.chars().collect();
            for i in 0..chars.len() {
                let before = if i == 0 { ' ' } else { chars[i - 1] };
                if !chars[i].is_ascii_uppercase() || before.is_ascii_alphanumeric() || before == '_' || before == '.' {
                    continue;
                }
                let mut j = i + 1;
                // An apostrophe belongs to the word only inside it ("Kira's"), not as its closing quote.
                let inside = |k: usize| chars[k] == '\'' && chars.get(k + 1).is_some_and(|c| c.is_ascii_lowercase());
                while j < chars.len() && (chars[j].is_ascii_lowercase() || inside(j)) {
                    j += 1;
                }
                let word: String = chars[i..j].iter().collect();
                if j == i + 1 || AS_IS.contains(&word.as_str()) {
                    continue;
                }
                let sentence = j + 1 < chars.len() && chars[j] == ' ' && chars[j + 1].is_ascii_lowercase();
                let quote = ['\'', '"', '`'];
                let tail: String = chars[j..].iter().collect();
                let lone = quote.contains(&before) && (tail.starts_with(before) || tail.starts_with(&format!("...{before}")));
                if sentence || lone {
                    found.push(format!("{script}:{}: {}", n + 1, line.trim()));
                    break;
                }
            }
        }
        found
    }

    /// Every own text of the pages and scripts has a key (LNb): the list names each one left over.
    #[test]
    fn no_page_or_script_text_without_a_key() {
        let mut found = Vec::new();
        for page in PAGES {
            found.extend(english_in_page(page, &read(&ui().join(page))));
        }
        for script in SCRIPTS {
            found.extend(english_in_script(script, &read(&ui().join(script))));
        }
        assert!(found.is_empty(), "{} texts without a key:\n{}", found.len(), found.join("\n"));
    }

    #[test]
    fn the_scanners_find_english_and_pass_keys() {
        let page = r#"<p class="a">Two words</p><p data-i18n="k">Two words</p><button aria-label="Close" data-i18n-label="c"></button><button title="Open it"></button><span>-</span>"#;
        assert_eq!(english_in_page("p", page), ["p:1: Two words", "p:1: title=\"Open it\""]);
        let script = "x.textContent = 'Install from file';\nb.textContent = 'Play';\n// Not this one\nconst a = t('k.play');\nif (e.key === 'Escape') go();\nconsole.error('Kira failed here');";
        assert_eq!(english_in_script("s", script).len(), 2, "{:?}", english_in_script("s", script));
    }

    /// Every Rust file of the launcher (`src\` and its folders).
    fn rust_files() -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut dirs = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).flatten() {
                let path = entry.path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|x| x == "rs") {
                    found.push(path);
                }
            }
        }
        found
    }

    /// The string literals of Rust code with the line each starts on; comments, char literals and
    /// lifetimes are skipped, raw strings (`r#"..."#`) read whole.
    fn rust_literals(text: &str) -> Vec<(usize, String)> {
        let chars: Vec<char> = text.chars().collect();
        let at = |k: usize| chars.get(k).copied().unwrap_or('\0');
        let mut found = Vec::new();
        let (mut i, mut line) = (0, 1);
        while i < chars.len() {
            let (c, next) = (chars[i], at(i + 1));
            if c == '\n' {
                line += 1;
            }
            if c == '/' && next == '/' {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            if c == '/' && next == '*' {
                i += 2;
                while i < chars.len() && !(chars[i] == '*' && at(i + 1) == '/') {
                    line += usize::from(chars[i] == '\n');
                    i += 1;
                }
                i += 2;
                continue;
            }
            if c == '\'' {
                // A char literal ('"', '\'', 'x'); anything else is a lifetime ('a).
                i += match (next, at(i + 2)) {
                    ('\\', _) => chars[i + 3..].iter().position(|&q| q == '\'').map_or(1, |p| p + 4),
                    (_, '\'') => 3,
                    _ => 1,
                };
                continue;
            }
            let ident_before = i > 0 && (chars[i - 1].is_ascii_alphanumeric() || chars[i - 1] == '_');
            let hashes = chars[i + 1..].iter().take_while(|&&h| h == '#').count();
            if c == 'r' && !ident_before && at(i + 1 + hashes) == '"' {
                let start = i + 2 + hashes;
                let end_mark: Vec<char> = std::iter::once('"').chain(std::iter::repeat_n('#', hashes)).collect();
                let len = chars[start..].windows(end_mark.len()).position(|w| w == end_mark.as_slice()).unwrap_or(chars.len() - start);
                let literal: String = chars[start..start + len].iter().collect();
                found.push((line, literal.clone()));
                line += literal.matches('\n').count();
                i = start + len + end_mark.len();
                continue;
            }
            if c == '"' {
                let (start, mut j) = (line, i + 1);
                let mut literal = String::new();
                while j < chars.len() && chars[j] != '"' {
                    if chars[j] == '\\' {
                        literal.push(chars[j]);
                        j += 1;
                    }
                    line += usize::from(at(j) == '\n');
                    literal.push(at(j));
                    j += 1;
                }
                found.push((start, literal));
                i = j + 1;
                continue;
            }
            i += 1;
        }
        found
    }

    /// A Rust literal that reads as English: a word followed by a lowercase word ("is not", "The game"),
    /// or one capitalised word ("Music").
    fn looks_english(text: &str) -> bool {
        let lone = text.trim();
        if lone.len() > 2 && lone.starts_with(|c: char| c.is_ascii_uppercase()) && lone[1..].chars().all(|c| c.is_ascii_lowercase()) {
            return !AS_IS.contains(&lone);
        }
        let word = |w: &str| w.len() >= 2 && w.chars().all(|c| c.is_ascii_alphabetic() || c == '\'');
        let lower = |w: &str| w.chars().take(2).filter(char::is_ascii_lowercase).count() == 2;
        let words: Vec<&str> = text.split([' ', '\n']).collect();
        words.windows(2).any(|w| word(w[0]) && lower(w[1]))
    }

    /// Lines whose English stays (LNc-3): Kira's own log, test-free helpers that print, and texts marked
    /// `// i18n: <why>` (data, the error report for whoever fixes the bug, commands echoed in the console).
    const RUST_KEPT: &[&str] = &["i18n:", "log_line(", "eprintln!", "println!"];

    /// Rust texts without a key, outside the test module: "file:line: text".
    fn english_in_rust(file: &str, text: &str) -> Vec<String> {
        let tests = text.match_indices("#[cfg(test)]").find(|(at, mark)| text[at + mark.len()..].trim_start().starts_with("mod tests"));
        let code = tests.map_or(text, |(at, _)| &text[..at]);
        let lines: Vec<&str> = code.lines().collect();
        rust_literals(code)
            .into_iter()
            .filter(|(n, literal)| looks_english(literal) && !RUST_KEPT.iter().any(|kept| lines.get(n - 1).is_some_and(|l| l.contains(kept))))
            .map(|(n, literal)| format!("{file}:{n}: {literal}"))
            .collect()
    }

    /// Every Rust text a player reads has a key (LNc-3): the list names each one left over.
    #[test]
    fn no_rust_text_without_a_key() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found = Vec::new();
        for file in rust_files() {
            let name = file.strip_prefix(&src).unwrap_or(&file).to_string_lossy().replace('\\', "/");
            found.extend(english_in_rust(&name, &read(&file)));
        }
        assert!(rust_files().len() > 20, "the scanner read too few files");
        assert!(found.is_empty(), "{} Rust texts without a key:\n{}", found.len(), found.join("\n"));
    }

    #[test]
    fn the_rust_scanner_finds_english_and_passes_keys_and_marks() {
        let code = r##"fn a<'a>(x: &'a str) -> char {
    // Not "this comment"
    let q = '"';
    let k = tr("err.no.preset");
    let e = format!("There is no preset {id}.");
    log_line("Kira started normally");
    let d = "Darner (official) is data"; // i18n: data
    let m = r#"Choose your "music" now"#;
    let t = "Music";
    let n = "Kira";
    /* block "Not this one" */ 'x'
}
#[cfg(test)]
mod tests {
    const A: &str = "Some test text";
}
"##;
        assert_eq!(english_in_rust("f", code), ["f:5: There is no preset {id}.", "f:8: Choose your \"music\" now", "f:9: Music"]);
    }

    #[test]
    fn every_key_rust_uses_is_in_english() {
        let en = texts("en");
        let mut used = Vec::new();
        for file in rust_files() {
            let text = read(&file);
            for call in ["tr(\"", "trf(\"", "file_error(\""] {
                used.extend(keys_after(&text, call, '"'));
            }
        }
        assert!(used.len() >= 6, "{used:?}");
        let unknown: Vec<_> = used.iter().filter(|k| !en.contains_key(*k)).collect();
        assert!(unknown.is_empty(), "keys Rust uses that en.json lacks: {unknown:?}");
    }

    #[test]
    fn the_built_in_files_are_the_languages_kira_lists() {
        let codes: Vec<&str> = FILES.iter().map(|(code, _)| *code).collect();
        assert_eq!(codes, CODES);
        for (code, text) in FILES {
            assert!(serde_json::from_str::<serde_json::Map<String, Value>>(text).is_ok(), "{code}.json does not parse");
        }
    }

    #[test]
    fn rust_texts_follow_the_language_and_fall_back_to_english() {
        assert_eq!(text_in("en", "setup.title", &[]), "Set up Kira");
        assert_eq!(text_in("de", "setup.title", &[]), texts("de")["setup.title"].as_str().unwrap());
        assert_eq!(text_in("xx", "setup.title", &[]), "Set up Kira", "a language without the key shows English");
        assert_eq!(text_in("de", "no.such.key", &[]), "no.such.key", "an unknown key shows itself, never nothing");
        assert_eq!(text_in("en", "unit.mb", &[("count", &61)]), "61 MB");
    }

    #[test]
    fn placeholders_are_filled_and_other_braces_stay() {
        assert_eq!(fill("Kira: {name} is running", &[("name", &"CNF")]), "Kira: CNF is running");
        assert_eq!(fill("{a}{b} {a}", &[("a", &1), ("b", &"x")]), "1x 1");
        assert_eq!(fill("{missing} and { and }", &[("a", &1)]), "{missing} and { and }");
        assert_eq!(fill("ends with {", &[]), "ends with {");
    }

    #[test]
    fn plural_forms_match_the_windows() {
        let forms = |code: &str, list: &[u64]| list.iter().map(|n| plural(code, *n)).collect::<Vec<_>>();
        assert_eq!(forms("en", &[0, 1, 2, 11]), ["other", "one", "other", "other"]);
        assert_eq!(forms("de", &[1, 5]), ["one", "other"]);
        assert_eq!(forms("ru", &[1, 2, 5, 11, 12, 21, 22, 25, 111]), ["one", "few", "many", "many", "many", "one", "few", "many", "many"]);
        assert_eq!(forms("uk", &[1, 3, 14]), ["one", "few", "many"]);
        assert_eq!(forms("pl", &[1, 2, 5, 21, 22, 112]), ["one", "few", "many", "many", "few", "many"]);
        assert_eq!(forms("fr", &[0, 1, 2]), ["one", "one", "other"]);
        assert_eq!(forms("pt-BR", &[0, 1, 2]), ["one", "one", "other"]);
        assert_eq!(forms("pt-PT", &[0, 1]), ["other", "one"]);
        assert_eq!(forms("zh-Hans", &[1, 2]), ["other", "other"]);
    }

    #[test]
    fn numbers_follow_the_language() {
        assert_eq!(super::grouped(2970), "2,970");
        assert_eq!(super::decimal(5.26, 1), "5.3");
        super::within("de", || {
            assert_eq!(super::grouped(1_234_567), "1.234.567");
            assert_eq!(super::decimal(3.0, 2), "3,00");
        });
        assert_eq!(super::grouped(999), "999");
    }

    #[test]
    fn english_holds_on_its_thread_and_ends_with_it() {
        super::within("de", || {
            assert!(!super::is_english());
            assert_eq!(super::tr("pc.on"), "An");
            assert_eq!(super::english(|| super::tr("pc.on")), "On");
            assert_eq!(super::tr("pc.on"), "An", "German again after english()");
        });
        assert!(super::is_english());
    }

    #[test]
    fn i18n_js_lists_every_language() {
        let text = read(&ui().join("i18n.js"));
        for code in CODES {
            assert!(text.contains(&format!("['{code}', '")), "i18n.js LANGUAGES lacks {code}");
        }
    }

    // The website (public/docs, LNg) has its own language files, `docs/lang/<code>.json`, for the same codes.
    // Its texts are plain strings (no plurals); some hold <code>, <strong> or a link, which every language keeps.

    /// The website folder: `public\docs` here, `docs` in the public source, where the launcher is the root.
    fn docs() -> PathBuf {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let here = root.join("public").join("docs");
        if here.is_dir() { here } else { root.join("docs") }
    }

    fn site_texts(code: &str) -> BTreeMap<String, String> {
        let path = docs().join("lang").join(format!("{code}.json"));
        let Value::Object(map) = serde_json::from_str(&read(&path)).unwrap_or_else(|e| panic!("site {code}.json: {e}")) else {
            panic!("site {code}.json is not an object");
        };
        map.into_iter()
            .map(|(key, value)| match value {
                Value::String(text) => (key, text),
                _ => panic!("site {code}.json {key}: the website takes plain texts only"),
            })
            .collect()
    }

    /// Every tag of a text, attributes included, sorted: translations keep the same markup and links.
    fn markup(text: &str) -> Vec<String> {
        let mut found: Vec<String> = text
            .match_indices('<')
            .filter_map(|(at, _)| text[at..].find('>').map(|end| text[at..=at + end].to_owned()))
            .collect();
        found.sort();
        found
    }

    #[test]
    fn every_website_language_has_the_keys_placeholders_and_markup_of_english() {
        let en = site_texts("en");
        assert!(en.len() > 100, "docs/lang/en.json holds {} keys", en.len());
        for code in CODES {
            let other = site_texts(code);
            let missing: Vec<_> = en.keys().filter(|k| !other.contains_key(*k)).collect();
            let extra: Vec<_> = other.keys().filter(|k| !en.contains_key(*k)).collect();
            assert!(missing.is_empty() && extra.is_empty(), "docs {code}.json: missing {missing:?}, unknown {extra:?}");
            for (key, text) in &en {
                let own = &other[key];
                assert!(!own.trim().is_empty(), "docs {code}.json {key} is empty");
                assert_eq!(holes(own), holes(text), "docs {code}.json {key}: placeholders differ from English");
                assert_eq!(markup(own), markup(text), "docs {code}.json {key}: tags or links differ from English");
                assert_eq!(own.contains("%LOCALAPPDATA%"), text.contains("%LOCALAPPDATA%"), "docs {code}.json {key}: path");
            }
        }
    }

    const SITE_PAGES: &[&str] = &["index.html", "download.html", "roadmap.html"];

    /// The value of attribute `name` in a start tag (`name="value"`, preceded by a space).
    fn attribute(tag: &str, name: &str) -> Option<String> {
        let start = tag.find(&format!(" {name}=\""))? + name.len() + 3;
        Some(tag[start..start + tag[start..].find('"')?].to_owned())
    }

    fn squeeze(text: &str) -> String {
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// (key, what the page holds in English) for every `data-i18n*` mark of a page: the element's text or inner
    /// HTML, or the aria-label, title or alt text.
    fn site_marks(page: &str) -> Vec<(String, String)> {
        let mut marks = Vec::new();
        for (open, _) in page.match_indices('<') {
            let rest = &page[open..];
            let Some(end) = rest.find('>') else { continue };
            let tag = &rest[..=end];
            if tag.starts_with("</") || tag.starts_with("<!") {
                continue;
            }
            let name = tag[1..].split(|c: char| c.is_whitespace() || c == '>').next().unwrap_or_default();
            let inner = || rest[end + 1..].split(&format!("</{name}>")).next().unwrap_or_default();
            for mark in ["data-i18n", "data-i18n-html"] {
                if let Some(key) = attribute(tag, mark) {
                    let held = inner();
                    assert!(mark == "data-i18n-html" || !held.contains('<'), "{key}: data-i18n holds markup");
                    marks.push((key, squeeze(held)));
                }
            }
            for (mark, attr) in [("data-i18n-label", "aria-label"), ("data-i18n-title", "title"), ("data-i18n-alt", "alt")] {
                if let Some(key) = attribute(tag, mark) {
                    let held = attribute(tag, attr).unwrap_or_else(|| panic!("{key}: no {attr} on {tag}"));
                    marks.push((key, held));
                }
            }
        }
        marks
    }

    #[test]
    fn the_website_pages_hold_the_english_texts_of_known_keys() {
        let en = site_texts("en");
        let mut used = BTreeSet::new();
        for page in SITE_PAGES {
            for (key, held) in site_marks(&read(&docs().join(page))) {
                let want = en.get(&key).unwrap_or_else(|| panic!("{page}: key {key} is not in docs/lang/en.json"));
                // The translation note stays empty until a language other than English is shown.
                if key != "footer.translated" {
                    assert_eq!(&squeeze(&held), &squeeze(want), "{page}: the English text of {key} differs from en.json");
                }
                used.insert(key);
            }
        }
        assert!(used.len() > 100, "{} keys used in the pages", used.len());
        // The page title and description come from <page>.title and <page>.desc (<html data-page="...">).
        for page in SITE_PAGES {
            for name in keys_after(&read(&docs().join(page)), "data-page=\"", '"') {
                used.insert(format!("{name}.title"));
                used.insert(format!("{name}.desc"));
            }
        }
        let scripts: String = ["site.js", "demo-frame.js", "lang.js"].iter().map(|f| read(&docs().join(f))).collect();
        let unused: Vec<_> = en.keys().filter(|k| !used.contains(*k) && !scripts.contains(&format!("'{k}'"))).collect();
        assert!(unused.is_empty(), "keys in docs/lang/en.json that nothing uses: {unused:?}");
    }

    #[test]
    fn the_website_scripts_name_only_keys_english_has() {
        let en = site_texts("en");
        let mut named = 0;
        for script in ["site.js", "demo-frame.js"] {
            for key in keys_after(&read(&docs().join(script)), "t('", '\'') {
                assert!(en.contains_key(&key), "{script}: key {key} is not in docs/lang/en.json");
                named += 1;
            }
        }
        assert!(named > 10, "{named} keys named in the scripts");
    }

    #[test]
    fn every_website_page_has_the_language_switch_and_font() {
        for page in SITE_PAGES {
            let text = read(&docs().join(page));
            assert!(text.contains("<script src=\"lang.js\"></script>"), "{page} does not load lang.js");
            assert!(text.contains("data-lang-select"), "{page} has no language list");
            assert!(text.contains("data-page=\""), "{page} has no data-page");
        }
        let script = read(&docs().join("lang.js"));
        for code in CODES {
            assert!(script.contains(&format!("['{code}', '")), "lang.js LANGUAGES lacks {code}");
        }
        // Polish and Turkish letters need Saira's extra Latin file; Cyrillic and Chinese use the system fonts.
        assert!(read(&docs().join("site.css")).contains("fonts/saira-latin-ext-wght-normal.woff2"));
        assert!(docs().join("fonts").join("saira-latin-ext-wght-normal.woff2").is_file());
    }
}
