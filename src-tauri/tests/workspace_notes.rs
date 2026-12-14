use rusqlite::Connection;
use versefolio_lib::db::workspace::{create_space, migrate_workspace};
use versefolio_lib::db::workspace_notes::{create_standalone_note, update_standalone_note};

#[test]
fn create_and_update_standalone_note_persists_body() {
    let conn = Connection::open_in_memory().unwrap();
    migrate_workspace(&conn).unwrap();
    let space = create_space(&conn, "Dothan", None).unwrap();
    let note = create_standalone_note(&conn, &space.id, "Draft").unwrap();
    let updated = update_standalone_note(
        &conn,
        &note.id,
        Some("Draft title"),
        Some("## Content\n\nSaved."),
        None,
    )
    .unwrap();
    assert_eq!(updated.title.as_deref(), Some("Draft title"));
    assert_eq!(updated.body_markdown.as_deref(), Some("## Content\n\nSaved."));
}