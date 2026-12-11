//! The settings analyzer: suggests values for a CNF build's settings rows
//! from this PC's details (the launcher's PC check, `tools::Report`).
//!
//! Every rule comes from the builds' own texts: the comment above the key in options.ini or the F10
//! menu's settings.ini. Each suggestion names its source. A rule never suggests a value its row does
//! not allow (`Row::allows`), so applying it can never write a file that stops the start. Rules that
//! depend on what the player sees ("try 32 when the picture stays black") are hints: shown, never
//! applied. Windows and BIOS items are advice with steps; the launcher never changes them.

use serde::Serialize;

use crate::gpu::Maker;
use crate::lang::{self, tr, trf};
use crate::settings::{Page, Row};
use crate::tools::{Check, Report};

/// The parts of the PC the rules look at.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pc {
    pub card: String,
    pub maker: Option<Maker>,
    /// AMD: 6, 7 or 9 (RX 6000 / 7000 / 9000); NVIDIA: 20, 30, 40, 50 (RTX series).
    pub series: Option<u32>,
    pub vram_gb: Option<u32>,
    pub threads: Option<u32>,
    pub intel_cpu: bool,
    pub vcache: bool,
    /// The main display: width, height and its name line.
    pub display: Option<(u32, u32, String)>,
}

/// One table row: setting / now / suggested / why.
#[derive(Clone, Debug, Serialize)]
pub struct Suggestion {
    pub file: &'static str,
    pub key: String,
    pub label: String,
    pub now: String,
    pub suggested: String,
    pub why: String,
    pub source: String,
    /// "change" (offered for Apply), "right" (already right, grey) or "hint" (only if something
    /// happens in the game, or another setting wins over this row; never applied).
    pub kind: &'static str,
    pub rebuild: bool,
}

/// A Windows or BIOS item: what Kira's PC check read and the steps to change it yourself.
#[derive(Clone, Debug, Serialize)]
pub struct Advice {
    pub id: String,
    pub title: String,
    pub now: String,
    pub steps: String,
}

#[derive(Debug, Serialize)]
pub struct Analysis {
    /// One line naming what the analysis looked at.
    pub pc: String,
    pub rows: Vec<Suggestion>,
    pub advice: Vec<Advice>,
    /// Set when the PC check could not run (then only Windows' card maker is known).
    pub note: Option<String>,
}

// ---- reading the PC check ----

/// The first whole number in `text`.
fn first_number(text: &str) -> Option<u32> {
    let start = text.find(|c: char| c.is_ascii_digit())?;
    text[start..].chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()
}

/// The number before `word` ("16 cores, 32 threads" -> 32 for "threads").
fn number_before(text: &str, word: &str) -> Option<u32> {
    let head = text[..text.find(word)?].trim_end();
    let digits: String = head.chars().rev().take_while(char::is_ascii_digit).collect();
    digits.chars().rev().collect::<String>().parse().ok()
}

/// The maker named in a card's name (as the UI's `cardMaker`).
fn maker_of_name(name: &str) -> Option<Maker> {
    let words: Vec<String> = name.to_ascii_lowercase().split(|c: char| !c.is_ascii_alphanumeric()).map(str::to_owned).collect();
    let has = |list: &[&str]| words.iter().any(|w| list.contains(&w.as_str()));
    if has(&["rtx", "gtx", "geforce", "nvidia"]) {
        return Some(Maker::Nvidia);
    }
    if has(&["radeon", "rx", "amd"]) {
        return Some(Maker::Amd);
    }
    has(&["arc", "intel"]).then_some(Maker::Intel)
}

/// RX 9070 -> 9, RX 6800 -> 6; RTX 4090 -> 40, RTX 5070 -> 50.
fn series_of(name: &str, maker: Option<Maker>) -> Option<u32> {
    let (mark, digits) = match maker? {
        Maker::Amd => ("RX ", 1),
        Maker::Nvidia => ("RTX ", 2),
        Maker::Intel => return None,
    };
    let at = name.to_ascii_uppercase().find(mark)? + mark.len();
    let model: String = name[at..].chars().take_while(char::is_ascii_digit).collect();
    if model.len() != 4 {
        return None;
    }
    model[..digits].parse().ok()
}

