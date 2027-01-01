use crate::db::scripture::verse_display;
use crate::error::{AppError, AppResult};
use crate::models::{
    SpaceItemDetail, SpaceItemVerse, SpaceNoteRef, SpaceSummary, TagInfo, VerseRef,
};
use chrono::Utc;
use rusqlite::{params, Connection};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub const WORKSPACE_SCHEMA_VERSION: i64 = 7;

pub(crate) const SPACE_ITEM_SELECT: &str = "SELECT id, space_id, sort_order, edition_id, note, item_kind, lexical_strong, lexical_lemma,
                lexical_language, lexical_label, title, body_markdown, updated_at, reference_kind, reference_entity_id";

pub(crate) fn map_space_item_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<SpaceItemDetail> {
    Ok(SpaceItemDetail {
        id: row.get(0)?,
        space_id: row.get(1)?,
        sort_order: row.get(2)?,
        edition_id: row.get(3)?,
        note: row.get(4)?,
        verses: vec![],
        tags: vec![],
        item_kind: row.get(5)?,
        lexical_strong: row.get(6)?,
        lexical_lemma: row.get(7)?,
        lexical_language: row.get(8)?,
        lexical_label: row.get(9)?,
        title: row.get(10)?,
        body_markdown: row.get(11)?,
        updated_at: row.get(12)?,
        reference_kind: row.get(13).ok(),
        reference_entity_id: row.get(14).ok(),
        note_refs: vec![],
    })
}

pub fn read_workspace_schema_version(conn: &Connection) -> i64 {
    conn.query_row(
        "SELECT CAST(value AS INTEGER) FROM schema_meta WHERE key='workspace_schema_version'",
        [],
        |r| r.get(0),
    )
    .unwrap_or(1)
}

pub(crate) struct SpaceRow {
    pub id: String,
    pub name: String,
    pub note: Option<String>,
    pub description: Option<String>,
    pub parent_id: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub sort_order: i32,
    pub is_expanded: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl SpaceRow {
    pub fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            name: row.get(1)?,
            note: row.get(2)?,
            description: row.get(3)?,
            parent_id: row.get(4)?,
            icon: row.get(5)?,
            color: row.get(6)?,
            sort_order: row.get(7)?,
            is_expanded: row.get(8)?,
            created_at: row.get(9)?,
            updated_at: row.get(10)?,
        })
    }

    pub fn into_summary(self, conn: &Connection) -> AppResult<SpaceSummary> {
        let item_count: u32 = conn.query_row(
            "SELECT COUNT(*) FROM space_items WHERE space_id = ?1",
            params![self.id],
            |r| r.get(0),
        )?;
        let child_count: u32 = conn.query_row(
            "SELECT COUNT(*) FROM spaces WHERE parent_id = ?1",
            params![self.id],
            |r| r.get(0),
        )?;
        Ok(SpaceSummary {
            id: self.id,
            name: self.name,
            note: self.note,
            description: self.description,
            parent_id: self.parent_id,
            icon: self.icon,
            color: self.color,
            sort_order: self.sort_order,
            is_expanded: self.is_expanded != 0,
            item_count,
            child_count,
            updated_at: self.updated_at,
            created_at: Some(self.created_at),
        })
    }
}

pub fn backup_workspace_db(workspace_path: &std::path::Path) -> AppResult<std::path::PathBuf> {
    use crate::db::sqlite_file_backup_verified;
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let backup = workspace_path.with_extension(format!("sqlite.backup-{stamp}"));
    sqlite_file_backup_verified(workspace_path, &backup)?;
    Ok(backup)
}

