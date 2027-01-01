use crate::db::workspace::new_id;
use crate::error::{AppError, AppResult};
use crate::models::PrayerCustomTheme;
use chrono::Utc;
use rusqlite::{params, Connection};

pub const BUILTIN_PRAYER_THEMES: &[&str] = &[
    "Family",
    "Spiritual growth",
    "Thanksgiving",
    "Health",
    "Mission",
    "Work",
    "Community",
    "Wisdom",
];

fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

pub fn normalize_theme_name(name: &str) -> String {
    name.trim().to_string()
}

pub fn is_builtin_prayer_theme(name: &str) -> bool {
    let n = normalize_theme_name(name);
    if n.is_empty() {
        return false;
    }
    BUILTIN_PRAYER_THEMES
        .iter()
        .any(|b| b.eq_ignore_ascii_case(&n))
}

fn validate_theme_name(conn: &Connection, name: &str, except_id: Option<&str>) -> AppResult<String> {
    let n = normalize_theme_name(name);
    if n.is_empty() {
        return Err(AppError::msg("Theme name cannot be empty"));
    }
    if is_builtin_prayer_theme(&n) {
        return Err(AppError::msg(format!(
            "“{n}” is a built-in theme; choose a different name"
        )));
    }
    let exists: i64 = if let Some(id) = except_id {
        conn.query_row(
            "SELECT COUNT(*) FROM prayer_custom_themes WHERE name = ?1 COLLATE NOCASE AND id != ?2",
            params![n, id],
            |r| r.get(0),
        )?
    } else {
        conn.query_row(
            "SELECT COUNT(*) FROM prayer_custom_themes WHERE name = ?1 COLLATE NOCASE",
            params![n],
            |r| r.get(0),
        )?
    };
    if exists > 0 {
        return Err(AppError::msg(format!("A theme named “{n}” already exists")));
    }
    Ok(n)
}

fn map_theme_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PrayerCustomTheme> {
    Ok(PrayerCustomTheme {
        id: row.get(0)?,
        name: row.get(1)?,
        default_color: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
    })
}

pub fn list_prayer_custom_themes(conn: &Connection) -> AppResult<Vec<PrayerCustomTheme>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, default_color, created_at, updated_at
         FROM prayer_custom_themes ORDER BY name COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([], map_theme_row)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
}

pub fn create_prayer_custom_theme(
    conn: &Connection,
    name: &str,
    default_color: Option<&str>,
) -> AppResult<PrayerCustomTheme> {
    let name = validate_theme_name(conn, name, None)?;
    let id = new_id("prayer-theme");
    let now = now_iso();
    conn.execute(
        "INSERT INTO prayer_custom_themes (id, name, default_color, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?4)",
        params![id, name, default_color, now],
    )?;
    get_prayer_custom_theme(conn, &id)
}

pub fn rename_prayer_custom_theme(
    conn: &Connection,
    theme_id: &str,
    new_name: &str,
) -> AppResult<PrayerCustomTheme> {
    let new_name = validate_theme_name(conn, new_name, Some(theme_id))?;
    let old_name: String = conn.query_row(
        "SELECT name FROM prayer_custom_themes WHERE id = ?1",
        params![theme_id],
        |r| r.get(0),
    )?;
    let tx = conn.unchecked_transaction()?;
    tx.execute(
        "UPDATE prayer_custom_themes SET name = ?2, updated_at = ?3 WHERE id = ?1",
        params![theme_id, new_name, now_iso()],
    )?;
    tx.execute(
        "UPDATE prayer_cards SET theme = ?2, updated_at = ?3 WHERE theme = ?1",
        params![old_name, new_name, now_iso()],
    )?;
    tx.commit()?;
    get_prayer_custom_theme(conn, theme_id)
}

pub fn set_prayer_custom_theme_color(
    conn: &Connection,
    theme_id: &str,
    default_color: Option<&str>,
) -> AppResult<PrayerCustomTheme> {
    conn.execute(
        "UPDATE prayer_custom_themes SET default_color = ?2, updated_at = ?3 WHERE id = ?1",
        params![theme_id, default_color, now_iso()],
    )?;
    get_prayer_custom_theme(conn, theme_id)
}

pub fn prayer_custom_theme_usage_count(conn: &Connection, theme_name: &str) -> AppResult<u32> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM prayer_cards WHERE theme = ?1",
        params![theme_name],
        |r| r.get(0),
    )?;
    Ok(n as u32)
}

pub fn delete_prayer_custom_theme(
    conn: &Connection,
    theme_id: &str,
    reassign_to: Option<&str>,
    clear_association: bool,
) -> AppResult<()> {
    let name: String = conn.query_row(
        "SELECT name FROM prayer_custom_themes WHERE id = ?1",
        params![theme_id],
        |r| r.get(0),
    )?;
    let usage = prayer_custom_theme_usage_count(conn, &name)?;
    if usage > 0 {
        if let Some(target) = reassign_to.map(str::trim).filter(|s| !s.is_empty()) {
            let target = if is_builtin_prayer_theme(target) {
                normalize_theme_name(target)
            } else {
                validate_theme_name(conn, target, None)?
            };
            conn.execute(
                "UPDATE prayer_cards SET theme = ?2, updated_at = ?3 WHERE theme = ?1",
                params![name, target, now_iso()],
            )?;
        } else if clear_association {
            conn.execute(
                "UPDATE prayer_cards SET theme = '', updated_at = ?2 WHERE theme = ?1",
                params![name, now_iso()],
            )?;
        } else {
            return Err(AppError::msg(format!(
                "{usage} prayer card(s) use this theme; reassign or clear the association first"
            )));
        }
    }
    let n = conn.execute(
        "DELETE FROM prayer_custom_themes WHERE id = ?1",
        params![theme_id],
    )?;
    if n == 0 {
        return Err(AppError::msg("Custom theme not found"));
    }
    Ok(())
}

pub fn get_prayer_custom_theme(conn: &Connection, theme_id: &str) -> AppResult<PrayerCustomTheme> {
    conn.query_row(
        "SELECT id, name, default_color, created_at, updated_at FROM prayer_custom_themes WHERE id = ?1",
        params![theme_id],
        map_theme_row,
    )
    .map_err(|_| AppError::msg("Custom theme not found"))
}

pub fn migrate_workspace_v7(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS prayer_custom_themes (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL UNIQUE COLLATE NOCASE,
            default_color TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_prayer_custom_themes_name ON prayer_custom_themes(name COLLATE NOCASE);
        ",
    )?;
    sync_prayer_custom_themes_from_cards(conn)?;
    Ok(())
}

pub fn sync_prayer_custom_themes_from_cards(conn: &Connection) -> AppResult<()> {
    let mut stmt = conn.prepare("SELECT DISTINCT trim(theme) FROM prayer_cards WHERE trim(theme) != ''")?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
    for row in rows {
        let raw = row?;
        if is_builtin_prayer_theme(&raw) {
            continue;
        }
        let name = normalize_theme_name(&raw);
        if name.is_empty() || is_builtin_prayer_theme(&name) {
            continue;
        }
        let exists: i64 = conn.query_row(
            "SELECT COUNT(*) FROM prayer_custom_themes WHERE name = ?1 COLLATE NOCASE",
            params![name],
            |r| r.get(0),
        )?;
        if exists > 0 {
            continue;
        }
        let id = new_id("prayer-theme");
        let now = now_iso();
        let _ = conn.execute(
            "INSERT INTO prayer_custom_themes (id, name, default_color, created_at, updated_at)
             VALUES (?1, ?2, NULL, ?3, ?3)",
            params![id, name, now],
        );
    }
    Ok(())
}