/// "Monitor A, 2560 x 1440, 144 Hz" -> (2560, 1440).
fn size_of(text: &str) -> Option<(u32, u32)> {
    text.split(", ").find_map(|part| {
        let (w, h) = part.split_once(" x ")?;
        Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
    })
}

fn main_display(details: &[Check]) -> Option<(u32, u32, String)> {
    let displays: Vec<&Check> = details.iter().filter(|d| d.id.starts_with("display.")).collect();
    let main = displays.iter().find(|d| d.detail.contains("(main display)")).or(displays.first())?;
    let (w, h) = size_of(&main.detail)?;
    Some((w, h, main.detail.clone()))
}

impl Pc {
    /// The PC from the check's details; `windows` = the card maker Windows reports, used when the
    /// card's name names none.
    pub fn read(details: &[Check], windows: Option<Maker>) -> Pc {
        let get = |id: &str| details.iter().find(|d| d.id == id).map_or("", |d| d.detail.as_str());
        let card = get("gpu.name").to_owned();
        let maker = maker_of_name(&card).or(windows);
        Pc {
            series: series_of(&card, maker),
            vram_gb: first_number(get("gpu.vram")),
            threads: number_before(get("cpu.cores"), "threads"),
            intel_cpu: get("cpu.name").contains("Intel"), // i18n: reads the CPU's own name
            vcache: get("cpu.cache").contains("3D V-Cache"),
            display: main_display(details),
            card,
            maker,
        }
    }

    fn amd(&self, series: u32) -> bool {
        self.maker == Some(Maker::Amd) && self.series == Some(series)
    }

    /// One line for the analysis head.
    fn line(&self) -> String {
        let mut parts = vec![if self.card.is_empty() { tr("ana.pc.nocard") } else { self.card.clone() }];
        parts.extend(self.vram_gb.map(|g| trf("ana.pc.vram", &[("gb", &g)])));
        parts.extend(self.threads.map(|t| trf("ana.pc.threads", &[("count", &t)])));
        parts.extend(self.display.as_ref().map(|(w, h, _)| trf("ana.pc.display", &[("w", w), ("h", h)])));
        parts.join(" · ")
    }
}

// ---- rules ----

/// A rule's answer for one row.
struct Verdict {
    suggested: String,
    why: String,
    kind: &'static str,
}

fn change(value: &str, why: &str) -> Option<Verdict> {
    Some(Verdict { suggested: value.to_owned(), why: why.to_owned(), kind: "change" })
}

fn right(value: &str, why: &str) -> Option<Verdict> {
    Some(Verdict { suggested: value.to_owned(), why: why.to_owned(), kind: "right" })
}

fn hint(value: &str, why: &str) -> Option<Verdict> {
    Some(Verdict { suggested: value.to_owned(), why: why.to_owned(), kind: "hint" })
}

fn card_family(pc: &Pc) -> String {
    match (pc.maker, pc.series) {
        (Some(Maker::Amd), Some(s)) => format!("RX {s}000"),
        (Some(Maker::Nvidia), Some(s)) => format!("RTX {s}"),
        _ if !pc.card.is_empty() => pc.card.clone(),
        _ => tr("ana.card.this"),
    }
}

// options.ini (CNF AMD optimized)

fn heap_first_lane(r: &Row, pc: &Pc) -> Option<Verdict> {
    let rx6000 = pc.amd(6);
    match r.value.as_str() {
        "on" if !rx6000 => change("default", &tr("ana.why.hfl.on")),
        "off" if rx6000 => change("default", &tr("ana.why.hfl.off")),
        "default" if rx6000 => right("default", &tr("ana.why.hfl.default")),
        _ => right(&r.value, &trf("ana.why.hfl.other", &[("family", &card_family(pc))])),
    }
}

fn heap_nonuniform(r: &Row, pc: &Pc) -> Option<Verdict> {
    let rx6000 = pc.amd(6);
    match r.value.as_str() {
        "on" if !rx6000 => change("default", &tr("ana.why.hnu.on")),
        "off" if rx6000 => change("default", &tr("ana.why.hnu.off")),
        _ => right(&r.value, &tr("ana.why.hnu.right")),
    }
}

