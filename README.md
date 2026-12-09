# Kira Launcher

A Windows launcher for the community PC runtimes of Grand Theft Auto VI. Kira installs other people's runtime
builds, keeps them up to date, starts the game with the one you choose and checks whether your PC is ready.

Website and download: https://realbritakee.github.io/Kira-Launcher/

Kira holds no game code and no game files. You need your own copy of the game. The runtimes it installs are made
by their own authors (see [CREDITS.md](CREDITS.md)); Kira downloads them from their authors' release pages.
CNF Original has no release page, only a source zip (`src.zip`) in its author's post. Save it and choose it on the
Runtimes page with "Install from file": Kira builds it (installing Rust, the shader compiler and, if missing,
Microsoft's C++ build tools after one click) and installs the result. Settings > Launcher > Build tools removes
Kira's own copies again.

![The Play page](screenshots/play.png)

## What it does

- **Play**: start the game with the runtime you picked, with your save profile.
- **Runtimes**: install, update and remove runtimes. CNF, Darner and ReVIctory are the main ones; other builds
  with releases can be added. Each runtime's settings can be changed in the launcher, with an analysis that
  suggests values for your PC.
- **Watcher**: how far the community projects are, from PortWatch's public data.
- **Stats**: a PC check (graphics card, Resizable BAR, GPU scheduling, memory speed, drive, page file) and live
  PC details.
- **Settings**: game file, save profiles and save library, your own launcher music, updates, folders.

![The Runtimes page](screenshots/runtimes.png)

![The Watcher page](screenshots/watcher.png)

![The Settings page](screenshots/settings.png)

## Install

1. Download `kira-<version>.zip` from the [releases](https://github.com/realBritakee/Kira-Launcher/releases)
   (backup copy: [GTAHub](https://git.gtahub.st/realBritakee/Kira-Launcher/releases)).
2. Unpack it anywhere and start `kira-launcher.exe`.
3. Choose your game file under Settings > Game.

Kira needs Windows 10 or 11 (64-bit) and Microsoft Edge WebView2 (part of Windows 11). It keeps its own data in
`%LOCALAPPDATA%\kira`. The launcher updates itself from the GitHub releases (Settings > Updates) and checks each
download's SHA-256.

## FAQ

**Does Kira change my game files?** No. Runtimes and their settings live in Kira's own folder.

**Who makes the runtimes?** Their authors, not Kira. Report a runtime's bugs to its author; report launcher bugs
here.

**Why does my build from source look plain?** The release download carries the logo and wallpapers; the source
does not. A build from source shows a dark background and a simple window icon. Everything else is the same.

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
