//! Idempotent fictional demo workspace seeding (validated against bundled corpora).

use crate::db::open_connection;
use crate::db::workspace::{
    add_space_item, add_space_lexical_item, add_space_reference_item, create_space, get_setting,
    migrate_workspace, set_item_tags, set_setting, set_space_tags,
};
use crate::models::SpaceNoteRef;
use crate::db::workspace_highlights::upsert_highlights;
use crate::db::workspace_hierarchy::create_child_space;
use crate::db::workspace_knowledge::{
    rebuild_knowledge_index, upsert_highlight_doc, upsert_space_doc,
};
use crate::db::workspace_notes::{create_standalone_note, update_standalone_note};
use crate::db::workspace_prayer::{
    create_journal_entry, create_prayer_card, create_prayer_item, set_prayer_item_answered,
};
use crate::demo_paths::{assert_demo_data_dir, DEMO_SEED_VERSION};
use crate::error::{AppError, AppResult};
use crate::models::VerseRef;
use rusqlite::Connection;
use std::path::Path;

const EDITION: &str = "BSB";

fn verse_range(osis_id: &str, chapter: u32, from: u32, to: u32) -> Vec<VerseRef> {
    (from..=to)
        .map(|verse| VerseRef {
            edition_id: EDITION.into(),
            osis_id: osis_id.into(),
            chapter,
            verse,
        })
        .collect()
}

fn verify_verse(scripture: &Connection, r: &VerseRef) -> AppResult<()> {
    let ok: i64 = scripture.query_row(
        "SELECT COUNT(*) FROM verses WHERE edition_id = ?1 AND osis_id = ?2 AND chapter = ?3 AND verse = ?4",
        (&r.edition_id, &r.osis_id, r.chapter, r.verse),
        |row| row.get(0),
    )?;
    if ok == 0 {
        return Err(AppError::msg(format!(
            "Missing verse {} {}:{}:{}",
            r.edition_id, r.osis_id, r.chapter, r.verse
        )));
    }
    Ok(())
}

fn verify_refs(scripture: &Connection, refs: &[VerseRef]) -> AppResult<()> {
    for r in refs {
        verify_verse(scripture, r)?;
    }
    Ok(())
}

fn verify_entity(reference: &Connection, kind: &str, id: &str) -> AppResult<()> {
    let table = match kind {
        "person" => "biblical_people",
        "place" => "biblical_places",
        "event" => "biblical_events",
        _ => return Err(AppError::msg("invalid entity kind")),
    };
    let sql = format!("SELECT COUNT(*) FROM {table} WHERE id = ?1");
    let ok: i64 = reference.query_row(&sql, [id], |row| row.get(0))?;
    if ok == 0 {
        return Err(AppError::msg(format!("Missing {kind} entity {id}")));
    }
    Ok(())
}

fn verify_lexical(scripture: &Connection, strong: &str) -> AppResult<()> {
    let ok: i64 = scripture.query_row(
        "SELECT COUNT(*) FROM lexicon_senses WHERE strong_classical = ?1 OR strong_extended = ?1",
        [strong],
        |row| row.get(0),
    )?;
    if ok == 0 {
        return Err(AppError::msg(format!("Missing lexicon entry for {strong}")));
    }
    Ok(())
}