fn amd_leave_out(r: &Row, pc: &Pc) -> Option<Verdict> {
    if r.value == "off" && pc.amd(9) {
        return change("default", &tr("ana.why.alo.off"));
    }
    (r.value != "off").then(|| right(&r.value, &tr("ana.why.alo.right"))).flatten()
}

fn no_live_quads(r: &Row, pc: &Pc) -> Option<Verdict> {
    if pc.maker != Some(Maker::Amd) {
        return None;
    }
    match r.value.as_str() {
        "off" => change("default", &tr("ana.why.nlq.off")),
        "all" => hint("default", &tr("ana.why.nlq.all")),
        _ => right(&r.value, &tr("ana.why.nlq.right")),
    }
}

fn defer_discards(r: &Row, _: &Pc) -> Option<Verdict> {
    if r.value == "on" {
        return hint("off", &tr("ana.why.defer"));
    }
    None
}

fn wave_lanes(r: &Row, pc: &Pc) -> Option<Verdict> {
    if !pc.amd(9) {
        return None;
    }
    if r.value == "32" {
        return right("32", &tr("ana.why.wave.right"));
    }
    hint("32", &tr("ana.why.wave.hint"))
}

fn fsr_fg_version(r: &Row, pc: &Pc) -> Option<Verdict> {
    if !pc.amd(9) {
        return None;
    }
    if r.value == "3.1" {
        return right("3.1", &tr("ana.why.fsrfg.right"));
    }
    hint("3.1", &tr("ana.why.fsrfg.hint"))
}

/// stream_budget and texture_detail: both are for a card whose memory fills.
fn memory(r: &Row, pc: &Pc) -> Option<Verdict> {
    let gb = pc.vram_gb?;
    let lowered = r.value != "default" && r.value != "full";
    let budget = r.key == "stream_budget";
    if gb >= 12 {
        let why = trf("ana.why.mem.plenty", &[("gb", &gb), ("budget", &lang::grouped(6236))]);
        let kept = if budget { r.value.parse::<u32>().is_ok_and(|n| n >= 6236) } else { false };
        return if lowered && !kept { change("default", &why) } else { right(&r.value, &why) };
    }
    if lowered {
        return right(&r.value, &trf("ana.why.mem.lowered", &[("gb", &gb)]));
    }
    // Values the row writes into the file: never translated.
    let lower = if budget { "2000" } else { "1 level down" }; // i18n: a value written into the file
    hint(lower, &trf("ana.why.mem.hint", &[("gb", &gb)]))
}

fn cpu_cores(r: &Row, pc: &Pc) -> Option<Verdict> {
    if pc.intel_cpu && r.value == "fast" {
        return hint("free", &tr("ana.why.cores.intel"));
    }
    if pc.vcache && r.value == "fast" {
        return right("fast", &tr("ana.why.cores.vcache"));
    }
    if pc.vcache && r.value == "free" {
        return hint("fast", &tr("ana.why.cores.free"));
    }
    None
}

fn xess_fg(r: &Row, pc: &Pc) -> Option<Verdict> {
    let amd_or_nvidia = matches!(pc.maker, Some(Maker::Amd | Maker::Nvidia));
    match r.value.as_str() {
        "3" | "4" if amd_or_nvidia => change("2", &tr("ana.why.xess")),
        _ => None,
    }
}

fn options_antilag2(r: &Row, pc: &Pc) -> Option<Verdict> {
    if r.value == "on" && !matches!(pc.maker, Some(Maker::Amd) | None) {
        return change("menu", &tr("ana.why.antilag.radeon"));
    }
    None
}

// settings.ini (the F10 menu, both builds) and resolution (either file)

fn upscaler(r: &Row, pc: &Pc) -> Option<Verdict> {
    let (want, why) = match pc.maker? {
        Maker::Amd => ("fsr", tr("ana.why.up.fsr")),
        Maker::Nvidia => ("dlss", tr("ana.why.up.dlss")),
        Maker::Intel => return None,
    };
    if r.value == want { right(want, &why) } else { change(want, &why) }
}

