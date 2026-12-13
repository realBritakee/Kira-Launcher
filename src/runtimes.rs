//! The Runtimes page: the other runtimes the launcher can start next to Kira,
//! for comparison on the same PC: Darner (official), ReVIctory and larp. Each comes
//! from its project's release page, only when the player clicks Install or
//! Update, and lives in `%LOCALAPPDATA%\kira\runtimes\<id>` with `version.txt`
//! (the release tag). Their own data folders (`%LOCALAPPDATA%\darner`,
//! `%LOCALAPPDATA%\revictory`) are never touched. Windows' own curl.exe asks the
//! release pages and downloads, so the launcher needs no web library.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::config::Choices;
use crate::gpu::Maker;
use crate::lang::{file_error, tr, trf};
use crate::launch::CREATE_NO_WINDOW;
use crate::update::Phase;

/// Where one runtime comes from and how it is started.
pub struct Source {
    pub id: &'static str,
    /// Its English name: Kira's own lines, crashes.log and playtime.json keep this one.
    pub name: &'static str,
    /// The key of its name as the pages show it, the same as PLAY's ([`shown_name`]).
    pub key: &'static str,
    /// The release list (Forgejo and GitHub answer with the same fields).
    pub api: &'static str,
    /// The program's file name in the runtime's folder.
    pub exe: &'static str,
    /// The release asset that becomes `exe`: its name, or `*<end of its name>` when the name
    /// carries the version. A `.zip` asset holds `exe` somewhere inside ([`unzip_program`]).
    /// With [`Source::nvidia_asset`] this is the AMD build's.
    pub asset: &'static str,
    /// The release page, shown on the Runtimes page.
    pub page: &'static str,
    /// Its release is the program alone: Microsoft's D3D12 runtime and AMD's FSR files
    /// are fetched beside it at the same click ([`layer_files`]).
    pub layer_files: bool,
    /// The runtime publishes one build per card maker: the NVIDIA build's asset (also for Intel and
    /// other cards). The card then has the "Build" choice ([`Build`], U1).
    pub nvidia_asset: Option<&'static str>,
    /// The `.zip` asset is a whole package, unpacked and swapped in at once (`package.rs`);
    /// `exe` is then its path inside the package.
    pub package: bool,
    /// The project's own pages (label, address), shown on the CNF page; `open_link` opens these.
    pub links: &'static [(&'static str, &'static str)],
}

/// One of [`Source::links`], for the page.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Link {
    pub label: String,
    pub url: String,
}

/// `url` is one of the runtimes' own project pages.
pub fn project_link(url: &str) -> bool {
    SOURCES.iter().any(|s| s.links.iter().any(|(_, u)| *u == url))
}

pub const SOURCES: [Source; 6] = [
    Source {
        id: "darner",
        name: "Darner (official)",
        key: "run.darner",
        api: "https://git.gtahub.st/api/v1/repos/TrustNo1/Darner/releases?limit=10",
        exe: "darner.exe",
        asset: "darner.exe",
        page: "git.gtahub.st/TrustNo1/Darner/releases",
        layer_files: false,
        nvidia_asset: None,
        package: false,
        links: &[("Releases", "https://git.gtahub.st/TrustNo1/Darner/releases")], // i18n: name
    },
    Source {
        id: "revictory",
        name: "ReVIctory",
        key: "run.revictory",
        api: "https://api.github.com/repos/ReTerryDavis/ReVIctory/releases?per_page=10",
        exe: "victory.exe",
        asset: "victory.exe",
        page: "github.com/ReTerryDavis/ReVIctory/releases",
        layer_files: false,
        nvidia_asset: None,
        package: false,
        links: &[("Releases", "https://github.com/ReTerryDavis/ReVIctory/releases")], // i18n: name
    },
    // LarpCity, a fork of CNF (gamingwithhomie/larp, then larpcity/larp on GitHub). Kira called it
    // "Original CNF" until its own posts said it is a fork (2026-12-07); id and folder stay "larp".
    // From 2026-12-10 its releases came only from its own Forgejo site git.larpcity.xyz (its GitHub account
    // was suspended). Since 2026-12-11 the team releases on GitHub again (read: github.com/larpcity/larp
    // lists the same v1.3.1 assets with a SHA-256 digest each), and Forgejo's archive links sit behind a
    // Cloudflare check (403 "Just a moment") that stopped the shader-source download, so LarpCity is read
    // from GitHub again; the GTAHub mirror is not asked. GitHub gives each file's digest, which the install
    // checks. 50 releases are read: on 2026-12-10 the stable v1.3.0 was the 14th, behind four test builds
    // per release candidate.
    Source {
        id: "larp",
        name: "LarpCity",
        key: "cnf.v.larp",
        api: "https://api.github.com/repos/larpcity/larp/releases?per_page=50",
        exe: "larp.exe",
        // larp's Radeon build (from its release/amd-v<version> branches; amd-test is no longer used,
        // read 2026-12-08): its plain larp.exe drops four compute
        // shaders and reads lighting from the wrong view slots on AMD (larp #39, #21).
        // Since v1.1.0-amd it comes as `larp-v<version>-windows-amd-UPDATE.zip` holding only
        // `bin\larp.exe` (the FULL zip adds larp's own scripts, 127 MB, not needed here).
        // Published as pre-releases only, so it needs Test releases on (U1).
        asset: "*-windows-amd-UPDATE.zip",
        page: "github.com/larpcity/larp/releases",
        layer_files: true,
        // Its NVIDIA build is the stable release's `larp-v<version>-windows-UPDATE.zip` (named
        // `...-windows-nvidia-UPDATE.zip` until v1.1.12; v1.2.0 dropped "nvidia"). The Intel Arc
        // (`-windows-arc-UPDATE.zip`) and Linux builds do not fit either name.
        nvidia_asset: Some("*-windows-UPDATE.zip"),
        package: false,
        links: &[
            ("LarpCity", "https://larpcity.xyz"),
            ("Releases", "https://github.com/larpcity/larp/releases"), // i18n: name
            ("Wiki", "https://larpcity.xyz/wiki/"),                      // i18n: name
        ],
    },
    // CNF AMD optimized: iceboerg00/larp-amd, a fork for Radeon cards. Its release has the whole
    // package (with sha256) and, until 4.5.1, a bare larp.exe that needs the package's shaders of the
    // same build, so the package is taken (read 2026-12-06, v2026.12.06-amd-4.5). The package was
    // `larp-amd-fix-<n>.zip` until 4.5.1 and is `larp-amd-<n>.zip` from amd-4.6 (2026-12-07, same layout).
    Source {
        id: "cnf-amd",
        name: "CNF AMD",
        key: "cnf.v.amd.name",
        api: "https://api.github.com/repos/iceboerg00/larp-amd/releases?per_page=10",
        exe: r"bin\larp.exe",
        asset: "larp-amd-*.zip",
        page: "github.com/iceboerg00/larp-amd/releases",
        layer_files: false,
        nvidia_asset: None,
        package: true,
        links: &[("GitHub", "https://github.com/iceboerg00/larp-amd")],
    },
    // LarpCity Neo: the LarpCity team's experimental C++ rewrite, for testers (larpcity/larpcity-neo on
    // git.larpcity.xyz). Read 2026-12-10 from neo-t5: each release has one whole package
    // per card maker, `larpcity-neo-<tag>-windows-nvidia-FULL.zip` and `...-windows-amd-FULL.zip` (about
    // 135 MB, a `LarpNeo\` folder with `bin\larp.exe`, `bin\launch.ps1`, options.ini and series-x.cmd /
    // series-s.cmd, laid out as CNF AMD's package), and `sha256.txt` / `sha256-amd.txt` listing each zip.
    // Not marked as pre-releases although its README calls them tests. There is no UPDATE zip.
    Source {
        id: "larp-neo",
        name: "LarpCity Neo",
        key: "cnf.v.neo",
        api: "https://git.larpcity.xyz/api/v1/repos/larpcity/larpcity-neo/releases?limit=20",
        exe: r"bin\larp.exe",
        asset: "larpcity-neo-*-windows-amd-FULL.zip",
        page: "git.larpcity.xyz/larpcity/larpcity-neo/releases",
        layer_files: false,
        nvidia_asset: Some("larpcity-neo-*-windows-nvidia-FULL.zip"),
        package: true,
        links: &[
            ("LarpCity", "https://larpcity.xyz"),
            ("Releases", "https://git.larpcity.xyz/larpcity/larpcity-neo/releases"), // i18n: name
            ("Wiki", "https://larpcity.xyz/wiki/"),                                   // i18n: name
        ],
    },
    // CNF Original: the author ("cnf" on Fluxer) has no repository and no release feed, only posts
    // with a src.zip. The player chooses that with "Install from file" ([`install_file`]) and Kira builds
    // it (`cnf_build.rs`, C3); `package.rs` starts it as the author's launch.ps1 does. An empty `api`
    // marks a runtime without a feed ([`from_file`]).
    Source {
        id: "cnf",
        name: "CNF Original",
        key: "cnf.v.original.name",
        api: "",
        exe: r"bin\larp.exe",
        asset: "cnf-*.zip",
        page: "",
        layer_files: false,
        nvidia_asset: None,
        package: true,
        links: &[],
    },
];

/// A runtime without a release feed, installed from a package file.
pub fn from_file(src: &Source) -> bool {
    src.api.is_empty()
}

/// The "Build" choice of a runtime with one build per card maker (U1), kept in launcher.json.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Build {
    /// By the card Windows reports (as before U1).
    #[default]
    Auto,
    Nvidia,
    Amd,
}

impl Build {
    pub fn from_id(id: &str) -> Option<Build> {
        [Build::Auto, Build::Nvidia, Build::Amd].into_iter().find(|b| b.id() == id)
    }

    pub fn id(self) -> &'static str {
        match self {
            Build::Auto => "auto",
            Build::Nvidia => "nvidia",
            Build::Amd => "amd",
        }
    }
}

/// The build Auto takes: the AMD build on AMD cards and when the maker is unknown (as before U1),
/// the NVIDIA build on any other card.
fn auto_build(maker: Option<Maker>) -> Maker {
    if maker.is_none_or(|m| m == Maker::Amd) { Maker::Amd } else { Maker::Nvidia }
}

/// The asset to look for and which card maker's build it is (none for a runtime with one build).
pub fn asset_for(src: &Source, build: Build, maker: Option<Maker>) -> (&'static str, Option<Maker>) {
    let Some(nvidia) = src.nvidia_asset else { return (src.asset, None) };
    let picked = match build {
        Build::Auto => auto_build(maker),
        Build::Nvidia => Maker::Nvidia,
        Build::Amd => Maker::Amd,
    };
    if picked == Maker::Amd { (src.asset, Some(Maker::Amd)) } else { (nvidia, Some(Maker::Nvidia)) }
}

/// What one release check found (U1).
#[derive(Debug, PartialEq)]
pub struct Found {
    pub release: Result<Release, String>,
    /// Test releases count in this answer.
    pub test_releases: bool,
    /// Test releases were turned on because the installed release is one (no choice was stored yet).
    pub learned: bool,
    /// Nothing was found because the build comes only as test releases, and they are off.
    pub only_test: bool,
}

/// The newest release in `json` for `asset`. `stored` is the player's Test releases choice; without
/// one, an installed test release turns it on, so nothing that works before U1 disappears.
pub fn decide(json: &str, asset: &str, stored: Option<bool>, installed: Option<&str>) -> Found {
    let learned = stored.is_none() && installed.is_some_and(|tag| is_test_release(json, asset, tag));
    let test_releases = stored.unwrap_or(learned);
    let release = parse_newest(json, asset, test_releases);
    let only_test = !test_releases && release.is_err() && parse_newest(json, asset, true).is_ok();
    Found { release, test_releases, learned, only_test }
}

/// Release `tag` is a test release: the list marks it so, or (when it is no longer listed) the
/// build has nothing but test releases.
fn is_test_release(json: &str, asset: &str, tag: &str) -> bool {
    let Ok(list) = serde_json::from_str::<Vec<Answer>>(json) else { return false };
    if let Some(r) = list.iter().find(|r| r.tag_name == tag) {
        return r.prerelease;
    }
    parse_newest(json, asset, false).is_err() && parse_newest(json, asset, true).is_ok()
}

/// The card's sentence when the chosen build comes only as test releases.
fn only_test_note(src: &Source, picked: Option<Maker>) -> String {
    let key = match picked {
        Some(Maker::Amd) => "rt.p.only.amd",
        Some(_) => "rt.p.only.nvidia",
        None => "rt.p.only.test",
    };
    trf(key, &[("name", &shown_name(src))])
}

/// Runtime `src`'s name in Kira's language, as PLAY shows it ("CNF AMD optimized").
pub fn shown_name(src: &Source) -> String {
    tr(src.key)
}

