//! Sprache aller Texte der Engine und des Welteditors: Deutsch oder Englisch.
//!
//! Diese Datei benutzen Engine UND Welteditor (dort per `#[path]` eingebunden). Im Quelltext stehen
//! die deutschen Texte, die englischen in `en.txt` (Makros `t!`, `tf!`, `tw!`, siehe `sprache-makro`).
//!
//! * Engine: Ist eine Welt geladen, gilt ihre Einstellung `sprache` aus welt.toml, vorher
//!   (--hilfe, --update ...) die Sprache des Systems oder `--sprache de|en`.
//! * Welteditor: Einstellung „Sprache / Language“, sonst die Sprache des Systems.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

static ENGLISCH: AtomicBool = AtomicBool::new(false);

thread_local! {
    static HIER: Cell<Option<bool>> = const { Cell::new(None) };
}

pub fn en() -> bool {
    HIER.get().unwrap_or(ENGLISCH.load(Ordering::Relaxed))
}

/// "de", "en" oder alles andere = wie das System (ohne Angabe Deutsch).
pub fn setzen(wahl: &str) {
    let englisch = match wahl {
        "de" => false,
        "en" => true,
        _ => sys_locale::get_locale().is_some_and(|l| {
            let l = l.to_lowercase();
            !(l.starts_with("de") || l.starts_with("gsw") || l == "c" || l.starts_with("posix"))
        }),
    };
    ENGLISCH.store(englisch, Ordering::Relaxed);
}

/// Führt `f` in der angegebenen Sprache aus.
#[allow(dead_code)]
pub fn mit<T>(englisch: bool, f: impl FnOnce() -> T) -> T {
    struct Zurueck(Option<bool>);
    impl Drop for Zurueck {
        fn drop(&mut self) {
            HIER.set(self.0);
        }
    }
    let _zurueck = Zurueck(HIER.replace(Some(englisch)));
    f()
}

/// Feste Begriffe aus Tabellen (Befehlsliste, Auswahlfelder ...) in der gewählten Sprache.
/// Ohne Eintrag in `en.txt` bleibt der Text, wie er ist.
pub fn begriff(deutsch: &str) -> &str {
    static TABELLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    if !en() {
        return deutsch;
    }
    TABELLE
        .get_or_init(|| {
            include_str!("../en.txt").lines().filter(|z| !z.starts_with(['#', '!'])).filter_map(|z| z.split_once(" => ")).collect()
        })
        .get(deutsch)
        .copied()
        .unwrap_or(deutsch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn begriffe() {
        mit(false, || assert_eq!(begriff("Unterhaltung"), "Unterhaltung"));
        mit(true, || {
            assert_eq!(begriff("Unterhaltung"), "Talking");
            assert_eq!(begriff("Eigener Begriff"), "Eigener Begriff");
        });
    }
}
