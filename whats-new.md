# 1.4.1

## Move Kira's data to another drive, a community link

- Kira's data folder can live on another drive. Settings > Folders and the Runtime step of the setup window show where Kira keeps its runtimes, profiles, logs and lists. "Change" asks for a folder, tells you what will be moved and how much space it needs, and moves everything while a bar shows the progress. Every file is checked before the old copy is removed, and a failed move leaves your data where it was. "Use Kira's folder" moves it back.
- The move waits while a game, an install or build, an update or a VISE change is running, and Kira says so.
- Kira itself, its update files and the small `launcher.json` stay in `%LOCALAPPDATA%\kira`; that file remembers where the rest is.
- LarpCity installs from its GitHub repository again (github.com/larpcity/larp). Its own site now puts a Cloudflare check in front of the source download that LarpCity's shaders need, so Install stopped with "The site refused the download". Each file's checksum from GitHub is checked.
- A download that the site refuses for a moment (error 403 or 429, as seen on the LarpCity card) is tried again twice, after 4 and 12 seconds, before Kira shows "The site refused the download for now".
- A link to the Kira Games community on Fluxer in the README and in the footer of the website.