fn frame_generator(r: &Row, pc: &Pc) -> Option<Verdict> {
    let dlss_ok = pc.maker == Some(Maker::Nvidia) && pc.series.is_some_and(|s| s >= 40);
    if r.value == "dlss" && !dlss_ok {
        return change("fsr", &tr("ana.why.fg"));
    }
    None
}

fn reflex(r: &Row, pc: &Pc) -> Option<Verdict> {
    if matches!(r.value.as_str(), "on" | "boost") && !matches!(pc.maker, Some(Maker::Nvidia) | None) {
        return change("default", &tr("ana.why.reflex"));
    }
    None
}

fn game_antilag2(r: &Row, pc: &Pc) -> Option<Verdict> {
    if r.value == "on" && !matches!(pc.maker, Some(Maker::Amd) | None) {
        return change("default", &tr("ana.why.antilag"));
    }
    None
}

/// The largest offered size that fits the main display.
fn resolution(r: &Row, pc: &Pc) -> Option<Verdict> {
    let (w, h, name) = pc.display.as_ref()?;
    let fits = |c: &&String| size_of(&c.replace('x', " x ")).is_some_and(|(cw, ch)| cw <= *w && ch <= *h);
    let best = r.choices.iter().filter(fits).max_by_key(|c| size_of(&c.replace('x', " x ")).map_or(0, |(cw, ch)| cw * ch))?;
    let display = name.split(", ").next().unwrap_or("");
    let vars: &[(&str, &dyn std::fmt::Display)] = &[("display", &display), ("w", w), ("h", h)];
    let why = if *best == format!("{w}x{h}") { trf("ana.why.res.same", vars) } else { trf("ana.why.res.fits", vars) };
    if r.value == *best { right(best, &why) } else { change(best, &why) }
}

type Rule = fn(&Row, &Pc) -> Option<Verdict>;

/// The rules by file and key, in the order the table shows them.
const RULES: &[(&str, &str, Rule)] = &[
    ("options", "resolution", resolution),
    ("game", "resolution", resolution),
    ("game", "upscaler", upscaler),
    ("game", "frame_generator", frame_generator),
    ("game", "reflex", reflex),
    ("game", "antilag2", game_antilag2),
    ("options", "antilag2", options_antilag2),
    ("options", "xess_fg", xess_fg),
    ("options", "fsr_fg_version", fsr_fg_version),
    ("options", "stream_budget", memory),
    ("game", "texture_detail", memory),
    ("options", "cpu_cores", cpu_cores),
    ("options", "heap_first_lane", heap_first_lane),
    ("options", "heap_nonuniform", heap_nonuniform),
    ("options", "amd_leave_out", amd_leave_out),
    ("options", "no_live_quads", no_live_quads),
    ("options", "wave_lanes", wave_lanes),
    ("options", "defer_discards", defer_discards),
];

fn source_of(r: &Row) -> String {
    let file = if r.file == "options" { "options.ini" } else { "settings.ini (F10)" };
    trf("ana.source.comment", &[("file", &file), ("key", &r.key)])
}

/// The table row for `r`, or none when the rule has nothing to say or would suggest a value the row
/// does not allow. A row another setting wins over becomes a hint.
fn suggest(r: &Row, rule: Rule, pc: &Pc) -> Option<Suggestion> {
    let v = rule(r, pc)?;
    if !r.allows(&v.suggested) {
        return None;
    }
    let (mut kind, mut why) = (v.kind, v.why);
    if let Some(by) = r.set_by.as_deref().filter(|_| kind == "change") {
        kind = "hint";
        why = trf("ana.why.wins", &[("why", &why), ("by", &by)]);
    }
    Some(Suggestion { file: r.file, key: r.key.clone(), label: r.label.clone(), now: r.value.clone(), suggested: v.suggested, why, source: source_of(r), kind, rebuild: r.rebuild })
}