pub fn migrate_workspace(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS schema_meta (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS spaces (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            note TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS space_items (
            id TEXT PRIMARY KEY,
            space_id TEXT NOT NULL REFERENCES spaces(id) ON DELETE CASCADE,
            sort_order INTEGER NOT NULL,
            edition_id TEXT NOT NULL,
            note TEXT,
            created_at TEXT NOT NULL,
            capture_key TEXT NOT NULL,
            UNIQUE (space_id, capture_key)
        );
        CREATE TABLE IF NOT EXISTS space_item_verses (
            id INTEGER PRIMARY KEY,
            space_item_id TEXT NOT NULL REFERENCES space_items(id) ON DELETE CASCADE,
            sort_order INTEGER NOT NULL,
            edition_id TEXT NOT NULL,
            osis_id TEXT NOT NULL,
            chapter INTEGER NOT NULL,
            verse INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS tags (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL UNIQUE COLLATE NOCASE
        );
        CREATE TABLE IF NOT EXISTS space_tags (
            space_id TEXT NOT NULL REFERENCES spaces(id) ON DELETE CASCADE,
            tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
            PRIMARY KEY (space_id, tag_id)
        );
        CREATE TABLE IF NOT EXISTS space_item_tags (
            space_item_id TEXT NOT NULL REFERENCES space_items(id) ON DELETE CASCADE,
            tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
            PRIMARY KEY (space_item_id, tag_id)
        );
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        INSERT OR IGNORE INTO schema_meta (key, value) VALUES ('workspace_schema_version', '1');
        ",
    )?;
    let ver: i64 = conn
        .query_row(
            "SELECT CAST(value AS INTEGER) FROM schema_meta WHERE key='workspace_schema_version'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(1);
    if ver < 2 {
        for sql in [
            "ALTER TABLE space_items ADD COLUMN item_kind TEXT NOT NULL DEFAULT 'passage'",
            "ALTER TABLE space_items ADD COLUMN lexical_strong TEXT",
            "ALTER TABLE space_items ADD COLUMN lexical_lemma TEXT",
            "ALTER TABLE space_items ADD COLUMN lexical_language TEXT",
            "ALTER TABLE space_items ADD COLUMN lexical_label TEXT",
        ] {
            let _ = conn.execute(sql, []);
        }
        conn.execute(
            "UPDATE schema_meta SET value='2' WHERE key='workspace_schema_version'",
            [],
        )?;
    }
    let ver = read_workspace_schema_version(conn);
    if ver < 3 {
        migrate_workspace_v3(conn)?;
        conn.execute(
            "UPDATE schema_meta SET value='3' WHERE key='workspace_schema_version'",
            [],
        )?;
    }
    let ver = read_workspace_schema_version(conn);
    if ver < 4 {
        if let Some(path) = conn.path() {
            let path = std::path::Path::new(path);
            if !path.as_os_str().is_empty() && path.exists() {
                backup_workspace_db(path)?;
            }
        }
        migrate_workspace_v4(conn)?;
        conn.execute(
            "UPDATE schema_meta SET value='4' WHERE key='workspace_schema_version'",
            [],
        )?;
    }
    let ver = read_workspace_schema_version(conn);
    if ver < 5 {
        migrate_workspace_v5(conn)?;
        conn.execute(
            "UPDATE schema_meta SET value='5' WHERE key='workspace_schema_version'",
            [],
        )?;
    }
    let ver = read_workspace_schema_version(conn);
    if ver < 6 {
        if let Some(path) = conn.path() {
            let path = std::path::Path::new(path);
            if !path.as_os_str().is_empty() && path.exists() {
                backup_workspace_db(path)?;
            }
        }
        let tx = conn.unchecked_transaction()?;
        crate::db::workspace_prayer::migrate_workspace_v6(&tx)?;
        tx.execute(
            "UPDATE schema_meta SET value='6' WHERE key='workspace_schema_version'",
            [],
        )?;
        tx.commit()?;
    }
    let ver = read_workspace_schema_version(conn);
    if ver < 7 {
        if let Some(path) = conn.path() {
            let path = std::path::Path::new(path);
            if !path.as_os_str().is_empty() && path.exists() {
                backup_workspace_db(path)?;
            }
        }
        let tx = conn.unchecked_transaction()?;
        crate::db::workspace_prayer_themes::migrate_workspace_v7(&tx)?;
        tx.execute(
            "UPDATE schema_meta SET value='7' WHERE key='workspace_schema_version'",
            [],
        )?;
        tx.commit()?;
    }
    Ok(())
}

fn migrate_workspace_v5(conn: &Connection) -> AppResult<()> {
    for sql in [
        "ALTER TABLE space_items ADD COLUMN reference_kind TEXT",
        "ALTER TABLE space_items ADD COLUMN reference_entity_id TEXT",
    ] {
        let _ = conn.execute(sql, []);
    }
    Ok(())
}

fn migrate_workspace_v4(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS verse_highlights (
            id TEXT PRIMARY KEY,
            edition_id TEXT NOT NULL,
            osis_id TEXT NOT NULL,
            chapter INTEGER NOT NULL,
            verse INTEGER NOT NULL,
            color TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            UNIQUE (edition_id, osis_id, chapter, verse)
        );
        CREATE INDEX IF NOT EXISTS idx_verse_highlights_ref
            ON verse_highlights(edition_id, osis_id, chapter, verse);
        CREATE TABLE IF NOT EXISTS workspace_knowledge_docs (
            doc_key TEXT PRIMARY KEY,
            doc_type TEXT NOT NULL,
            space_id TEXT,
            item_id TEXT,
            title TEXT NOT NULL,
            body TEXT NOT NULL,
            tags TEXT NOT NULL DEFAULT '',
            ref_label TEXT NOT NULL DEFAULT '',
            updated_at TEXT NOT NULL
        );
        CREATE VIRTUAL TABLE IF NOT EXISTS workspace_knowledge_fts USING fts5(
            doc_key UNINDEXED,
            doc_type UNINDEXED,
            space_id UNINDEXED,
            item_id UNINDEXED,
            title,
            body,
            tags,
            ref_label,
            content='workspace_knowledge_docs',
            content_rowid='rowid',
            tokenize='unicode61 remove_diacritics 2'
        );
        ",
    )?;
    conn.execute(
        "INSERT INTO workspace_knowledge_fts(workspace_knowledge_fts) VALUES('rebuild')",
        [],
    )?;
    Ok(())
}

fn migrate_workspace_v3(conn: &Connection) -> AppResult<()> {
    let tx = conn.unchecked_transaction()?;
    for sql in [
        "ALTER TABLE spaces ADD COLUMN parent_id TEXT REFERENCES spaces(id)",
        "ALTER TABLE spaces ADD COLUMN description TEXT",
        "ALTER TABLE spaces ADD COLUMN icon TEXT",
        "ALTER TABLE spaces ADD COLUMN color TEXT",
        "ALTER TABLE spaces ADD COLUMN sort_order INTEGER NOT NULL DEFAULT 0",
        "ALTER TABLE spaces ADD COLUMN is_expanded INTEGER NOT NULL DEFAULT 1",
        "ALTER TABLE space_items ADD COLUMN title TEXT",
        "ALTER TABLE space_items ADD COLUMN body_markdown TEXT",
        "ALTER TABLE space_items ADD COLUMN updated_at TEXT",
    ] {
        let _ = tx.execute(sql, []);
    }
    tx.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS space_note_refs (
            id INTEGER PRIMARY KEY,
            note_item_id TEXT NOT NULL REFERENCES space_items(id) ON DELETE CASCADE,
            ref_kind TEXT NOT NULL,
            edition_id TEXT,
            osis_id TEXT,
            chapter INTEGER,
            verse INTEGER,
            strong_id TEXT,
            linked_item_id TEXT,
            sort_order INTEGER NOT NULL DEFAULT 0
        );
        CREATE INDEX IF NOT EXISTS idx_spaces_parent ON spaces(parent_id, sort_order);
        CREATE INDEX IF NOT EXISTS idx_space_items_space_order ON space_items(space_id, sort_order);
        CREATE INDEX IF NOT EXISTS idx_space_note_refs_note ON space_note_refs(note_item_id);
        ",
    )?;
    let ids: Vec<String> = {
        let mut stmt = tx.prepare("SELECT id FROM spaces ORDER BY updated_at DESC, rowid")?;
        let mut rows = stmt.query([])?;
        let mut ids = Vec::new();
        while let Some(row) = rows.next()? {
            ids.push(row.get(0)?);
        }
        ids
    };
    for (idx, id) in ids.into_iter().enumerate() {
        tx.execute(
            "UPDATE spaces SET sort_order = ?1, parent_id = NULL WHERE id = ?2",
            params![idx as i32, id],
        )?;
    }
    tx.commit()?;
    Ok(())
}

pub(crate) fn new_id(prefix: &str) -> String {
    let mut hasher = DefaultHasher::new();
    Utc::now().timestamp_nanos_opt().unwrap_or(0).hash(&mut hasher);
    format!("{prefix}-{:x}", hasher.finish())
}

pub(crate) fn capture_key(refs: &[VerseRef]) -> String {
    let mut parts: Vec<String> = refs
        .iter()
        .map(|r| format!("{}:{}:{}:{}", r.edition_id, r.osis_id, r.chapter, r.verse))
        .collect();
    parts.sort();
    parts.join("|")
}

pub fn list_spaces(conn: &Connection) -> AppResult<Vec<SpaceSummary>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, note, description, parent_id, icon, color, sort_order, is_expanded,
                created_at, updated_at
         FROM spaces
         ORDER BY COALESCE(parent_id, ''), sort_order, name COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([], SpaceRow::from_row)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?.into_summary(conn)?);
    }
    Ok(out)
}