/// A run's stored name in Kira's language: crashes.log and playtime.json keep the English start name
/// (or PLAY's English name); an added build's repository and any other name stay as stored. A runtime
/// from a zip has no repository: its stored `zip/<id>` reads as its manifest's name.
pub fn shown_run(stored: &str) -> String {
    if stored.starts_with("zip/")
        && let Some(a) = crate::added::find(&crate::added::id_of(stored))
        && !a.name.trim().is_empty()
    {
        return a.name.trim().to_owned();
    }
    // Kira up to 1.4.6 showed the LarpCity fork for Radeon cards as "CNF AMD optimized".
    let stored_as = if stored == "CNF AMD optimized" { "CNF AMD" } else { stored }; // i18n: data
    SOURCES
        .iter()
        .find(|s| s.name == stored_as || crate::lang::english(|| tr(s.key)) == stored_as)
        .map_or_else(|| stored.to_owned(), shown_name)
}

/// The statuses for the pages: the built-in runtimes named in Kira's language (the kept list stays English),
/// each with the folder it has now (Kira's data folder can move while the list is kept).
pub fn shown(shared: &Shared) -> Vec<Status> {
    let mut list = shared.lock().unwrap_or_else(|e| e.into_inner()).clone();
    for (status, src) in list.iter_mut().zip(SOURCES.iter()) {
        status.name = shown_name(src);
        status.folder = dir(src).map(|d| d.display().to_string());
    }
    for status in list.iter_mut().skip(SOURCES.len()) {
        status.folder = crate::added::dir(&status.id).map(|d| d.display().to_string());
    }
    list
}

/// Microsoft's D3D12 runtime (Agility SDK) 1.620.2: larp.exe asks Windows for SDK version 620
/// from `.\D3D12\` beside itself (larp `apps/larp/src/agility.rs`) and makes no device without it.
pub(crate) const D3D12_VERSION: &str = "1.620.2";
pub(crate) const D3D12_PACKAGE: &str =
    "https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.d3d12/1.620.2/microsoft.direct3d.d3d12.1.620.2.nupkg";
const D3D12_PACKAGE_SIZE: u64 = 35_006_223;
/// nuget.org's published packageHash (SHA-512) of that package, in hex.
pub(crate) const D3D12_PACKAGE_SHA512: &str = "d683ff7f5726906c3f43d299f6cdd4b1cad22f8329ccd27b3492d0a1413d9904\
                                    102b8d543419bec3b3545c86bf49f6a500ebf42d95c999aa0969e5d693032735";
pub(crate) const D3D12_CORE: &str = "build/native/bin/x64/D3D12Core.dll";

/// larp's sources of a release tag (`<tag>.zip`), for its replacement shaders (GitHub's archive link).
const LARP_SOURCE: &str = "https://github.com/larpcity/larp/archive/";

/// AMD's FSR files from AMD's own FidelityFX SDK v2.4.0, with the SHA-256 of the copies
/// tested (as `scripts/get-amd-fsr.ps1`); larp loads them from `LARP_FSR_PATH`.
const FSR_BASE: &str = "https://raw.githubusercontent.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/v2.4.0/Kits/FidelityFX/signedbin";
const FSR_FILES: [(&str, &str); 3] = [
    ("amd_fidelityfx_loader_dx12.dll", "E2191D3C0828BE45EB8AFFD4E3EC0378F2293ADC345B772A7170EDCF3B021ECB"),
    ("amd_fidelityfx_framegeneration_dx12.dll", "E6843252F58B0341A0D80F6A20BC0D840643EE95BC48C22CAC08745344577BB6"),
    ("amd_fidelityfx_upscaler_dx12.dll", "AAD4FCCCCB29084A655F9A4F9F613BD22C8C03FB4A0F8840148CC6543B4CCACE"),
];

pub fn source(id: &str) -> Option<&'static Source> {
    SOURCES.iter().find(|s| s.id == id)
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Release {
    pub tag: String,
    pub published: String,
    pub url: String,
    pub size: u64,
    pub digest: Option<String>,
    /// The release file's name.
    pub name: String,
    /// The same release's checksum files ([`SUMS_FILES`]), read when the list gives no digest ([`fill_digest`]).
    #[serde(skip)]
    pub sums: Vec<String>,
}

#[derive(Deserialize)]
struct Answer {
    tag_name: String,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<AssetAnswer>,
}

#[derive(Deserialize)]
struct AssetAnswer {
    name: String,
    size: u64,
    browser_download_url: String,
    #[serde(default)]
    digest: Option<String>,
}

/// The checksum files some releases carry beside their files, lines `HEX  name`: LarpCity's
/// `SHA256SUMS.txt`, LarpCity Neo's `sha256.txt` (NVIDIA zip) and `sha256-amd.txt` (AMD zip).
const SUMS_FILES: [&str; 3] = ["SHA256SUMS.txt", "sha256.txt", "sha256-amd.txt"];

/// The SHA-256 a `SHA256SUMS.txt` text gives for file `name`, as `sha256:<lower-case hex>`.
fn sum_for(text: &str, name: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let hex = parts.next()?;
        let file = parts.next()?.trim_start_matches('*'); // `*` marks binary mode in sha256sum's output
        let fits = file == name && hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit());
        fits.then(|| format!("sha256:{}", hex.to_ascii_lowercase()))
    })
}

/// A release without a digest takes it from its checksum files (the first that lists its file); sums
/// files that do not list the release's file stop it. Without any it stays as before (Darner's
/// releases give neither).
fn fill_digest(release: &mut Release) -> Result<(), String> {
    if release.digest.is_some() || release.sums.is_empty() {
        return Ok(());
    }
    let mut texts = Vec::new();
    for url in &release.sums {
        let text = retry_refused(&REFUSED_PAUSES, || {
            let out = curl().args(["--max-time", "30"]).arg(url).output().map_err(|e| trf("err.curl", &[("error", &e)]))?;
            if !out.status.success() {
                let said = String::from_utf8_lossy(&out.stderr);
                return Err(curl_failed(&said, |said| trf("rt.err.sums.read", &[("said", &said)])));
            }
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        })?;
        texts.push(text);
    }
    let sum = texts.iter().find_map(|text| sum_for(text, &release.name));
    release.digest = Some(sum.ok_or_else(|| trf("rt.err.sums.missing", &[("name", &release.name)]))?);
    Ok(())
}

/// The release with its checksum from its checksum files when the list gave none ([`fill_digest`]).
fn checked(mut release: Release) -> Result<Release, String> {
    fill_digest(&mut release)?;
    Ok(release)
}

/// An asset's name fits `asset` (see [`Source::asset`]); one `*` stands for the varying part.
fn asset_fits(name: &str, asset: &str) -> bool {
    match asset.split_once('*') {
        Some((start, end)) => name.len() > start.len() + end.len() && name.starts_with(start) && name.ends_with(end),
        None => name == asset,
    }
}

/// The newest release in a release list that is no draft (nor a pre-release, unless
/// `prereleases`) and has an asset that fits `asset`.
pub fn parse_newest(json: &str, asset: &str, prereleases: bool) -> Result<Release, String> {
    let exe = asset.trim_start_matches('*');
    let list: Vec<Answer> = serde_json::from_str(json).map_err(|e| trf("rt.err.page.parse", &[("error", &e)]))?;
    let usable = list.into_iter().filter(|r| !r.draft && (prereleases || !r.prerelease));
    let found = usable.filter_map(|r| {
        let is_sums = |a: &&AssetAnswer| SUMS_FILES.iter().any(|f| a.name.eq_ignore_ascii_case(f));
        let sums = r.assets.iter().filter(is_sums).map(|a| a.browser_download_url.clone()).collect();
        let asset = r.assets.into_iter().find(|a| asset_fits(&a.name, asset))?;
        Some(Release {
            tag: r.tag_name,
            published: r.published_at.unwrap_or_default(),
            url: asset.browser_download_url,
            size: asset.size,
            digest: asset.digest.filter(|d| !d.is_empty()),
            name: asset.name,
            sums,
        })
    });
    let mut found: Vec<Release> = found.collect();
    found.sort_by(|a, b| b.published.cmp(&a.published));
    found.into_iter().next().ok_or_else(|| trf("rt.err.no.release", &[("exe", &exe)]))
}

pub fn curl() -> Command {
    let mut cmd = curl_any();
    cmd.arg("--fail");
    cmd
}

/// The error for a failed curl call that `said` this on stderr: in plain words when the site
/// refused the download for a while (403 or 429, as Cloudflare answers for a moment), else
/// `otherwise` with curl's own words.
pub fn curl_failed(said: &str, otherwise: impl FnOnce(&str) -> String) -> String {
    let said = said.trim();
    if refused(said) { tr("dl.refused") } else { otherwise(said) }
}

/// curl `--fail` says "The requested URL returned error: 403" (older versions add the reason).
fn refused(said: &str) -> bool {
    ["error: 403", "error: 429"].iter().any(|code| said.contains(code))
}

/// curl without `--fail`: the caller reads the answer's status itself (github.rs).
pub fn curl_any() -> Command {
    let root = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let mut cmd = Command::new(root.join("System32").join("curl.exe"));
    cmd.args(["--silent", "--show-error", "--location", "--user-agent", "kira-launcher"]);
    cmd.stdin(Stdio::null()).creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// `%LOCALAPPDATA%\kira\runtimes\<id>`.
pub fn dir(src: &Source) -> Option<PathBuf> {
    Some(crate::config::data_home()?.join("runtimes").join(src.id))
}

/// The installed program of runtime `id` (also an added build's), when it is there.
pub fn exe(id: &str) -> Option<PathBuf> {
    let Some(src) = source(id) else { return crate::added::exe(id) };
    Some(dir(src)?.join(src.exe)).filter(|p| p.is_file())
}

/// The installed release's tag, when the program is there.
fn installed_tag(src: &Source) -> Option<String> {
    exe(src.id)?;
    if src.layer_files && !layer_ready(&dir(src)?) {
        return None; // shown as not installed, so Install fetches what is missing
    }
    let text = std::fs::read_to_string(dir(src)?.join("version.txt")).ok()?;
    // The first line: a Kira-built package's second line is its source's checksum.
    Some(text.lines().next().unwrap_or("").trim().to_owned()).filter(|t| !t.is_empty())
}

/// What the Runtimes page shows for one runtime.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Status {
    pub id: String,
    pub name: String,
    pub page: String,
    pub folder: Option<String>,
    pub phase: Phase,
    pub installed: Option<String>,
    pub release: Option<Release>,
    /// The newest release differs from the installed one.
    pub update: bool,
    pub done: u64,
    pub total: u64,
    pub note: Option<String>,
    pub links: Vec<Link>,
    /// It has a release feed: its card shows the "Test releases" switch (U1).
    pub feed: bool,
    /// It publishes one build per card maker: its card shows the "Build" choice.
    pub builds: bool,
    pub build: Build,
    /// The build Auto takes on this PC.
    pub auto: Option<Maker>,
    /// The build the last check looked for.
    pub picked: Option<Maker>,
    pub test_releases: bool,
    /// The chosen build comes only as test releases, and they are off (`note` says so).
    pub only_test: bool,
    /// A build the player added from a Watcher card (R1, `added.rs`).
    pub added: bool,
    /// The added build came from a zip the player chose (RU1): no GitHub repo, no release feed.
    pub zip: bool,
    /// A fault of this build the player is told about (`fork_build.rs`).
    pub fault: Option<String>,
    /// An added build's GitHub repo, `owner/name`.
    pub repo: Option<String>,
    /// An added build's start command as the player saved it (none: Play stays off).
    pub start: Option<String>,
    /// Kira's guess at an added build's start command, once it is installed.
    pub guess: Option<String>,
    /// An added build starts its own launcher (found beside its program, or the player's tick).
    pub own_launcher: bool,
    /// The launcher file Kira found beside an added build's program.
    pub launcher: Option<String>,
    /// Kira knows an added build's key file: it has a "Keys" page (KB).
    pub keys: bool,
    /// GitHub's limit for this PC is used up until then (unix seconds); the release shown is the
    /// last known one (G1, `github.rs`).
    pub limited_until: Option<u64>,
}

/// One status per [`SOURCES`] entry, in that order, then one per added build (`added.rs`).
pub type Shared = Arc<Mutex<Vec<Status>>>;

/// The player's choices for runtime `id`: its build and its stored Test releases switch.
fn prefs(choices: &Choices, id: &str) -> (Build, Option<bool>) {
    let build = choices.builds.get(id).and_then(|b| Build::from_id(b)).unwrap_or_default();
    (build, choices.test_releases.get(id).copied())
}

