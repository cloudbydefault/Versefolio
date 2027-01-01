use crate::db::workspace::new_id;
use crate::error::{AppError, AppResult};
use crate::models::{
    PrayerCardDetail, PrayerCardFilter, PrayerCardSummary, PrayerItem, PrayerJournalEntry,
    VerseRef,
};
use chrono::Utc;
use rusqlite::{params, Connection};
use std::collections::HashMap;

const CARD_SELECT: &str = "SELECT c.id, c.title, c.purpose, c.theme, c.color, c.country, c.city,
    c.status, c.created_at, c.updated_at,
    (SELECT COUNT(*) FROM prayer_items p WHERE p.card_id = c.id),
    (SELECT COUNT(*) FROM prayer_journal_entries j WHERE j.card_id = c.id),
    (SELECT COUNT(*) FROM prayer_items p WHERE p.card_id = c.id AND p.is_answered = 1)";

fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

fn map_card_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PrayerCardSummary> {
    Ok(PrayerCardSummary {
        id: row.get(0)?,
        title: row.get(1)?,
        purpose: row.get(2)?,
        theme: row.get(3)?,
        color: row.get(4)?,
        country: row.get(5)?,
        city: row.get(6)?,
        status: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
        prayer_count: row.get(10)?,
        journal_entry_count: row.get(11)?,
        answered_prayer_count: row.get(12)?,
    })
}

fn filter_clause(filter: PrayerCardFilter) -> &'static str {
    match filter {
        PrayerCardFilter::Ongoing => "c.status = 'ongoing'",
        PrayerCardFilter::Archived => "c.status = 'archived'",
        PrayerCardFilter::Answered => {
            "EXISTS (SELECT 1 FROM prayer_items p WHERE p.card_id = c.id AND p.is_answered = 1)"
        }
        PrayerCardFilter::All => "1=1",
    }
}

pub fn list_prayer_cards(
    conn: &Connection,
    filter: PrayerCardFilter,
    search: Option<&str>,
) -> AppResult<Vec<PrayerCardSummary>> {
    let mut sql = format!(
        "{CARD_SELECT} FROM prayer_cards c WHERE {} ",
        filter_clause(filter)
    );
    let mut bind: Vec<String> = Vec::new();
    if let Some(q) = search.map(str::trim).filter(|s| !s.is_empty()) {
        let like = format!("%{q}%");
        sql.push_str(
            "AND (c.title LIKE ?1 COLLATE NOCASE OR c.theme LIKE ?1 COLLATE NOCASE
             OR c.country LIKE ?1 COLLATE NOCASE OR c.city LIKE ?1 COLLATE NOCASE
             OR EXISTS (
                SELECT 1 FROM prayer_items pi WHERE pi.card_id = c.id
                  AND (pi.title LIKE ?1 COLLATE NOCASE OR pi.body LIKE ?1 COLLATE NOCASE)
             )
             OR EXISTS (
                SELECT 1 FROM prayer_journal_entries je WHERE je.card_id = c.id
                  AND je.body LIKE ?1 COLLATE NOCASE
             )) ",
        );
        bind.push(like);
    }
    sql.push_str("ORDER BY c.updated_at DESC, c.title COLLATE NOCASE");
    let mut stmt = conn.prepare(&sql)?;
    let rows = if bind.is_empty() {
        stmt.query_map([], map_card_row)?
    } else {
        stmt.query_map(params![bind[0]], map_card_row)?
    };
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn get_prayer_card(conn: &Connection, card_id: &str) -> AppResult<PrayerCardDetail> {
    let summary = conn
        .query_row(
            &format!("{CARD_SELECT} FROM prayer_cards c WHERE c.id = ?1"),
            params![card_id],
            map_card_row,
        )
        .map_err(|_| AppError::msg("Prayer card not found"))?;

    let mut prayer_stmt = conn.prepare(
        "SELECT id, card_id, title, body, is_answered, answered_at, country, city,
                sort_order, created_at, updated_at
         FROM prayer_items WHERE card_id = ?1 ORDER BY sort_order, created_at",
    )?;
    let prayers: Vec<PrayerItem> = prayer_stmt
        .query_map(params![card_id], |r| {
            Ok(PrayerItem {
                id: r.get(0)?,
                card_id: r.get(1)?,
                title: r.get(2)?,
                body: r.get(3)?,
                is_answered: r.get::<_, i32>(4)? != 0,
                answered_at: r.get(5)?,
                country: r.get(6)?,
                city: r.get(7)?,
                sort_order: r.get(8)?,
                created_at: r.get(9)?,
                updated_at: r.get(10)?,
            })
        })?
        .collect::<Result<_, _>>()?;

    let mut journal_stmt = conn.prepare(
        "SELECT id, card_id, entry_kind, body, entry_date, country, city, created_at, updated_at
         FROM prayer_journal_entries WHERE card_id = ?1
         ORDER BY entry_date DESC, created_at DESC",
    )?;
    let journal_rows: Vec<(PrayerJournalEntry, String)> = journal_stmt
        .query_map(params![card_id], |r| {
            let id: String = r.get(0)?;
            let entry = PrayerJournalEntry {
                id: id.clone(),
                card_id: r.get(1)?,
                entry_kind: r.get(2)?,
                body: r.get(3)?,
                entry_date: r.get(4)?,
                country: r.get(5)?,
                city: r.get(6)?,
                created_at: r.get(7)?,
                updated_at: r.get(8)?,
                scripture_refs: vec![],
            };
            Ok((entry, id))
        })?
        .collect::<Result<_, _>>()?;

    let refs_by_entry = load_scripture_refs_for_card(conn, card_id)?;
    let journal = journal_rows
        .into_iter()
        .map(|(mut e, id)| {
            e.scripture_refs = refs_by_entry.get(&id).cloned().unwrap_or_default();
            e
        })
        .collect();

    Ok(PrayerCardDetail {
        summary,
        prayers,
        journal,
    })
}

