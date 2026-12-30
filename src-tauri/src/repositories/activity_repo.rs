use rusqlite::{params, Connection};

use crate::error::AppResult;
use crate::models::auth::ActivityLogItem;
use crate::utils::date::now_iso;

pub fn log_activity(
    conn: &Connection,
    user_id: Option<i64>,
    action: &str,
    entity_type: &str,
    entity_id: Option<i64>,
    description: &str,
) -> AppResult<()> {
    let now = now_iso();
    conn.execute(
        "INSERT INTO activity_logs (user_id, action, entity_type, entity_id, description, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![user_id, action, entity_type, entity_id, description, now],
    )?;
    Ok(())
}

pub fn list_activity_logs(conn: &Connection, limit: i64) -> AppResult<Vec<ActivityLogItem>> {
    let mut stmt = conn.prepare(
        "SELECT a.id, a.user_id, u.username, a.action, a.entity_type, a.entity_id, a.description, a.created_at
         FROM activity_logs a
         LEFT JOIN users u ON u.id = a.user_id
         ORDER BY a.id DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], |row| {
        Ok(ActivityLogItem {
            id: row.get(0)?,
            user_id: row.get(1)?,
            username: row.get(2)?,
            action: row.get(3)?,
            entity_type: row.get(4)?,
            entity_id: row.get(5)?,
            description: row.get(6)?,
            created_at: row.get(7)?,
        })
    })?;

    let mut items = Vec::new();
    for r in rows {
        items.push(r?);
    }
    Ok(items)
}