pub fn create_space(conn: &Connection, name: &str, note: Option<&str>) -> AppResult<SpaceSummary> {
    let id = new_id("sp");
    let now = Utc::now().to_rfc3339();
    let sort_order = conn.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM spaces WHERE parent_id IS NULL",
        [],
        |r| r.get::<_, i32>(0),
    )?;
    conn.execute(
        "INSERT INTO spaces (id, name, note, description, parent_id, sort_order, is_expanded, created_at, updated_at)
         VALUES (?1, ?2, ?3, NULL, NULL, ?4, 1, ?5, ?5)",
        params![id, name, note, sort_order, now],
    )?;
    SpaceRow {
        id,
        name: name.to_string(),
        note: note.map(str::to_string),
        description: None,
        parent_id: None,
        icon: None,
        color: None,
        sort_order,
        is_expanded: 1,
        created_at: now.clone(),
        updated_at: now,
    }
    .into_summary(conn)
}

pub fn update_space(
    conn: &Connection,
    space_id: &str,
    name: Option<&str>,
    note: Option<Option<&str>>,
) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    if let Some(n) = name {
        conn.execute(
            "UPDATE spaces SET name = ?1, updated_at = ?2 WHERE id = ?3",
            params![n, now, space_id],
        )?;
    }
    if let Some(note_val) = note {
        conn.execute(
            "UPDATE spaces SET note = ?1, updated_at = ?2 WHERE id = ?3",
            params![note_val, now, space_id],
        )?;
    }
    Ok(())
}