/// The suggestions for a settings page's rows. When options.ini has an output size (CNF Original),
/// settings.ini's resolution row is left out: options.ini's sets the size the game starts with.
pub fn suggestions(page: &Page, pc: &Pc) -> Vec<Suggestion> {
    let options_size = page.rows.iter().any(|r| r.file == "options" && r.key == "resolution");
    let mut out = Vec::new();
    for (file, key, rule) in RULES {
        if *file == "game" && *key == "resolution" && options_size {
            continue;
        }
        let Some(row) = page.rows.iter().find(|r| r.file == *file && r.key == *key && !r.untested) else { continue };
        out.extend(suggest(row, *rule, pc));
    }
    out
}

// ---- Windows and BIOS ----

fn find<'a>(report: &'a Report, id: &str) -> Option<&'a Check> {
    report.checks.iter().chain(&report.details).find(|c| c.id == id)
}

/// The steps for check `c` (read in English), in Kira's language.
fn advice_for(c: &Check) -> Option<String> {
    let judged = c.verdict == "warn" || c.verdict == "bad";
    let key = match c.id.as_str() {
        "rebar" if judged => "ana.steps.rebar",
        "ram" if judged => "ana.steps.ram",
        "page.size" if judged => "ana.steps.page",
        "win.hvci" if c.detail.starts_with("On") => "ana.steps.hvci",
        "win.power" if !(c.detail.contains("High performance") || c.detail.contains("Ultimate")) => "ana.steps.power", // i18n: reads the English check
        "win.gamemode" if c.detail.starts_with("Off") => "ana.steps.gamemode", // i18n: reads the English check
        _ => return None,
    };
    Some(tr(key))
}

/// The Windows and BIOS items the PC check judged, or reads as worth a look, with steps. `report` is the
/// check in English (what is read), `shown` the same check in Kira's language (what the rows say), if
/// that is not English.
pub fn advice(report: &Report, shown: Option<&Report>) -> Vec<Advice> {
    let ids = ["rebar", "ram", "page.size", "win.hvci", "win.power", "win.gamemode"];
    ids.iter()
        .filter_map(|id| find(report, id))
        .filter_map(|c| {
            let steps = advice_for(c)?;
            let says = shown.and_then(|s| find(s, &c.id)).unwrap_or(c);
            Some(Advice { id: c.id.clone(), title: says.title.clone(), now: says.detail.clone(), steps })
        })
        .collect()
}

