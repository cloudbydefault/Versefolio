use rusqlite::Connection;
use versefolio_lib::db::scripture::{migrate_scripture, seed_demo_corpus};
use versefolio_lib::db::workspace::{add_space_item, create_space, list_space_items, migrate_workspace};
use versefolio_lib::db::workspace_passage::{extend_passage_item, merge_passage_items, undo_passage_mutation};
use versefolio_lib::models::VerseRef;

fn verse(ed: &str, book: &str, ch: u32, v: u32) -> VerseRef {
    VerseRef {
        edition_id: ed.into(),
        osis_id: book.into(),
        chapter: ch,
        verse: v,
    }
}

fn setup() -> (Connection, Connection, String) {
    let scripture = Connection::open_in_memory().unwrap();
    migrate_scripture(&scripture).unwrap();
    seed_demo_corpus(&scripture).unwrap();
    let workspace = Connection::open_in_memory().unwrap();
    migrate_workspace(&workspace).unwrap();
    let sp = create_space(&workspace, "Dothan", None).unwrap().id;
    (scripture, workspace, sp)
}

#[test]
fn extend_adjacent_verses_preserves_item_id() {
    let (scripture, workspace, sp) = setup();
    let refs = (8..=15)
        .map(|v| verse("BSB", "John", 3, v))
        .collect::<Vec<_>>();
    let item = add_space_item(&scripture, &workspace, &sp, &refs, None).unwrap();
    let add = vec![verse("BSB", "John", 3, 16), verse("BSB", "John", 3, 17)];
    let (updated, undo) =
        extend_passage_item(&scripture, &workspace, &item.id, &add).unwrap();
    assert_eq!(updated.id, item.id);
    assert_eq!(updated.verses.len(), 10);
    undo_passage_mutation(&scripture, &workspace, &undo).unwrap();
    assert_eq!(list_space_items(&scripture, &workspace, &sp).unwrap()[0].verses.len(), 8);
}

#[test]
fn merge_passages_keeps_gap() {
    let (scripture, workspace, sp) = setup();
    let a_refs = (8..=10).map(|v| verse("BSB", "John", 3, v)).collect::<Vec<_>>();
    let b_refs = vec![verse("BSB", "John", 3, 16), verse("BSB", "John", 3, 17)];
    let a = add_space_item(&scripture, &workspace, &sp, &a_refs, Some("note A".into())).unwrap();
    let b = add_space_item(&scripture, &workspace, &sp, &b_refs, None).unwrap();
    let (merged, undo) =
        merge_passage_items(&scripture, &workspace, &a.id, &[b.id.clone()]).unwrap();
    assert_eq!(merged.verses.len(), 5);
    assert_eq!(list_space_items(&scripture, &workspace, &sp).unwrap().len(), 1);
    undo_passage_mutation(&scripture, &workspace, &undo).unwrap();
    assert_eq!(list_space_items(&scripture, &workspace, &sp).unwrap().len(), 2);
}