pub fn shared(choices: &Choices) -> Shared {
    let list = SOURCES
        .iter()
        .map(|s| {
            let (build, test) = prefs(choices, s.id);
            Status {
                id: s.id.to_owned(),
                name: s.name.to_owned(),
                page: s.page.to_owned(),
                folder: dir(s).map(|d| d.display().to_string()),
                installed: installed_tag(s),
                links: s.links.iter().map(|(label, url)| Link { label: (*label).to_owned(), url: (*url).to_owned() }).collect(),
                feed: !from_file(s),
                builds: s.nvidia_asset.is_some(),
                build,
                auto: s.nvidia_asset.map(|_| auto_build(crate::gpu::maker())),
                test_releases: test.unwrap_or(false),
                ..Status::default()
            }
        })
        .chain(crate::added::list().iter().map(crate::added::status))
        .collect();
    Arc::new(Mutex::new(list))
}

pub fn set(shared: &Shared, i: usize, change: impl FnOnce(&mut Status)) {
    if let Some(s) = shared.lock().unwrap_or_else(|e| e.into_inner()).get_mut(i) {
        change(s);
    }
}

fn index(id: &str) -> Result<usize, String> {
    SOURCES.iter().position(|s| s.id == id).ok_or_else(|| trf("err.no.runtime", &[("id", &id)]))
}

pub fn working(shared: &Shared) -> bool {
    let list = shared.lock().unwrap_or_else(|e| e.into_inner());
    list.iter().any(|s| matches!(s.phase, Phase::Downloading | Phase::Installing))
}

/// Looks for every runtime's newest release, each on its own thread; `ask` (the player's "Check for
/// updates") asks GitHub even when its list was kept less than 15 minutes ago (github.rs).
pub fn check(shared: &Shared, choices: &Arc<Mutex<Choices>>, ask: bool) {
    for (i, src) in SOURCES.iter().enumerate() {
        if from_file(src) {
            let installed = installed_tag(src);
            set(shared, i, |s| s.installed = installed);
            continue; // no feed to ask
        }
        check_one(shared, i, choices, ask);
    }
    for a in crate::added::list() {
        crate::added::check_one(shared, &crate::added::id_of(&a.repo), ask);
    }
}

/// Asks runtime `id`'s release page again (after its Build or Test releases choice changed).
pub fn check_runtime(shared: &Shared, id: &str, choices: &Arc<Mutex<Choices>>) -> Result<(), String> {
    if crate::added::known(id) {
        crate::added::check_one(shared, id, false);
        return Ok(());
    }
    let i = index(id)?;
    if from_file(&SOURCES[i]) {
        return Err(trf("err.no.release.page", &[("name", &shown_name(&SOURCES[i]))]));
    }
    check_one(shared, i, choices, false);
    Ok(())
}

/// The release check of `SOURCES[i]` on its own thread, by the player's Build and Test releases choice.
fn check_one(shared: &Shared, i: usize, choices: &Arc<Mutex<Choices>>, ask: bool) {
    let src = &SOURCES[i];
    let (build, stored) = prefs(&choices.lock().unwrap_or_else(|e| e.into_inner()), src.id);
    let (asset, picked) = asset_for(src, build, crate::gpu::maker());
    set(shared, i, |s| {
        s.phase = Phase::Checking;
        s.note = None;
        s.build = build;
        s.picked = picked;
        s.test_releases = stored.unwrap_or(false);
        s.only_test = false;
        s.limited_until = None;
    });
    let (shared, choices) = (shared.clone(), choices.clone());
    std::thread::spawn(move || {
        let installed = installed_tag(src);
        let fetched = crate::github::releases(src.api, src.page, ask);
        let limited = fetched.limited_until;
        let answer = fetched.json.map(|json| {
            let mut found = decide(&json, asset, stored, installed.as_deref());
            found.release = found.release.and_then(checked);
            found
        });
        let kept = match &answer {
            Ok(found) if found.learned => remember_test_releases(&choices, src.id).err(),
            _ => None,
        };
        set(&shared, i, |s| {
            s.installed = installed.clone();
            s.release = None;
            s.update = false;
            s.limited_until = limited;
            let found = match answer {
                Ok(found) => found,
                Err(e) => {
                    s.phase = Phase::Failed;
                    s.note = Some(e);
                    return;
                }
            };
            s.test_releases = found.test_releases;
            s.only_test = found.only_test;
            match found.release {
                Ok(r) => {
                    s.update = installed.as_deref().is_some_and(|t| t != r.tag);
                    s.release = Some(r);
                    s.phase = Phase::Checked;
                    s.note = kept;
                }
                Err(_) if found.only_test => {
                    s.phase = Phase::Checked;
                    s.note = Some(only_test_note(src, picked));
                }
                Err(e) => {
                    s.phase = Phase::Failed;
                    s.note = Some(e);
                }
            }
        });
    });
}

/// Stores Test releases on for runtime `id` (its installed release is a test release).
fn remember_test_releases(choices: &Arc<Mutex<Choices>>, id: &str) -> Result<(), String> {
    let mut choices = choices.lock().unwrap_or_else(|e| e.into_inner());
    choices.test_releases.insert(id.to_owned(), true);
    crate::config::save_choices(&choices)
}

/// Downloads and installs the newest checked release of runtime `id`.
pub fn install(shared: &Shared, id: &str) -> Result<(), String> {
    if crate::added::known(id) {
        return crate::added::install(shared, id);
    }
    let i = index(id)?;
    if from_file(&SOURCES[i]) {
        return Err(trf("rt.err.from.file", &[("name", &shown_name(&SOURCES[i]))]));
    }
    let release = shared.lock().unwrap_or_else(|e| e.into_inner())[i].release.clone();
    let release = release.ok_or_else(|| tr("rt.err.check.first"))?;
    set(shared, i, |s| {
        s.phase = Phase::Downloading;
        s.done = 0;
        s.total = release.size;
        s.note = None;
    });
    let shared = shared.clone();
    std::thread::spawn(move || {
        let src = &SOURCES[i];
        let result = install_now(&shared, i, src, &release);
        set(&shared, i, |s| match result {
            Ok(()) => {
                s.phase = Phase::Checked;
                s.installed = Some(release.tag.clone());
                s.update = false;
                s.note = None;
            }
            Err(e) => {
                s.phase = Phase::Failed;
                s.note = Some(e);
            }
        });
    });
    Ok(())
}

fn install_now(shared: &Shared, i: usize, src: &Source, release: &Release) -> Result<(), String> {
    let target = dir(src).ok_or_else(|| tr("err.localappdata"))?;
    let work = target.with_file_name(format!(".download-{}", src.id));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| file_error("err.create", &work, e))?;
    if src.package {
        let result = install_package(shared, i, src, release, &work, &target);
        let _ = std::fs::remove_dir_all(&work);
        return result;
    }
    let file = work.join(src.exe);
    if release.url.to_ascii_lowercase().ends_with(".zip") {
        let zip = work.join("release.zip");
        download(shared, i, &release.url, &zip)?;
        set(shared, i, |s| s.phase = Phase::Installing);
        check_download(&zip, release)?;
        unzip_program(&zip, src.exe, &file)?;
        let _ = std::fs::remove_file(&zip);
    } else {
        download(shared, i, &release.url, &file)?;
        set(shared, i, |s| s.phase = Phase::Installing);
        check_download(&file, release)?;
    }
    is_program(&file)?;
    if src.layer_files {
        layer_files(shared, i, &target, &release.tag)?;
        set(shared, i, |s| {
            s.phase = Phase::Installing;
            s.note = None;
        });
    }
    crate::update::swap(&work, &target, &[src.exe])?;
    let version = target.join("version.txt");
    std::fs::write(&version, &release.tag).map_err(|e| file_error("err.write", &version, e))?;
    let _ = std::fs::remove_file(target.join(format!("{}.old", src.exe))); // still running: removed at the next install
    let _ = std::fs::remove_dir_all(&work);
    Ok(())
}

/// A whole package: downloaded and checked, unpacked in `work`, and swapped in only when it holds
/// the program (`package.rs`), so a failure leaves the working version as it was.
fn install_package(shared: &Shared, i: usize, src: &Source, release: &Release, work: &Path, target: &Path) -> Result<(), String> {
    let zip = work.join("release.zip");
    download(shared, i, &release.url, &zip)?;
    set(shared, i, |s| s.phase = Phase::Installing);
    check_download(&zip, release)?;
    let unpacked = work.join("package");
    untar(&zip, &[], &unpacked)?;
    let _ = std::fs::remove_file(&zip);
    let root = crate::package::package_root(&unpacked, src.exe)
        .ok_or_else(|| trf("rt.err.package.no.exe", &[("exe", &src.exe)]))?;
    is_program(&root.join(src.exe))?;
    let version = root.join("version.txt");
    std::fs::write(&version, &release.tag).map_err(|e| file_error("err.write", &version, e))?;
    crate::package::put_in_place(&root, target)
}

/// Installs runtime `id` from a zip the player chose (CNF Original): the author's src.zip, which Kira
/// builds first (`cnf_build.rs`, C3), or a package built before. The build's lines go into `lines`.
pub fn install_file(shared: &Shared, id: &str, zip: PathBuf, lines: &Arc<Mutex<crate::launch::Lines>>) -> Result<(), String> {
    let i = index(id)?;
    if !from_file(&SOURCES[i]) {
        return Err(trf("rt.err.from.page", &[("name", &shown_name(&SOURCES[i]))]));
    }
    set(shared, i, |s| {
        s.phase = Phase::Installing;
        s.done = 0;
        s.total = 0;
        s.note = Some(tr("rt.p.unpack"));
    });
    let shared = shared.clone();
    let lines = lines.clone();
    std::thread::spawn(move || {
        let src = &SOURCES[i];
        let result = if crate::cnf_build::is_source(&zip) {
            build_and_install(&shared, i, src, &zip, &lines)
        } else {
            install_file_now(&shared, i, src, &zip)
        };
        let installed = installed_tag(src);
        set(&shared, i, |s| match result {
            Ok(()) => {
                s.phase = Phase::Checked;
                s.installed = installed;
                s.note = None;
            }
            Err(e) => {
                s.phase = Phase::Failed;
                s.note = Some(e);
            }
        });
    });
    Ok(())
}

fn install_file_now(shared: &Shared, i: usize, src: &Source, zip: &Path) -> Result<(), String> {
    let target = dir(src).ok_or_else(|| tr("err.localappdata"))?;
    let work = target.with_file_name(format!(".download-{}", src.id));
    let _ = std::fs::remove_dir_all(&work);
    let result = (|| {
        let unpacked = work.join("package");
        untar(zip, &[], &unpacked)?;
        let root = crate::package::package_root(&unpacked, src.exe)
            .ok_or_else(|| trf("rt.err.not.cnf", &[("exe", &src.exe)]))?;
        install_root(shared, i, src, &root, &target)
    })();
    let _ = std::fs::remove_dir_all(&work);
    result
}

/// Builds the author's src.zip, installs the result and removes the build's work folder (its downloads stay).
fn build_and_install(shared: &Shared, i: usize, src: &Source, zip: &Path, lines: &Arc<Mutex<crate::launch::Lines>>) -> Result<(), String> {
    let target = dir(src).ok_or_else(|| tr("err.localappdata"))?;
    let (stage, job) = crate::cnf_build::build(shared, i, zip, lines)?;
    // A first install: `runtimes\` may not exist yet (a zip install makes it with its unpack folder).
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|e| file_error("err.create", parent, e))?;
    }
    install_root(shared, i, src, &stage, &target)?;
    let _ = std::fs::remove_dir_all(&job); // the next build of another source starts clean anyway
    Ok(())
}

/// A package folder (unpacked or just built) checked and put in place.
fn install_root(shared: &Shared, i: usize, src: &Source, root: &Path, target: &Path) -> Result<(), String> {
    crate::package::check_cnf_package(root)?;
    is_program(&root.join(src.exe))?;
    crate::package::cnf_own_files(root, target)?;
    fsr_files(shared, i, &root.join("bin").join("fsr"), &target.join("bin").join("fsr"))?;
    set(shared, i, |s| {
        s.phase = Phase::Installing;
        s.note = Some(tr("rt.p.place"));
    });
    crate::package::put_in_place(root, target)
}

/// AMD's FSR files into `into`: taken from `old` (the version installed before) when their checksum
/// fits, else downloaded (the files and checksums CNF's own libraries.ps1 names, FidelityFX 2.4.0).
pub(crate) fn fsr_files(shared: &Shared, i: usize, into: &Path, old: &Path) -> Result<(), String> {
    std::fs::create_dir_all(into).map_err(|e| file_error("err.create", into, e))?;
    for (name, want) in FSR_FILES {
        let (file, before) = (into.join(name), old.join(name));
        if has_hash(&before, want, crate::update::sha256) && std::fs::copy(&before, &file).is_ok() {
            continue;
        }
        let what = trf("rt.p.amd.file", &[("name", &name)]);
        fetch(shared, i, &what, &format!("{FSR_BASE}/{name}"), &file, 0, Some((want, crate::update::sha256)))?;
    }
    Ok(())
}

/// Pauses before the second and third try of a call the site refused (403 or 429).
const REFUSED_PAUSES: [Duration; 2] = [Duration::from_secs(4), Duration::from_secs(12)];