/// The whole analysis for `page`; `report` = the PC check in English (none when it could not run, with the
/// reason), `shown` the same check in Kira's language when that is not English.
pub fn analyze(page: &Page, report: Result<&Report, String>, shown: Option<&Report>, windows: Option<Maker>) -> Analysis {
    let (details, note, advice) = match &report {
        Ok(r) => (r.details.as_slice(), None, advice(r, shown)),
        Err(e) => (&[][..], Some(trf("ana.note.nocheck", &[("error", e)])), Vec::new()),
    };
    let pc = Pc::read(details, windows);
    Analysis { pc: pc.line(), rows: suggestions(page, &pc), advice, note }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{game_rows, option_rows};

    // An example PC with a Radeon card, shaped like a real `kira.exe pc-check` run, shortened.
    const CHECK: &str = "rebar\tok\tResizable BAR is on\tCPU window into video memory 16304 MB (full; Vulkan)\n\
        ram\tok\tRAM runs at 6000 MT/s\tDDR5, 2 sticks, made for 6000 MT/s.\n\
        cpu.name\tinfo\tProcessor\tAMD Ryzen 9 9950X3D 16-Core Processor\n\
        cpu.cores\tinfo\tCores\t16 cores, 32 threads\n\
        cpu.cache\tinfo\tL3 cache\t128 MB (96 + 32 MB, with 3D V-Cache)\n\
        gpu.name\tinfo\tGraphics card\tAMD Radeon RX 9070 XT\n\
        gpu.vram\tinfo\tVideo memory\t16 GB\n\
        win.hvci\tinfo\tMemory integrity\tOn. It can cost some frame rate in games\n\
        win.power\tinfo\tPower plan\tBalanced\n\
        win.gamemode\tinfo\tGame Mode\tOn\n\
        page.size\tok\tPagefile\t40 GB on D: (hard disk), size managed by Windows\n\
        display.1\tinfo\tDisplay 1\tMonitor A, 2560 x 1440, 144 Hz, HDR off (main display)\n\
        display.2\tinfo\tDisplay 2\tMonitor B, 1920 x 1080, 144 Hz, HDR off\n";

    // Shaped like the real files (CNF AMD v2026.12.06-amd-4.5.1), shortened.
    const OPTIONS_INI: &str = "stream_budget = default\nwave_lanes = default\nfsr_fg_version = default\nheap_first_lane = on\nheap_nonuniform = default\nno_live_quads = default\namd_leave_out = off\ncpu_cores = fast\nantilag2 = menu\nxess_fg = 4\n";
    const SETTINGS_INI: &str = "[picture]\n; Resolution. Output size.\n; Values: default, 3840x2160, 2560x1440, 1920x1080, 1664x936, 1280x720. Takes effect at the next start. LARP_RESOLUTION wins over it.\nresolution = default\n; Upscaler. What upscales.\n; Values: default, off, dlss, fsr. Takes effect at once. LARP_UPSCALER wins over it.\nupscaler = default\n; Frame generator. What generates.\n; Values: default, dlss, fsr. Takes effect at once. LARP_FRAME_GENERATOR wins over it.\nframe_generator = dlss\n; NVIDIA Reflex. Lag.\n; Values: default, off, on, boost. Takes effect at once. LARP_REFLEX wins over it.\nreflex = boost\n; Texture detail. Coarser.\n; Values: default, full, 1 level down, 2 levels down. Takes effect at once. LARP_TEXTURE_DETAIL wins over it.\ntexture_detail = 1 level down\n";

    fn page(build: &str, options: &str, game: &str) -> Page {
        let mut rows = option_rows(build, options);
        rows.extend(game_rows(game));
        Page { build: build.into(), installed: true, game_file: None, options_file: None, rows, undo: false, profile: None }
    }

    fn row<'a>(a: &'a Analysis, file: &str, key: &str) -> &'a Suggestion {
        a.rows.iter().find(|s| s.file == file && s.key == key).unwrap_or_else(|| panic!("no row {file}:{key}"))
    }

    #[test]
    fn the_pc_is_read_from_the_check() {
        let report = crate::tools::parse(CHECK);
        let pc = Pc::read(&report.details, None);
        assert_eq!((pc.maker, pc.series, pc.vram_gb, pc.threads), (Some(Maker::Amd), Some(9), Some(16), Some(32)));
        assert!(pc.vcache && !pc.intel_cpu);
        assert_eq!(pc.display.as_ref().map(|d| (d.0, d.1)), Some((2560, 1440)), "the main display, not display 2");
        assert_eq!(series_of("NVIDIA GeForce RTX 4070 Ti", Some(Maker::Nvidia)), Some(40));
        assert_eq!(series_of("AMD Radeon RX 6800 XT", Some(Maker::Amd)), Some(6));
        assert_eq!(series_of("AMD Radeon Graphics", Some(Maker::Amd)), None);
        assert_eq!(maker_of_name("Intel(R) Arc(TM) A770 Graphics"), Some(Maker::Intel));
        assert_eq!(Pc::read(&[], Some(Maker::Nvidia)).maker, Some(Maker::Nvidia), "Windows' maker without a check");
    }

    #[test]
    fn suggestions_for_an_rx_9070_xt() {
        let report = crate::tools::parse(CHECK);
        let a = analyze(&page("cnf-amd", OPTIONS_INI, SETTINGS_INI), Ok(&report), None, None);
        let res = row(&a, "game", "resolution");
        assert_eq!((res.suggested.as_str(), res.kind), ("2560x1440", "change"));
        assert!(res.why.contains("Monitor A"), "{}", res.why);
        assert_eq!((row(&a, "game", "upscaler").suggested.as_str(), row(&a, "game", "upscaler").kind), ("fsr", "change"));
        assert_eq!(row(&a, "game", "frame_generator").suggested, "fsr");
        assert_eq!(row(&a, "game", "reflex").suggested, "default");
        let td = row(&a, "game", "texture_detail");
        assert_eq!((td.suggested.as_str(), td.kind), ("default", "change"), "16 GB needs no lower texture detail");
        assert_eq!(row(&a, "options", "stream_budget").kind, "right");
        assert_eq!((row(&a, "options", "heap_first_lane").suggested.as_str(), row(&a, "options", "heap_first_lane").kind), ("default", "change"));
        assert!(row(&a, "options", "heap_first_lane").rebuild);
        assert_eq!(row(&a, "options", "amd_leave_out").suggested, "default");
        assert_eq!(row(&a, "options", "xess_fg").suggested, "2");
        assert_eq!((row(&a, "options", "wave_lanes").suggested.as_str(), row(&a, "options", "wave_lanes").kind), ("32", "hint"));
        assert_eq!(row(&a, "options", "fsr_fg_version").kind, "hint");
        assert_eq!(row(&a, "options", "cpu_cores").kind, "right");
        assert_eq!(row(&a, "options", "no_live_quads").kind, "right");
        assert!(a.rows.iter().all(|s| s.source.contains(&s.key)), "every row names its source");
        assert!(!a.rows.iter().any(|s| s.key == "antilag2"), "menu on an AMD card: nothing to say");
        assert!(a.pc.contains("RX 9070 XT") && a.pc.contains("2560 x 1440"), "{}", a.pc);
    }

    #[test]
    fn the_analysis_comes_in_kiras_language() {
        let report = crate::tools::parse(CHECK);
        let mut p = page("cnf-amd", OPTIONS_INI, SETTINGS_INI);
        p.rows.iter_mut().find(|r| r.key == "upscaler").unwrap().set_by = Some("Kiras Start (LARP_UPSCALER=off)".into());
        let a = crate::lang::within("de", || analyze(&p, Ok(&report), None, None));
        assert_eq!(a.pc, "AMD Radeon RX 9070 XT · 16 GB Grafikspeicher · 32 CPU-Threads · Hauptbildschirm 2560 x 1440");
        assert_eq!(row(&a, "game", "resolution").why, "Dein Hauptbildschirm (Monitor A) hat 2560 x 1440.");
        assert!(row(&a, "game", "texture_detail").why.contains("6.236 MB"), "{}", row(&a, "game", "texture_detail").why);
        assert!(row(&a, "game", "upscaler").why.ends_with("Kiras Start (LARP_UPSCALER=off) hat Vorrang vor dieser Zeile: Ändere es dort."));
        assert_eq!(row(&a, "options", "heap_first_lane").source, "options.ini, der Kommentar zu heap_first_lane");
        assert!(a.advice.iter().all(|x| !x.steps.is_empty() && !x.steps.starts_with("Windows Settings")), "{:?}", a.advice);
        assert_eq!(row(&a, "options", "stream_budget").suggested, "default", "values written to the files stay as they are");
        let none = crate::lang::within("de", || analyze(&p, Err("x".into()), None, None));
        assert!(none.note.unwrap().starts_with("Der PC-Check konnte nicht laufen (x)"));
        assert!(crate::lang::english(|| Pc::default().line()) == "Graphics card not read");
    }

    #[test]
    fn rules_follow_the_card() {
        let nvidia = "gpu.name\tinfo\tGraphics card\tNVIDIA GeForce RTX 3060\ngpu.vram\tinfo\tVideo memory\t8 GB\ndisplay.1\tinfo\tDisplay 1\tX, 1920 x 1200, 60 Hz (main display)\n";
        let report = crate::tools::parse(nvidia);
        let opts = "heap_first_lane = on\nantilag2 = on\nno_live_quads = off\nstream_budget = default\n";
        let a = analyze(&page("cnf-amd", opts, SETTINGS_INI), Ok(&report), None, None);
        assert_eq!(row(&a, "game", "upscaler").suggested, "dlss");
        assert_eq!(row(&a, "game", "frame_generator").suggested, "fsr", "an RTX 30 has no DLSS frame generation");
        assert!(!a.rows.iter().any(|s| s.key == "reflex"), "Reflex on an NVIDIA card is fine");
        assert_eq!(row(&a, "options", "antilag2").suggested, "menu");
        assert!(!a.rows.iter().any(|s| s.key == "no_live_quads"), "an AMD-only fix says nothing on NVIDIA");
        assert_eq!(row(&a, "game", "resolution").suggested, "1920x1080", "the largest size that fits 1920 x 1200");
        assert_eq!(row(&a, "options", "stream_budget").kind, "hint", "8 GB: lower only if F9 shows it full");
        assert_eq!(row(&a, "game", "texture_detail").kind, "right", "already lowered on 8 GB");
        let rx6000 = crate::tools::parse("gpu.name\tinfo\tGraphics card\tAMD Radeon RX 6700 XT\n");
        let a = analyze(&page("cnf-amd", "heap_first_lane = off\nheap_nonuniform = off\n", ""), Ok(&rx6000), None, None);
        assert_eq!(row(&a, "options", "heap_first_lane").kind, "change");
        assert_eq!(row(&a, "options", "heap_nonuniform").suggested, "default");
    }

    #[test]
    fn cnf_originals_output_size_is_suggested_in_options_ini() {
        let report = crate::tools::parse(CHECK);
        let opts = crate::package::CNF_OPTIONS;
        let a = analyze(&page("cnf", opts, SETTINGS_INI), Ok(&report), None, None);
        assert_eq!(row(&a, "options", "resolution").suggested, "2560x1440");
        assert!(!a.rows.iter().any(|s| s.file == "game" && s.key == "resolution"), "options.ini's size is the one the game starts with");
    }

    #[test]
    fn a_row_another_setting_wins_over_is_only_a_hint() {
        let report = crate::tools::parse(CHECK);
        let mut p = page("cnf-amd", "", SETTINGS_INI);
        p.rows.iter_mut().find(|r| r.key == "upscaler").unwrap().set_by = Some("Kira's start (LARP_UPSCALER=off)".into());
        let a = analyze(&p, Ok(&report), None, None);
        let up = row(&a, "game", "upscaler");
        assert_eq!(up.kind, "hint");
        assert!(up.why.contains("wins over this row"), "{}", up.why);
    }

    #[test]
    fn a_suggestion_is_always_a_value_its_row_allows() {
        let report = crate::tools::parse(CHECK);
        // A larp version whose upscaler list has no fsr: no suggestion rather than a bad value.
        let game = "[picture]\n; Upscaler. X.\n; Values: default, off, dlss. Takes effect at once.\nupscaler = default\n";
        let a = analyze(&page("larp", "", game), Ok(&report), None, None);
        assert!(a.rows.is_empty(), "{:?}", a.rows);
    }

    #[test]
    fn windows_and_bios_items_are_advice_only_when_worth_a_look() {
        let report = crate::tools::parse(CHECK);
        let ids: Vec<String> = advice(&report, None).into_iter().map(|a| a.id).collect();
        assert_eq!(ids, ["win.hvci", "win.power"], "ReBAR, RAM, pagefile and Game Mode are fine here");
        let bad = crate::tools::parse("rebar\tbad\tResizable BAR is off\t256 MB\nwin.gamemode\tinfo\tGame Mode\tOff\nwin.power\tinfo\tPower plan\tHigh performance\n");
        let ids: Vec<String> = advice(&bad, None).into_iter().map(|a| a.id).collect();
        assert_eq!(ids, ["rebar", "win.gamemode"]);
        // The English check decides; the rows say what the check says in Kira's language.
        let german = crate::tools::parse("rebar\tbad\tResizable BAR ist aus\t256 MB\nwin.gamemode\tinfo\tSpielmodus\tAus\nwin.power\tinfo\tEnergiesparplan\tHöchstleistung\n");
        let shown: Vec<(String, String)> = advice(&bad, Some(&german)).into_iter().map(|a| (a.title, a.now)).collect();
        assert_eq!(shown, [("Resizable BAR ist aus".to_owned(), "256 MB".to_owned()), ("Spielmodus".to_owned(), "Aus".to_owned())]);
        let none = analyze(&page("cnf-amd", OPTIONS_INI, ""), Err("kira.exe was not found".into()), None, Some(Maker::Amd));
        assert!(none.note.as_deref().unwrap().contains("kira.exe was not found"));
        assert!(none.advice.is_empty());
        assert_eq!(row(&none, "options", "heap_first_lane").suggested, "default", "Windows' maker still drives the card rules");
    }
}