fn load_scripture_refs_for_card(
    conn: &Connection,
    card_id: &str,
) -> AppResult<HashMap<String, Vec<VerseRef>>> {
    let mut stmt = conn.prepare(
        "SELECT r.entry_id, r.edition_id, r.osis_id, r.chapter, r.verse
         FROM prayer_journal_scripture_refs r
         JOIN prayer_journal_entries e ON e.id = r.entry_id
         WHERE e.card_id = ?1
         ORDER BY r.sort_order, r.id",
    )?;
    let mut map: HashMap<String, Vec<VerseRef>> = HashMap::new();
    for row in stmt.query_map(params![card_id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            VerseRef {
                edition_id: r.get(1)?,
                osis_id: r.get(2)?,
                chapter: r.get::<_, i64>(3)? as u32,
                verse: r.get::<_, i64>(4)? as u32,
            },
        ))
    })? {
        let (entry_id, vr) = row?;
        map.entry(entry_id).or_default().push(vr);
    }
    Ok(map)
}

pub fn create_prayer_card(
    conn: &Connection,
    title: &str,
    purpose: &str,
    theme: &str,
    color: &str,
    country: Option<&str>,
    city: Option<&str>,
) -> AppResult<PrayerCardSummary> {
    let id = new_id("prayer-card");
    let now = now_iso();
    conn.execute(
        "INSERT INTO prayer_cards (id, title, purpose, theme, color, country, city, status, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'ongoing', ?8, ?8)",
        params![id, title, purpose, theme, color, country, city, now],
    )?;
    get_prayer_card(conn, &id).map(|d| d.summary)
}

pub fn update_prayer_card(
    conn: &Connection,
    card_id: &str,
    title: &str,
    purpose: &str,
    theme: &str,
    color: &str,
    country: Option<&str>,
    city: Option<&str>,
) -> AppResult<PrayerCardSummary> {
    let now = now_iso();
    let n = conn.execute(
        "UPDATE prayer_cards SET title=?2, purpose=?3, theme=?4, color=?5,
         country=?6, city=?7, updated_at=?8 WHERE id=?1",
        params![card_id, title, purpose, theme, color, country, city, now],
    )?;
    if n == 0 {
        return Err(AppError::msg("Prayer card not found"));
    }
    get_prayer_card(conn, card_id).map(|d| d.summary)
}

pub fn set_prayer_card_status(conn: &Connection, card_id: &str, archived: bool) -> AppResult<()> {
    let status = if archived { "archived" } else { "ongoing" };
    let now = now_iso();
    let n = conn.execute(
        "UPDATE prayer_cards SET status=?2, updated_at=?3 WHERE id=?1",
        params![card_id, status, now],
    )?;
    if n == 0 {
        return Err(AppError::msg("Prayer card not found"));
    }
    Ok(())
}

