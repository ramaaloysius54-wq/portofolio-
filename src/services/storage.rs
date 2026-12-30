use crate::models::Inquiry;
use rusqlite::{Connection, OptionalExtension, params};
use std::{fs, io, path::Path, sync::Mutex, time::Duration};

pub struct Inbox(Mutex<Connection>);

impl Inbox {
    pub fn open(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        if let Some(dir) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(dir)?;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            fs::OpenOptions::new()
                .create(true)
                .truncate(false)
                .write(true)
                .mode(0o600)
                .open(path)?;
        }
        let db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(3))?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS inquiries (
               id TEXT PRIMARY KEY,
               created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ','now')),
               name TEXT NOT NULL, email TEXT NOT NULL, message TEXT NOT NULL
            ) STRICT;",
        )?;
        Ok(Self(Mutex::new(db)))
    }

    pub fn add(&self, item: Inquiry) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let id = uuid::Uuid::new_v4().to_string();
        let db = self
            .0
            .lock()
            .map_err(|_| io::Error::other("database lock"))?;
        db.execute(
            "INSERT INTO inquiries(id,name,email,message) VALUES(?1,?2,?3,?4)",
            params![id, item.name, item.email, item.message],
        )?;
        Ok(id)
    }

    pub fn ready(&self) -> bool {
        self.0.lock().is_ok_and(|db| {
            db.query_row("SELECT 1 FROM inquiries LIMIT 1", [], |_| Ok(()))
                .optional()
                .is_ok()
        })
    }
}

/// Local-only, read-only inspection for the operator. One JSON object per line.
pub fn print_inbox(path: &Path, limit: u32) -> Result<(), Box<dyn std::error::Error>> {
    use rusqlite::OpenFlags;
    use std::io::Write;
    if !(1..=100).contains(&limit) {
        return Err("Gunakan batas 1 sampai 100 pesan.".into());
    }
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.busy_timeout(Duration::from_secs(3))?;
    let mut statement = db.prepare(
        "SELECT id,created_at,name,email,message FROM inquiries ORDER BY rowid DESC LIMIT ?1",
    )?;
    let rows = statement.query_map([limit], |row| {
        Ok(serde_json::json!({
            "id":row.get::<_,String>(0)?,
            "created_at":row.get::<_,String>(1)?,
            "name":row.get::<_,String>(2)?,
            "email":row.get::<_,String>(3)?,
            "message":row.get::<_,String>(4)?
        }))
    })?;
    let mut out = io::stdout().lock();
    for row in rows {
        writeln!(out, "{}", row?)?;
    }
    Ok(())
}
