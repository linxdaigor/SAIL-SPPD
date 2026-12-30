use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rusqlite::Connection;

use crate::database::migrations::run_migrations;
use crate::error::AppResult;

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub base_dir: PathBuf,
    pub db_path: PathBuf,
    pub backups_dir: PathBuf,
    pub exports_dir: PathBuf,
    pub imports_dir: PathBuf,
    pub logs_dir: PathBuf,
    pub config_dir: PathBuf,
    pub evidences_dir: PathBuf,
}

impl AppPaths {
    pub fn initialize(base_dir: PathBuf) -> AppResult<Self> {
        let db_dir = base_dir.join("database");
        let backups_dir = base_dir.join("backups");
        let exports_dir = base_dir.join("exports");
        let imports_dir = base_dir.join("imports");
        let logs_dir = base_dir.join("logs");
        let config_dir = base_dir.join("config");
        let evidences_dir = base_dir.join("evidences");

        for dir in [
            &base_dir,
            &db_dir,
            &backups_dir,
            &exports_dir,
            &imports_dir,
            &logs_dir,
            &config_dir,
            &evidences_dir,
        ] {
            std::fs::create_dir_all(dir)?;
        }

        Ok(Self {
            base_dir,
            db_path: db_dir.join("sail_sppd.sqlite"),
            backups_dir,
            exports_dir,
            imports_dir,
            logs_dir,
            config_dir,
            evidences_dir,
        })
    }
}

pub struct DbState {
    pub conn: Mutex<Connection>,
    pub paths: AppPaths,
    pub current_user_id: Mutex<Option<i64>>,
}

pub fn open_configured_connection(db_path: &Path) -> AppResult<Connection> {
    let conn = Connection::open(db_path)?;
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA busy_timeout = 5000;",
    )?;
    Ok(conn)
}

pub fn initialize_database(paths: AppPaths) -> AppResult<DbState> {
    let mut conn = open_configured_connection(&paths.db_path)?;
    run_migrations(&mut conn)?;
    Ok(DbState {
        conn: Mutex::new(conn),
        paths,
        current_user_id: Mutex::new(None),
    })
}

#[cfg(test)]
pub fn initialize_in_memory_for_test() -> AppResult<Connection> {
    let mut conn = Connection::open_in_memory()?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    run_migrations(&mut conn)?;
    Ok(conn)
}
