use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{AppError, AppResult};
use crate::models::auth::{OpdSettings, UpdateOpdSettingsInput, UserInfo};
use crate::utils::date::now_iso;

pub struct UserAuthRecord {
    pub user: UserInfo,
    pub password_hash: String,
}

pub fn find_user_by_username(conn: &Connection, username: &str) -> AppResult<Option<UserAuthRecord>> {
    let row = conn
        .query_row(
            "SELECT id, username, full_name, role, is_active, password_hash
             FROM users WHERE LOWER(username) = LOWER(?1)",
            params![username.trim()],
            |r| {
                Ok(UserAuthRecord {
                    user: UserInfo {
                        id: r.get(0)?,
                        username: r.get(1)?,
                        full_name: r.get(2)?,
                        role: r.get(3)?,
                        is_active: r.get::<_, i64>(4)? != 0,
                    },
                    password_hash: r.get(5)?,
                })
            },
        )
        .optional()?;
    Ok(row)
}

pub fn find_user_by_id(conn: &Connection, user_id: i64) -> AppResult<Option<UserAuthRecord>> {
    let row = conn
        .query_row(
            "SELECT id, username, full_name, role, is_active, password_hash
             FROM users WHERE id = ?1",
            params![user_id],
            |r| {
                Ok(UserAuthRecord {
                    user: UserInfo {
                        id: r.get(0)?,
                        username: r.get(1)?,
                        full_name: r.get(2)?,
                        role: r.get(3)?,
                        is_active: r.get::<_, i64>(4)? != 0,
                    },
                    password_hash: r.get(5)?,
                })
            },
        )
        .optional()?;
    Ok(row)
}

pub fn update_user_password(conn: &Connection, user_id: i64, new_hash: &str) -> AppResult<()> {
    let now = now_iso();
    let changed = conn.execute(
        "UPDATE users SET password_hash = ?1, updated_at = ?2 WHERE id = ?3",
        params![new_hash, now, user_id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound("Akun operator tidak ditemukan".to_string()));
    }
    Ok(())
}

pub fn update_user_profile(
    conn: &Connection,
    user_id: i64,
    username: &str,
    full_name: &str,
) -> AppResult<UserInfo> {
    let now = now_iso();
    let changed = conn.execute(
        "UPDATE users SET username = ?1, full_name = ?2, updated_at = ?3 WHERE id = ?4",
        params![username.trim(), full_name.trim(), now, user_id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound("Akun operator tidak ditemukan".to_string()));
    }
    Ok(find_user_by_id(conn, user_id)?
        .ok_or_else(|| AppError::NotFound("Akun operator tidak ditemukan".to_string()))?
        .user)
}

pub fn get_opd_settings(conn: &Connection) -> AppResult<OpdSettings> {
    let row = conn.query_row(
        "SELECT opd_name, opd_short_name, address, city, phone, email, logo_path,
                signer_name, signer_nip, signer_title, lra_luar_daerah, lra_dalam_daerah, updated_at
         FROM opd_settings WHERE id = 1",
        [],
        |r| {
            Ok(OpdSettings {
                opd_name: r.get(0)?,
                opd_short_name: r.get(1)?,
                address: r.get(2)?,
                city: r.get(3)?,
                phone: r.get(4)?,
                email: r.get(5)?,
                logo_path: r.get(6)?,
                logo_data_url: None,
                signer_name: r.get(7)?,
                signer_nip: r.get(8)?,
                signer_title: r.get(9)?,
                lra_luar_daerah: r.get(10)?,
                lra_dalam_daerah: r.get(11)?,
                updated_at: r.get(12)?,
            })
        },
    )?;
    Ok(row)
}

pub fn update_opd_settings(conn: &Connection, input: &UpdateOpdSettingsInput) -> AppResult<OpdSettings> {
    let now = now_iso();
    conn.execute(
        "UPDATE opd_settings
         SET opd_name = ?1, opd_short_name = ?2, address = ?3, city = ?4, phone = ?5, email = ?6,
             signer_name = ?7, signer_nip = ?8, signer_title = ?9, lra_luar_daerah = ?10, lra_dalam_daerah = ?11, updated_at = ?12
         WHERE id = 1",
        params![
            input.opd_name.trim(),
            input.opd_short_name.trim(),
            input.address.trim(),
            input.city.trim(),
            input.phone.trim(),
            input.email.trim(),
            input.signer_name.trim(),
            input.signer_nip.trim(),
            input.signer_title.trim(),
            input.lra_luar_daerah,
            input.lra_dalam_daerah,
            now,
        ],
    )?;
    get_opd_settings(conn)
}

pub fn update_opd_logo_path(conn: &Connection, logo_path: Option<&str>) -> AppResult<OpdSettings> {
    let now = now_iso();
    conn.execute(
        "UPDATE opd_settings SET logo_path = ?1, updated_at = ?2 WHERE id = 1",
        params![logo_path, now],
    )?;
    get_opd_settings(conn)
}
