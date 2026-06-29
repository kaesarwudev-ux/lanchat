pub mod queries;
pub mod schema;

use rusqlite::{Connection, OpenFlags};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DbError {
    #[error("Database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Migration error: {0}")]
    Migration(String),
    #[error("Initialization error: {0}")]
    Init(String),
}

/// Thread-safe database connection manager
#[derive(Clone)]
pub struct Database {
    // For a local app, a single shared connection with a mutex is often sufficient
    // since SQLite handles concurrent reads/writes well in WAL mode.
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    /// Initialize a new or existing database at the given path
    pub fn new(path: Option<PathBuf>) -> Result<Self, DbError> {
        let conn = match path {
            Some(p) => {
                // Ensure directory exists
                if let Some(parent) = p.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| {
                        DbError::Init(format!("Failed to create DB directory: {}", e))
                    })?;
                }
                Connection::open_with_flags(
                    &p,
                    OpenFlags::SQLITE_OPEN_READ_WRITE
                        | OpenFlags::SQLITE_OPEN_CREATE
                        | OpenFlags::SQLITE_OPEN_URI,
                )?
            }
            None => Connection::open_in_memory()?,
        };

        // Enable WAL mode for better concurrency
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;

        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };

        // Run migrations
        db.run_migrations()?;

        Ok(db)
    }

    /// Access the underlying connection
    pub fn get_conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap()
    }

    /// Run all necessary migrations
    fn run_migrations(&self) -> Result<(), DbError> {
        let conn = self.get_conn();

        // Simple migration system for now: just execute the full schema
        // In a production app, we would use a migration table to track versions
        conn.execute_batch(schema::SCHEMA_SQL)
            .map_err(|e| DbError::Migration(e.to_string()))?;

        Ok(())
    }
}