pub fn delete_prayer_card(conn: &Connection, card_id: &str) -> AppResult<()> {
    let n = conn.execute("DELETE FROM prayer_cards WHERE id=?1", params![card_id])?;
    if n == 0 {
        return Err(AppError::msg("Prayer card not found"));
    }
    Ok(())
}

pub fn create_prayer_item(
    conn: &Connection,
    card_id: &str,
    title: &str,
    body: &str,
    country: Option<&str>,
    city: Option<&str>,
) -> AppResult<PrayerItem> {
    ensure_card(conn, card_id)?;
    let id = new_id("prayer-item");
    let now = now_iso();
    let sort_order: i32 = conn.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM prayer_items WHERE card_id=?1",
        params![card_id],
        |r| r.get(0),
    )?;
    let loc = resolve_location(conn, card_id, country, city)?;
    conn.execute(
        "INSERT INTO prayer_items (id, card_id, title, body, is_answered, answered_at, country, city,
         sort_order, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, 0, NULL, ?5, ?6, ?7, ?8, ?8)",
        params![id, card_id, title, body, loc.0, loc.1, sort_order, now],
    )?;
    touch_card(conn, card_id)?;
    get_prayer_item(conn, &id)
}

pub fn update_prayer_item(
    conn: &Connection,
    item_id: &str,
    title: &str,
    body: &str,
    country: Option<&str>,
    city: Option<&str>,
    request_date: Option<&str>,
    is_answered: Option<bool>,
) -> AppResult<PrayerItem> {
    let existing = get_prayer_item(conn, item_id)?;
    let now = now_iso();
    let created_at = request_date
        .map(|d| format!("{d}T12:00:00Z"))
        .unwrap_or(existing.created_at);
    let (answered, answered_at) = match is_answered {
        Some(true) => (1, existing.answered_at.or_else(|| Some(now.clone()))),
        Some(false) => (0, None),
        None => (
            i32::from(existing.is_answered),
            existing.answered_at,
        ),
    };
    let n = conn.execute(
        "UPDATE prayer_items SET title=?2, body=?3, country=?4, city=?5, created_at=?6,
         is_answered=?7, answered_at=?8, updated_at=?9 WHERE id=?1",
        params![
            item_id,
            title,
            body,
            country,
            city,
            created_at,
            answered,
            answered_at,
            now
        ],
    )?;
    if n == 0 {
        return Err(AppError::msg("Prayer not found"));
    }
    let item = get_prayer_item(conn, item_id)?;
    touch_card(conn, &item.card_id)?;
    Ok(item)
}

pub fn set_prayer_item_answered(
    conn: &Connection,
    item_id: &str,
    answered: bool,
) -> AppResult<PrayerItem> {
    let now = now_iso();
    let answered_at = if answered { Some(now.clone()) } else { None };
    let n = conn.execute(
        "UPDATE prayer_items SET is_answered=?2, answered_at=?3, updated_at=?4 WHERE id=?1",
        params![item_id, answered as i32, answered_at, now],
    )?;
    if n == 0 {
        return Err(AppError::msg("Prayer not found"));
    }
    let item = get_prayer_item(conn, item_id)?;
    touch_card(conn, &item.card_id)?;
    Ok(item)
}

pub fn delete_prayer_item(conn: &Connection, item_id: &str) -> AppResult<()> {
    let card_id: String = conn
        .query_row(
            "SELECT card_id FROM prayer_items WHERE id=?1",
            params![item_id],
            |r| r.get(0),
        )
        .map_err(|_| AppError::msg("Prayer not found"))?;
    conn.execute("DELETE FROM prayer_items WHERE id=?1", params![item_id])?;
    touch_card(conn, &card_id)?;
    Ok(())
}

pub fn create_journal_entry(
    conn: &Connection,
    card_id: &str,
    entry_kind: &str,
    body: &str,
    entry_date: &str,
    country: Option<&str>,
    city: Option<&str>,
    scripture_refs: &[VerseRef],
) -> AppResult<PrayerJournalEntry> {
    ensure_card(conn, card_id)?;
    validate_entry_kind(entry_kind)?;
    let id = new_id("prayer-journal");
    let now = now_iso();
    let loc = resolve_location(conn, card_id, country, city)?;
    conn.execute(
        "INSERT INTO prayer_journal_entries (id, card_id, entry_kind, body, entry_date, country, city, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)",
        params![id, card_id, entry_kind, body, entry_date, loc.0, loc.1, now],
    )?;
    replace_entry_scripture_refs(conn, &id, scripture_refs)?;
    touch_card(conn, card_id)?;
    get_journal_entry(conn, &id)
}

