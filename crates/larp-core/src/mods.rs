//! What the mod loader did this run, and the lists of mods the user switched off.
//!
//! `apps/larp` loads `.dll` / `.asi` files from the `mods\` folders and [`record`]s each outcome
//! here; the settings menu (`larp-hle`) reads [`snapshot`] and calls [`toggle`]. A mod is switched
//! off by a line with its file name in `disabled.txt` beside it (`#` or `;` start a comment); the
//! change takes effect at the next start, because a loaded library is never unloaded.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

/// The name of the disabled list, inside each mods folder.
pub const DISABLED_FILE: &str = "disabled.txt";

/// What happened to a mod at this start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Loaded,
    /// `LoadLibraryW` failed with this Win32 error.
    Failed(u32),
    /// Listed in `disabled.txt`, so not loaded.
    Disabled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The file name, e.g. `trainer.dll`.
    pub name: String,
    /// The mods folder it was found in; `None` for a mod that has no disabled list (MFG Unlocker).
    pub dir: Option<PathBuf>,
    pub status: Status,
    /// Whether the disabled list has it now, which is what the next start does.
    pub disabled_next: bool,
}

static REGISTRY: Mutex<Vec<Entry>> = Mutex::new(Vec::new());

fn registry() -> MutexGuard<'static, Vec<Entry>> {
    REGISTRY.lock().unwrap_or_else(|e| e.into_inner())
}

/// Notes the outcome for the mod `name` found in `dir`.
pub fn record(name: &str, dir: Option<&Path>, status: Status) {
    registry().push(Entry {
        name: name.to_owned(),
        dir: dir.map(Path::to_path_buf),
        status,
        disabled_next: status == Status::Disabled,
    });
}

/// Every mod seen this run, in load order.
pub fn snapshot() -> Vec<Entry> {
    registry().clone()
}

/// The file names (lower case) a disabled list names.
pub fn parse_disabled(text: &str) -> HashSet<String> {
    text.trim_start_matches('\u{FEFF}')
        .lines()
        .map(|l| l.split(['#', ';']).next().unwrap_or("").trim())
        .filter(|l| !l.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

/// The names in `dir`'s disabled list; empty if there is none.
pub fn read_disabled(dir: &Path) -> HashSet<String> {
    std::fs::read_to_string(dir.join(DISABLED_FILE))
        .map_or_else(|_| HashSet::new(), |t| parse_disabled(&t))
}

/// `text` with `name` listed (`disabled`) or not, every other line, comment included, kept.
pub fn with_disabled(text: &str, name: &str, disabled: bool) -> String {
    let named = |l: &str| {
        let key = l.split(['#', ';']).next().unwrap_or("").trim();
        key.trim_start_matches('\u{FEFF}')
            .eq_ignore_ascii_case(name)
    };
    let mut lines: Vec<&str> = text.lines().filter(|l| !named(l)).collect();
    if disabled {
        lines.push(name);
    }
    let mut out = lines.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

/// Flips entry `index` in the disabled list on disk and in the registry; returns whether it is
/// disabled now. `Ok(None)` if the entry does not exist or has no list.
pub fn toggle(index: usize) -> std::io::Result<Option<bool>> {
    let mut reg = registry();
    let Some(entry) = reg.get_mut(index) else {
        return Ok(None);
    };
    let Some(dir) = entry.dir.clone() else {
        return Ok(None);
    };
    let path = dir.join(DISABLED_FILE);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let disabled = !entry.disabled_next;
    std::fs::write(&path, with_disabled(&text, &entry.name, disabled))?;
    entry.disabled_next = disabled;
    Ok(Some(disabled))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_skips_comments_blanks_bom_and_case() {
        let set = parse_disabled("\u{FEFF}# off\r\nTrainer.DLL ; why\n\n  b.asi  \n;c.dll\n");
        assert_eq!(
            set,
            HashSet::from(["trainer.dll".to_owned(), "b.asi".to_owned()])
        );
    }

    #[test]
    fn with_disabled_adds_removes_and_keeps_other_lines() {
        let text = "# mine\na.dll\nb.asi\n";
        let added = with_disabled(text, "C.dll", true);
        assert_eq!(added, "# mine\na.dll\nb.asi\nC.dll\n");
        assert_eq!(with_disabled(&added, "c.DLL", false), text);
        assert_eq!(with_disabled(&added, "C.dll", true), added);
        assert_eq!(with_disabled("", "a.dll", false), "");
    }

    #[test]
    fn registry_records_and_toggle_writes_the_list() {
        let dir = std::env::temp_dir().join(format!("larp_mods_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        record("m.dll", Some(&dir), Status::Failed(193));
        record("off.dll", Some(&dir), Status::Disabled);
        record("mfg", None, Status::Loaded);
        let all = snapshot();
        let first = all.iter().position(|e| e.name == "m.dll").unwrap();
        assert_eq!(all[first].status, Status::Failed(193));
        assert!(!all[first].disabled_next);
        assert!(all[first + 1].disabled_next);
        assert_eq!(toggle(first).unwrap(), Some(true));
        assert!(read_disabled(&dir).contains("m.dll"));
        assert_eq!(toggle(first).unwrap(), Some(false));
        assert!(!read_disabled(&dir).contains("m.dll"));
        assert_eq!(toggle(first + 2).unwrap(), None);
        assert_eq!(toggle(usize::MAX).unwrap(), None);
        std::fs::remove_dir_all(&dir).ok();
    }
}
