# Kira Launcher

A Windows launcher for the community PC runtimes of Grand Theft Auto VI. Kira installs other people's runtime
builds, keeps them up to date, starts the game with the one you choose and checks whether your PC is ready.

Website and download: https://realbritakee.github.io/Kira-Launcher/ · What comes next: [ROADMAP.md](ROADMAP.md) ·
Community: [Kira Games on Fluxer](https://fluxer.gg/oAMTSUhJ)

Kira holds no game code and no game files. You need your own copy of the game. The runtimes it installs are made
by their own authors (see [CREDITS.md](CREDITS.md)); Kira downloads them from their authors' release pages.
CNF Original has no release page, only a source zip (`src.zip`) in its author's post. Save it and choose it on the
Runtimes page with "Install from file": Kira builds it (installing Rust, the shader compiler and, if missing,
Microsoft's C++ build tools after one click) and installs the result. Settings > Launcher > Build tools removes
Kira's own copies again.

![The Play page](screenshots/play.png)

## What it does

- **Setup**: on the first start a short setup finds the game on your drives, checks your PC, suggests and
  installs a runtime, and sets the main options. Settings > Launcher > "Run setup again" opens it later.
- **Play**: start the game with the runtime you picked, with your save profile.
- **Runtimes**: install, update and remove runtimes. CNF, Darner and ReVIctory are the main ones; other builds
  with releases can be added from the Watcher or from a [GitHub link](#add-from-a-github-link), or any runtime zip
  installed ([how](#runtime-zip-layout)). Each runtime's settings can be changed in the launcher, with an
  analysis that suggests values for your PC.
- **Keys**: change a runtime's keys and mouse buttons by pressing them, in its settings. Kira writes into the
  runtime's own key file.
- **Watcher**: how far the community projects are, from PortWatch's public data.
- **Stats**: playtime per build, a PC check (graphics card, Resizable BAR, GPU scheduling, memory speed, drive,
  page file) and live PC details. With "Measure fps" on (Settings, off by default), each session also shows average
  fps and 1 % low, measured with Intel's PresentMon after one download and one Windows permission.
- **Settings**: game file, save profiles and save library, your own launcher music, updates, folders.

![The Runtimes page](screenshots/runtimes.png)

![The Watcher page, PortWatch tab](screenshots/watcher.png)

![The Watcher page, BuildWatch tab](screenshots/buildwatch.png)

![The settings page of a build](screenshots/settings.png)

![The Stats page with the PC details](screenshots/stats.png)

![The Crash page with an exit code looked up](screenshots/crash.png)

## Install

1. Download `kira-<version>.zip` from the [releases](https://github.com/realBritakee/Kira-Launcher/releases)
   (backup copy: [GTAHub](https://git.gtahub.st/realBritakee/Kira-Launcher/releases)).
2. Unpack it anywhere and start `kira-launcher.exe`.
3. The setup window opens: choose your game copy, install the suggested runtime, and click Done.

Kira needs Windows 10 or 11 (64-bit) and Microsoft Edge WebView2 (part of Windows 11). It keeps its own data in
`%LOCALAPPDATA%\kira`. The launcher updates itself from the GitHub releases (Settings > Updates) and checks each
download's SHA-256.

## FAQ

**Does Kira change my game files?** No. Runtimes and their settings live in Kira's own folder.

**Who makes the runtimes?** Their authors, not Kira. Report a runtime's bugs to its author; report launcher bugs
here.

**Why does my build from source look plain?** The release download carries the logo and wallpapers; the source
does not. A build from source shows a dark background and a simple window icon. Everything else is the same.

## Add from a GitHub link

On the Runtimes page, **Add from GitHub link** takes `github.com/owner/name` (or `owner/name`) for a build no list
names. GitHub only.

- The repository has a release with a Windows file: Kira installs it like a build from the Watcher.
- It has none and is a larp fork: Kira can build it from source. It warns first, then downloads the newest commit of
  the default branch and builds it with the tools it also uses for CNF Original. The first build takes 5-15 minutes
  and several GB of free space. "Check for updates" looks for newer commits, and Kira asks again when the build
  scripts changed.
- Anything else is refused with the reason.

It is someone else's program that Kira has not checked. It runs on your PC while it is built and while you play;
Windows Defender scans the result, which does not replace a review of the code.

## Runtime zip layout

On the Runtimes page, **Install from zip** installs a finished runtime from any zip file. Kira shows what it
found and says the program is someone else's and unchecked before it installs anything. Windows Defender scans
the files first.

Nothing has to be added to the zip. Kira takes the name and version from the file name (`MyRuntime-1.2.zip`), finds
the program, and uses the package's own start script (`play.cmd` or similar) when it has one. Such a script runs in
its own window, so you can answer its questions. A newer zip with the same name updates the runtime.

Runtime makers can add a file named `kira-runtime.json` at the zip's top, or in the one folder at its top, to set
these things themselves:

```json
{
  "format": 1,
  "id": "my-runtime",
  "name": "My runtime",
  "version": "1.2.0",
  "program": "bin/my.exe",
  "start": "\"bin\\my.exe\" run \"{game}\" --console {console} --execute",
  "own_launcher": false
}
```

- `format`: always `1`.
- `id`: 3 to 40 characters, `a-z`, `0-9` and `-`. Kira's runtime id is `zip-` plus this id; the same id again updates it.
- `name` and `version`: shown on the card. A zip with the same id and a lower version asks before it replaces
  the installed one.
- `program`: an `.exe` inside the zip, relative to the manifest's folder.
- `start` (optional): the start command, as for a build added from the Watcher. `{game}` is the game's program,
  `{game_dir}` its folder and `{console}` is `series-x` or `series-s`. Without it Kira suggests one the first time.
- `own_launcher` (optional): `true` when the program opens its own launcher, so Play opens that instead.

An update keeps the start command the player saved and the files the runtime made itself (settings, caches).

## Roadmap

What is planned next, later and as ideas is in [ROADMAP.md](ROADMAP.md), also on the
[website](https://realbritakee.github.io/Kira-Launcher/roadmap.html) and in the launcher under Settings > Updates >
"What's new" > Roadmap. Finished features move to the [changelog](CHANGELOG.md).

## Build from source

Needs [Rust](https://rustup.rs) (the version in `rust-toolchain.toml` is fetched on its own) and Visual Studio's
C++ build tools.

```powershell
cargo build --release
```

The program is `target\release\kira-launcher.exe`.

## Tests

```powershell
cargo test --release
cargo clippy --all-targets -- -D warnings
```

## License

GPL-3.0-or-later, see [LICENSE](LICENSE). The fonts are under the SIL Open Font License (`ui\fonts\`).
