# Changelog

All notable changes to the Kira Launcher. Newest first.

## Unreleased

- New "Servers" page: the public servers of AmericasM, a multiplayer program of its own, with players, tags and a
  search. "Join" opens the installed AmericasM on that server; Kira does not download it.

## 1.4.8 - Shared save profiles and settings for Darner

- Darner and ReVIctory now use the same save profiles as LarpCity and CNF. At the first start their own saves become
  profiles of their own ("Darner saves", "ReVIctory saves"); nothing is deleted. Play time counts per profile.
- When ReVIctory's own launcher uses a save profile other than Default, Kira says that its own choice does not apply.
- Darner has a settings page with the rows of its `settings.ini`, kept per save profile. A value saved by its F1 menu
  is tagged "F1 menu" and wins. "Analyze for this PC" stays a CNF-only button.
- Darner and ReVIctory show their icons before they are installed.
- "LarpCity AMD optimized" shows the LarpCity logo instead of letters.
- Fixed: the tiles and buttons of the small sidebar sit in its middle.

## 1.4.7 - Fluxer and Ko-fi buttons, tidier Runtimes page

- "Join Fluxer" and "Support Kira" (Ko-fi) buttons at the bottom of the sidebar; in the small sidebar they are icons.
- Darner and ReVIctory have their own headings on the Runtimes page; the "Other runtimes" category is gone.
- The LarpCity fork for Radeon cards is now called "LarpCity AMD optimized" (before: "CNF AMD optimized"). Play time
  and crash entries from before show the new name.
- Fixed: LarpCity showed the same link twice on its Watcher card. LarpCity releases on GitHub again, so there is one
  "GitHub" button.
- In small windows the sidebar's list is tighter and scrolls when many builds are added.

## 1.4.6 - Install any runtime from a zip

- "Install from zip" takes any zip; a `kira-runtime.json` inside it is no longer required. Without one, Kira takes
  the name and version from the file name, finds the program and the package's start script (`play.cmd` or similar),
  shows them and asks before it installs. Windows Defender scans the files first.
- A runtime installed this way runs its start script in its own window, so you can answer its questions. When the
  package reads the game's folder from `game-dir.txt`, Kira writes it.
- A newer zip with the same name updates the runtime.
- Darner and ReVIctory cards have a "Releases" button; builds you added from GitHub have a "GitHub" button.
- Fixed: pages no longer scroll through behind the menu at the top.

## 1.4.5 - Change your keys in Kira

- A runtime's settings have a "Keys" section: click a key and press the new one (keyboard, mouse buttons, and the
  wheel where the runtime reads it), remove it or add another. A key used twice is marked, "Undo last save" takes a
  change back, and nothing is written while the game runs.
- For CNF, CNF AMD, Darner, LarpCity, LarpCity Neo and ReVIctory, and for added builds with a `bindings.ini` or
  `controls.ini` (VODKA, ReVictory-RDNA3 and others). Only the changed lines of the runtime's own file are rewritten.
- Mouse sensitivity and "invert up and down" are there too, where the runtime has them.
- In LarpCity, a changed key sets its profile to "custom", so its Classic PC preset does not take the change back.

## 1.4.4 - Runtimes from a GitHub link

- Runtimes page: "Add from GitHub link" takes a repository's address. With a Windows release it installs like a
  build from the Watcher.
- A larp fork without a release can be built from source: one warning, then Kira downloads the newest commit, builds
  it and adds it. "Check for updates" looks for newer commits and asks again when the build scripts changed.
- A build with its own launcher shows its "own launcher" button right after the install, not only after a restart.
- The PLAY page of an added build says it came from GitHub.

## 1.4.3 - Fps per session, runtimes from a zip, safer Watcher cards

- "Measure fps" (off until chosen; Settings or the setup window): Stats > Playtime shows average fps and 1 % low per
  session and per build, kept apart by frame generation. Only frames that reached the screen count, generated ones
  included. Kira downloads Intel's PresentMon 2.6.1 (MIT, checksum checked) with a button, and one Windows prompt
  adds your account to "Performance Log Users" (sign out and in once; "Remove permission" takes it back). Only the
  two numbers are kept; the recording is deleted after the game ends.
- Runtimes page: "Install from zip" installs a finished zip with a `kira-runtime.json` (layout in the README):
  one question, a Defender scan, then a card with start command, update and remove.
- Added builds: known start commands for ReVIve, DarlingLucia and kilo-nvidia, a better guess for others, and a
  message with the program's own output when a start command does not fit.
- A Watcher card whose repository has no Windows file says "No download on GitHub" and Install is off.
- A build PortWatch lists as taken offline shows a red note with the notice and cannot be installed; an installed one
  keeps working.
- A second plugin loader next to VISE is named on the CNF card, the Mods page and PLAY.

## 1.4.2 - Darner starts again, playtime counts only the game

- Darner (official) is started with `run <game> --console series-x|series-s --execute`: its new base has no `play`
  command, `--res`, `--dlss` or `--set` any more (PLAY ended with "unrecognized subcommand 'play'"). Its picture
  settings are in its F1 menu in the game, so the Preset field is hidden for Darner and its PLAY page shows the
  Console selection.