pub fn update_journal_entry(
    conn: &Connection,
    entry_id: &str,
    entry_kind: &str,
    body: &str,
    entry_date: &str,
    country: Option<&str>,
    city: Option<&str>,
    scripture_refs: &[VerseRef],
) -> AppResult<PrayerJournalEntry> {
    validate_entry_kind(entry_kind)?;
    let card_id: String = conn.query_row(
        "SELECT card_id FROM prayer_journal_entries WHERE id=?1",
        params![entry_id],
        |r| r.get(0),
    )?;
    let now = now_iso();
    conn.execute(
        "UPDATE prayer_journal_entries SET entry_kind=?2, body=?3, entry_date=?4,
         country=?5, city=?6, updated_at=?7 WHERE id=?1",
        params![entry_id, entry_kind, body, entry_date, country, city, now],
    )?;
    replace_entry_scripture_refs(conn, entry_id, scripture_refs)?;
    touch_card(conn, &card_id)?;
    get_journal_entry(conn, entry_id)
}

pub fn delete_journal_entry(conn: &Connection, entry_id: &str) -> AppResult<()> {
    let card_id: String = conn.query_row(
        "SELECT card_id FROM prayer_journal_entries WHERE id=?1",
        params![entry_id],
        |r| r.get(0),
    )?;
    conn.execute(
        "DELETE FROM prayer_journal_scripture_refs WHERE entry_id=?1",
        params![entry_id],
    )?;
    conn.execute(
        "DELETE FROM prayer_journal_entries WHERE id=?1",
        params![entry_id],
    )?;
    touch_card(conn, &card_id)?;
    Ok(())
}

pub fn attach_scripture_to_card(
    conn: &Connection,
    card_id: &str,
    refs: &[VerseRef],
) -> AppResult<PrayerJournalEntry> {
    if refs.is_empty() {
        return Err(AppError::msg("No scripture references provided"));
    }
    let edition = &refs[0].edition_id;
    let label = refs
        .iter()
        .map(|r| format!("{} {}:{}", r.osis_id, r.chapter, r.verse))
        .collect::<Vec<_>>()
        .join(", ");
    let body = format!("Scripture: {label} ({edition})");
    let today = Utc::now().format("%Y-%m-%d").to_string();
    create_journal_entry(conn, card_id, "scripture", &body, &today, None, None, refs)
}

fn replace_entry_scripture_refs(
    conn: &Connection,
    entry_id: &str,
    refs: &[VerseRef],
) -> AppResult<()> {
    conn.execute(
        "DELETE FROM prayer_journal_scripture_refs WHERE entry_id=?1",
        params![entry_id],
    )?;
    for (i, r) in refs.iter().enumerate() {
        conn.execute(
            "INSERT INTO prayer_journal_scripture_refs (entry_id, edition_id, osis_id, chapter, verse, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                entry_id,
                r.edition_id,
                r.osis_id,
                r.chapter,
                r.verse,
                i as i32
            ],
        )?;
    }
    Ok(())
}

fn get_prayer_item(conn: &Connection, item_id: &str) -> AppResult<PrayerItem> {
    conn.query_row(
        "SELECT id, card_id, title, body, is_answered, answered_at, country, city,
                sort_order, created_at, updated_at FROM prayer_items WHERE id=?1",
        params![item_id],
        |r| {
            Ok(PrayerItem {
                id: r.get(0)?,
                card_id: r.get(1)?,
                title: r.get(2)?,
                body: r.get(3)?,
                is_answered: r.get::<_, i32>(4)? != 0,
                answered_at: r.get(5)?,
                country: r.get(6)?,
                city: r.get(7)?,
                sort_order: r.get(8)?,
                created_at: r.get(9)?,
                updated_at: r.get(10)?,
            })
        },
    )
    .map_err(|_| AppError::msg("Prayer not found"))
}

