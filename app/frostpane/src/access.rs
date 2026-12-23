//! When to show the OS access prompt (`Platform::ask_access`; macOS asks for
//! Accessibility, for the Dock's real shape): on the first start, and once
//! more when an update lost a grant. macOS ties the grant of an ad-hoc signed
//! app to the exact build, so the next version is not trusted any more. A user
//! who said no, or took the grant back, is not asked again.

use fp_core::prefs::Prefs;
use serde_json::Value;

/// Settings key: the prompt was shown.
const KEY_ASKED: &str = "askedAccess";
/// Settings key: the last version that ran with the access granted.
const KEY_GRANTED_IN: &str = "accessGrantedIn";

/// At startup: calls `ask` when it is time to, and keeps the record of the
/// grant. `granted` is `Platform::access_granted`.
pub fn check(granted: Option<bool>, ask: impl FnOnce() -> bool, prefs: &mut Prefs, version: &str) {
    let had = prefs.get_str(KEY_GRANTED_IN).map(str::to_string);
    let lost = granted == Some(false) && had.as_ref().is_some_and(|v| v != version);
    if (!prefs.get_bool(KEY_ASKED) || lost) && ask() {
        let _ = prefs.set(KEY_ASKED, Some(Value::Bool(true)));
    }
    if granted == Some(false) && had.is_some() {
        // Asked just now, or the user took it back in this version.
        let _ = prefs.set(KEY_GRANTED_IN, None);
    }
    note(granted, prefs, version);
}

/// Remembers that this version has the grant (also at exit: the user may have
/// given it while the app ran).
pub fn note(granted: Option<bool>, prefs: &mut Prefs, version: &str) {
    if granted == Some(true) && prefs.get_str(KEY_GRANTED_IN) != Some(version) {
        let _ = prefs.set(KEY_GRANTED_IN, Some(Value::from(version)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One start; true when the prompt was shown.
    fn start(prefs: &mut Prefs, version: &str, granted: bool) -> bool {
        let mut shown = false;
        let ask = || {
            shown = !granted;
            shown
        };
        check(Some(granted), ask, prefs, version);
        shown
    }

    #[test]
    fn asks_once_per_lost_grant() {
        let mut p = Prefs::memory(Default::default());
        assert!(start(&mut p, "1.0.0", false));
        assert!(!start(&mut p, "1.0.0", false));
        // Granted while running, noted at exit; the next version lost it.
        note(Some(true), &mut p, "1.0.0");
        assert!(!start(&mut p, "1.0.0", true));
        assert!(start(&mut p, "1.1.0", false));
        // Not given again: never asked again.
        assert!(!start(&mut p, "1.1.0", false));
        assert!(!start(&mut p, "1.2.0", false));
        // A grant that survives an update moves on with it.
        assert!(!start(&mut p, "1.2.0", true));
        assert!(!start(&mut p, "1.3.0", true));
        assert_eq!(p.get_str(KEY_GRANTED_IN), Some("1.3.0"));
    }

    #[test]
    fn a_no_stays_a_no() {
        let mut p = Prefs::memory(Default::default());
        assert!(start(&mut p, "1.0.0", false));
        assert!(!start(&mut p, "1.1.0", false));
        // Granted, then taken back in the same version.
        assert!(!start(&mut p, "1.1.0", true));
        assert!(!start(&mut p, "1.1.0", false));
        assert!(!start(&mut p, "1.2.0", false));
    }

    #[test]
    fn nothing_to_ask_for() {
        let mut p = Prefs::memory(Default::default());
        check(None, || false, &mut p, "1.0.0");
        note(None, &mut p, "1.0.0");
        assert!(p.map().is_empty());
    }
}