fn seed_demo_prayer_journal(workspace: &Connection, scripture: &Connection) -> AppResult<()> {
    let family_heb = verse_range("Heb", 11, 1, 1);
    let family_ps = verse_range("Ps", 127, 1, 3);
    verify_refs(scripture, &family_heb)?;
    verify_refs(scripture, &family_ps)?;
    let family = create_prayer_card(
        workspace,
        "Our Family",
        "Wisdom, unity, and protection for our household",
        "Family",
        "#0ea5e9",
        Some("France"),
        Some("Lyon"),
    )?;
    create_prayer_item(
        workspace,
        &family.id,
        "Children's faith",
        "That they would know Christ early and walk in wisdom.",
        None,
        None,
    )?;
    create_prayer_item(
        workspace,
        &family.id,
        "Marriage",
        "Patience and mutual encouragement in busy seasons.",
        None,
        None,
    )?;
    create_journal_entry(
        workspace,
        &family.id,
        "note",
        "Visited grandparents; prayed together after dinner.",
        "2026-03-10",
        Some("France"),
        Some("Lyon"),
        &[],
    )?;
    create_journal_entry(
        workspace,
        &family.id,
        "scripture",
        "Meditating on household Psalm 127.",
        "2026-03-11",
        None,
        None,
        &family_ps,
    )?;

    let growth = create_prayer_card(
        workspace,
        "Spiritual Disciplines",
        "Deeper Scripture memory and prayer rhythm",
        "Spiritual growth",
        "#8b5cf6",
        Some("United States"),
        Some("Chicago"),
    )?;
    create_prayer_item(
        workspace,
        &growth.id,
        "Morning Scripture",
        "Consistent lectio before work.",
        None,
        None,
    )?;
    create_journal_entry(
        workspace,
        &growth.id,
        "event",
        "Started a four-week Hebrews reading plan with a friend.",
        "2026-03-01",
        Some("United States"),
        Some("Chicago"),
        &[],
    )?;
    let growth_refs = family_heb.clone();
    create_journal_entry(
        workspace,
        &growth.id,
        "scripture",
        "Hebrews 11:1 — definition of faith for the study.",
        "2026-03-02",
        None,
        None,
        &growth_refs,
    )?;

    let thanks = create_prayer_card(
        workspace,
        "Gratitude Journal",
        "Recording God's faithfulness",
        "Thanksgiving",
        "#eab308",
        Some("Kenya"),
        Some("Nairobi"),
    )?;
    create_journal_entry(
        workspace,
        &thanks.id,
        "thanksgiving",
        "Thankful for provision during a difficult month and for faithful friends.",
        "2026-02-28",
        Some("Kenya"),
        Some("Nairobi"),
        &[],
    )?;
    create_journal_entry(
        workspace,
        &thanks.id,
        "answered",
        "Answered prayer for safe travel to Nairobi conference.",
        "2026-03-05",
        None,
        None,
        &[],
    )?;

    let health = create_prayer_card(
        workspace,
        "Health & Strength",
        "Recovery and sustainable pace",
        "Health",
        "#22c55e",
        Some("Canada"),
        Some("Vancouver"),
    )?;
    let health_item = create_prayer_item(
        workspace,
        &health.id,
        "Back recovery",
        "Healing and wisdom for physical therapy.",
        Some("Canada"),
        Some("Vancouver"),
    )?;
    set_prayer_item_answered(workspace, &health_item.id, true)?;
    create_journal_entry(
        workspace,
        &health.id,
        "request",
        "Sleep and rest during project crunch.",
        "2026-03-08",
        None,
        None,
        &[],
    )?;
    let phil46 = verse_range("Phil", 4, 6, 6);
    verify_refs(scripture, &phil46)?;
    create_journal_entry(
        workspace,
        &health.id,
        "scripture",
        "Peace in prayer — Philippians 4:6",
        "2026-03-09",
        None,
        None,
        &phil46,
    )?;

    Ok(())
}

