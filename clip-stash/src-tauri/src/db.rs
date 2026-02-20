use crate::commands::ClipboardEntry;
use rusqlite::Connection;
use std::sync::Mutex;
use thiserror::Error;

const MAX_HISTORY_SIZE: i64 = 500;

#[derive(Error, Debug)]
pub enum DbError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Lock error")]
    Lock,
}

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn new(db_path: &str) -> Result<Self, DbError> {
        let conn = Connection::open(db_path)?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.initialize()?;
        Ok(db)
    }

    fn initialize(&self) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS clipboard_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                content TEXT NOT NULL,
                timestamp TEXT NOT NULL,
                source_app TEXT
            );
            CREATE INDEX IF NOT EXISTS idx_timestamp ON clipboard_history(timestamp DESC);",
        )?;
        Ok(())
    }

    pub fn insert_entry(
        &self,
        content: &str,
        timestamp: &str,
        source_app: Option<&str>,
    ) -> Result<i64, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute(
            "INSERT INTO clipboard_history (content, timestamp, source_app) VALUES (?1, ?2, ?3)",
            rusqlite::params![content, timestamp, source_app],
        )?;
        let id = conn.last_insert_rowid();

        // Enforce max history size
        conn.execute(
            "DELETE FROM clipboard_history WHERE id NOT IN (
                SELECT id FROM clipboard_history ORDER BY timestamp DESC LIMIT ?1
            )",
            [MAX_HISTORY_SIZE],
        )?;

        Ok(id)
    }

    pub fn get_recent_entries(&self, limit: i64) -> Result<Vec<ClipboardEntry>, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let mut stmt = conn.prepare(
            "SELECT id, content, timestamp, source_app FROM clipboard_history ORDER BY timestamp DESC LIMIT ?1",
        )?;
        let entries = stmt
            .query_map([limit], |row| {
                Ok(ClipboardEntry {
                    id: row.get(0)?,
                    content: row.get(1)?,
                    timestamp: row.get(2)?,
                    source_app: row.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(entries)
    }

    pub fn search_entries(&self, query: &str) -> Result<Vec<ClipboardEntry>, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let pattern = format!("%{}%", query);
        let mut stmt = conn.prepare(
            "SELECT id, content, timestamp, source_app FROM clipboard_history WHERE content LIKE ?1 ORDER BY timestamp DESC LIMIT 100",
        )?;
        let entries = stmt
            .query_map(rusqlite::params![pattern], |row| {
                Ok(ClipboardEntry {
                    id: row.get(0)?,
                    content: row.get(1)?,
                    timestamp: row.get(2)?,
                    source_app: row.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(entries)
    }

    pub fn get_entry_by_id(&self, id: i64) -> Result<Option<ClipboardEntry>, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let mut stmt = conn.prepare(
            "SELECT id, content, timestamp, source_app FROM clipboard_history WHERE id = ?1",
        )?;
        let result = stmt
            .query_row([id], |row| {
                Ok(ClipboardEntry {
                    id: row.get(0)?,
                    content: row.get(1)?,
                    timestamp: row.get(2)?,
                    source_app: row.get(3)?,
                })
            })
            .ok();
        Ok(result)
    }

    pub fn delete_entry(&self, id: i64) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute("DELETE FROM clipboard_history WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn clear_all(&self) -> Result<(), DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        conn.execute("DELETE FROM clipboard_history", [])?;
        Ok(())
    }

    pub fn get_latest_content(&self) -> Result<Option<String>, DbError> {
        let conn = self.conn.lock().map_err(|_| DbError::Lock)?;
        let mut stmt = conn.prepare(
            "SELECT content FROM clipboard_history ORDER BY timestamp DESC LIMIT 1",
        )?;
        let result = stmt
            .query_row([], |row| row.get::<_, String>(0))
            .ok();
        Ok(result)
    }
}
