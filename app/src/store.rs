//! The one data file. Everything else asks here.
use crate::apps::Ident;
use crate::clock::{Day, Ts};
use crate::seal::{Seal, hex};
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// 1 had names and jokes in plain text.
pub const VERSION: i64 = 2;
const SESSION: &str = "CREATE TABLE session(id INTEGER PRIMARY KEY, target INTEGER NOT NULL REFERENCES target(id), start INTEGER NOT NULL, end INTEGER NOT NULL, day INTEGER NOT NULL, visit INTEGER NOT NULL, private INTEGER NOT NULL, site INTEGER NOT NULL);
    CREATE INDEX session_day ON session(day, start); CREATE INDEX session_target ON session(target, day);
    CREATE TABLE extra_line(id INTEGER PRIMARY KEY, trigger TEXT NOT NULL, level INTEGER NOT NULL, line TEXT NOT NULL);
    CREATE TABLE setting(key TEXT PRIMARY KEY, value TEXT NOT NULL);";
/// `mark` finds a name without showing it. `sealed` is the encrypted rest: key, name, kind and video, or line, trigger and text.
const SEALED: &str = "CREATE TABLE target(id INTEGER PRIMARY KEY, mark TEXT NOT NULL UNIQUE, sealed BLOB NOT NULL);
    CREATE TABLE remark(id INTEGER PRIMARY KEY, sealed BLOB NOT NULL, at INTEGER NOT NULL, day INTEGER NOT NULL, seen INTEGER NOT NULL);";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble { Unreadable, Newer, Full, Stopped, Locked }

/// One unbroken stretch in one app. `id` is set once it is in the file.
#[derive(Debug, Clone, PartialEq)]
pub struct Row { pub id: Option<i64>, pub ident: Ident, pub start: Ts, pub end: Ts, pub day: Day, pub visit: bool }

#[derive(Debug, Clone, PartialEq)]
pub struct Session { pub key: String, pub name: String, pub kind: String, pub video: bool, pub start: Ts, pub end: Ts, pub day: Day, pub visit: bool, pub private: bool, pub site: bool }

#[derive(Debug, Clone, PartialEq)]
pub struct Remark { pub id: i64, pub line: String, pub trigger: String, pub text: String, pub at: Ts, pub day: Day, pub seen: bool }

pub struct Store { db: Connection, seal: Seal }

pub fn default_path() -> PathBuf {
    if let Some(p) = std::env::var_os("SIDE_EYE_DATA") { return p.into() }
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("side-eye").join("side-eye.db")
}