pub fn delete_space(conn: &Connection, space_id: &str) -> AppResult<()> {
    conn.execute("DELETE FROM spaces WHERE id = ?1", params![space_id])?;
    Ok(())
}

fn load_item_verses(
    scripture: &Connection,
    workspace: &Connection,
    item_id: &str,
) -> AppResult<Vec<SpaceItemVerse>> {
    let mut stmt = workspace.prepare(
        "SELECT edition_id, osis_id, chapter, verse
         FROM space_item_verses
         WHERE space_item_id = ?1
         ORDER BY sort_order",
    )?;
    let rows = stmt.query_map(params![item_id], |row| {
        let edition_id: String = row.get(0)?;
        let osis_id: String = row.get(1)?;
        let chapter: u32 = row.get(2)?;
        let verse: u32 = row.get(3)?;
        let resolved = verse_display(scripture, &edition_id, &osis_id, chapter, verse);
        let text_unresolved = resolved.is_err();
        let display_text = resolved.unwrap_or_else(|_| {
            format!(
                "[Reference unresolved: {osis_id} {chapter}:{verse} ({edition_id})]"
            )
        });
        let book_name = scripture
            .query_row(
                "SELECT CASE WHEN e.language = 'fr' THEN b.name_fr ELSE b.name_en END
                 FROM books b
                 JOIN editions e ON e.id = ?1
                 WHERE b.osis_id = ?2",
                params![edition_id, osis_id],
                |r| r.get::<_, String>(0),
            )
            .unwrap_or(osis_id.clone());
        Ok(SpaceItemVerse {
            edition_id,
            osis_id,
            book_name,
            chapter,
            verse,
            display_text,
            text_unresolved,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub(crate) fn load_item_tags(conn: &Connection, item_id: &str) -> AppResult<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT t.name FROM tags t
         JOIN space_item_tags sit ON sit.tag_id = t.id
         WHERE sit.space_item_id = ?1
         ORDER BY t.name",
    )?;
    let rows = stmt.query_map(params![item_id], |row| row.get(0))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn list_space_items(
    scripture: &Connection,
    workspace: &Connection,
    space_id: &str,
) -> AppResult<Vec<SpaceItemDetail>> {
    let sql = format!("{SPACE_ITEM_SELECT} FROM space_items WHERE space_id = ?1 ORDER BY sort_order");
    let mut stmt = workspace.prepare(&sql)?;
    let rows = stmt.query_map(params![space_id], |row| {
        let id: String = row.get(0)?;
        let mut detail = map_space_item_row(row)?;
        detail.id = String::new();
        Ok((id, detail))
    })?;
    let mut items = Vec::new();
    for row in rows {
        let (id, mut detail) = row?;
        detail.id = id.clone();
        if detail.item_kind != "note"
            && !matches!(detail.item_kind.as_str(), "person" | "place" | "event")
        {
            detail.verses = load_item_verses(scripture, workspace, &id)?;
        }
        detail.tags = load_item_tags(workspace, &id)?;
        if detail.item_kind == "note" {
            detail.note_refs = load_note_refs(workspace, &id)?;
        }
        items.push(detail);
    }
    Ok(items)
}

pub fn load_note_refs(conn: &Connection, note_item_id: &str) -> AppResult<Vec<SpaceNoteRef>> {
    let mut stmt = conn.prepare(
        "SELECT ref_kind, edition_id, osis_id, chapter, verse, strong_id, linked_item_id
         FROM space_note_refs WHERE note_item_id = ?1 ORDER BY sort_order",
    )?;
    let rows = stmt.query_map(params![note_item_id], |row| {
        Ok(SpaceNoteRef {
            ref_kind: row.get(0)?,
            edition_id: row.get(1)?,
            osis_id: row.get(2)?,
            chapter: row.get::<_, Option<u32>>(3)?,
            verse: row.get::<_, Option<u32>>(4)?,
            strong_id: row.get(5)?,
            linked_item_id: row.get(6)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn add_space_item(
    scripture: &Connection,
    workspace: &Connection,
    space_id: &str,
    refs: &[VerseRef],
    note: Option<&str>,
) -> AppResult<SpaceItemDetail> {
    if refs.is_empty() {
        return Err(AppError::msg("No verses selected"));
    }
    let edition_id = refs[0].edition_id.clone();
    if refs.iter().any(|r| r.edition_id != edition_id) {
        return Err(AppError::msg(
            "All verses in a capture must share the same edition",
        ));
    }
    let key = capture_key(refs);
    let item_id = new_id("si");
    let now = Utc::now().to_rfc3339();
    let max_order: i32 = workspace.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) FROM space_items WHERE space_id = ?1",
        params![space_id],
        |row| row.get(0),
    )?;
    let sort_order = max_order + 1;

    let tx = workspace.unchecked_transaction()?;
    if tx
        .query_row(
            "SELECT COUNT(*) FROM space_items WHERE space_id = ?1 AND capture_key = ?2",
            params![space_id, key],
            |row| row.get::<_, i64>(0),
        )?
        > 0
    {
        return Err(AppError::msg(
            "This passage is already captured in this Space",
        ));
    }
    tx.execute(
        "INSERT INTO space_items (id, space_id, sort_order, edition_id, note, created_at, capture_key, item_kind)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'passage')",
        params![item_id, space_id, sort_order, edition_id, note, now, key],
    )?;
    for (idx, r) in refs.iter().enumerate() {
        tx.execute(
            "INSERT INTO space_item_verses (space_item_id, sort_order, edition_id, osis_id, chapter, verse)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                item_id,
                idx as i32,
                r.edition_id,
                r.osis_id,
                r.chapter,
                r.verse
            ],
        )?;
    }
    tx.execute(
        "UPDATE spaces SET updated_at = ?1 WHERE id = ?2",
        params![now, space_id],
    )?;
    tx.commit()?;

    let mut detail = SpaceItemDetail {
        id: item_id.clone(),
        space_id: space_id.to_string(),
        sort_order,
        edition_id,
        note: note.map(str::to_string),
        verses: load_item_verses(scripture, workspace, &item_id)?,
        tags: vec![],
        item_kind: "passage".to_string(),
        lexical_strong: None,
        lexical_lemma: None,
        lexical_language: None,
        lexical_label: None,
        title: None,
        body_markdown: None,
        updated_at: Some(now.clone()),
        note_refs: vec![],
        reference_kind: None,
        reference_entity_id: None,
    };
    Ok(detail)
}

pub fn get_space_item(
    scripture: &Connection,
    workspace: &Connection,
    item_id: &str,
) -> AppResult<SpaceItemDetail> {
    let mut detail = load_space_item(workspace, item_id)?;
    if detail.item_kind != "note"
        && !matches!(detail.item_kind.as_str(), "person" | "place" | "event")
    {
        detail.verses = load_item_verses(scripture, workspace, item_id)?;
    }
    Ok(detail)
}

pub fn load_space_item(workspace: &Connection, item_id: &str) -> AppResult<SpaceItemDetail> {
    let sql = format!("{SPACE_ITEM_SELECT} FROM space_items WHERE id = ?1");
    let mut detail = workspace.query_row(&sql, params![item_id], map_space_item_row)?;
    detail.tags = load_item_tags(workspace, &detail.id)?;
    if detail.item_kind == "note" {
        detail.note_refs = load_note_refs(workspace, &detail.id)?;
    }
    Ok(detail)
}

pub fn add_space_reference_item(
    workspace: &Connection,
    space_id: &str,
    reference_kind: &str,
    entity_id: &str,
    title: Option<&str>,
    note: Option<&str>,
) -> AppResult<SpaceItemDetail> {
    let kind = reference_kind.trim();
    if !matches!(kind, "person" | "place" | "event") {
        return Err(AppError::msg("reference_kind must be person, place, or event"));
    }
    let entity_id = entity_id.trim();
    if entity_id.is_empty() {
        return Err(AppError::msg("reference entity id required"));
    }
    let key = format!("ref:{kind}:{entity_id}");
    let item_id = new_id("si");
    let now = Utc::now().to_rfc3339();
    let max_order: i32 = workspace.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) FROM space_items WHERE space_id = ?1",
        params![space_id],
        |row| row.get(0),
    )?;
    let sort_order = max_order + 1;
    let tx = workspace.unchecked_transaction()?;
    if tx
        .query_row(
            "SELECT COUNT(*) FROM space_items WHERE space_id = ?1 AND capture_key = ?2",
            params![space_id, key],
            |row| row.get::<_, i64>(0),
        )?
        > 0
    {
        return Err(AppError::msg("This reference profile is already captured in this Space"));
    }
    tx.execute(
        "INSERT INTO space_items (
            id, space_id, sort_order, edition_id, note, created_at, capture_key,
            item_kind, title, reference_kind, reference_entity_id
         ) VALUES (?1, ?2, ?3, 'reference', ?4, ?5, ?6, ?7, ?8, ?7, ?9)",
        params![
            item_id,
            space_id,
            sort_order,
            note,
            now,
            key,
            kind,
            title,
            entity_id,
        ],
    )?;
    tx.execute(
        "UPDATE spaces SET updated_at = ?1 WHERE id = ?2",
        params![now, space_id],
    )?;
    tx.commit()?;
    Ok(SpaceItemDetail {
        id: item_id,
        space_id: space_id.to_string(),
        sort_order,
        edition_id: "reference".into(),
        note: note.map(str::to_string),
        verses: vec![],
        tags: vec![],
        item_kind: kind.to_string(),
        lexical_strong: None,
        lexical_lemma: None,
        lexical_language: None,
        lexical_label: None,
        title: title.map(str::to_string),
        body_markdown: None,
        updated_at: Some(now),
        note_refs: vec![],
        reference_kind: Some(kind.to_string()),
        reference_entity_id: Some(entity_id.to_string()),
    })
}

pub fn add_space_lexical_item(
    workspace: &Connection,
    space_id: &str,
    strong: &str,
    lemma: Option<&str>,
    language: Option<&str>,
    label: Option<&str>,
    note: Option<&str>,
) -> AppResult<SpaceItemDetail> {
    let strong = strong.trim();
    if strong.is_empty() {
        return Err(AppError::msg("Strong identifier required"));
    }
    let key = format!("lexical:{strong}");
    let item_id = new_id("si");
    let now = Utc::now().to_rfc3339();
    let max_order: i32 = workspace.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) FROM space_items WHERE space_id = ?1",
        params![space_id],
        |row| row.get(0),
    )?;
    let sort_order = max_order + 1;
    let tx = workspace.unchecked_transaction()?;
    if tx
        .query_row(
            "SELECT COUNT(*) FROM space_items WHERE space_id = ?1 AND capture_key = ?2",
            params![space_id, key],
            |row| row.get::<_, i64>(0),
        )?
        > 0
    {
        return Err(AppError::msg("This lexical entry is already captured in this Space"));
    }
    let edition_id = language.unwrap_or("lexicon").to_string();
    tx.execute(
        "INSERT INTO space_items (
            id, space_id, sort_order, edition_id, note, created_at, capture_key,
            item_kind, lexical_strong, lexical_lemma, lexical_language, lexical_label
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'lexical', ?8, ?9, ?10, ?11)",
        params![
            item_id,
            space_id,
            sort_order,
            edition_id,
            note,
            now,
            key,
            strong,
            lemma,
            language,
            label
        ],
    )?;
    tx.execute(
        "UPDATE spaces SET updated_at = ?1 WHERE id = ?2",
        params![now, space_id],
    )?;
    tx.commit()?;
    Ok(SpaceItemDetail {
        id: item_id,
        space_id: space_id.to_string(),
        sort_order,
        edition_id,
        note: note.map(str::to_string),
        verses: vec![],
        tags: vec![],
        item_kind: "lexical".to_string(),
        lexical_strong: Some(strong.to_string()),
        lexical_lemma: lemma.map(str::to_string),
        lexical_language: language.map(str::to_string),
        lexical_label: label.map(str::to_string),
        title: None,
        body_markdown: None,
        updated_at: Some(now),
        note_refs: vec![],
        reference_kind: None,
        reference_entity_id: None,
    })
}

