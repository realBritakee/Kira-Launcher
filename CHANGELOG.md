# Changelog

All notable changes to the Kira Launcher. Newest first.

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
