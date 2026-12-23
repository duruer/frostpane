//! settings.json store (core-app 2.12): one flat JSON object, rewritten
//! whole through `settings.json.new` and a rename. Unknown keys survive.
//! A file that does not parse is copied to `settings.json.bad` (one copy, the
//! latest) before anything replaces it; a file that cannot be read at all is
//! left alone for the whole run.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Reads of a file another program holds for a moment (antivirus, backup).
const READ_TRIES: u32 = 10;
/// Pause between those reads.
const READ_WAIT: Duration = Duration::from_millis(50);

/// The prefs file. `path == None` keeps everything in memory (tests, `--seconds` smoke runs).
#[derive(Clone, Debug, Default)]
pub struct Prefs {
    path: Option<PathBuf>,
    map: Map<String, Value>,
    /// The bytes last written, so an unchanged store is not written again.
    written: Option<Vec<u8>>,
    /// The file on disk holds settings this store does not have: never
    /// overwrite it.
    held: bool,
    /// What went wrong while loading, for the log.
    problem: Option<String>,
}

/// `path` with `ext` added to the whole file name.
fn beside(path: &Path, ext: &str) -> PathBuf {
    let mut p = path.to_path_buf().into_os_string();
    p.push(ext);
    PathBuf::from(p)
}

/// Atomic and durable: `<file>.new`, synced, then renamed over the file.
/// Without the sync a power loss could leave a renamed file without content.
fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = beside(path, ".new");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&tmp, path)
}

/// The JSON object in `bytes`; editors may put a UTF-8 BOM in front.
fn parse(bytes: &[u8]) -> Option<Map<String, Value>> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    serde_json::from_slice(bytes).ok()
}

/// Copies the unreadable content to `<file>.bad`. A file without any content
/// never replaces an earlier copy, which may still hold real settings. When
/// that name cannot be written (read-only), the copy is `<file>.bad2`.
fn back_up(path: &Path, bytes: &[u8]) -> io::Result<PathBuf> {
    let bad = beside(path, ".bad");
    let blank = bytes.iter().all(|b| *b == 0 || b.is_ascii_whitespace());
    if (blank && bad.exists()) || replace(&bad, bytes).is_ok() {
        return Ok(bad);
    }
    let second = beside(path, ".bad2");
    replace(&second, bytes).map(|()| second)
}

impl Prefs {
    /// In-memory store that never touches disk.
    pub fn memory(map: Map<String, Value>) -> Self {
        Self { map, ..Self::default() }
    }

    /// Loads `path`. A missing file gives an empty store; so does one that
    /// cannot be read or parsed, see [`Prefs::problem`].
    pub fn load(path: impl Into<PathBuf>) -> Self {
        Self::load_with(path.into(), READ_WAIT, |p| std::fs::read(p))
    }

