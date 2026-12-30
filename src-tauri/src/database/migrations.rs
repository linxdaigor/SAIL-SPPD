use rusqlite::{params, Connection};

use crate::database::schema::{
    MIGRATION_001_NAME, MIGRATION_001_SQL, MIGRATION_002_NAME, MIGRATION_002_SQL,
    MIGRATION_003_NAME, MIGRATION_003_SQL,
};
use crate::error::AppResult;
use crate::utils::{date::now_iso, password::hash_password};

pub fn run_migrations(conn: &mut Connection) -> AppResult<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL
        );",
    )?;

    let already_applied: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 1)",
        [],
        |row| row.get(0),
    )?;

    if !already_applied {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_001_SQL)?;

        let now = now_iso();
        let default_hash = hash_password("admin123")?;
        tx.execute(
            "INSERT INTO users (username, password_hash, full_name, role, is_active, created_at, updated_at)
             VALUES (?1, ?2, ?3, 'admin', 1, ?4, ?4)",
            params!["admin", default_hash, "Administrator BKAD", now],
        )?;

        tx.execute(
            "INSERT INTO opd_settings (id, opd_name, opd_short_name, address, city, phone, email, signer_name, signer_nip, signer_title, updated_at)
             VALUES (1, 'Badan Keuangan dan Aset Daerah (BKAD)', 'BKAD', '', '', '', '', '', '', 'Kepala Badan Keuangan dan Aset Daerah', ?1)",
            params![now],
        )?;

        tx.execute(
            "INSERT INTO schema_migrations (version, name, applied_at) VALUES (1, ?1, ?2)",
            params![MIGRATION_001_NAME, now],
        )?;
        tx.commit()?;
    }

    let m2_applied: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 2)",
        [],
        |row| row.get(0),
    )?;

    if !m2_applied {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_002_SQL)?;
        let now = now_iso();
        tx.execute(
            "INSERT INTO schema_migrations (version, name, applied_at) VALUES (2, ?1, ?2)",
            params![MIGRATION_002_NAME, now],
        )?;
        tx.commit()?;
    }

    let m3_applied: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 3)",
        [],
        |row| row.get(0),
    )?;

    if !m3_applied {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_003_SQL)?;
        let now = now_iso();
        tx.execute(
            "INSERT INTO schema_migrations (version, name, applied_at) VALUES (3, ?1, ?2)",
            params![MIGRATION_003_NAME, now],
        )?;
        tx.commit()?;
    }

    Ok(())
}