- A build with its own launcher (vodka) counts only the time its game program runs, not the time the launcher is
  open: the session starts when the game appears and ends when it is gone. Menu time and a game under one minute
  add nothing.

## 1.4.1 - Move Kira's data to another drive, a community link

- Kira's data folder (runtimes, profiles, logs, lists) can live on another drive: Settings > Folders and the
  Runtime step of the setup window show it with "Change" and "Use Kira's folder". The move shows its plan and the
  space needed, copies with a progress bar, checks every file, switches, then removes the old copy; a failed move
  leaves the data where it was. It waits while a game, an install or build, an update or a VISE change runs.
- Kira itself, its update files and `launcher.json` stay in `%LOCALAPPDATA%\kira`; `launcher.json` holds the pointer.
- LarpCity is read from github.com/larpcity/larp again (releases, files with their SHA-256, shader sources): its own
  Forgejo site now answers the source download with a Cloudflare check (403), which stopped Install.
- A runtime download or checksum file that the site refuses for a moment (403 or 429) is tried again twice, after
  4 and 12 seconds, before the "site refused" message shows.
- Link to the Kira Games community on Fluxer in the README and in the website footer.

## 1.4.0 - Eleven languages, right-click menus, a new Runtimes page, builds with their own launcher

- Kira and its website speak English, German, Spanish, French, Portuguese (Brazil and Portugal), Polish, Turkish,
  Russian, Ukrainian and Simplified Chinese. Chosen in the setup window or Settings > Launcher > Language; the
  website follows the browser on the first visit and keeps the choice. Translations are made by AI, corrections
  are welcome as an issue. Roadmap, release notes and the demo stay in English. Longer texts wrap at the smallest
  window size.
- Own right-click menus instead of the browser's: sidebar entries, the PLAY background, cards on Runtimes,
  Watcher and Mods, and the log panel. Selected text keeps the normal copy menu.
- Runtimes page: one card per runtime with Search, Filter and Style (large tiles or compact rows), remembered.
- Added builds with their own `<name>-launcher.exe` (or a tick on the card): Play opens that launcher; Console and
  Preset are hidden, Version and Save profile stay.
- "Install VISE" aligned right on the CNF card.

## 1.3.3 - German everywhere, What's new opens once, a DxDiag file for PortWatch Lab, a Refresh button

- Every text Kira makes follows the chosen language (English or German): errors, file dialogs, PC check and PC
  details, crash explanations, CNF settings rows and advice, tray menu, window titles, number formats. The other
  languages follow in 1.4.0.
- "What's new" opens once at the first start after an update (not after a fresh install; closing it counts as
  seen). Switch "Show What's new after an update" in Settings > Updates, on by default.
- Stats > PC details: "Save as DxDiag.txt" writes the short System Information and Display Devices file that
  PortWatch Lab > My PC reads; no machine name or ID in it, nothing is started.
- Watcher: "Refresh" (once per 30 s per list) and links to PortWatch and BuildWatch; kept copies of the lists are
  replaced with a retry; a refused download says so.
- LarpCity's own logo for LarpCity and LarpCity Neo in the sidebar, on their cards and on PLAY.

## 1.3.2 - LarpCity from its own site, LarpCity Neo and German

- LarpCity installs and updates only from git.larpcity.xyz (its GitHub account was suspended); a checksum file
  that a release carries must list the file. Card and Watcher links point there.
- LarpCity has its own sidebar entry (LarpCity, LarpCity Neo, AMD optimized); CNF keeps CNF Original. Saved
  choices, saves and playtime are unchanged.
- LarpCity Neo (experimental C++ rewrite by the LarpCity team): installed as a whole NVIDIA or AMD package from
  git.larpcity.xyz, checked against its sha256.txt / sha256-amd.txt, started as its own series-x.cmd /
  series-s.cmd do, with the save profiles; marked Experimental.
- English and German for every page and window, chosen in the setup window or Settings > Launcher (the first
  start follows Windows). Errors, PC check rows, crash explanations and the tray menu stay English until 1.4.0.
- PLAY's "Updates" row: PortWatch's news and Kira's releases together, newest first.
- "Work in progress" note on Mods, Watcher, Stats and Crash.

## 1.3.1 - Every window looks like Kira

- The "What's new" window and the small console while playing have Kira's own title bar (drag, minimise,
  close) instead of the Windows frame, like the main and setup windows.

## 1.3.0 - A setup window for new players, and the roadmap

- Setup window on the first start (and whenever the game file is missing), one step per screen with Back and
  Next: Game (Kira searches your drives and lists every copy with its version; or choose its folder or exe),
  Your PC (graphics card, memory, driver and the suggested runtime), Runtime (install it with a progress bar,
  or choose another), Options (hide Kira while playing, small console, playtime, mods). Settings > Launcher >
  "Run setup again" opens it any time.