/// Runs `attempt`; when the site refused it for a moment (the plain "refused" text), waits and tries again
/// after each pause. Any other error, and the last refusal, come back as they are.
fn retry_refused<T>(pauses: &[Duration], mut attempt: impl FnMut() -> Result<T, String>) -> Result<T, String> {
    let mut left = pauses.iter();
    loop {
        match attempt() {
            Err(e) if e == tr("dl.refused") => match left.next() {
                Some(pause) => std::thread::sleep(*pause),
                None => return Err(e),
            },
            done => return done,
        }
    }
}

/// curl to `to`, with the file's growing size as progress. A refusal for a moment is tried again twice.
pub fn download(shared: &Shared, i: usize, url: &str, to: &Path) -> Result<(), String> {
    retry_refused(&REFUSED_PAUSES, || {
        set(shared, i, |s| s.done = 0);
        download_once(shared, i, url, to)
    })
}

fn download_once(shared: &Shared, i: usize, url: &str, to: &Path) -> Result<(), String> {
    let mut child = curl()
        .arg("--output")
        .arg(to)
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| trf("err.curl", &[("error", &e)]))?;
    let ended = loop {
        let size = std::fs::metadata(to).map(|m| m.len()).unwrap_or(0);
        set(shared, i, |s| s.done = size);
        match child.try_wait() {
            Ok(Some(code)) => break code,
            Ok(None) => std::thread::sleep(Duration::from_millis(200)),
            Err(e) => return Err(trf("dl.lost", &[("error", &e)])),
        }
    };
    if ended.success() {
        return Ok(());
    }
    let mut said = String::new();
    if let Some(mut err) = child.stderr.take() {
        let _ = std::io::Read::read_to_string(&mut err, &mut said);
    }
    Err(curl_failed(&said, |said| trf("dl.failed", &[("error", &said)])))
}

/// The download has the release's size and its SHA-256 when the page gives one.
pub fn check_download(file: &Path, release: &Release) -> Result<(), String> {
    let size = std::fs::metadata(file).map_err(|e| trf("dl.missing", &[("error", &e)]))?.len();
    if size != release.size {
        return Err(trf("dl.size", &[("size", &size), ("want", &release.size)]));
    }
    if let Some(want) = release.digest.as_deref().and_then(|d| d.strip_prefix("sha256:")) {
        let got = crate::update::sha256(file)?;
        if !got.eq_ignore_ascii_case(want) {
            return Err(tr("dl.checksum"));
        }
    }
    Ok(())
}

/// `file` is a Windows program (starts with "MZ").
pub fn is_program(file: &Path) -> Result<(), String> {
    let mut head = [0u8; 2];
    let read = std::fs::File::open(file).and_then(|mut f| std::io::Read::read_exact(&mut f, &mut head));
    if read.is_err() || &head != b"MZ" {
        return Err(tr("rt.err.not.program"));
    }
    Ok(())
}

/// Unpacks the one `exe` inside the zip `archive` (in any folder, e.g. larp's `bin\larp.exe`)
/// to `to`; nothing else of the zip is unpacked.
fn unzip_program(archive: &Path, exe: &str, to: &Path) -> Result<(), String> {
    let unpacked = archive.with_extension("unzipped");
    let _ = std::fs::remove_dir_all(&unpacked);
    // `*` also takes the folder separators, so the pattern finds `exe` at any depth. tar fails
    // when nothing fits; the zip's checksum was already right, so that means `exe` is not in it.
    if untar(archive, &[&format!("*{exe}")], &unpacked).is_err() {
        let _ = std::fs::remove_dir_all(&unpacked);
        return Err(trf("rt.err.zip.no.exe", &[("exe", &exe)]));
    }
    let mut found = Vec::new();
    files_named(&unpacked, exe, &mut found);
    let result = match found.as_slice() {
        [one] => std::fs::rename(one, to).map_err(|e| file_error("err.place", Path::new(exe), e)),
        [] => Err(trf("rt.err.zip.no.exe", &[("exe", &exe)])),
        _ => Err(trf("rt.err.zip.many", &[("exe", &exe)])),
    };
    let _ = std::fs::remove_dir_all(&unpacked);
    result
}

/// Every file under `folder` named `name` (any case), also when a zip made with `\` in its
/// paths left the folders in the name (`Larp\bin\larp.exe` as one file).
fn files_named(folder: &Path, name: &str, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_named(&path, name, found);
            continue;
        }
        let file = entry.file_name().to_string_lossy().to_lowercase();
        let name = name.to_lowercase();
        if file == name || file.ends_with(&format!("\\{name}")) {
            found.push(path);
        }
    }
}

pub(crate) type Hasher = fn(&Path) -> Result<String, String>;

/// `file` is there and has the checksum `want`.
pub(crate) fn has_hash(file: &Path, want: &str, hash: Hasher) -> bool {
    file.is_file() && hash(file).is_ok_and(|got| got.eq_ignore_ascii_case(want))
}

/// The files a runtime keeps beside its program, relative to its folder (removed with it).
fn neighbours(src: &Source) -> Vec<PathBuf> {
    if !src.layer_files {
        return Vec::new();
    }
    let mut list = vec![
        PathBuf::from(r"D3D12\D3D12Core.dll"),
        PathBuf::from(r"D3D12\version.txt"),
        PathBuf::from(SHADER_MARKER),
    ];
    list.extend(FSR_FILES.iter().map(|(name, _)| Path::new("fidelityfx").join(name)));
    list
}

/// The files beside the program are all there (a folder installed before they were fetched is not).
fn layer_ready(folder: &Path) -> bool {
    let fsr = FSR_FILES.iter().all(|(name, _)| folder.join("fidelityfx").join(name).is_file());
    fsr && folder.join(r"D3D12\D3D12Core.dll").is_file() && folder.join(SHADER_MARKER).is_file()
}

/// The tag the shaders in `shader-replace\` were compiled from. Kept beside the folder:
/// larp reads every file inside it and warns about any other name.
const SHADER_MARKER: &str = "shader-replace.version";

/// AMD's FSR files into `fidelityfx\`, Microsoft's D3D12 runtime into `D3D12\` (each fetched
/// only when missing and kept only with its checksum) and the release's shaders into `shader-replace\`.
fn layer_files(shared: &Shared, i: usize, target: &Path, tag: &str) -> Result<(), String> {
    let fsr = target.join("fidelityfx");
    for (name, want) in FSR_FILES {
        let file = fsr.join(name);
        if !has_hash(&file, want, crate::update::sha256) {
            let what = trf("rt.p.amd.file", &[("name", &name)]);
            fetch(shared, i, &what, &format!("{FSR_BASE}/{name}"), &file, 0, Some((want, crate::update::sha256)))?;
        }
    }
    d3d12_runtime(shared, i, target)?;
    shader_replace(shared, i, target, tag)
}

/// Microsoft's D3D12 runtime into `D3D12\`, unless that version is there.
fn d3d12_runtime(shared: &Shared, i: usize, target: &Path) -> Result<(), String> {
    let d3d12 = target.join("D3D12");
    let marker = d3d12.join("version.txt");
    let have = std::fs::read_to_string(&marker).unwrap_or_default();
    if d3d12.join("D3D12Core.dll").is_file() && have.trim() == D3D12_VERSION {
        return Ok(());
    }
    let package = target.join(".d3d12.nupkg");
    let what = trf("rt.p.d3d12", &[("version", &D3D12_VERSION)]);
    let want = Some((D3D12_PACKAGE_SHA512, crate::update::sha512 as Hasher));
    fetch(shared, i, &what, D3D12_PACKAGE, &package, D3D12_PACKAGE_SIZE, want)?;
    let unpacked = target.join(".d3d12");
    let result = untar(&package, &[D3D12_CORE], &unpacked).and_then(|()| {
        if !unpacked.join(D3D12_CORE).is_file() {
            return Err(trf("rt.err.not.in.package", &[("file", &D3D12_CORE)]));
        }
        std::fs::create_dir_all(&d3d12).map_err(|e| file_error("err.create", &d3d12, e))?;
        let core = d3d12.join("D3D12Core.dll");
        std::fs::rename(unpacked.join(D3D12_CORE), &core).map_err(|e| file_error("err.place", &core, e))?;
        std::fs::write(&marker, D3D12_VERSION).map_err(|e| file_error("err.write", &marker, e))
    });
    let _ = std::fs::remove_file(&package);
    let _ = std::fs::remove_dir_all(&unpacked);
    result
}

/// larp's replacement shaders, compiled from the sources of its release tag into
/// `shader-replace\`: larp refuses to start without them, and its release carries the
/// program only (larp builds them with dxc in `apps/larp/build.rs`; same files, same flags).
fn shader_replace(shared: &Shared, i: usize, target: &Path, tag: &str) -> Result<(), String> {
    let out = target.join("shader-replace");
    let marker = target.join(SHADER_MARKER);
    if out.is_dir() && std::fs::read_to_string(&marker).is_ok_and(|t| t.trim() == tag) {
        return Ok(());
    }
    let dxc = dxc().ok_or_else(|| tr("rt.err.no.dxc"))?;
    let zip = target.join(".larp-source.zip");
    fetch(shared, i, &trf("rt.p.larp.src", &[("tag", &tag)]), &format!("{LARP_SOURCE}{tag}.zip"), &zip, 0, None)?;
    let unpacked = target.join(".larp-source");
    let _ = std::fs::remove_dir_all(&unpacked);
    let result = untar(&zip, &["*/shaders/*"], &unpacked).and_then(|()| {
        let top = std::fs::read_dir(&unpacked).ok().and_then(|mut d| d.next()).and_then(Result::ok);
        let sources = top.ok_or_else(|| tr("rt.err.src.empty"))?.path().join("shaders").join("replace");
        let _ = std::fs::remove_dir_all(&out);
        compile_all(shared, i, &dxc, &sources, &out)?;
        std::fs::write(&marker, tag).map_err(|e| file_error("err.write", &marker, e))
    });
    let _ = std::fs::remove_file(&zip);
    let _ = std::fs::remove_dir_all(&unpacked);
    result
}

/// The newest Windows SDK's x64 dxc.exe.
pub(crate) fn dxc() -> Option<PathBuf> {
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut found: Vec<PathBuf> = std::fs::read_dir(kits)
        .into_iter()
        .flatten()
        .flatten()
        .map(|version| version.path().join("x64").join("dxc.exe"))
        .filter(|exe| exe.is_file())
        .collect();
    found.sort();
    found.pop()
}

/// The dxc target profile of a replacement named `<16 hex>.<stage>` (larp build.rs `profile`).
fn shader_profile(name: &str) -> Option<&'static str> {
    let (hash, stage) = name.split_once('.')?;
    if hash.len() != 16 || !hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return None;
    }
    [("compute", "cs_6_6"), ("pixel", "ps_6_6"), ("vertex", "vs_6_6"), ("mesh", "ms_6_6")]
        .into_iter()
        .find(|(s, _)| *s == stage)
        .map(|(_, p)| p)
}

/// Every `.hlsl` in `sources` compiled into `out` as `.dxil`; `.views` and `.interface` copied.
fn compile_all(shared: &Shared, i: usize, dxc: &Path, sources: &Path, out: &Path) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| file_error("err.create", out, e))?;
    let mut files: Vec<PathBuf> = std::fs::read_dir(sources)
        .map_err(|e| trf("rt.err.shader.src", &[("error", &e)]))?
        .flatten()
        .map(|e| e.path())
        .collect();
    files.sort();
    let shaders = files.iter().filter(|p| p.extension().is_some_and(|e| e == "hlsl")).count() as u64;
    let mut done = 0u64;
    for path in &files {
        let (Some(name), Some(kind)) = (path.file_stem().and_then(|s| s.to_str()), path.extension().and_then(|e| e.to_str()))
        else {
            continue;
        };
        let Some(profile) = shader_profile(name) else { continue };
        match kind {
            "views" | "interface" => {
                std::fs::copy(path, out.join(format!("{name}.{kind}"))).map_err(|e| file_error("err.copy", path, e))?;
            }
            "hlsl" => {
                done += 1;
                set(shared, i, |s| {
                    s.phase = Phase::Installing;
                    s.note = Some(trf("rt.p.shaders", &[("done", &done), ("total", &shaders)]));
                });
                compile(dxc, path, &out.join(format!("{name}.dxil")), profile)?;
            }
            _ => {}
        }
    }
    if done == 0 {
        return Err(tr("rt.err.no.shaders"));
    }
    Ok(())
}

fn compile(dxc: &Path, from: &Path, to: &Path, profile: &str) -> Result<(), String> {
    let run = Command::new(dxc)
        .args(["-nologo", "-T", profile, "-E", "main", "-HV", "2021", "-O3", "-Qstrip_reflect"])
        .arg(from)
        .arg("-Fo")
        .arg(to)
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| trf("rt.err.dxc.run", &[("error", &e)]))?;
    if !run.status.success() {
        let name = from.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let said = String::from_utf8_lossy(&run.stderr);
        let first = said.lines().next().unwrap_or("").trim();
        return Err(trf("rt.err.dxc.compile", &[("name", &name), ("error", &first)]));
    }
    Ok(())
}