pub fn update_space_item_note(
    conn: &Connection,
    item_id: &str,
    note: Option<&str>,
) -> AppResult<()> {
    conn.execute(
        "UPDATE space_items SET note = ?1 WHERE id = ?2",
        params![note, item_id],
    )?;
    Ok(())
}

pub fn remove_space_item(
    scripture: &Connection,
    workspace: &Connection,
    item_id: &str,
) -> AppResult<SpaceItemDetail> {
    let sql = format!("{SPACE_ITEM_SELECT} FROM space_items WHERE id = ?1");
    let mut full = workspace.query_row(&sql, params![item_id], map_space_item_row)?;
    if full.item_kind != "note" {
        full.verses = load_item_verses(scripture, workspace, &full.id)?;
    } else {
        full.note_refs = load_note_refs(workspace, &full.id)?;
    }
    full.tags = load_item_tags(workspace, &full.id)?;
    workspace.execute("DELETE FROM space_items WHERE id = ?1", params![item_id])?;
    Ok(full)
}

pub fn restore_space_item(
    scripture: &Connection,
    workspace: &Connection,
    item: &SpaceItemDetail,
) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    let refs: Vec<VerseRef> = item
        .verses
        .iter()
        .map(|v| VerseRef {
            edition_id: v.edition_id.clone(),
            osis_id: v.osis_id.clone(),
            chapter: v.chapter,
            verse: v.verse,
        })
        .collect();
    let key = if item.item_kind == "lexical" {
        format!(
            "lexical:{}",
            item.lexical_strong.clone().unwrap_or_default()
        )
    } else if item.item_kind == "note" {
        format!("note:{}", item.id)
    } else if matches!(item.item_kind.as_str(), "person" | "place" | "event") {
        format!(
            "ref:{}:{}",
            item.reference_kind.as_deref().unwrap_or(&item.item_kind),
            item.reference_entity_id.as_deref().unwrap_or("")
        )
    } else {
        capture_key(&refs)
    };
    let tx = workspace.unchecked_transaction()?;
    tx.execute(
        "INSERT INTO space_items (
            id, space_id, sort_order, edition_id, note, created_at, capture_key,
            item_kind, lexical_strong, lexical_lemma, lexical_language, lexical_label,
            title, body_markdown, updated_at, reference_kind, reference_entity_id
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
        params![
            item.id,
            item.space_id,
            item.sort_order,
            item.edition_id,
            item.note,
            now,
            key,
            item.item_kind,
            item.lexical_strong,
            item.lexical_lemma,
            item.lexical_language,
            item.lexical_label,
            item.title,
            item.body_markdown,
            item.updated_at.as_deref().unwrap_or(&now),
            item.reference_kind,
            item.reference_entity_id,
        ],
    )?;
    if item.item_kind == "note" {
        for (idx, r) in item.note_refs.iter().enumerate() {
            tx.execute(
                "INSERT INTO space_note_refs (
                    note_item_id, ref_kind, edition_id, osis_id, chapter, verse, strong_id, linked_item_id, sort_order
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    item.id,
                    r.ref_kind,
                    r.edition_id,
                    r.osis_id,
                    r.chapter,
                    r.verse,
                    r.strong_id,
                    r.linked_item_id,
                    idx as i32
                ],
            )?;
        }
    }
    for (idx, v) in item.verses.iter().enumerate() {
        tx.execute(
            "INSERT INTO space_item_verses (space_item_id, sort_order, edition_id, osis_id, chapter, verse)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                item.id,
                idx as i32,
                v.edition_id,
                v.osis_id,
                v.chapter,
                v.verse
            ],
        )?;
    }
    for tag in &item.tags {
        let tag_id = ensure_tag(&tx, tag)?;
        tx.execute(
            "INSERT OR IGNORE INTO space_item_tags (space_item_id, tag_id) VALUES (?1, ?2)",
            params![item.id, tag_id],
        )?;
    }
    tx.commit()?;
    Ok(())
}

