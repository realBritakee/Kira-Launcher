//! The PLAY page's own music: a file the player picks, copied to
//! `%LOCALAPPDATA%\kira\sound\` (one file, its name kept). Kira ships no music:
//! without a chosen file the page stays quiet.

use std::path::{Path, PathBuf};

/// Kinds WebView2 plays.
pub const KINDS: [&str; 6] = ["mp3", "m4a", "aac", "ogg", "wav", "flac"];

fn dir() -> Option<PathBuf> {
    Some(crate::config::kira_home()?.join("sound"))
}

fn playable(path: &Path) -> bool {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    path.is_file() && KINDS.contains(&ext.as_str())
}

/// The chosen music file, when there is one.
pub fn own() -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir()?).ok()?;
    entries.flatten().map(|e| e.path()).find(|p| playable(p))
}

/// Removes the chosen music; the page is quiet again.
pub fn clear() -> Result<(), String> {
    let Some(file) = own() else { return Ok(()) };
    std::fs::remove_file(&file).map_err(|e| format!("Could not remove {}: {e}", file.display()))
}

/// Copies `from` as the new music and returns its name.
pub fn choose(from: &Path) -> Result<String, String> {
    if !playable(from) {
        return Err(format!("{} is not a music file Kira can play ({}).", from.display(), KINDS.join(", ")));
    }
    let dir = dir().ok_or("LOCALAPPDATA is not set.")?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    clear()?;
    let name = from.file_name().ok_or("The file has no name.")?;
    std::fs::copy(from, dir.join(name)).map_err(|e| format!("Could not copy the music: {e}"))?;
    Ok(name.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_kinds_play() {
        let dir = std::env::temp_dir().join("kira-sound-test");
        std::fs::create_dir_all(&dir).unwrap();
        let song = dir.join("Song.MP3");
        let text = dir.join("notes.txt");
        std::fs::write(&song, b"x").unwrap();
        std::fs::write(&text, b"x").unwrap();
        assert!(playable(&song));
        assert!(!playable(&text));
        assert!(!playable(&dir.join("missing.mp3")));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
