//! Whether this computer is a slow one, and what the app then does lighter:
//! animations start switched off (Settings can turn each back on) and the
//! sticker cache is smaller.
#![deny(clippy::indexing_slicing)]

use crate::settings::AppearancePrefs;
use std::sync::OnceLock;

const GIB: u64 = 1 << 30;
/// "8 GB" machines report a little under 8 GiB and are not slow; "4 GB" and
/// "6 GB" ones are.
const SLOW_MEMORY: u64 = 6 * GIB;
const SLOW_THREADS: usize = 4;

/// Whether this is a slow computer, looked up once.
pub fn detected() -> bool {
    static SLOW: OnceLock<bool> = OnceLock::new();
    *SLOW.get_or_init(|| {
        let threads = std::thread::available_parallelism().ok().map(usize::from);
        is_slow(physical_memory(), threads)
    })
}

/// A figure the system does not give says nothing.
fn is_slow(memory: Option<u64>, threads: Option<usize>) -> bool {
    memory.is_some_and(|bytes| bytes <= SLOW_MEMORY)
        || threads.is_some_and(|count| count <= SLOW_THREADS)
}

/// Turn the animations off once on a slow computer. The prefs remember that
/// it happened, so an animation switched back on stays on.
pub fn apply_once(prefs: &mut AppearancePrefs, slow: bool) {
    if prefs.low_end_checked {
        return;
    }
    prefs.low_end_checked = true;
    if slow {
        prefs.power_saving = crate::power_saving::ALL_BITS;
    }
}

/// A memory budget for this computer: half on a slow one.
pub fn budget(bytes: usize) -> usize {
    if detected() { bytes / 2 } else { bytes }
}

#[cfg(windows)]
#[allow(unsafe_code, reason = "GlobalMemoryStatusEx fills a plain C struct")]
fn physical_memory() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: MEMORYSTATUSEX is plain integers, for which zero is valid.
    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = u32::try_from(std::mem::size_of::<MEMORYSTATUSEX>()).ok()?;
    // SAFETY: `status` is writable and `dwLength` holds its size.
    let filled = unsafe { GlobalMemoryStatusEx(&mut status) };
    (filled != 0).then_some(status.ullTotalPhys)
}

#[cfg(not(windows))]
fn physical_memory() -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn little_memory_or_few_threads_is_slow() {
        assert!(is_slow(Some(4 * GIB), Some(8)));
        assert!(is_slow(Some(16 * GIB), Some(2)));
        assert!(!is_slow(Some(8 * GIB - (300 << 20)), Some(8)));
        assert!(!is_slow(None, None));
    }

    #[test]
    fn animations_go_off_once_and_a_later_choice_stays() {
        let mut prefs = AppearancePrefs::default();
        apply_once(&mut prefs, true);
        assert_eq!(prefs.power_saving, crate::power_saving::ALL_BITS);
        prefs.power_saving = 0;
        apply_once(&mut prefs, true);
        assert_eq!(prefs.power_saving, 0);
    }

    #[test]
    fn a_fast_computer_keeps_its_animations() {
        let mut prefs = AppearancePrefs::default();
        apply_once(&mut prefs, false);
        assert_eq!(prefs.power_saving, 0);
    }

    #[cfg(windows)]
    #[test]
    fn windows_reports_its_memory() {
        assert!(physical_memory().is_some_and(|bytes| bytes > GIB / 2));
    }
}