/// Downloads `url` to `to` (through `<to>.part`); with `want`, keeps it only with that checksum.
pub(crate) fn fetch(shared: &Shared, i: usize, what: &str, url: &str, to: &Path, size: u64, want: Option<(&str, Hasher)>) -> Result<(), String> {
    let folder = to.parent().ok_or_else(|| tr("rt.err.no.folder"))?;
    std::fs::create_dir_all(folder).map_err(|e| file_error("err.create", folder, e))?;
    let part = to.with_extension("part");
    set(shared, i, |s| {
        s.phase = Phase::Downloading;
        s.done = 0;
        s.total = size;
        s.note = Some(what.to_owned());
    });
    download(shared, i, url, &part)?;
    if let Some((want, hash)) = want
        && !has_hash(&part, want, hash)
    {
        let _ = std::fs::remove_file(&part);
        return Err(trf("rt.err.fetch.sum", &[("what", &what)]));
    }
    std::fs::rename(&part, to).map_err(|e| file_error("err.place", to, e))
}

/// Unpacks the members of the zip `archive` (a .nupkg is a zip) that match `patterns` (all of
/// them when none is given) into `to`, with Windows' own tar.exe (it refuses absolute paths and
/// `..` in member names).
/// Windows' own tar.exe (bsdtar: reads and writes zips), without a console window.
pub fn tar() -> Command {
    let root = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let mut cmd = Command::new(root.join("System32").join("tar.exe"));
    cmd.stdin(Stdio::null()).creation_flags(CREATE_NO_WINDOW);
    cmd
}

pub fn untar(archive: &Path, patterns: &[&str], to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| file_error("err.create", to, e))?;
    let status = tar()
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(to)
        .args(patterns)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| trf("err.tar", &[("error", &e)]))?;
    if !status.success() {
        if patterns.is_empty() {
            return Err(trf("rt.err.unpack.package", &[("path", &archive.display())]));
        }
        return Err(trf("rt.err.unpack", &[("what", &patterns.join(", ")), ("path", &archive.display())]));
    }
    Ok(())
}

/// Removes runtime `id`'s program, version.txt and the files beside it, nothing of its data.
pub fn remove(shared: &Shared, id: &str) -> Result<(), String> {
    if crate::added::known(id) {
        return crate::added::remove(shared, id);
    }
    let i = index(id)?;
    let src = &SOURCES[i];
    let target = dir(src).ok_or_else(|| tr("err.localappdata"))?;
    if src.package {
        crate::package::remove(&target)?;
        forget(shared, i);
        return Ok(());
    }
    let own = [src.exe.to_owned(), format!("{}.old", src.exe), "version.txt".to_owned()].map(PathBuf::from);
    for name in own.into_iter().chain(neighbours(src)) {
        let path = target.join(&name);
        if path.exists() {
            std::fs::remove_file(&path).map_err(|e| file_error("err.remove", &path, e))?;
        }
    }
    if src.layer_files {
        let compiled = target.join("shader-replace"); // made by Kira at the install, nothing else in it
        if compiled.exists() {
            std::fs::remove_dir_all(&compiled).map_err(|e| file_error("err.remove", &compiled, e))?;
        }
    }
    for folder in ["D3D12", "fidelityfx"] {
        let _ = std::fs::remove_dir(target.join(folder)); // only when empty
    }
    let _ = std::fs::remove_dir(&target); // only when empty
    forget(shared, i);
    Ok(())
}

/// The status of a removed runtime.
fn forget(shared: &Shared, i: usize) {
    set(shared, i, |s| {
        s.installed = None;
        s.update = false;
        s.note = None;
        if s.phase == Phase::Failed {
            s.phase = if s.release.is_some() { Phase::Checked } else { Phase::Idle };
        }
    });
}

/// darner.exe's command line since its new base (v2026.12.10.01): `run <game exe> --console x --execute`, as
/// larp's. Its `play` command and the `--res`, `--dlss` and `--set` switches of Kira's presets are gone
/// (`darner.exe` says "unrecognized subcommand 'play'"); the picture is set in its F1 menu in the game.
pub fn darner_args(game: &Path, series_s: bool) -> Vec<String> {
    larp_args(game, series_s)
}

/// Darner's log folder: `DARNER_HOME\logs`, else `%LOCALAPPDATA%\darner\logs` (darner-core `home`).
pub fn darner_logs() -> Option<PathBuf> {
    Some(darner_home()?.join("logs"))
}

/// Darner's data folder: `DARNER_HOME`, else `%LOCALAPPDATA%\darner`.
pub fn darner_home() -> Option<PathBuf> {
    let named = std::env::var_os("DARNER_HOME").filter(|v| !v.is_empty()).map(PathBuf::from);
    named.or_else(|| std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("darner")))
}

/// ReVIctory's data folder: `%LOCALAPPDATA%\revictory`.
pub fn revictory_home() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("revictory"))
}

/// The save profile chosen in ReVIctory's own launcher (`save_profile=` in its `launcher.txt`), when it
/// is not the default one: the game then saves there, not in the folder Kira's profile is linked to.
pub fn revictory_own_profile() -> Option<String> {
    own_profile(&std::fs::read_to_string(revictory_home()?.join("launcher.txt")).ok()?)
}

fn own_profile(launcher_txt: &str) -> Option<String> {
    let name = launcher_txt.lines().find_map(|l| l.trim().strip_prefix("save_profile="))?.trim();
    (!name.is_empty() && !name.eq_ignore_ascii_case(crate::profiles::DEFAULT)).then(|| name.to_owned())
}

/// ReVIctory's log folder (its launcher writes `play-<time>.log` there when logging is on).
pub fn revictory_logs() -> Option<PathBuf> {
    revictory_home().map(|d| d.join("logs"))
}

/// larp's command line for the game, as its own `docs/launchers/3-Play-SeriesX-KBM.bat` (branch
/// amd-test): `run <game exe> --console series-x|series-s --execute`.
pub fn larp_args(game: &Path, series_s: bool) -> Vec<String> {
    let console = if series_s { "series-s" } else { "series-x" };
    ["run", &game.display().to_string(), "--console", console, "--execute"].map(str::to_owned).into()
}

