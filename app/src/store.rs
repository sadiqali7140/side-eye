//! The one data file. Everything else asks here.
use crate::apps::Ident;
use crate::clock::{Day, Ts};
use rusqlite::{Connection, OptionalExtension, params};
use std::path::{Path, PathBuf};

pub const VERSION: i64 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble { Unreadable, Newer, Full, Stopped }

/// One unbroken stretch in one app. `id` is set once it is in the file.
#[derive(Debug, Clone, PartialEq)]
pub struct Row { pub id: Option<i64>, pub ident: Ident, pub start: Ts, pub end: Ts, pub day: Day, pub visit: bool }

#[derive(Debug, Clone, PartialEq)]
pub struct Session { pub key: String, pub name: String, pub kind: String, pub video: bool, pub start: Ts, pub end: Ts, pub day: Day, pub visit: bool, pub private: bool, pub site: bool }

#[derive(Debug, Clone, PartialEq)]
pub struct Remark { pub id: i64, pub line: String, pub trigger: String, pub text: String, pub at: Ts, pub day: Day, pub seen: bool }

pub struct Store { db: Connection }

pub fn default_path() -> PathBuf {
    if let Some(p) = std::env::var_os("SIDE_EYE_DATA") { return p.into() }
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("side-eye").join("side-eye.db")
}

fn trouble(e: rusqlite::Error) -> Trouble {
    match e.sqlite_error_code() { Some(rusqlite::ErrorCode::DiskFull) => Trouble::Full, _ => Trouble::Unreadable }
}
type R<T> = Result<T, Trouble>;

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
        db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA foreign_keys=ON; PRAGMA cache_size=-512;").map_err(trouble)?;
        if v == 0 {
            db.execute_batch(&format!("BEGIN;
                CREATE TABLE target(id INTEGER PRIMARY KEY, key TEXT NOT NULL UNIQUE, name TEXT NOT NULL, kind TEXT NOT NULL, video INTEGER NOT NULL);
                CREATE TABLE session(id INTEGER PRIMARY KEY, target INTEGER NOT NULL REFERENCES target(id), start INTEGER NOT NULL, end INTEGER NOT NULL, day INTEGER NOT NULL, visit INTEGER NOT NULL, private INTEGER NOT NULL, site INTEGER NOT NULL);
                CREATE INDEX session_day ON session(day, start);
                CREATE INDEX session_target ON session(target, day);
                CREATE TABLE remark(id INTEGER PRIMARY KEY, line TEXT NOT NULL, trigger TEXT NOT NULL, text TEXT NOT NULL, at INTEGER NOT NULL, day INTEGER NOT NULL, seen INTEGER NOT NULL);
                CREATE TABLE extra_line(id INTEGER PRIMARY KEY, trigger TEXT NOT NULL, level INTEGER NOT NULL, line TEXT NOT NULL);
                CREATE TABLE setting(key TEXT PRIMARY KEY, value TEXT NOT NULL);
                PRAGMA user_version={VERSION}; COMMIT;")).map_err(trouble)?;
        }
        // proves the file can be written, not only read
        db.execute("INSERT INTO setting VALUES('opened','1') ON CONFLICT(key) DO UPDATE SET value=value+1", []).map_err(trouble)?;
        Ok(Store { db })
    }

    pub fn save(&self, rows: &mut [Row]) -> R<()> {
        let tx = self.db.unchecked_transaction().map_err(trouble)?;
        let mut ids = Vec::with_capacity(rows.len());
        for r in rows.iter() {
            let i = &r.ident;
            ids.push(match r.id {
                Some(id) => { tx.execute("UPDATE session SET end=max(end,?2) WHERE id=?1", params![id, r.end]).map_err(trouble)?; id }
                None => {
                    tx.execute("INSERT INTO target(key,name,kind,video) VALUES(?1,?2,?3,?4) ON CONFLICT(key) DO UPDATE SET name=?2,kind=?3,video=?4", params![i.key, i.name, i.kind, i.video]).map_err(trouble)?;
                    tx.execute("INSERT INTO session(target,start,end,day,visit,private,site) SELECT id,?2,?3,?4,?5,?6,?7 FROM target WHERE key=?1", params![i.key, r.start, r.end, r.day, r.visit, i.private, i.site]).map_err(trouble)?;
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
        let mut q = self.db.prepare_cached("SELECT t.key,t.name,t.kind,t.video,s.start,s.end,s.day,s.visit,s.private,s.site FROM session s JOIN target t ON t.id=s.target WHERE s.day BETWEEN ?1 AND ?2 ORDER BY s.start,s.id").map_err(trouble)?;
        let rows = q.query_map([from, to], |r| Ok(Session { key: r.get(0)?, name: r.get(1)?, kind: r.get(2)?, video: r.get(3)?, start: r.get(4)?, end: r.get(5)?, day: r.get(6)?, visit: r.get(7)?, private: r.get(8)?, site: r.get(9)? })).map_err(trouble)?;
        rows.collect::<Result<_, _>>().map_err(trouble)
    }
    pub fn first_day(&self) -> Option<Day> { self.db.query_row("SELECT min(day) FROM session", [], |r| r.get(0)).ok().flatten() }
    /// The last day before `day` on which this app was used.
    pub fn last_used(&self, key: &str, before: Day) -> Option<Day> {
        self.db.query_row("SELECT max(s.day) FROM session s JOIN target t ON t.id=s.target WHERE t.key=?1 AND s.day<?2", params![key, before], |r| r.get(0)).ok().flatten()
    }

    pub fn remarks_since(&self, at: Ts) -> Vec<Remark> {
        let Ok(mut q) = self.db.prepare_cached("SELECT id,line,trigger,text,at,day,seen FROM remark WHERE at>=?1 ORDER BY at,id") else { return vec![] };
        q.query_map([at], |r| Ok(Remark { id: r.get(0)?, line: r.get(1)?, trigger: r.get(2)?, text: r.get(3)?, at: r.get(4)?, day: r.get(5)?, seen: r.get(6)? })).map(|r| r.flatten().collect()).unwrap_or_default()
    }
    pub fn add_remark(&self, line: &str, trigger: &str, text: &str, at: Ts, day: Day) -> R<()> {
        self.db.execute("INSERT INTO remark(line,trigger,text,at,day,seen) VALUES(?1,?2,?3,?4,?5,0)", params![line, trigger, text, at, day]).map(|_| ()).map_err(trouble)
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
