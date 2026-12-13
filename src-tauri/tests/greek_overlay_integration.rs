use rusqlite::params;
use versefolio_lib::db::open_connection;
use versefolio_lib::db::scripture_schema::{ensure_schema_v2, migrate_scripture};
use versefolio_lib::import::greek_align::{align_verse_sequences, AlignKind};
use versefolio_lib::import::stepbible::tokens::{
    overlay_sblgnt_lexical_from_step, register_original_editions, STEP_GNT_SBL_EDITION,
};
use versefolio_lib::import::sblgnt::SBLGNT_EDITION;

#[test]
fn overlay_assigns_strong_on_john_1_1() {
    let db = tempfile::NamedTempFile::new().unwrap();
    let conn = open_connection(db.path()).unwrap();
    migrate_scripture(&conn).unwrap();
    ensure_schema_v2(&conn).unwrap();
    conn.execute(
        "INSERT OR IGNORE INTO books (osis_id, name_en, name_fr, testament, order_index)
         VALUES ('John','John','John','NT',1)",
        [],
    )
    .unwrap();
    register_original_editions(&conn).unwrap();
    conn.execute(
        "INSERT OR REPLACE INTO editions (id, label, language, versification, license_note, source_url)
         VALUES (?1,'SBLGNT','grc','osis','','')",
        params![SBLGNT_EDITION],
    )
    .unwrap();
    for (ed, pos, surf, strong) in [
        (SBLGNT_EDITION, "01", "Ἐν", ""),
        (SBLGNT_EDITION, "02", "ἀρχῇ", ""),
        (STEP_GNT_SBL_EDITION, "01", "Ἐν", "G1722"),
        (STEP_GNT_SBL_EDITION, "02", "ἀρχῇ", "G0746"),
    ] {
        conn.execute(
            "INSERT INTO ol_tokens (
                token_key, edition_id, osis_id, chapter, verse, verse_label, position,
                surface_text, transliteration, gloss_en, strong_classical, strong_extended,
                morphology, language, reading_flag, witness_note)
             VALUES (?1,?2,'John',1,1,'1',?3,?4,'','','',?5,'','grc','','')",
            params![format!("{ed}:John:1:1:{pos}"), ed, pos, surf, strong],
        )
        .unwrap();
    }
    let n = overlay_sblgnt_lexical_from_step(&conn).unwrap();
    assert!(n >= 2, "overlay updates: {n}");
    let strong: String = conn
        .query_row(
            "SELECT strong_extended FROM ol_tokens WHERE edition_id=?1 AND position='01'",
            params![SBLGNT_EDITION],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(strong, "G1722");
}

#[test]
fn dp_align_recovers_after_gap() {
    let sbl = vec!["α".into(), "β".into(), "γ".into()];
    let step = vec!["α".into(), "ξ".into(), "β".into(), "γ".into()];
    let (pairs, _) = align_verse_sequences(&sbl, &step);
    assert!(pairs.iter().any(|p| p.kind == AlignKind::Unmatched && p.step_index == Some(1)));
    assert!(pairs.iter().any(|p| p.sbl_index == Some(2) && p.step_index == Some(3)));
}