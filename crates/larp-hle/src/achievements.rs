//! Local achievements (`LARP_ACHIEVEMENTS=1` with `LARP_XBL_LOCAL=1`): the
//! progress updates the title sends to Xbox Live (answered locally by
//! `apps/larp` `xbl_local`) are kept in `achievements.json` beside
//! `settings.ini`; an achievement reaching 100 for the first time pops up
//! over the frame (bottom right) with a system sound, and the F10 menu lists
//! them (`settings::menu`). Names come from an optional
//! `achievements-names.ini` (`id=Name` lines) beside it. The parsing and the
//! store are `larp_game::achievements`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use larp_game::achievements::{self as ach, Store};
use larp_gpu::overlay::{self, Band, Panel, Row, Span, Tone};

/// How long a pop-up stays.
const TOAST: Duration = Duration::from_secs(5);

struct Local {
    file: PathBuf,
    store: Store,
    names: BTreeMap<String, String>,
}

static LOCAL: Mutex<Option<Local>> = Mutex::new(None);
/// Held by the thread showing pop-ups, so that two batches show one after
/// the other.
static TOASTS: Mutex<()> = Mutex::new(());

fn local() -> std::sync::MutexGuard<'static, Option<Local>> {
    LOCAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether the feature is on: `LARP_ACHIEVEMENTS=1` and `LARP_XBL_LOCAL=1`.
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    let one = |var: &str| std::env::var(var).is_ok_and(|v| v.trim() == "1");
    *ON.get_or_init(|| one("LARP_ACHIEVEMENTS") && one("LARP_XBL_LOCAL"))
}

/// Loads the store and the names beside `settings_file`; does nothing while
/// the feature is off.
pub fn load(settings_file: PathBuf) {
    if !enabled() {
        return;
    }
    let file = settings_file.with_file_name("achievements.json");
    let store = std::fs::read_to_string(&file)
        .map(|t| Store::parse(&t))
        .unwrap_or_default();
    let names = std::fs::read_to_string(file.with_file_name("achievements-names.ini"))
        .map(|t| ach::parse_names(&t))
        .unwrap_or_default();
    println!(
        "achievements  {} kept in {} (LARP_ACHIEVEMENTS)",
        store.overview().len(),
        file.display()
    );
    *local() = Some(Local { file, store, names });
}

/// The body of a request to the achievements service: keeps its updates and
/// announces the achievements that reached 100 for the first time.
pub fn record(body: &str) {
    if !enabled() {
        return;
    }
    let updates = ach::parse_progress(body);
    if updates.is_empty() {
        return;
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let mut guard = local();
    let Some(l) = guard.as_mut() else { return };
    let (unlocked, changed) = l.store.apply(&updates, now);
    if changed && let Err(e) = write(&l.file, &l.store.text()) {
        tracing::warn!("achievements: {} not written ({e})", l.file.display());
    }
    let names: Vec<String> = unlocked.iter().map(|id| ach::name(&l.names, id)).collect();
    drop(guard);
    if !names.is_empty() {
        println!("achievements  unlocked: {}", names.join(", "));
        announce(names);
    }
}

/// Through a temporary file, so a crash leaves the old file whole.
fn write(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

/// One pop-up after the other, each with a sound, on a thread of its own.
fn announce(names: Vec<String>) {
    let spawned = std::thread::Builder::new()
        .name("achievements".into())
        .spawn(move || {
            let _one_at_a_time = TOASTS.lock().unwrap_or_else(|e| e.into_inner());
            for name in names {
                overlay::show_toast(toast(&name));
                beep();
                std::thread::sleep(TOAST);
            }
            overlay::hide_toast();
        });
    if let Err(e) = spawned {
        tracing::warn!(error = %e, "achievements: no thread for the pop-up");
    }
}

/// The longest name a pop-up shows, in characters.
const NAME_MAX: usize = 48;

fn toast(name: &str) -> Panel {
    let name: String = name
        .chars()
        .filter(|c| !c.is_control())
        .take(NAME_MAX)
        .collect();
    let name = name.as_str();
    let span = |text: &str, tone| Span {
        column: 0,
        text: text.to_owned(),
        tone,
    };
    let width = larp_core::i18n::display_width(name).max(24) as u16;
    Panel {
        columns: width,
        rows: vec![
            Row {
                band: Band::Plain,
                spans: vec![span(
                    larp_core::i18n::text("achievements.unlocked"),
                    Tone::Dim,
                )],
            },
            Row {
                band: Band::Plain,
                spans: vec![span(name, Tone::Heading)],
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn long_names_are_cut() {
        let panel = super::toast(&"W".repeat(500));
        assert!(panel.columns as usize <= super::NAME_MAX.max(24));
        assert_eq!(panel.rows[1].spans[0].text.chars().count(), super::NAME_MAX);
    }
}

/// The system's "asterisk" sound.
fn beep() {
    // SAFETY: no pointers; plays the sound asynchronously.
    unsafe {
        windows_sys::Win32::System::Diagnostics::Debug::MessageBeep(
            windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONASTERISK,
        )
    };
}

/// A line of the overview: name, progress in percent, and the date it was
/// unlocked.
pub struct Line {
    pub name: String,
    pub percent: u32,
    pub date: Option<String>,
}

/// What the F10 menu lists: unlocked ones, latest first, then the others.
pub fn overview() -> Vec<Line> {
    let guard = local();
    let Some(l) = guard.as_ref() else {
        return Vec::new();
    };
    l.store
        .overview()
        .into_iter()
        .map(|(id, e)| Line {
            name: ach::name(&l.names, id),
            percent: e.percent,
            date: e.unlocked.map(ach::date),
        })
        .collect()
}