fn trouble(e: rusqlite::Error) -> Trouble {
    match e.sqlite_error_code() { Some(rusqlite::ErrorCode::DiskFull) => Trouble::Full, _ => Trouble::Unreadable }
}
type R<T> = Result<T, Trouble>;
fn unhex(s: &str) -> Option<Vec<u8>> { if s.len() % 2 != 0 || !s.is_ascii() { return None } (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect() }
fn keep(db: &Connection, key: &[u8]) -> R<()> { db.execute("INSERT INTO setting VALUES('seal',?1)", [hex(key)]).map(|_| ()).map_err(trouble) }
/// Turns a plain file from before 1.2.0 into a sealed one: all of it, or nothing.
fn seal_up(db: &Connection, s: &Seal, key: &[u8]) -> R<()> {
    let tx = db.unchecked_transaction().map_err(trouble)?;
    tx.execute_batch("ALTER TABLE target RENAME TO old_target; ALTER TABLE remark RENAME TO old_remark;").map_err(trouble)?;
    // renaming also pointed the sessions at the old table, so they are made again
    tx.execute_batch(&format!("ALTER TABLE session RENAME TO old_session; DROP INDEX session_day; DROP INDEX session_target; ALTER TABLE extra_line RENAME TO old_line; ALTER TABLE setting RENAME TO old_setting; {SESSION} {SEALED}")).map_err(trouble)?;
    {
        let mut q = tx.prepare("SELECT id,key,name,kind,video FROM old_target").map_err(trouble)?;
        let mut rows = q.query([]).map_err(trouble)?;
        while let Some(r) = rows.next().map_err(trouble)? {
            let (id, k, n, kind, video): (i64, String, String, String, bool) = r.try_into().map_err(trouble)?;
            tx.execute("INSERT INTO target VALUES(?1,?2,?3)", params![id, s.mark(&k), s.close(&[&k, &n, &kind, flag(video)]).ok_or(Trouble::Locked)?]).map_err(trouble)?;
        }
        let mut q = tx.prepare("SELECT id,line,trigger,text,at,day,seen FROM old_remark").map_err(trouble)?;
        let mut rows = q.query([]).map_err(trouble)?;
        while let Some(r) = rows.next().map_err(trouble)? {
            let (id, l, t, x, at, day, seen): (i64, String, String, String, i64, i32, bool) = r.try_into().map_err(trouble)?;
            tx.execute("INSERT INTO remark VALUES(?1,?2,?3,?4,?5)", params![id, s.close(&[&l, &t, &x]).ok_or(Trouble::Locked)?, at, day, seen]).map_err(trouble)?;
        }
    }
    tx.execute_batch("INSERT INTO session SELECT * FROM old_session; INSERT INTO extra_line SELECT * FROM old_line; INSERT INTO setting SELECT * FROM old_setting;
        DROP TABLE old_session; DROP TABLE old_target; DROP TABLE old_remark; DROP TABLE old_line; DROP TABLE old_setting;").map_err(trouble)?;
    keep(&tx, key)?;
    tx.execute_batch(&format!("PRAGMA user_version={VERSION};")).map_err(trouble)?;
    tx.commit().map_err(trouble)?;
    // the plain names are gone from the tables; this takes them out of the spare room and the journal
    let _ = db.execute_batch("VACUUM; PRAGMA wal_checkpoint(TRUNCATE);");
    Ok(())
}
fn flag(b: bool) -> &'static str { if b { "1" } else { "" } }

impl Store {
    pub fn open(path: &Path) -> R<Store> {
        if let Some(dir) = path.parent() { let _ = std::fs::create_dir_all(dir); }
        Self::ready(Connection::open(path).map_err(trouble)?)
    }
    #[cfg(test)]
    pub fn memory() -> Store { Self::ready(Connection::open_in_memory().unwrap()).unwrap() }

    fn ready(db: Connection) -> R<Store> {
        db.busy_timeout(std::time::Duration::from_millis(1500)).map_err(trouble)?;
        let v: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(trouble)?;
        if v > VERSION { return Err(Trouble::Newer) }
        let sound: String = db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0)).map_err(trouble)?;
        if sound != "ok" { return Err(Trouble::Unreadable) }
        if v == 0 {
            // a database with tables but no version is somebody else's; leave it alone
            let n: i64 = db.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get(0)).map_err(trouble)?;
            if n > 0 { return Err(Trouble::Unreadable) }
        }
        // what is deleted is overwritten too
        db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA secure_delete=ON; PRAGMA cache_size=-512;").map_err(trouble)?;
        if v == 0 { db.execute_batch(&format!("BEGIN; {SESSION} {SEALED} PRAGMA user_version={VERSION}; COMMIT;")).map_err(trouble)? }
        let kept: Option<String> = db.query_row("SELECT value FROM setting WHERE key='seal'", [], |r| r.get(0)).optional().map_err(trouble)?;
        let seal = match kept {
            Some(k) => Seal::open(&unhex(&k).ok_or(Trouble::Unreadable)?).ok_or(Trouble::Locked)?,
            // names that are already closed need the key they were closed with
            None if v == VERSION && db.query_row("SELECT count(*) FROM target", [], |r| r.get::<_, i64>(0)).map_err(trouble)? > 0 => return Err(Trouble::Locked),
            None => { let (s, k) = Seal::new().ok_or(Trouble::Locked)?; if v != 1 { keep(&db, &k)? } else { seal_up(&db, &s, &k)? } s }
        };
        // proves the file can be written, not only read
        db.execute_batch("PRAGMA foreign_keys=ON; INSERT INTO setting VALUES('opened','1') ON CONFLICT(key) DO UPDATE SET value=value+1").map_err(trouble)?;
        Ok(Store { db, seal })
    }

    pub fn save(&self, rows: &mut [Row]) -> R<()> {
        let tx = self.db.unchecked_transaction().map_err(trouble)?;
        let mut ids = Vec::with_capacity(rows.len());
        for r in rows.iter() {
            let i = &r.ident;
            ids.push(match r.id {
                Some(id) => { tx.execute("UPDATE session SET end=max(end,?2) WHERE id=?1", params![id, r.end]).map_err(trouble)?; id }
                None => {
                    let mark = self.seal.mark(&i.key);
                    tx.execute("INSERT INTO target(mark,sealed) VALUES(?1,?2) ON CONFLICT(mark) DO UPDATE SET sealed=?2", params![mark, self.seal.close(&[&i.key, &i.name, &i.kind, flag(i.video)]).ok_or(Trouble::Locked)?]).map_err(trouble)?;
                    tx.execute("INSERT INTO session(target,start,end,day,visit,private,site) SELECT id,?2,?3,?4,?5,?6,?7 FROM target WHERE mark=?1", params![mark, r.start, r.end, r.day, r.visit, i.private, i.site]).map_err(trouble)?;
                    tx.last_insert_rowid()
                }
            });
        }
        tx.commit().map_err(trouble)?;
        // only now are the ids real
        rows.iter_mut().zip(ids).for_each(|(r, id)| r.id = Some(id));
        Ok(())
    }

    pub fn sessions(&self, from: Day, to: Day) -> R<Vec<Session>> {
        let mut q = self.db.prepare_cached("SELECT s.target,s.start,s.end,s.day,s.visit,s.private,s.site FROM session s WHERE s.day BETWEEN ?1 AND ?2 ORDER BY s.start,s.id").map_err(trouble)?;
        let mut name = self.db.prepare_cached("SELECT sealed FROM target WHERE id=?1").map_err(trouble)?;
        // each name is opened once, however many visits it has
        let mut names: HashMap<i64, Vec<String>> = HashMap::new();
        let (mut rows, mut out) = (q.query([from, to]).map_err(trouble)?, vec![]);
        while let Some(r) = rows.next().map_err(trouble)? {
            let id: i64 = r.get(0).map_err(trouble)?;
            if let std::collections::hash_map::Entry::Vacant(e) = names.entry(id) {
                let b: Vec<u8> = name.query_row([id], |r| r.get(0)).map_err(trouble)?;
                e.insert(self.seal.read(&b).filter(|p| p.len() == 4).ok_or(Trouble::Unreadable)?);
            }
            let n = &names[&id];
            let (start, end, day, visit, private, site) = (|| Ok((r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)))().map_err(trouble)?;
            out.push(Session { key: n[0].clone(), name: n[1].clone(), kind: n[2].clone(), video: n[3] == "1", start, end, day, visit, private, site });
        }
        Ok(out)
    }
    pub fn first_day(&self) -> Option<Day> { self.db.query_row("SELECT min(day) FROM session", [], |r| r.get(0)).ok().flatten() }
    /// The last day before `day` on which this app was used.
    pub fn last_used(&self, key: &str, before: Day) -> Option<Day> {
        self.db.query_row("SELECT max(s.day) FROM session s JOIN target t ON t.id=s.target WHERE t.mark=?1 AND s.day<?2", params![self.seal.mark(key), before], |r| r.get(0)).ok().flatten()
    }

    pub fn remarks_since(&self, at: Ts) -> Vec<Remark> {
        let Ok(mut q) = self.db.prepare_cached("SELECT id,sealed,at,day,seen FROM remark WHERE at>=?1 ORDER BY at,id") else { return vec![] };
        let rows = q.query_map([at], |r| Ok((r.get(0)?, r.get::<_, Vec<u8>>(1)?, r.get(2)?, r.get(3)?, r.get(4)?)));
        rows.map(|r| r.flatten().filter_map(|(id, b, at, day, seen)| { let [line, trigger, text] = self.seal.read(&b)?.try_into().ok()?; Some(Remark { id, line, trigger, text, at, day, seen }) }).collect()).unwrap_or_default()
    }
    pub fn add_remark(&self, line: &str, trigger: &str, text: &str, at: Ts, day: Day) -> R<()> {
        self.db.execute("INSERT INTO remark(sealed,at,day,seen) VALUES(?1,?2,?3,0)", params![self.seal.close(&[line, trigger, text]).ok_or(Trouble::Locked)?, at, day]).map(|_| ()).map_err(trouble)
    }
    pub fn see_remarks(&self) { let _ = self.db.execute("UPDATE remark SET seen=1 WHERE seen=0", []); }
    pub fn extra_lines(&self) -> Vec<(String, u8, String)> {
        let Ok(mut q) = self.db.prepare("SELECT trigger,level,line FROM extra_line") else { return vec![] };
        q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map(|r| r.flatten().collect()).unwrap_or_default()
    }

    pub fn get(&self, key: &str) -> Option<String> { self.db.query_row("SELECT value FROM setting WHERE key=?1", [key], |r| r.get(0)).optional().ok().flatten() }
    pub fn set(&self, key: &str, value: &str) -> R<()> {
        self.db.execute("INSERT INTO setting VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=?2", [key, value]).map(|_| ()).map_err(trouble)
    }

    /// Lets go of what is more than three months old, and of apps with nothing left.
    pub fn trim(&self, today: Day) -> R<usize> {
        let from = crate::clock::three_months_before(today);
        // a clock that is years ahead would make everything look old, so wait for a week of days on this side of the line
        let days: i64 = self.db.query_row("SELECT count(DISTINCT day) FROM session WHERE day BETWEEN ?1 AND ?2", [from, today], |r| r.get(0)).map_err(trouble)?;
        if days < 7 { return Ok(0) }
        let tx = self.db.unchecked_transaction().map_err(trouble)?;
        let gone = tx.execute("DELETE FROM session WHERE day<?1", [from]).map_err(trouble)?;
        tx.execute("DELETE FROM remark WHERE day<?1", [from]).map_err(trouble)?;
        if gone > 0 { tx.execute("DELETE FROM target WHERE id NOT IN (SELECT target FROM session)", []).map_err(trouble)?; }
        tx.commit().map_err(trouble)?;
        Ok(gone)
    }

    /// Times, visits and jokes already told go. Settings and added lines stay.
    pub fn erase(&self) -> R<()> {
        self.db.execute_batch("BEGIN; DELETE FROM session; DELETE FROM target; DELETE FROM remark; DELETE FROM setting WHERE key IN ('week_told','month_told'); COMMIT;").map_err(trouble)?;
        // hand the space back, so the old rows are not left readable in the file
        let _ = self.db.execute_batch("VACUUM; PRAGMA wal_checkpoint(TRUNCATE);");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(key: &str, start: Ts, end: Ts) -> Row { Row { id: None, ident: Ident { key: key.into(), name: key.into(), ..Default::default() }, start, end, day: 1, visit: true } }
    #[test]
    fn saves_updates_and_erases() {
        let s = Store::memory();
        let mut r = vec![row("a", 10, 20)];
        s.save(&mut r).unwrap();
        r[0].end = 50;
        s.save(&mut r).unwrap();
        let got = s.sessions(1, 1).unwrap();
        assert_eq!((got.len(), got[0].end), (1, 50));
        s.set("color", "blue").unwrap();
        s.erase().unwrap();
        assert!(s.sessions(0, 9).unwrap().is_empty());
        assert_eq!(s.get("color").as_deref(), Some("blue"));
    }
    fn folder(what: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("side-eye-{what}-{}", std::process::id())); std::fs::create_dir_all(&d).unwrap(); d }
    /// Is this text anywhere in the data file or its journal?
    fn readable(path: &Path, text: &str) -> bool { ["", "-wal"].iter().any(|e| { let mut p = path.as_os_str().to_owned(); p.push(e); std::fs::read(p).is_ok_and(|b| b.windows(text.len()).any(|w| w == text.as_bytes())) }) }
    #[test]
    fn names_and_jokes_cannot_be_read_in_the_file() {
        let dir = folder("sealed"); let path = dir.join("a.db");
        let s = Store::open(&path).unwrap();
        s.save(&mut [row("secret-site.example", 10, 20)]).unwrap();
        s.add_remark("line {n}", "app:bank", "secret joke", 15, 1).unwrap();
        for t in ["secret-site", "secret joke", "app:bank"] { assert!(!readable(&path, t), "{t}") }
        drop(s);
        let s = Store::open(&path).unwrap();
        assert_eq!(s.sessions(1, 1).unwrap()[0].name, "secret-site.example");
        assert_eq!(s.last_used("secret-site.example", 5), Some(1));
        let r = &s.remarks_since(0)[0]; assert_eq!((r.line.as_str(), r.trigger.as_str(), r.text.as_str(), r.seen), ("line {n}", "app:bank", "secret joke", false));
        // a key from another Windows account
        s.set("seal", "00ff").unwrap(); drop(s);
        assert!(matches!(Store::open(&path), Err(Trouble::Locked)));
        Connection::open(&path).unwrap().execute_batch("DELETE FROM setting WHERE key='seal'").unwrap();
        assert!(matches!(Store::open(&path), Err(Trouble::Locked)), "never a new key over old names");
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn a_plain_file_is_sealed_and_loses_nothing() {
        let dir = folder("plain"); let path = dir.join("a.db");
        let old = Connection::open(&path).unwrap();
        old.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON; BEGIN;
            CREATE TABLE target(id INTEGER PRIMARY KEY, key TEXT NOT NULL UNIQUE, name TEXT NOT NULL, kind TEXT NOT NULL, video INTEGER NOT NULL);
            CREATE TABLE session(id INTEGER PRIMARY KEY, target INTEGER NOT NULL REFERENCES target(id), start INTEGER NOT NULL, end INTEGER NOT NULL, day INTEGER NOT NULL, visit INTEGER NOT NULL, private INTEGER NOT NULL, site INTEGER NOT NULL);
            CREATE INDEX session_day ON session(day, start); CREATE INDEX session_target ON session(target, day);
            CREATE TABLE remark(id INTEGER PRIMARY KEY, line TEXT NOT NULL, trigger TEXT NOT NULL, text TEXT NOT NULL, at INTEGER NOT NULL, day INTEGER NOT NULL, seen INTEGER NOT NULL);
            CREATE TABLE extra_line(id INTEGER PRIMARY KEY, trigger TEXT NOT NULL, level INTEGER NOT NULL, line TEXT NOT NULL);
            CREATE TABLE setting(key TEXT PRIMARY KEY, value TEXT NOT NULL);
            INSERT INTO target VALUES(1,'secret-a','Secret A','bank',0),(7,'secret-b','Secret B','',1);
            INSERT INTO session VALUES(1,1,10,20,1,1,0,0),(2,7,20,90,1,1,1,1),(3,1,90,95,1,0,0,0);
            INSERT INTO remark VALUES(4,'secret line','app:bank','secret text',50,1,1);
            INSERT INTO setting VALUES('color','3'),('welcomed','1');
            PRAGMA user_version=1; COMMIT;").unwrap();
        for i in 0..400 { old.execute("INSERT INTO target VALUES(?1,?2,'Secret Many','',0)", params![100 + i, format!("secret-{i}")]).unwrap(); }
        assert!(readable(&path, "secret-b"));
        drop(old);
        let mut s = Store::open(&path).unwrap();
        for _ in 0..2 {
            let got = s.sessions(1, 1).unwrap();
            assert_eq!(got.iter().map(|g| (g.key.as_str(), g.name.as_str(), g.kind.as_str(), g.video, g.start, g.end, g.visit, g.private, g.site)).collect::<Vec<_>>(), [("secret-a", "Secret A", "bank", false, 10, 20, true, false, false), ("secret-b", "Secret B", "", true, 20, 90, true, true, true), ("secret-a", "Secret A", "bank", false, 90, 95, false, false, false)]);
            let r = s.remarks_since(0); assert_eq!((r.len(), r[0].id, r[0].text.as_str(), r[0].seen), (1, 4, "secret text", true));
            assert_eq!((s.get("color").as_deref(), s.get("welcomed").as_deref()), (Some("3"), Some("1")));
            for t in ["secret", "Secret", "app:bank"] { assert!(!readable(&path, t), "{t} is still in the file") }
            drop(s); s = Store::open(&path).unwrap();
        }
        s.save(&mut [row("secret-a", 100, 110)]).unwrap();
        assert_eq!(s.db.query_row("SELECT count(*) FROM target", [], |r| r.get::<_, i64>(0)).unwrap(), 402, "the same app is still the same app");
        s.erase().unwrap(); s.save(&mut [row("after", 1, 2)]).unwrap();
        drop(s);
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn keeps_three_months() {
        let s = Store::memory();
        let today = crate::clock::day_of(crate::clock::from_local(chrono::NaiveDate::from_ymd_opt(2027, 5, 31).unwrap().and_hms_opt(12, 0, 0).unwrap()), 0);
        let from = crate::clock::three_months_before(today);
        assert_eq!(crate::clock::date(from), chrono::NaiveDate::from_ymd_opt(2027, 2, 28).unwrap());
        let put = |key: &str, day: Day| { let mut r = row(key, day as i64 * 86400, day as i64 * 86400 + 60); r.day = day; s.save(&mut [r]).unwrap(); s.add_remark("l", "t", "x", day as i64 * 86400, day).unwrap() };
        put("old", from - 1); put("both", from - 40); put("both", from);
        assert_eq!(s.trim(today).unwrap(), 0, "too few days to trust the clock");
        for d in 0..6 { put("new", today - d) }
        assert_eq!(s.trim(today + 2000).unwrap(), 0, "a clock years ahead deletes nothing");
        assert_eq!(s.trim(today).unwrap(), 2);
        assert_eq!((s.first_day(), s.sessions(0, 9_999_999).unwrap().len(), s.remarks_since(0).len()), (Some(from), 7, 7));
        assert_eq!(s.db.query_row("SELECT count(*) FROM target", [], |r| r.get::<_, i64>(0)).unwrap(), 2, "an app with nothing left is forgotten");
        assert_eq!(s.trim(today).unwrap(), 0);
        put("old", today); assert_eq!(s.last_used("old", today + 1), Some(today), "and can come back");
    }
    #[test]
    fn never_touches_a_bad_or_newer_file() {
        let dir = std::env::temp_dir().join(format!("side-eye-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bad = dir.join("bad.db");
        std::fs::write(&bad, b"this is not a database, it is a sad text file".repeat(50)).unwrap();
        let before = std::fs::read(&bad).unwrap();
        assert!(matches!(Store::open(&bad), Err(Trouble::Unreadable)));
        assert_eq!(before, std::fs::read(&bad).unwrap());
        let newer = dir.join("newer.db");
        Connection::open(&newer).unwrap().execute_batch("CREATE TABLE x(a); PRAGMA user_version=9").unwrap();
        assert!(matches!(Store::open(&newer), Err(Trouble::Newer)));
        let _ = std::fs::remove_dir_all(dir);
    }
}