- Roadmap: a "Roadmap" tab in the "What's new" window, a page on the website and ROADMAP.md.
- Watcher: one Search field filters the Lab list, Projects and BuildWatch.
- A build added from the Watcher takes Kira's guessed start command when none is saved.
- Card buttons wrap on narrow windows.
- The published source builds again (1.2.0's lacked whats-new.md).

## 1.2.0 - Mods, playtime, a crash page and a quieter launcher while you play

- VISE mod loader on the CNF Original and CNF AMD cards: install, update and remove it from its own GitHub
  release (checked against its checksums), turn mods off and on, open its Plugins, Scripts and Mods folders. An
  update of CNF or VISE keeps your plugins, scripts, mods and VISE settings. PLAY shows VISE's state, and
  "Without mods" starts the game once without it.
- Mods page: Kira's own list of mods per build, with install, update, turn off/on and remove (Kira asks first;
  it removes only files it wrote and puts replaced files back). Files in the mod folders that Kira did not
  install are listed too. The list is empty for now.
- Playtime per build and per save profile on PLAY, the save profiles and Stats (sessions under a minute are
  skipped); Settings > Launcher > "Count playtime" turns it off.
- Crash page: a run that ends with an error code is written down; the page explains known codes, lists common
  problems with a button to the page that fixes them, and copies an error report without your user name.
- Settings > Updates > "What's new" opens a window with the notes of the last 10 releases.
- Settings > Launcher > "Hide Kira while the game runs" (off by default): Kira goes to a tray icon after a start
  and comes back when the game ends; the tray menu has Show Kira, Show console, Stop the game and Quit Kira.
- Settings > Launcher > "Show a small console while playing" (off by default): a small window with the run's
  lines that closes a few seconds after the game ends.
- LarpCity: when its GitHub release list has no release of your build (empty at the moment), Kira takes it from
  LarpCity's GTAHub mirror and checks it against the release's SHA256SUMS.txt (test releases: turn on Test
  releases on its card).
- An added build's run is named by its repository in the status line, the crash list and the error report.

## 1.1.0 - CNF Original built by Kira

- CNF Original has no release page, only a source zip (`src.zip`) in its author's post. Save it, choose it on the
  Runtimes page with "Install from file", and Kira builds the game files from it and installs them (about 2
  minutes with the tools below, longer the first time). A package zip made earlier still installs.
- Kira checks the build tools first: Rust, Microsoft's C++ build tools with a Windows SDK, and the shader
  compiler dxc. A missing one is listed with its size and source; nothing is installed until you click OK.
  Rust and dxc go into Kira's own folder; Microsoft's installer asks for administrator rights and for you to
  accept its licence.
- If the source zip holds build scripts Kira has not read before, Kira names them and builds only after you
  confirm. Only build a zip that comes from the author's own post.
- Settings > Launcher > Build tools shows how much space Kira's own build tools use and removes them again
  (Microsoft's C++ tools and a Rust you installed yourself stay).
- CNF Original is built for NVIDIA cards; on Radeon cards use CNF AMD optimized.

## 1.0.0 - installer and website

- Each release now has two downloads: the setup `kira-setup-<version>.exe` and the portable `kira-<version>.zip`.
  The setup installs for your Windows user only (no administrator prompt) into `%LOCALAPPDATA%\kira\app`, adds a
  Start menu entry, an optional desktop entry and an entry in Windows "Apps"; uninstalling asks whether to keep
  your runtimes, settings and save profiles (default: keep).
- After a launcher update, the "Apps" entry shows the new version.
- LarpCity keeps its settings and saves in its own folder, so the settings page and save profiles now apply to
  it (before, LarpCity used `%LOCALAPPDATA%\larp\data`). Its old settings are copied over once, and its old
  saves into a new profile "LarpCity saves"; the old folder is left as it was.
- The launcher writes `%LOCALAPPDATA%\kira\logs\launcher.log`: start, normal end and any crash with its place
  in the code. Attach it to a bug report when Kira closes by itself.
- Website: https://realbritakee.github.io/Kira-Launcher/ with a download page (both files with size and SHA-256)
  and a demo of the launcher you can click through in the browser.
- GitHub: issue forms for bugs and ideas, Discussions for questions, a build check on every push.

## 0.7.1 - updates from GitHub

- The launcher reads its updates from github.com/realBritakee/Kira-Launcher and checks each download's SHA-256.
  GTAHub keeps a backup copy of the source and the releases.

## 0.7.0 - first public source

- Play page: start the game with the chosen runtime and save profile, with a wallpaper slideshow (release
  download only) and your own music.
- Runtimes page: CNF (Original, LarpCity and a Radeon fork), Darner and ReVIctory; install, update and remove;
  "Test releases" and a card-maker build choice where a runtime has them; other builds with releases can be added.
- Runtime settings with an analysis for this PC; save profiles that keep their settings; a save library.
- Watcher page: the community projects' progress from PortWatch's public data.
- Stats page: PC check and live PC details, read by the launcher itself.
- Updates from this repository's releases, without a sign-in; release lists are kept 15 minutes so GitHub's
  hourly limit for runtimes on GitHub is rarely reached, and a used-up limit is named with its end time.
