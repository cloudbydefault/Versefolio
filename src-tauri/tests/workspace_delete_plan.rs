use rusqlite::Connection;
use versefolio_lib::db::workspace::{create_space, migrate_workspace};
use versefolio_lib::db::workspace_hierarchy::{create_child_space, space_delete_plan};

#[test]
fn delete_plan_counts_descendants() {
    let conn = Connection::open_in_memory().unwrap();
    migrate_workspace(&conn).unwrap();
    let root = create_space(&conn, "Root", None).unwrap();
    let _child = create_child_space(&conn, &root.id, "Child", None).unwrap();
    let _grand = create_child_space(&conn, &_child.id, "Grand", None).unwrap();
    let plan = space_delete_plan(&conn, &root.id).unwrap();
    assert_eq!(plan.child_count, 1);
    assert_eq!(plan.descendant_space_count, 2);
}