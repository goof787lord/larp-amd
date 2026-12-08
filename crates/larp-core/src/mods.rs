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
    /// Not loaded: a mod of the same file name came from an earlier folder.
    Duplicate,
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

/// A line of a disabled list that names a file: not blank, not a `#` or `;` comment. Only a line
/// that starts with the comment mark is one, so a file name may contain either character.
fn listed(line: &str) -> Option<&str> {
    let t = line.trim().trim_start_matches('\u{FEFF}').trim();
    (!t.is_empty() && !t.starts_with(['#', ';'])).then_some(t)
}

/// The file names (lower case) a disabled list names.
pub fn parse_disabled(text: &str) -> HashSet<String> {
    text.lines().filter_map(listed).map(str::to_ascii_lowercase).collect()
}

/// The names in `dir`'s disabled list; empty if there is none.
pub fn read_disabled(dir: &Path) -> HashSet<String> {
    std::fs::read_to_string(dir.join(DISABLED_FILE)).map_or_else(|_| HashSet::new(), |t| parse_disabled(&t))
}

/// The names any of `dirs`' lists has: a mod is off if one folder's list says so.
pub fn read_disabled_in(dirs: &[PathBuf]) -> HashSet<String> {
    dirs.iter().flat_map(|d| read_disabled(d)).collect()
}

/// `text` with `name` listed (`disabled`) or not, every other line, comment included, kept, and
/// the file's line ending (CRLF if it has one) kept.
pub fn with_disabled(text: &str, name: &str, disabled: bool) -> String {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<&str> = text.lines().filter(|l| !listed(l).is_some_and(|n| n.eq_ignore_ascii_case(name))).collect();
    if disabled {
        lines.push(name);
    }
    let mut out = lines.join(nl);
    if !out.is_empty() {
        out.push_str(nl);
    }
    out
}

/// Makes `name` listed in `dir`'s list (`disabled`), or not listed in any of `dirs`' lists.
/// Only lists that change are written.
fn write_lists(dirs: &[PathBuf], dir: &Path, name: &str, disabled: bool) -> std::io::Result<()> {
    let targets: Vec<&Path> = if disabled { vec![dir] } else { dirs.iter().map(PathBuf::as_path).chain([dir]).collect() };
    for d in targets {
        let path = d.join(DISABLED_FILE);
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let listed_now = parse_disabled(&text).contains(&name.to_ascii_lowercase());
        if listed_now != disabled {
            std::fs::write(&path, with_disabled(&text, name, disabled))?;
        }
    }
    Ok(())
}

/// Every mods folder the loader looked in, so that enabling a mod clears it from all their lists.
static DIRS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

pub fn set_dirs(dirs: &[PathBuf]) {
    *DIRS.lock().unwrap_or_else(|e| e.into_inner()) = dirs.to_vec();
}

/// Flips entry `index` in the disabled lists on disk and in the registry (every entry of that
/// file name); returns whether it is disabled now. `Ok(None)` if the entry does not exist or has
/// no list. The registry is not locked while the files are written.
pub fn toggle(index: usize) -> std::io::Result<Option<bool>> {
    let Some(Entry { name, dir: Some(dir), disabled_next, .. }) = registry().get(index).cloned() else {
        return Ok(None);
    };
    let dirs = DIRS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let disabled = !disabled_next;
    write_lists(&dirs, &dir, &name, disabled)?;
    for e in registry().iter_mut().filter(|e| e.name.eq_ignore_ascii_case(&name)) {
        e.disabled_next = disabled;
    }
    Ok(Some(disabled))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_skips_comment_lines_blanks_bom_and_case_but_keeps_marks_inside_names() {
        let set = parse_disabled("\u{FEFF}# off\r\nTrainer.DLL\n\n  b.asi  \n;c.dll\nmy#mod;v2.dll\n");
        assert_eq!(
            set,
            HashSet::from(["trainer.dll".to_owned(), "b.asi".to_owned(), "my#mod;v2.dll".to_owned()])
        );
    }

    #[test]
    fn with_disabled_adds_removes_and_keeps_other_lines_and_line_ending() {
        let text = "# mine\na.dll\nb.asi\n";
        let added = with_disabled(text, "C.dll", true);
        assert_eq!(added, "# mine\na.dll\nb.asi\nC.dll\n");
        assert_eq!(with_disabled(&added, "c.DLL", false), text);
        assert_eq!(with_disabled(text, "a#.dll", true), "# mine\na.dll\nb.asi\na#.dll\n");
        assert_eq!(with_disabled("a.dll\r\nb.dll\r\n", "c.dll", true), "a.dll\r\nb.dll\r\nc.dll\r\n");
        assert_eq!(with_disabled("a.dll\r\nb.dll\r\n", "a.dll", false), "b.dll\r\n");
        assert_eq!(with_disabled("", "a.dll", false), "");
    }

    #[test]
    fn registry_records_and_toggle_writes_and_clears_every_folder_list() {
        let base = std::env::temp_dir().join(format!("larp_mods_test_{}", std::process::id()));
        let (a, b) = (base.join("a"), base.join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join(DISABLED_FILE), "# b\r\nM.dll\r\n").unwrap();
        set_dirs(&[a.clone(), b.clone()]);
        assert!(read_disabled_in(&[a.clone(), b.clone()]).contains("m.dll"));
        record("m.dll", Some(&a), Status::Disabled);
        record("m.dll", Some(&b), Status::Disabled);
        record("mfg", None, Status::Loaded);
        let first = snapshot().iter().position(|e| e.name == "m.dll").unwrap();
        assert!(snapshot()[first + 1].disabled_next);
        assert_eq!(toggle(first).unwrap(), Some(false));
        assert!(read_disabled_in(&[a.clone(), b.clone()]).is_empty());
        assert_eq!(std::fs::read_to_string(b.join(DISABLED_FILE)).unwrap(), "# b\r\n");
        assert!(!snapshot()[first + 1].disabled_next);
        assert_eq!(toggle(first).unwrap(), Some(true));
        assert!(read_disabled(&a).contains("m.dll") && !read_disabled(&b).contains("m.dll"));
        assert_eq!(toggle(first + 2).unwrap(), None);
        assert_eq!(toggle(usize::MAX).unwrap(), None);
        std::fs::remove_dir_all(&base).ok();
    }
}
