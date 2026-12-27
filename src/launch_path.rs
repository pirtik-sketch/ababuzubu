//! The file the system should start: autostart, `tg://` links and "Send to".
//!
//! The one-file build unpacks the program under the user's local app data
//! and starts it from there; that folder changes with every version. The
//! starter names its own file in `ABABUZUBU_LAUNCHER`.
#![deny(clippy::indexing_slicing)]

use std::path::PathBuf;

pub const LAUNCHER_ENV: &str = "ABABUZUBU_LAUNCHER";

/// The one-file starter if it started this process and is still there, else
/// the running executable.
pub fn get() -> std::io::Result<PathBuf> {
    match choose(std::env::var_os(LAUNCHER_ENV).map(PathBuf::from)) {
        Some(path) => Ok(path),
        None => std::env::current_exe(),
    }
}

fn choose(launcher: Option<PathBuf>) -> Option<PathBuf> {
    launcher.filter(|path| path.is_absolute() && path.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_or_relative_starter_is_ignored() {
        assert_eq!(choose(None), None);
        assert_eq!(choose(Some("Ababuzubu.exe".into())), None);
        assert_eq!(
            choose(Some(std::env::temp_dir().join("no-such-starter"))),
            None
        );
        let exe = std::env::current_exe().unwrap();
        assert_eq!(choose(Some(exe.clone())), Some(exe));
    }
}