fn get_journal_entry(conn: &Connection, entry_id: &str) -> AppResult<PrayerJournalEntry> {
    let mut entry = conn
        .query_row(
            "SELECT id, card_id, entry_kind, body, entry_date, country, city, created_at, updated_at
             FROM prayer_journal_entries WHERE id=?1",
            params![entry_id],
            |r| {
                Ok(PrayerJournalEntry {
                    id: r.get(0)?,
                    card_id: r.get(1)?,
                    entry_kind: r.get(2)?,
                    body: r.get(3)?,
                    entry_date: r.get(4)?,
                    country: r.get(5)?,
                    city: r.get(6)?,
                    created_at: r.get(7)?,
                    updated_at: r.get(8)?,
                    scripture_refs: vec![],
                })
            },
        )
        .map_err(|_| AppError::msg("Journal entry not found"))?;
    let refs = conn
        .prepare(
            "SELECT edition_id, osis_id, chapter, verse FROM prayer_journal_scripture_refs
             WHERE entry_id=?1 ORDER BY sort_order, id",
        )?
        .query_map(params![entry_id], |r| {
            Ok(VerseRef {
                edition_id: r.get(0)?,
                osis_id: r.get(1)?,
                chapter: r.get::<_, i64>(2)? as u32,
                verse: r.get::<_, i64>(3)? as u32,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    entry.scripture_refs = refs;
    Ok(entry)
}

fn ensure_card(conn: &Connection, card_id: &str) -> AppResult<()> {
    let exists: i64 = conn.query_row(
        "SELECT COUNT(*) FROM prayer_cards WHERE id=?1",
        params![card_id],
        |r| r.get(0),
    )?;
    if exists == 0 {
        return Err(AppError::msg("Prayer card not found"));
    }
    Ok(())
}

fn touch_card(conn: &Connection, card_id: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE prayer_cards SET updated_at=?2 WHERE id=?1",
        params![card_id, now_iso()],
    )?;
    Ok(())
}

fn resolve_location(
    conn: &Connection,
    card_id: &str,
    country: Option<&str>,
    city: Option<&str>,
) -> AppResult<(Option<String>, Option<String>)> {
    if country.is_some() || city.is_some() {
        return Ok((country.map(str::to_string), city.map(str::to_string)));
    }
    conn.query_row(
        "SELECT country, city FROM prayer_cards WHERE id=?1",
        params![card_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .map_err(AppError::from)
}

fn validate_entry_kind(kind: &str) -> AppResult<()> {
    match kind {
        "request" | "note" | "event" | "scripture" | "thanksgiving" | "answered" => Ok(()),
        _ => Err(AppError::msg(format!("Invalid journal entry kind: {kind}"))),
    }
}

pub fn migrate_workspace_v6(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS prayer_cards (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            purpose TEXT NOT NULL DEFAULT '',
            theme TEXT NOT NULL DEFAULT '',
            color TEXT NOT NULL DEFAULT '#6366f1',
            country TEXT,
            city TEXT,
            status TEXT NOT NULL DEFAULT 'ongoing'
                CHECK (status IN ('ongoing', 'archived')),
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS prayer_items (
            id TEXT PRIMARY KEY,
            card_id TEXT NOT NULL REFERENCES prayer_cards(id) ON DELETE CASCADE,
            title TEXT NOT NULL DEFAULT '',
            body TEXT NOT NULL DEFAULT '',
            is_answered INTEGER NOT NULL DEFAULT 0,
            answered_at TEXT,
            country TEXT,
            city TEXT,
            sort_order INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_prayer_items_card ON prayer_items(card_id);
        CREATE TABLE IF NOT EXISTS prayer_journal_entries (
            id TEXT PRIMARY KEY,
            card_id TEXT NOT NULL REFERENCES prayer_cards(id) ON DELETE CASCADE,
            entry_kind TEXT NOT NULL,
            body TEXT NOT NULL DEFAULT '',
            entry_date TEXT NOT NULL,
            country TEXT,
            city TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_prayer_journal_card ON prayer_journal_entries(card_id);
        CREATE TABLE IF NOT EXISTS prayer_journal_scripture_refs (
            id INTEGER PRIMARY KEY,
            entry_id TEXT NOT NULL REFERENCES prayer_journal_entries(id) ON DELETE CASCADE,
            edition_id TEXT NOT NULL,
            osis_id TEXT NOT NULL,
            chapter INTEGER NOT NULL,
            verse INTEGER NOT NULL,
            sort_order INTEGER NOT NULL DEFAULT 0
        );
        CREATE INDEX IF NOT EXISTS idx_prayer_scripture_entry ON prayer_journal_scripture_refs(entry_id);
        ",
    )?;
    Ok(())
}

pub fn prayer_card_count(conn: &Connection) -> u64 {
    conn.query_row("SELECT COUNT(*) FROM prayer_cards", [], |r| r.get(0))
        .unwrap_or(0)
}