    fn load_with(path: PathBuf, wait: Duration, mut read: impl FnMut(&Path) -> io::Result<Vec<u8>>) -> Self {
        let mut found = read(&path);
        for _ in 1..READ_TRIES {
            if !found.as_ref().is_err_and(|e| e.kind() != io::ErrorKind::NotFound) {
                break;
            }
            std::thread::sleep(wait);
            found = read(&path);
        }
        let mut p = Self::default();
        match found {
            Ok(bytes) => match parse(&bytes) {
                Some(map) => p.map = map,
                None => {
                    let kept = back_up(&path, &bytes);
                    p.held = kept.is_err();
                    p.problem = Some(match kept {
                        Ok(bad) => format!("{} is damaged, a copy is in {}", path.display(), bad.display()),
                        Err(e) => format!("{} is damaged and stays as it is, no copy possible: {e}", path.display()),
                    });
                }
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => {
                p.held = true;
                p.problem = Some(format!("{} cannot be read and stays as it is: {e}", path.display()));
            }
        }
        p.path = Some(path);
        p
    }

    /// Why the file on disk was not used, if it was not.
    pub fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn map(&self) -> &Map<String, Value> {
        &self.map
    }

    pub fn get_str(&self, k: &str) -> Option<&str> {
        self.map.get(k).and_then(Value::as_str)
    }

    /// True only for JSON `true`.
    pub fn get_bool(&self, k: &str) -> bool {
        self.map.get(k) == Some(&Value::Bool(true))
    }

    pub fn get_f64(&self, k: &str) -> Option<f64> {
        self.map.get(k).and_then(Value::as_f64)
    }

    /// Typed read; absent or malformed -> `None`.
    pub fn get<T: DeserializeOwned>(&self, k: &str) -> Option<T> {
        self.map.get(k).and_then(|v| T::deserialize(v).ok())
    }

    /// Sets one key (`None` removes it) and saves.
    pub fn set(&mut self, k: &str, v: Option<Value>) -> io::Result<()> {
        match v {
            Some(v) => self.map.insert(k.to_owned(), v),
            None => self.map.remove(k),
        };
        self.save()
    }

    /// Serialises `v` under `k` and saves.
    pub fn put<T: Serialize>(&mut self, k: &str, v: &T) -> io::Result<()> {
        let v = serde_json::to_value(v).map_err(io::Error::other)?;
        self.set(k, Some(v))
    }

    /// Edits several keys and saves once.
    pub fn edit(&mut self, f: impl FnOnce(&mut Map<String, Value>)) -> io::Result<()> {
        f(&mut self.map);
        self.save()
    }

    /// Durable atomic write (folder, `<file>.new`, sync, rename over the
    /// file). Does nothing when the content is what was last written.
    pub fn save(&mut self) -> io::Result<()> {
        let Some(path) = &self.path else { return Ok(()) };
        if self.held {
            return Err(io::Error::other("the settings file could not be read at start and is not overwritten"));
        }
        let bytes = serde_json::to_vec(&self.map).map_err(io::Error::other)?;
        if self.written.as_ref() == Some(&bytes) {
            return Ok(());
        }
        path.parent().map(std::fs::create_dir_all).transpose()?;
        replace(path, &bytes)?;
        self.written = Some(bytes);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("fp-core-prefs-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn round_trip_on_disk() {
        let dir = temp("rt");
        let file = dir.join("sub").join("settings.json");
        let mut p = Prefs::load(&file);
        assert!(p.map().is_empty());
        assert_eq!(p.path(), Some(file.as_path()));
        p.set("a", Some(json!("x"))).unwrap();
        p.put("b", &vec![1, 2]).unwrap();
        p.edit(|m| {
            m.insert("c".into(), json!(true));
        })
        .unwrap();
        p.set("a", None).unwrap();
        let q = Prefs::load(&file);
        assert_eq!(q.get::<Vec<i32>>("b"), Some(vec![1, 2]));
        assert!(q.get_bool("c"));
        assert_eq!(q.get_str("a"), None);
        assert!(!file.with_extension("json.new").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bad_files_and_typed_reads() {
        let dir = temp("bad");
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("settings.json");
        std::fs::write(&f, b"[1,2]").unwrap();
        assert!(Prefs::load(&f).map().is_empty());
        std::fs::write(&f, b"{oops").unwrap();
        assert!(Prefs::load(&f).map().is_empty());
        let mut p = Prefs::memory(json!({"n": 2.5, "s": "t", "b": 1}).as_object().unwrap().clone());
        assert_eq!(p.get_f64("n"), Some(2.5));
        assert_eq!(p.get_str("s"), Some("t"));
        assert!(!p.get_bool("b"));
        assert_eq!(p.get::<String>("n"), None);
        assert!(p.path().is_none());
        p.save().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_bom_is_accepted() {
        let dir = temp("bom");
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("settings.json");
        std::fs::write(&f, b"\xEF\xBB\xBF{\"seenWelcome\":true}").unwrap();
        let p = Prefs::load(&f);
        assert!(p.get_bool("seenWelcome"));
        assert_eq!(p.problem(), None);
        assert!(!dir.join("settings.json.bad").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_damaged_file_is_kept_in_one_copy() {
        let dir = temp("damaged");
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("settings.json");
        let bad = dir.join("settings.json.bad");
        for text in [&b"{\"city\": \"Oslo\""[..], b"{\"city\": \"Rome\""] {
            std::fs::write(&f, text).unwrap();
            let mut p = Prefs::load(&f);
            assert!(p.map().is_empty());
            assert!(p.problem().unwrap().contains("settings.json.bad"));
            p.set("a", Some(json!(1))).unwrap();
            assert_eq!(std::fs::read(&bad).unwrap(), text, "the latest damaged file");
            assert_eq!(Prefs::load(&f).get_f64("a"), Some(1.0));
        }
        // A file without content does not push out the copy that has some.
        for blank in [&b""[..], b"\0\0\0\0", b" \r\n"] {
            std::fs::write(&f, blank).unwrap();
            assert!(Prefs::load(&f).problem().is_some());
            assert_eq!(std::fs::read(&bad).unwrap(), b"{\"city\": \"Rome\"");
        }
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2, "copies do not pile up");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_damaged_file_stays_when_no_copy_is_possible() {
        let dir = temp("nocopy");
        // A folder where the copy should go: the second name is used.
        std::fs::create_dir_all(dir.join("settings.json.bad").join("inner")).unwrap();
        let f = dir.join("settings.json");
        std::fs::write(&f, b"{first").unwrap();
        let mut p = Prefs::load(&f);
        assert!(p.problem().unwrap().contains("settings.json.bad2"));
        p.set("a", Some(json!(1))).unwrap();
        assert_eq!(std::fs::read(dir.join("settings.json.bad2")).unwrap(), b"{first");
        // Neither name can be written.
        std::fs::remove_file(dir.join("settings.json.bad2")).unwrap();
        std::fs::create_dir_all(dir.join("settings.json.bad2").join("inner")).unwrap();
        std::fs::write(&f, b"{oops").unwrap();
        let mut p = Prefs::load(&f);
        assert!(p.problem().unwrap().contains("no copy possible"));
        assert!(p.set("a", Some(json!(1))).is_err());
        assert_eq!(std::fs::read(&f).unwrap(), b"{oops");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_locked_file_is_read_later_or_left_alone() {
        let dir = temp("locked");
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("settings.json");
        std::fs::write(&f, b"{\"a\":1}").unwrap();
        let locked = || io::Error::from(io::ErrorKind::PermissionDenied);
        // Free again after a moment: nothing is lost.
        let mut tries = 0;
        let p = Prefs::load_with(f.clone(), Duration::ZERO, |p| {
            tries += 1;
            if tries < 4 { Err(locked()) } else { std::fs::read(p) }
        });
        assert_eq!((p.get_f64("a"), p.problem()), (Some(1.0), None));
        // Locked for good: defaults for this run, the file stays.
        let mut p = Prefs::load_with(f.clone(), Duration::ZERO, |_| Err(locked()));
        assert!(p.map().is_empty());
        assert!(p.problem().unwrap().contains("cannot be read"));
        assert!(p.set("b", Some(json!(2))).is_err());
        assert_eq!(std::fs::read(&f).unwrap(), b"{\"a\":1}");
        // A missing file is a first start, not a problem.
        assert_eq!(Prefs::load(dir.join("none.json")).problem(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_unchanged_store_is_written_once() {
        let dir = temp("same");
        let f = dir.join("settings.json");
        let mut p = Prefs::load(&f);
        p.set("a", Some(json!(1))).unwrap();
        std::fs::write(&f, b"marker").unwrap();
        p.set("a", Some(json!(1))).unwrap();
        assert_eq!(std::fs::read(&f).unwrap(), b"marker");
        p.set("a", Some(json!(2))).unwrap();
        assert_eq!(std::fs::read(&f).unwrap(), b"{\"a\":2}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_errors_propagate() {
        let dir = temp("err");
        std::fs::create_dir_all(&dir).unwrap();
        let blocker = dir.join("file");
        std::fs::write(&blocker, b"x").unwrap();
        // parent is a file -> create_dir_all fails
        let mut p = Prefs::load(blocker.join("settings.json"));
        assert!(p.set("k", Some(json!(1))).is_err());
        // target is a directory -> cannot be read, never replaced
        let target = dir.join("asdir");
        std::fs::create_dir_all(target.join("inner")).unwrap();
        let mut p = Prefs::load(&target);
        assert!(p.set("k", Some(json!(1))).is_err());
        // .new path is a directory -> write fails
        let t2 = dir.join("t2.json");
        std::fs::create_dir_all(dir.join("t2.json.new")).unwrap();
        let mut p = Prefs::load(&t2);
        assert!(p.set("k", Some(json!(1))).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
