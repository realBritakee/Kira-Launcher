//! The language Kira shows its texts in (LN). The texts live in `ui/lang/<code>.json` (English is the
//! source; a key missing in another language shows the English text). The first time Kira follows the
//! Windows display language; the setup window and Settings > Launcher > Language change it.

/// The languages Kira has a text file for, as `ui/lang/<code>.json`. English first.
pub const CODES: &[&str] = &["en", "de"];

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
    let value = wide("Languages");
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

#[cfg(test)]
mod tests {
    use super::{CODES, pick};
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
                    assert!(!text.trim().is_empty(), "{code}.json {key} is empty");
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
    const SCRIPTS: &[&str] = &["setup.js", "app.js", "i18n.js", "changelog.js", "console.js"];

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
        let all: String = PAGES.iter().chain(SCRIPTS).map(|f| read(&ui().join(f))).collect();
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
        "Kira", "PortWatch", "BuildWatch", "LarpCity", "Windows", "Linux", "Xbox Series X", "Xbox Series S",
        "Grand Theft Auto VI", "Escape", "Enter", "Tab", "Node", "Intl", "English", "Deutsch", "0xC0000005",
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

    #[test]
    fn i18n_js_lists_every_language() {
        let text = read(&ui().join("i18n.js"));
        for code in CODES {
            assert!(text.contains(&format!("['{code}', '")), "i18n.js LANGUAGES lacks {code}");
        }
    }
}