/// larp's environment: where its FSR files are (`LARP_FSR_PATH`, larp-gpu `ffx.rs`), and
/// shaders translated for 32-lane waves (`LARP_HOST_MAX_WAVE`, larp amd-test `translate.rs`):
/// on Radeon's 64-lane path four compute shaders do not translate and their draws are
/// dropped, which left cutscenes black (larp #39).
pub fn larp_env(exe: &Path) -> Vec<(String, String)> {
    let Some(folder) = exe.parent() else { return Vec::new() };
    vec![
        ("LARP_FSR_PATH".to_owned(), folder.join("fidelityfx").display().to_string()),
        ("LARP_HOST_MAX_WAVE".to_owned(), "32".to_owned()),
        // Settings and saves in the build's own `data` folder, where Kira's settings page and save
        // profiles work (without it larp uses %LOCALAPPDATA%\larp\data; profiles::take_old_larp).
        ("LARP_DATA_DIR".to_owned(), folder.join("data").display().to_string()),
        // Starts in borderless full screen (larp-gpu `host.rs`).
        ("LARP_DISPLAY_MODE".to_owned(), "borderless".to_owned()),
        // Mouse look as strong as Darner's: larp scales a count by 0.00125, Darner's mnk.rs by
        // 0.008 (6.4 times more).
        ("LARP_MOUSE_SENS".to_owned(), "6.4".to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_download_says_so_in_plain_words() {
        let plain = |said: &str| curl_failed(said, |said| format!("curl: {said}"));
        assert_eq!(plain("curl: (22) The requested URL returned error: 403\r\n"), tr("dl.refused"));
        assert_eq!(plain("curl: (22) The requested URL returned error: 429 Too Many Requests"), tr("dl.refused"));
        let other = "curl: (22) The requested URL returned error: 404";
        assert_eq!(plain(other), format!("curl: {other}"), "other errors keep curl's words");
        assert_eq!(plain(" curl: (6) Could not resolve host \n"), "curl: curl: (6) Could not resolve host");
    }

    #[test]
    fn a_refusal_for_a_moment_is_tried_again_and_other_errors_are_not() {
        let none = [Duration::ZERO, Duration::ZERO];
        let mut calls = 0;
        let ok = retry_refused(&none, || {
            calls += 1;
            if calls < 3 { Err(tr("dl.refused")) } else { Ok(calls) }
        });
        assert_eq!(ok, Ok(3), "the third try may succeed");

        calls = 0;
        let refused: Result<u32, String> = retry_refused(&none, || {
            calls += 1;
            Err(tr("dl.refused"))
        });
        assert_eq!((calls, refused), (3, Err(tr("dl.refused"))), "three tries, then the refusal");

        calls = 0;
        let other: Result<u32, String> = retry_refused(&none, || {
            calls += 1;
            Err("curl: not found".to_owned())
        });
        assert_eq!((calls, other), (1, Err("curl: not found".to_owned())), "another error stops at once");
    }

    // Shapes as the two release pages answered on 2026-12-05 (fields cut to the ones read, plus some others).
    const DARNER: &str = r#"[
        {"id":3,"tag_name":"v2026.12.04.01","draft":false,"prerelease":false,"published_at":"2026-12-05T04:12:36Z",
         "body":"Put darner.exe ...","assets":[{"id":9,"name":"darner.exe","size":21650432,"download_count":5,"uuid":"x","type":"attachment",
         "browser_download_url":"https://git.gtahub.st/TrustNo1/Darner/releases/download/v2026.12.04.01/darner.exe"}]},
        {"id":2,"tag_name":"v2026.12.03.02","draft":false,"prerelease":false,"published_at":"2026-12-04T03:39:15Z",
         "assets":[{"name":"darner.exe","size":21150720,"browser_download_url":"https://x/darner.exe"}]}]"#;
    const REVICTORY: &str = r#"[
        {"tag_name":"v0.6.0","draft":true,"prerelease":false,"published_at":null,"assets":[]},
        {"tag_name":"v0.5.0","draft":false,"prerelease":false,"published_at":"2026-12-04T07:29:17Z","immutable":false,
         "assets":[{"name":"victory.exe","size":110382080,"digest":"sha256:0d6e53e5fe71183513dabac072327360e7bedf062984784db3d76e5cac76632d",
           "browser_download_url":"https://github.com/ReTerryDavis/ReVIctory/releases/download/v0.5.0/victory.exe","label":null},
          {"name":"victory.pdb","size":54276096,"digest":"sha256:06","browser_download_url":"https://x/victory.pdb"}]},
        {"tag_name":"v0.4.0","draft":false,"prerelease":false,"published_at":"2026-12-04T04:29:12Z",
         "assets":[{"name":"victory.exe","size":110312960,"digest":null,"browser_download_url":"https://x/victory.exe"}]}]"#;

    #[test]
    fn the_newest_release_with_the_program_is_taken_from_both_pages() {
        let d = parse_newest(DARNER, "darner.exe", false).unwrap();
        assert_eq!((d.tag.as_str(), d.size, d.digest.as_deref()), ("v2026.12.04.01", 21650432, None));
        assert!(d.url.ends_with("/v2026.12.04.01/darner.exe"));
        let r = parse_newest(REVICTORY, "victory.exe", true).unwrap();
        assert_eq!((r.tag.as_str(), r.size), ("v0.5.0", 110382080), "the draft is skipped");
        assert!(r.digest.unwrap().starts_with("sha256:0d6e"));
        assert!(parse_newest(DARNER, "victory.exe", false).unwrap_err().contains("victory.exe"));
        assert!(parse_newest("{\"message\":\"rate limit\"}", "victory.exe", false).is_err());
    }

    // larp's page on 2026-12-05 evening (shortened, list order as GitHub gave it): NVIDIA
    // releases with a bare larp.exe, the AMD build as a pre-release with a FULL and an UPDATE
    // zip, an older AMD zip of another name, and an old pre-release with a bare exe.
    const LARP: &str = r#"[
        {"tag_name":"v2026.12.05-enhanced-v5","draft":false,"prerelease":false,"published_at":"2026-12-05T15:22:21Z",
         "assets":[{"name":"larp.exe","size":15113728,"digest":"sha256:1b2b","browser_download_url":"https://x/v5/larp.exe"}]},
        {"tag_name":"v1.1.0-amd","draft":false,"prerelease":true,"published_at":"2026-12-05T19:09:07Z",
         "assets":[{"name":"larp-v1.1.0-windows-amd-FULL.zip","size":126795032,"digest":"sha256:c9eb","browser_download_url":"https://x/full.zip"},
           {"name":"larp-v1.1.0-windows-amd-UPDATE.zip","size":5742246,"digest":"sha256:64207d08dde6cf13d",
            "browser_download_url":"https://github.com/gamingwithhomie/larp/releases/download/v1.1.0-amd/larp-v1.1.0-windows-amd-UPDATE.zip"}]},
        {"tag_name":"v1.0.11-amd","draft":false,"prerelease":true,"published_at":"2026-12-05T16:19:58Z",
         "assets":[{"name":"larp-v1.0.11-windows-amd.zip","size":5869921,"digest":"sha256:f839","browser_download_url":"https://x/old.zip"}]},
        {"tag_name":"v1.0.7-amd-test.2","draft":false,"prerelease":true,"published_at":"2026-12-05T15:54:15Z",
         "assets":[{"name":"larp.exe","size":15167488,"browser_download_url":"https://x/old.exe"}]}]"#;

    #[test]
    fn larp_takes_the_newest_amd_build_and_its_files_beside_it() {
        let larp = source("larp").unwrap();
        let r = parse_newest(LARP, larp.asset, true).unwrap();
        assert_eq!((r.tag.as_str(), r.size), ("v1.1.0-amd", 5742246), "the UPDATE zip, not FULL");
        assert!(r.url.ends_with("-windows-amd-UPDATE.zip"));
        assert!(r.digest.unwrap().starts_with("sha256:6420"));
        assert!(parse_newest(LARP, larp.asset, false).is_err(), "AMD builds are pre-releases only");
        assert!(!asset_fits("-windows-amd-UPDATE.zip", larp.asset), "a name part must come before the end");
        assert_eq!(larp.exe, "larp.exe");
        assert!(larp.layer_files && !source("revictory").unwrap().layer_files);
        let files = neighbours(larp);
        assert!(files.contains(&PathBuf::from(r"D3D12\D3D12Core.dll")));
        assert_eq!(files.iter().filter(|f| f.starts_with("fidelityfx")).count(), 3);
        assert!(neighbours(source("darner").unwrap()).is_empty());
        assert_eq!(D3D12_PACKAGE_SHA512.len(), 128, "the string continuation keeps no spaces");
        let exe = Path::new(r"C:\x\larp\larp.exe");
        let game = Path::new(r"C:\g\game.exe");
        assert_eq!(larp_args(game, false), ["run", r"C:\g\game.exe", "--console", "series-x", "--execute"]);
        assert_eq!(larp_args(game, true)[3], "series-s");
        let env = larp_env(exe);
        assert_eq!(env[0], ("LARP_FSR_PATH".to_owned(), r"C:\x\larp\fidelityfx".to_owned()));
        assert_eq!(env[1], ("LARP_HOST_MAX_WAVE".to_owned(), "32".to_owned()));
        assert_eq!(env[2], ("LARP_DATA_DIR".to_owned(), r"C:\x\larp\data".to_owned()), "where profiles link the saves");
        assert_eq!(env[3], ("LARP_DISPLAY_MODE".to_owned(), "borderless".to_owned()));
        assert_eq!(env[4], ("LARP_MOUSE_SENS".to_owned(), "6.4".to_owned()));
        assert!(files.contains(&PathBuf::from(SHADER_MARKER)), "the marker sits beside shader-replace, not in it");
    }

    // larpcity/larp's page on 2026-12-07 (shortened): the NVIDIA build is the stable release, the
    // AMD and Linux builds are pre-releases; v1.2.0 dropped "nvidia" from the NVIDIA zip's name.
    const LARP_1112: &str = r#"[
        {"tag_name":"v1.2.4","draft":false,"prerelease":false,"published_at":"2026-12-07T17:31:00Z",
         "assets":[{"name":"larp-v1.2.4-windows-FULL.zip","size":133985603,"digest":"sha256:fedad17e","browser_download_url":"https://x/nv-full.zip"},
           {"name":"larp-v1.2.4-windows-UPDATE.zip","size":18097016,"digest":"sha256:5476a555","browser_download_url":"https://x/nv.zip"}]},
        {"tag_name":"v1.2.4-linux","draft":false,"prerelease":true,"published_at":"2026-12-07T17:31:38Z",
         "assets":[{"name":"larp-v1.2.4-linux-linux-UPDATE.zip","size":18340692,"browser_download_url":"https://x/linux.zip"}]},
        {"tag_name":"v1.2.4-amd","draft":false,"prerelease":true,"published_at":"2026-12-07T17:31:23Z",
         "assets":[{"name":"larp-v1.2.4-amd-windows-amd-FULL.zip","size":134599582,"browser_download_url":"https://x/amd-full.zip"},
           {"name":"larp-v1.2.4-amd-windows-amd-UPDATE.zip","size":18710866,"digest":"sha256:e1285f72","browser_download_url":"https://x/amd.zip"}]},
        {"tag_name":"v1.1.12","draft":false,"prerelease":false,"published_at":"2026-12-06T17:39:50Z",
         "assets":[{"name":"larp-v1.1.12-linux-proton-UPDATE.zip","size":17231348,"digest":"sha256:d639","browser_download_url":"https://x/linux.zip"},
           {"name":"larp-v1.1.12-windows-nvidia-FULL.zip","size":133081458,"digest":"sha256:26ea","browser_download_url":"https://x/nv-full.zip"},
           {"name":"larp-v1.1.12-windows-nvidia-UPDATE.zip","size":17196843,"digest":"sha256:7c3a","browser_download_url":"https://x/nv.zip"}]},
        {"tag_name":"v1.1.12-amd.2","draft":false,"prerelease":true,"published_at":"2026-12-06T19:30:32Z",
         "assets":[{"name":"larp-v1.1.12.2-windows-amd-UPDATE.zip","size":18085253,"digest":"sha256:6e6f","browser_download_url":"https://x/amd.zip"}]}]"#;

    #[test]
    fn auto_takes_the_build_of_the_card_and_a_choice_wins() {
        let larp = source("larp").unwrap();
        let pick = |build, maker| {
            let (asset, _) = asset_for(larp, build, maker);
            parse_newest(LARP_1112, asset, true).unwrap().tag
        };
        assert_eq!(pick(Build::Auto, Some(Maker::Amd)), "v1.2.4-amd");
        assert_eq!(pick(Build::Auto, None), "v1.2.4-amd", "an unknown card keeps the AMD build, as before");
        assert_eq!(pick(Build::Auto, Some(Maker::Nvidia)), "v1.2.4");
        assert_eq!(pick(Build::Auto, Some(Maker::Intel)), "v1.2.4");
        assert_eq!(pick(Build::Nvidia, Some(Maker::Amd)), "v1.2.4", "NVIDIA chosen on an AMD card");
        assert_eq!(pick(Build::Amd, Some(Maker::Nvidia)), "v1.2.4-amd", "AMD chosen on an NVIDIA card");
        assert_eq!(asset_for(larp, Build::Auto, Some(Maker::Intel)).1, Some(Maker::Nvidia));
        let (asset, _) = asset_for(larp, Build::Nvidia, None);
        assert_eq!(parse_newest(LARP_1112, asset, true).unwrap().size, 18097016, "the UPDATE zip, not FULL, AMD or Linux");
        let (asset, _) = asset_for(larp, Build::Amd, None);
        assert_eq!(parse_newest(LARP_1112, asset, true).unwrap().size, 18710866, "the AMD UPDATE zip");
        let amd = source("cnf-amd").unwrap();
        assert_eq!(asset_for(amd, Build::Nvidia, Some(Maker::Nvidia)), (amd.asset, None), "CNF AMD has one build");
        for build in [Build::Auto, Build::Nvidia, Build::Amd] {
            assert_eq!(Build::from_id(build.id()), Some(build));
        }
        assert_eq!(Build::from_id("intel"), None);
    }

    #[test]
    fn run_names_and_notes_come_in_kiras_language() {
        for code in crate::lang::CODES {
            crate::lang::within(code, || {
                for src in &SOURCES {
                    assert!(tr(src.key) != src.key && !tr(src.key).is_empty(), "{} is missing in {code}.json", src.key);
                }
            });
        }
        let de = |stored: &str| crate::lang::within("de", || shown_run(stored));
        assert_eq!(de("Darner (official)"), "Darner (offiziell)");
        assert_eq!(de("CNF AMD"), "LarpCity AMD-optimiert", "the start name stored before");
        assert_eq!(de("CNF AMD optimized"), "LarpCity AMD-optimiert", "PLAY's English name up to 1.4.6");
        assert_eq!(de("LarpCity AMD optimized"), "LarpCity AMD-optimiert", "PLAY's English name");
        assert_eq!(de("someone/larp-fork"), "someone/larp-fork", "an added build keeps its repository");
        assert_eq!(crate::lang::english(|| shown_run("CNF AMD")), "LarpCity AMD optimized", "the same name as on PLAY");
        let larp = source("larp").unwrap();
        let note = crate::lang::within("de", || only_test_note(larp, Some(Maker::Nvidia)));
        assert_eq!(note, "Den NVIDIA-Build von LarpCity gibt es nur als Test-Release: Schalte Test-Releases ein, um ihn zu bekommen.");
        let cnf = source("cnf").unwrap();
        assert!(crate::lang::english(|| only_test_note(cnf, None)).starts_with("CNF Original comes only"));
        let shared = Arc::new(Mutex::new(vec![Status { name: "Darner (official)".into(), ..Status::default() }]));
        assert_eq!(crate::lang::within("de", || shown(&shared))[0].name, "Darner (offiziell)");
        assert_eq!(shared.lock().unwrap()[0].name, "Darner (official)", "the kept list stays English");
    }

    #[test]
    fn test_releases_are_off_by_default_and_never_fall_back_to_the_other_build() {
        let larp = source("larp").unwrap();
        let (amd, picked) = asset_for(larp, Build::Amd, None);
        let off = decide(LARP_1112, amd, Some(false), None);
        assert!(off.release.is_err() && off.only_test && !off.test_releases, "AMD build: test releases only");
        assert_eq!(
            crate::lang::english(|| only_test_note(larp, picked)),
            "LarpCity's AMD build comes only as test releases: turn on Test releases to get it."
        );
        let on = decide(LARP_1112, amd, Some(true), None);
        assert_eq!(on.release.unwrap().tag, "v1.2.4-amd");
        assert!(!on.only_test && !on.learned);
        let (nvidia, _) = asset_for(larp, Build::Nvidia, None);
        assert_eq!(decide(LARP_1112, nvidia, None, None).release.unwrap().tag, "v1.2.4", "stable without the switch");
        // An NVIDIA test release (a name like v1.2.5-rc.1) is offered only with the switch on.
        let rc = LARP_1112.replacen('[', r#"[
            {"tag_name":"v1.2.5-rc.1","draft":false,"prerelease":true,"published_at":"2026-12-08T09:00:00Z",
             "assets":[{"name":"larp-v1.2.5-rc.1-windows-UPDATE.zip","size":18100000,"browser_download_url":"https://x/rc.zip"}]},"#, 1);
        assert_eq!(decide(&rc, nvidia, Some(false), None).release.unwrap().tag, "v1.2.4");
        assert_eq!(decide(&rc, nvidia, Some(true), None).release.unwrap().tag, "v1.2.5-rc.1");
        let darner = decide(DARNER, "darner.exe", None, None);
        assert!(darner.release.is_ok() && !darner.test_releases && !darner.only_test);
        let none = decide(DARNER, "victory.exe", Some(false), None);
        assert!(none.release.is_err() && !none.only_test, "missing everywhere is no test-only case");
    }

    #[test]
    fn an_installed_test_release_turns_the_switch_on_once() {
        let larp = source("larp").unwrap();
        let (amd, _) = asset_for(larp, Build::Auto, Some(Maker::Amd));
        // An installed LarpCity AMD build: listed as a pre-release.
        let listed = decide(LARP_1112, amd, None, Some("v1.1.12-amd.2"));
        assert!(listed.learned && listed.test_releases);
        assert_eq!(listed.release.unwrap().tag, "v1.2.4-amd", "and the update is offered");
        // An older AMD install no longer in the list of 10: the build has only test releases.
        assert!(decide(LARP_1112, amd, None, Some("v1.0.11-amd")).learned);
        // A stable install keeps the switch off; a stored choice is never changed.
        let (nvidia, _) = asset_for(larp, Build::Nvidia, None);
        assert!(!decide(LARP_1112, nvidia, None, Some("v1.1.12")).learned);
        assert!(!decide(LARP_1112, nvidia, None, Some("v1.0.0")).learned, "an unlisted install of a stable build");
        let kept = decide(LARP_1112, amd, Some(false), Some("v1.1.12-amd.2"));
        assert!(!kept.learned && !kept.test_releases && kept.only_test);
        assert!(!decide(DARNER, "darner.exe", None, Some("v2026.12.04.01")).learned);
    }

    #[test]
    fn the_status_carries_the_stored_choices() {
        let mut choices = Choices::default();
        choices.builds.insert("larp".into(), "nvidia".into());
        choices.builds.insert("darner".into(), "bogus".into());
        choices.test_releases.insert("revictory".into(), true);
        let list = shared(&choices);
        let list = list.lock().unwrap();
        let of = |id: &str| list.iter().find(|s| s.id == id).unwrap().clone();
        let (larp, darner, revictory, cnf) = (of("larp"), of("darner"), of("revictory"), of("cnf"));
        assert!(larp.builds && larp.feed && larp.build == Build::Nvidia && larp.auto.is_some());
        assert!(!darner.builds && darner.build == Build::Auto && darner.auto.is_none());
        assert!(revictory.test_releases && !larp.test_releases);
        assert!(!cnf.feed && !cnf.builds, "CNF Original has no feed: no switch");
    }

    // iceboerg00/larp-amd's page on 2026-12-06 (shortened): the full package and a bare larp.exe
    // per release, and a test build as a pre-release.
    const LARP_AMD: &str = r#"[
        {"tag_name":"v2026.12.06-amd-4.5","draft":false,"prerelease":false,"published_at":"2026-12-06T19:49:40Z",
         "assets":[{"name":"larp-amd-fix-4.5.zip","size":126960020,"digest":"sha256:58b219c8e1c6bfff7189a6e9879d1ed5ea542363b9e1d7e1b98ae68b43010053",
           "browser_download_url":"https://github.com/iceboerg00/larp-amd/releases/download/v2026.12.06-amd-4.5/larp-amd-fix-4.5.zip"},
           {"name":"larp.exe","size":14002688,"digest":"sha256:3cf1","browser_download_url":"https://x/larp.exe"}]},
        {"tag_name":"v2026.12.06-amd-4.3-test1","draft":false,"prerelease":true,"published_at":"2026-12-06T02:21:43Z",
         "assets":[{"name":"larp-amd-fix-4.3-test1.zip","size":127221575,"browser_download_url":"https://x/test.zip"}]},
        {"tag_name":"v2026.12.05-amd-fix","draft":false,"prerelease":false,"published_at":"2026-12-05T14:01:22Z",
         "assets":[{"name":"larp-amd-fix-2026.12.05.zip","size":127762918,"browser_download_url":"https://x/old.zip"}]}]"#;

    #[test]
    fn cnf_amd_takes_the_whole_package_of_the_newest_stable_release() {
        let amd = source("cnf-amd").unwrap();
        let r = parse_newest(LARP_AMD, amd.asset, false).unwrap();
        assert_eq!((r.tag.as_str(), r.size), ("v2026.12.06-amd-4.5", 126960020), "the package, not the bare exe");
        assert!(r.digest.unwrap().starts_with("sha256:58b2"));
        assert!(amd.package && !amd.layer_files && amd.exe == r"bin\larp.exe");
        assert!(asset_fits("larp-amd-fix-4.5.zip", amd.asset));
        assert!(!asset_fits("larp.exe", amd.asset) && !asset_fits("larp-amd-.zip", amd.asset));
        // amd-4.6 renamed its package and tag (iceboerg00/larp-amd's page on 2026-12-08, shortened).
        let renamed = LARP_AMD.replacen('[', r#"[
            {"tag_name":"amd-4.6","draft":false,"prerelease":false,"published_at":"2026-12-07T19:55:07Z",
             "assets":[{"name":"larp-amd-4.6.zip","size":127010396,"digest":"sha256:a8f9c2b57d41147a440cc2aa4217c815f78dd9d48d56d27da0259304f5351a1b",
               "browser_download_url":"https://github.com/iceboerg00/larp-amd/releases/download/amd-4.6/larp-amd-4.6.zip"}]},"#, 1);
        let r = parse_newest(&renamed, amd.asset, false).unwrap();
        assert_eq!((r.tag.as_str(), r.size), ("amd-4.6", 127010396), "the renamed package is found");
        assert!(!source("larp").unwrap().package, "LarpCity keeps its program-only install");
        let cnf = source("cnf").unwrap();
        assert!(from_file(cnf) && cnf.package && !from_file(amd), "CNF Original has no feed, only a package file");
        assert!(project_link("https://github.com/iceboerg00/larp-amd"));
        assert!(project_link("https://github.com/larpcity/larp/releases"));
        assert!(!project_link("https://git.gtahub.st/recklessfish/CNF-Larp"), "not the original CNF");
    }

    #[test]
    fn only_larp_named_shaders_get_a_profile() {
        assert_eq!(shader_profile("002e93a6cc2aa355.compute"), Some("cs_6_6"));
        assert_eq!(shader_profile("002e93a6cc2aa355.pixel"), Some("ps_6_6"));
        assert_eq!(shader_profile("002E93A6CC2AA355.compute"), None, "lower-case hex only");
        assert_eq!(shader_profile("README"), None);
        assert_eq!(shader_profile("002e93a6cc2aa355.geometry"), None);
    }

    /// The real path: a source zip unpacked by tar.exe's pattern, compiled by the SDK's dxc.
    #[test]
    fn shaders_are_unpacked_from_a_source_zip_and_compiled() {
        let Some(dxc) = dxc() else {
            eprintln!("no Windows SDK dxc.exe on this PC: compile part not run");
            return;
        };
        let root = std::env::temp_dir().join(format!("kira-launcher-shaders-{}", std::process::id()));
        let src = root.join("larp-v1").join("shaders").join("replace");
        std::fs::create_dir_all(&src).unwrap();
        let hlsl = "RWStructuredBuffer<uint> o : register(u0);\n[numthreads(64, 1, 1)] void main(uint3 t : SV_DispatchThreadID) { o[t.x] = t.x; }\n";
        std::fs::write(src.join("0123456789abcdef.compute.hlsl"), hlsl).unwrap();
        std::fs::write(src.join("0123456789abcdef.compute.views"), "v").unwrap();
        std::fs::write(root.join("larp-v1").join("README.md"), "not a shader").unwrap();
        let tar = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32").join("tar.exe");
        let zip = root.join("source.zip");
        let made = Command::new(tar).arg("-a").arg("-cf").arg(&zip).arg("-C").arg(&root).arg("larp-v1").status().unwrap();
        assert!(made.success());
        let unpacked = root.join("unpacked");
        untar(&zip, &["*/shaders/*"], &unpacked).unwrap();
        assert!(!unpacked.join("larp-v1").join("README.md").exists(), "only the shaders are unpacked");
        let out = root.join("out");
        let shared = shared(&Choices::default());
        compile_all(&shared, 0, &dxc, &unpacked.join("larp-v1").join("shaders").join("replace"), &out).unwrap();
        let dxil = std::fs::read(out.join("0123456789abcdef.compute.dxil")).unwrap();
        assert_eq!(&dxil[..4], b"DXBC", "a DXIL container");
        assert!(out.join("0123456789abcdef.compute.views").is_file());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn darner_runs_the_game_with_its_run_command() {
        let game = Path::new(r"C:\Games\Grand Theft Auto VI\game\game_scarlett_master.exe");
        assert_eq!(
            darner_args(game, false),
            ["run", r"C:\Games\Grand Theft Auto VI\game\game_scarlett_master.exe", "--console", "series-x", "--execute"]
        );
        assert_eq!(darner_args(game, true)[3], "series-s");
        assert!(!darner_args(game, false).iter().any(|a| a == "play" || a.starts_with("--res")), "the old play command is gone");
    }

    #[test]
    fn a_wrong_size_or_no_program_is_refused() {
        let dir = std::env::temp_dir().join(format!("kira-launcher-runtime-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("darner.exe");
        let release = |size| Release { tag: "v1".into(), published: String::new(), url: String::new(), size, digest: None, name: String::new(), sums: Vec::new() };
        std::fs::write(&file, b"MZ\x90\x00").unwrap();
        assert!(check_download(&file, &release(4)).is_ok() && is_program(&file).is_ok());
        assert!(check_download(&file, &release(5)).unwrap_err().contains("bytes"));
        std::fs::write(&file, b"<htm").unwrap();
        assert!(is_program(&file).unwrap_err().contains("not a Windows program"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// larp's UPDATE zip: only `bin\larp.exe` comes out, from any folder depth, other files stay in.
    #[test]
    fn the_program_alone_is_unpacked_from_a_release_zip() {
        let root = std::env::temp_dir().join(format!("kira-launcher-unzip-{}", std::process::id()));
        let bin = root.join("pack").join("Larp").join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("larp.exe"), b"MZlarp").unwrap();
        std::fs::write(root.join("pack").join("Larp").join("configure.cmd"), "echo").unwrap();
        let tar = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32").join("tar.exe");
        let zip = root.join("release.zip");
        let made = Command::new(tar).arg("-a").arg("-cf").arg(&zip).arg("-C").arg(root.join("pack")).arg("Larp").status().unwrap();
        assert!(made.success());
        let to = root.join("larp.exe");
        unzip_program(&zip, "larp.exe", &to).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), b"MZlarp");
        assert!(!root.join("release.unzipped").exists(), "the unpack folder is cleaned up");
        assert!(unzip_program(&zip, "victory.exe", &root.join("v.exe")).unwrap_err().contains("no victory.exe"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    // LarpCity's own site git.larpcity.xyz on 2026-12-10 (`?limit=50`, shortened: 9 of the 13 test
    // releases before v1.3.0 left out). Forgejo gives no digest; test releases carry a SHA256SUMS.txt,
    // the stable v1.3.0 has none.
    const LARP_CITY: &str = r#"[
        {"tag_name":"v1.3.1-arc-rc.3","draft":false,"prerelease":true,"published_at":"2026-12-09T19:49:19Z",
         "assets":[{"name":"SHA256SUMS.txt","size":315,"browser_download_url":"https://l/arc-sums"},
           {"name":"larp-v1.3.1-arc-rc.3-windows-arc-UPDATE.zip","size":19820303,"browser_download_url":"https://l/arc.zip"}]},
        {"tag_name":"v1.3.1-amd-rc.3","draft":false,"prerelease":true,"published_at":"2026-12-09T19:49:17Z",
         "assets":[{"name":"SHA256SUMS.txt","size":315,"browser_download_url":"https://l/amd-sums"},
           {"name":"larp-v1.3.1-amd-rc.3-windows-amd-FULL.zip","size":133589770,"browser_download_url":"https://l/amd-full.zip"},
           {"name":"larp-v1.3.1-amd-rc.3-windows-amd-UPDATE.zip","size":18389440,"browser_download_url":"https://l/amd.zip"}]},
        {"tag_name":"v1.3.1-rc.3","draft":false,"prerelease":true,"published_at":"2026-12-09T19:49:01Z",
         "assets":[{"name":"SHA256SUMS.txt","size":299,"browser_download_url":"https://l/nv-sums"},
           {"name":"larp-v1.3.1-rc.3-windows-UPDATE.zip","size":17889272,"browser_download_url":"https://l/nv.zip"}]},
        {"tag_name":"v1.3.1-rc.3-test1","draft":false,"prerelease":true,"published_at":"2026-12-09T16:05:20Z",
         "assets":[{"name":"SHA256SUMS.txt","size":115,"browser_download_url":"https://l/t1-sums"},
           {"name":"larp-v1.3.1-rc.3-test1-windows-nvidia-UPDATE.zip","size":6900654,"browser_download_url":"https://l/t1.zip"}]},
        {"tag_name":"v1.3.0","draft":false,"prerelease":false,"published_at":"2026-12-09T00:39:33Z",
         "assets":[{"name":"larp-v1.3.0-amd-windows-amd-FULL.zip","size":133425194,"browser_download_url":"https://l/130-amd-full.zip"},
           {"name":"larp-v1.3.0-amd-windows-amd-UPDATE.zip","size":18224564,"browser_download_url":"https://l/130-amd.zip"},
           {"name":"larp-v1.3.0-linux-linux-UPDATE.zip","size":18298467,"browser_download_url":"https://l/130-linux.zip"},
           {"name":"larp-v1.3.0-windows-UPDATE.zip","size":17728411,"browser_download_url":"https://l/130-nv.zip"}]}]"#;

    #[test]
    fn revictorys_own_save_profile_is_read_from_its_launcher_file() {
        assert_eq!(own_profile("exe=x\nsave_profile=Second run \nkbm=1"), Some("Second run".into()));
        assert_eq!(own_profile("save_profile=\nkbm=1"), None);
        assert_eq!(own_profile("save_profile=default"), None);
        assert_eq!(own_profile("kbm=1"), None);
    }

    #[test]
    fn larpcity_comes_from_its_github_repository() {
        let larp = source("larp").unwrap();
        assert!(larp.api.starts_with("https://api.github.com/repos/larpcity/larp/releases"));
        assert!(larp.api.ends_with("per_page=50"), "the stable release sits behind a dozen test releases");
        assert!(larp.page.starts_with("github.com/larpcity/larp/"));
        assert!(LARP_SOURCE.starts_with("https://github.com/larpcity/larp/"), "its shader sources too");
        let urls: Vec<&str> = larp.links.iter().map(|(_, u)| *u).collect();
        assert_eq!(urls, ["https://larpcity.xyz", "https://github.com/larpcity/larp/releases", "https://larpcity.xyz/wiki/"]);
        let old = |u: &str| u.contains("gtahub.st") || u.contains("radicle") || u.contains("git.larpcity.xyz");
        assert!(!old(larp.api) && !old(larp.page) && !urls.iter().any(|u| old(u)), "the mirrors and Forgejo are not asked");
    }

    #[test]
    fn larpcitys_builds_are_found_in_its_own_release_list() {
        let larp = source("larp").unwrap();
        let nv = larp.nvidia_asset.unwrap();
        let amd = parse_newest(LARP_CITY, larp.asset, true).unwrap();
        assert_eq!((amd.tag.as_str(), amd.size), ("v1.3.1-amd-rc.3", 18389440), "the AMD UPDATE zip, not FULL or Arc");
        assert_eq!(amd.sums, ["https://l/amd-sums"], "the sums file of the same release");
        let nvidia = parse_newest(LARP_CITY, nv, true).unwrap();
        assert_eq!(nvidia.tag, "v1.3.1-rc.3", "-windows-arc-UPDATE.zip is not the NVIDIA build");
        let stable_amd = parse_newest(LARP_CITY, larp.asset, false).unwrap();
        assert_eq!(stable_amd.name, "larp-v1.3.0-amd-windows-amd-UPDATE.zip");
        assert!(stable_amd.sums.is_empty());
        let stable_nv = parse_newest(LARP_CITY, nv, false).unwrap();
        assert_eq!((stable_nv.tag.as_str(), stable_nv.size), ("v1.3.0", 17728411), "not the Linux zip");
        assert!(!asset_fits("larp-v1.3.1-rc.3-test1-windows-nvidia-UPDATE.zip", nv), "the old NVIDIA name is no longer asked");
    }

    // LarpCity Neo's release list on git.larpcity.xyz, 2026-12-10 (shortened: neo-t4 to neo-t2 left out).
    const NEO: &str = r#"[
        {"tag_name":"neo-t5","draft":false,"prerelease":false,"published_at":"2026-12-09T21:09:43Z",
         "assets":[{"name":"larpcity-neo-t5-windows-amd-FULL.zip","size":135609027,"browser_download_url":"https://n/t5-amd.zip"},
           {"name":"larpcity-neo-t5-windows-nvidia-FULL.zip","size":135010442,"browser_download_url":"https://n/t5-nv.zip"},
           {"name":"sha256-amd.txt","size":190,"browser_download_url":"https://n/t5-amd-sums"},
           {"name":"sha256.txt","size":193,"browser_download_url":"https://n/t5-sums"}]},
        {"tag_name":"neo-t1","draft":false,"prerelease":false,"published_at":"2026-12-08T20:17:14Z",
         "assets":[{"name":"larpcity-neo-t1-windows-nvidia-FULL.zip","size":132731439,"browser_download_url":"https://n/t1-nv.zip"},
           {"name":"sha256.txt","size":193,"browser_download_url":"https://n/t1-sums"}]}]"#;

    #[test]
    fn larpcity_neo_is_a_whole_package_per_card_from_its_own_site() {
        let neo = source("larp-neo").unwrap();
        assert!(neo.api.starts_with("https://git.larpcity.xyz/api/v1/repos/larpcity/larpcity-neo/releases"));
        assert!(neo.package && !neo.layer_files && neo.exe == r"bin\larp.exe", "the whole package, as CNF AMD's");
        let (amd_asset, amd_maker) = asset_for(neo, Build::Auto, Some(Maker::Amd));
        let (nv_asset, nv_maker) = asset_for(neo, Build::Auto, Some(Maker::Nvidia));
        assert_eq!((amd_maker, nv_maker), (Some(Maker::Amd), Some(Maker::Nvidia)), "Auto takes the card's build");
        let amd = parse_newest(NEO, amd_asset, false).unwrap();
        assert_eq!((amd.tag.as_str(), amd.size), ("neo-t5", 135609027));
        assert_eq!(amd.sums, ["https://n/t5-amd-sums", "https://n/t5-sums"], "both checksum files of the release");
        let nv = parse_newest(NEO, nv_asset, false).unwrap();
        assert_eq!((nv.name.as_str(), nv.url.as_str()), ("larpcity-neo-t5-windows-nvidia-FULL.zip", "https://n/t5-nv.zip"));
        assert!(!asset_fits("larp-v1.3.0-amd-windows-amd-FULL.zip", amd_asset), "never LarpCity's own package");
        let old = |u: &str| u.contains("github.com") || u.contains("gtahub.st");
        assert!(!old(neo.api) && !old(neo.page) && neo.links.iter().all(|(_, u)| !old(u)));
        assert!(project_link("https://git.larpcity.xyz/larpcity/larpcity-neo/releases"));
    }

    #[test]
    fn neos_checksum_comes_from_the_file_that_lists_its_zip() {
        // neo-t5's two files as sent (two spaces, LF); the AMD zip is only in sha256-amd.txt.
        let nvidia = "a2b02ad4a638063cc1c4cf64f66d390b1876a9c8ff938217944cda28d0660c8c  larpcity-neo-t5-windows-nvidia-FULL.zip\n\
                      d6a570f5dd73f8eaddd2562553545c1f935adb84acf8ea041f0304e086da00f2  LarpNeo/bin/larp.exe\n";
        let amd = "5fd86bc89bfa03c4151efff859132ab16c86389a36959fbbb793615f363cf90c  larpcity-neo-t5-windows-amd-FULL.zip\n\
                   d0061a333b42ec842264354329ed152754c59fd12bd666d02947ae60c42b56eb  LarpNeo/bin/larp.exe\n";
        let texts = [nvidia, amd];
        let find = |name: &str| texts.iter().find_map(|t| sum_for(t, name));
        assert_eq!(find("larpcity-neo-t5-windows-amd-FULL.zip").unwrap()[7..15], *"5fd86bc8");
        assert_eq!(find("larpcity-neo-t5-windows-nvidia-FULL.zip").unwrap()[7..15], *"a2b02ad4");
        assert!(SUMS_FILES.contains(&"sha256.txt") && SUMS_FILES.contains(&"sha256-amd.txt"));
    }

    #[test]
    fn a_sums_file_gives_the_checksum_of_exactly_that_file() {
        // As LarpCity sends it: upper-case hex, two spaces, CRLF.
        let text = "EB418AAACE1BD9C9B9ED25CD9A9465422B657FFC5D06D4134A32D69D6D3804A8  larp-v1.3.1-amd-rc.3-windows-amd-FULL.zip\r\n\
                    719B798AB20010E1EBFDEBB7470962D215EE1D2BF15016A155F549CA9CC6519E  larp-v1.3.1-amd-rc.3-windows-amd-UPDATE.zip\r\n";
        assert_eq!(
            sum_for(text, "larp-v1.3.1-amd-rc.3-windows-amd-UPDATE.zip").as_deref(),
            Some("sha256:719b798ab20010e1ebfdebb7470962d215ee1d2bf15016a155f549ca9cc6519e")
        );
        assert_eq!(sum_for(text, "larp-v1.3.1-amd-rc.3-windows-amd-FULL.zip").unwrap()[7..11], *"eb41");
        assert_eq!(sum_for("abc  x.zip\n", "x.zip"), None, "a short or broken line is no checksum");
        assert_eq!(sum_for(&format!("{}  *x.zip\n", "a".repeat(64)), "x.zip").unwrap(), format!("sha256:{}", "a".repeat(64)));
        assert_eq!(sum_for(text, "larp-v1.3.1-amd-rc.3-windows-amd.zip"), None);
    }

    /// Waits until runtime `i` leaves Checking, Downloading and Installing.
    fn settled(shared: &Shared, i: usize) -> Status {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let s = shared.lock().unwrap()[i].clone();
            if !matches!(s.phase, Phase::Checking | Phase::Downloading | Phase::Installing) {
                return s;
            }
        }
    }

    /// The real thing from git.larpcity.xyz, into a test folder (LC1): the AMD test release (checked
    /// against its SHA256SUMS.txt), then the NVIDIA stable release over it (no sums file).
    /// `$env:LOCALAPPDATA='...\target\lc1'; cargo test --release -- --ignored installs_larpcity`
    #[test]
    #[ignore]
    fn installs_larpcity_from_its_own_site() {
        let home = crate::config::kira_home().unwrap();
        let real = PathBuf::from(std::env::var("USERPROFILE").unwrap()).join(r"AppData\Local\kira");
        assert!(!home.to_string_lossy().eq_ignore_ascii_case(&real.to_string_lossy()), "LOCALAPPDATA must be a test folder, not {}", home.display());
        let i = index("larp").unwrap();
        let pass = |build: &str, test: bool| {
            let mut choices = Choices::default();
            choices.builds.insert("larp".into(), build.into());
            choices.test_releases.insert("larp".into(), test);
            let shared = shared(&choices);
            check_runtime(&shared, "larp", &Arc::new(Mutex::new(choices))).unwrap();
            let s = settled(&shared, i);
            let release = s.release.clone().unwrap_or_else(|| panic!("{:?}: {:?}", s.phase, s.note));
            install(&shared, "larp").unwrap();
            let s = settled(&shared, i);
            assert!(matches!(s.phase, Phase::Checked), "{:?}: {:?}", s.phase, s.note);
            let target = dir(source("larp").unwrap()).unwrap();
            assert!(target.join("larp.exe").is_file() && layer_ready(&target), "larp.exe, D3D12, FSR and shaders");
            assert_eq!(installed_tag(source("larp").unwrap()).as_deref(), Some(release.tag.as_str()));
            eprintln!("{build}, test releases {test}: {} ({}), digest {:?}", release.tag, release.name, release.digest);
            release
        };
        let amd = pass("amd", true);
        assert!(amd.digest.is_some_and(|d| d.starts_with("sha256:")), "the test release's sums file gave the checksum");
        let nvidia = pass("nvidia", false);
        assert!(!nvidia.name.contains("-amd-") && nvidia.digest.is_none(), "the stable release, without a checksum");
    }

    /// The real thing (NEO1): LarpCity Neo's AMD package from git.larpcity.xyz into a test folder, checked
    /// against its sha256-amd.txt and swapped in whole, with its start script and options.ini.
    /// `$env:LOCALAPPDATA='...\target\neo1'; cargo test --release -- --ignored installs_larpcity_neo`
    #[test]
    #[ignore]
    fn installs_larpcity_neo_from_its_own_site() {
        let home = crate::config::kira_home().unwrap();
        let real = PathBuf::from(std::env::var("USERPROFILE").unwrap()).join(r"AppData\Local\kira");
        assert!(!home.to_string_lossy().eq_ignore_ascii_case(&real.to_string_lossy()), "LOCALAPPDATA must be a test folder, not {}", home.display());
        let i = index("larp-neo").unwrap();
        let mut choices = Choices::default();
        choices.builds.insert("larp-neo".into(), "amd".into());
        let shared = shared(&choices);
        check_runtime(&shared, "larp-neo", &Arc::new(Mutex::new(choices))).unwrap();
        let s = settled(&shared, i);
        let release = s.release.clone().unwrap_or_else(|| panic!("{:?}: {:?}", s.phase, s.note));
        assert!(release.name.ends_with("-windows-amd-FULL.zip"), "{}", release.name);
        assert!(release.digest.as_deref().is_some_and(|d| d.starts_with("sha256:")), "sha256-amd.txt gave the checksum");
        install(&shared, "larp-neo").unwrap();
        let s = settled(&shared, i);
        assert!(matches!(s.phase, Phase::Checked), "{:?}: {:?}", s.phase, s.note);
        let neo = source("larp-neo").unwrap();
        let target = dir(neo).unwrap();
        for file in [r"bin\larp.exe", r"bin\launch.ps1", "options.ini", "series-x.cmd", "BUILD.txt"] {
            assert!(target.join(file).is_file(), "{file} is in the package");
        }
        assert_eq!(installed_tag(neo).as_deref(), Some(release.tag.as_str()));
        eprintln!("{} ({}), digest {:?}", release.tag, release.name, release.digest);
    }

    #[test]
    fn a_release_without_a_sums_file_stays_as_it_is() {
        let stable = parse_newest(LARP_CITY, "*-windows-amd-UPDATE.zip", false).unwrap();
        assert_eq!(checked(stable.clone()).unwrap(), stable, "LarpCity's stable release has no sums file (allowed)");
        let mut r = parse_newest(LARP_CITY, "*-windows-amd-UPDATE.zip", true).unwrap();
        r.digest = Some("sha256:ab".into()); // a digest of its own is enough, no sums file is read
        assert_eq!(checked(r.clone()).unwrap().digest.as_deref(), Some("sha256:ab"));
        let plain = parse_newest(DARNER, "darner.exe", false).unwrap();
        assert_eq!(checked(plain.clone()).unwrap(), plain, "Darner's releases stay as before");
    }
}