pub fn list_tags(conn: &Connection) -> AppResult<Vec<TagInfo>> {
    let mut stmt = conn.prepare("SELECT id, name FROM tags ORDER BY name")?;
    let rows = stmt.query_map([], |row| {
        Ok(TagInfo {
            id: row.get(0)?,
            name: row.get(1)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn ensure_tag(conn: &Connection, name: &str) -> AppResult<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(AppError::msg("Tag name cannot be empty"));
    }
    if let Ok(id) = conn.query_row(
        "SELECT id FROM tags WHERE name = ?1 COLLATE NOCASE",
        params![trimmed],
        |row| row.get::<_, String>(0),
    ) {
        return Ok(id);
    }
    let id = new_id("tag");
    conn.execute(
        "INSERT INTO tags (id, name) VALUES (?1, ?2)",
        params![id, trimmed],
    )?;
    Ok(id)
}

pub fn set_space_tags(conn: &Connection, space_id: &str, tags: &[String]) -> AppResult<()> {
    let tx = conn.unchecked_transaction()?;
    tx.execute(
        "DELETE FROM space_tags WHERE space_id = ?1",
        params![space_id],
    )?;
    for t in tags {
        let tag_id = ensure_tag(&tx, t)?;
        tx.execute(
            "INSERT OR IGNORE INTO space_tags (space_id, tag_id) VALUES (?1, ?2)",
            params![space_id, tag_id],
        )?;
    }
    tx.commit()?;
    Ok(())
}

pub fn set_item_tags(conn: &Connection, item_id: &str, tags: &[String]) -> AppResult<()> {
    let tx = conn.unchecked_transaction()?;
    tx.execute(
        "DELETE FROM space_item_tags WHERE space_item_id = ?1",
        params![item_id],
    )?;
    for t in tags {
        let tag_id = ensure_tag(&tx, t)?;
        tx.execute(
            "INSERT OR IGNORE INTO space_item_tags (space_item_id, tag_id) VALUES (?1, ?2)",
            params![item_id, tag_id],
        )?;
    }
    tx.commit()?;
    Ok(())
}

pub fn get_setting(conn: &Connection, key: &str) -> AppResult<Option<String>> {
    let value: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .ok();
    Ok(value)
}

pub fn set_setting(conn: &Connection, key: &str, value: &str) -> AppResult<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::scripture::{migrate_scripture, seed_demo_corpus};

    #[test]
    fn capture_persists_and_undo_restores() {
        let scripture = Connection::open_in_memory().unwrap();
        migrate_scripture(&scripture).unwrap();
        seed_demo_corpus(&scripture).unwrap();
        let workspace = Connection::open_in_memory().unwrap();
        migrate_workspace(&workspace).unwrap();
        let space = create_space(&workspace, "Research", None).unwrap();
        let refs = vec![
            VerseRef {
                edition_id: "BSB".into(),
                osis_id: "John".into(),
                chapter: 3,
                verse: 16,
            },
            VerseRef {
                edition_id: "BSB".into(),
                osis_id: "John".into(),
                chapter: 3,
                verse: 17,
            },
        ];
        let item = add_space_item(&scripture, &workspace, &space.id, &refs, None).unwrap();
        set_item_tags(&workspace, &item.id, &["grace".into(), "love".into()]).unwrap();
        let removed = remove_space_item(&scripture, &workspace, &item.id).unwrap();
        assert!(list_space_items(&scripture, &workspace, &space.id).unwrap().is_empty());
        restore_space_item(&scripture, &workspace, &removed).unwrap();
        assert_eq!(
            list_space_items(&scripture, &workspace, &space.id).unwrap().len(),
            1
        );
    }
}

pub fn space_tags(conn: &Connection, space_id: &str) -> AppResult<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT t.name FROM tags t
         JOIN space_tags st ON st.tag_id = t.id
         WHERE st.space_id = ?1 ORDER BY t.name",
    )?;
    let rows = stmt.query_map(params![space_id], |row| row.get(0))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}