pub fn seed_demo_workspace(
    data_dir: &Path,
    resources_dir: &Path,
    force: bool,
) -> AppResult<()> {
    assert_demo_data_dir(data_dir)?;

    let scripture_path = resources_dir.join("scripture.sqlite");
    let reference_path = resources_dir.join("reference.sqlite");
    let workspace_path = data_dir.join("workspace.sqlite");

    if !scripture_path.is_file() || !reference_path.is_file() {
        return Err(AppError::msg(format!(
            "Bundled resources not found under {}; build corpus/reference first",
            resources_dir.display()
        )));
    }

    let scripture = Connection::open(&scripture_path)?;
    let reference = Connection::open(&reference_path)?;

    if workspace_path.is_file() && !force {
        let workspace = open_connection(&workspace_path)?;
        migrate_workspace(&workspace)?;
        if let Some(v) = get_setting(&workspace, "demo_seed_version")? {
            if v == DEMO_SEED_VERSION {
                eprintln!("Demo workspace already seeded ({DEMO_SEED_VERSION}); skipping.");
                return Ok(());
            }
        }
    }

  if workspace_path.is_file() {
        std::fs::remove_file(&workspace_path)?;
    }

    let workspace = open_connection(&workspace_path)?;
    migrate_workspace(&workspace)?;
    set_setting(&workspace, "demo_workspace", "1")?;
    set_setting(&workspace, "default_edition_id", EDITION)?;

    // Entity / lexical validation (fixed IDs from reference + scripture builds).
    const ELISHA: &str = "theo_person:1153";
    const PAUL: &str = "theo_person:2479";
    const DOTHAN: &str = "theo_place:342";
    const ATHENS: &str = "theo_place:118";
    const H7225: &str = "H7225";
    const G0026: &str = "G0026";

    verify_entity(&reference, "person", ELISHA)?;
    verify_entity(&reference, "person", PAUL)?;
    verify_entity(&reference, "place", DOTHAN)?;
    verify_entity(&reference, "place", ATHENS)?;
    verify_lexical(&scripture, H7225)?;
    verify_lexical(&scripture, G0026)?;

    let root = create_space(
        &workspace,
        "Biblical Studies",
        Some("Fictional demonstration collection for screenshots."),
    )?;
    set_space_tags(
        &workspace,
        &root.id,
        &["demo".into(), "scripture".into()],
    )?;

    // Faith and Trust
    let faith = create_child_space(
        &workspace,
        &root.id,
        "Faith and Trust",
        Some("Assurance and God's love in trial."),
    )?;
    let heb = verse_range("Heb", 11, 1, 6);
    let rom = verse_range("Rom", 8, 31, 39);
    verify_refs(&scripture, &heb)?;
    verify_refs(&scripture, &rom)?;
    let heb_item =
        add_space_item(&scripture, &workspace, &faith.id, &heb, Some("Hall of faith — opening definition"))?;
    set_item_tags(&workspace, &heb_item.id, &["faith".into(), "hebrews".into()])?;
    add_space_item(
        &scripture,
        &workspace,
        &faith.id,
        &rom,
        Some("Nothing can separate — rhetorical climax"),
    )?;
    let note_faith = create_standalone_note(&workspace, &faith.id, "What is biblical faith?")?;
    update_standalone_note(
        &workspace,
        &note_faith.id,
        None,
        Some(
            "## Assurance\n\n\
             Hebrews 11:1 defines faith as assurance of things hoped for. \
             Pair with Romans 8 for perseverance.\n\n\
             Jump to [Hebrews 11:1](vf:scripture/BSB/Heb/11/1) or \
             [Paul's profile](vf:person/theo_person:2479).\n",
        ),
        None,
    )?;

    // Elisha at Dothan
    let elisha_space = create_child_space(
        &workspace,
        &root.id,
        "Elisha at Dothan",
        Some("Narrative study — angels and hospitality."),
    )?;
    let kgs = verse_range("2Kgs", 6, 8, 23);
    verify_refs(&scripture, &kgs)?;
    add_space_item(
        &scripture,
        &workspace,
        &elisha_space.id,
        &kgs,
        Some("Aramean siege and opened eyes"),
    )?;
    add_space_reference_item(
        &workspace,
        &elisha_space.id,
        "person",
        ELISHA,
        Some("Elisha"),
        Some("Prophet at Dothan"),
    )?;
    add_space_reference_item(
        &workspace,
        &elisha_space.id,
        "place",
        DOTHAN,
        Some("Dothan"),
        Some("Hill city in Manasseh"),
    )?;
    let note_sight = create_standalone_note(&workspace, &elisha_space.id, "Spiritual sight")?;
    update_standalone_note(
        &workspace,
        &note_sight.id,
        None,
        Some(
            "The servant's eyes are opened to the **chariots of fire** (2 Kings 6:17). \
             Contrast fear with the prophet's calm.\n\n\
             See [Dothan](vf:place/theo_place:342).\n",
        ),
        Some(&[SpaceNoteRef {
            ref_kind: "scripture".into(),
            edition_id: Some(EDITION.into()),
            osis_id: Some("2Kgs".into()),
            chapter: Some(6),
            verse: Some(17),
            strong_id: None,
            linked_item_id: None,
        }]),
    )?;

    // Original Language Studies
    let ol = create_child_space(
        &workspace,
        &root.id,
        "Original Language Studies",
        Some("Hebrew and Greek word studies."),
    )?;
    add_space_lexical_item(
        &workspace,
        &ol.id,
        H7225,
        Some("רֵאשִׁית"),
        Some("heb"),
        Some("beginning / first"),
        Some("Genesis opening word"),
    )?;
    add_space_lexical_item(
        &workspace,
        &ol.id,
        G0026,
        Some("ἀγάπη"),
        Some("grc"),
        Some("love (agape)"),
        Some("John's key term"),
    )?;
    let gen11 = verse_range("Gen", 1, 1, 1);
    let jhn11 = verse_range("John", 1, 1, 1);
    verify_refs(&scripture, &gen11)?;
    verify_refs(&scripture, &jhn11)?;
    add_space_item(&scripture, &workspace, &ol.id, &gen11, Some("In the beginning"))?;
    add_space_item(&scripture, &workspace, &ol.id, &jhn11, Some("The Word was God"))?;

    // Journeys of Paul
    let paul = create_child_space(
        &workspace,
        &root.id,
        "Journeys of Paul",
        Some("Acts narrative — Areopagus."),
    )?;
    let acts17 = verse_range("Acts", 17, 15, 34);
    verify_refs(&scripture, &acts17)?;
    add_space_item(
        &scripture,
        &workspace,
        &paul.id,
        &acts17,
        Some("Paul in Athens — Areopagus address"),
    )?;
    add_space_reference_item(
        &workspace,
        &paul.id,
        "person",
        PAUL,
        Some("Paul"),
        Some("Apostle to the nations"),
    )?;
    add_space_reference_item(
        &workspace,
        &paul.id,
        "place",
        ATHENS,
        Some("Athens"),
        Some("Center of Greek philosophy"),
    )?;

    // Highlights (reader)
    let highlights = upsert_highlights(&workspace, EDITION, "Heb", 11, &[1, 2], "gold")?;
    for h in &highlights {
        let _ = upsert_highlight_doc(&workspace, &h.id);
    }
    for h in upsert_highlights(&workspace, EDITION, "John", 1, &[1], "blue")? {
        let _ = upsert_highlight_doc(&workspace, &h.id);
    }
    for h in upsert_highlights(&workspace, EDITION, "Acts", 17, &[22, 23], "sage")? {
        let _ = upsert_highlight_doc(&workspace, &h.id);
    }

    // Prayer Journal (fictional)
    seed_demo_prayer_journal(&workspace, &scripture)?;

    // Knowledge index
    let _ = upsert_space_doc(&workspace, &root.id);
    for sp in [&faith.id, &elisha_space.id, &ol.id, &paul.id] {
        let _ = upsert_space_doc(&workspace, sp);
    }

    set_setting(&workspace, "demo_seed_version", DEMO_SEED_VERSION)?;
    rebuild_knowledge_index(&workspace, &scripture)?;
    eprintln!("Demo workspace seeded at {}", workspace_path.display());
    Ok(())
}