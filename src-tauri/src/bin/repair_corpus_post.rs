//! Re-import TVTMS and re-run Greek overlay without full corpus rebuild.
use std::path::PathBuf;
use std::time::Duration;
use versefolio_lib::db::open_connection;
use versefolio_lib::import::stepbible::tokens::overlay_sblgnt_lexical_from_step;
use versefolio_lib::import::stepbible::versification::import_tvtms;

fn main() {
    let path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("src-tauri/resources/scripture.sqlite"));
    let conn = open_connection(&path).expect("open");
    conn.busy_timeout(Duration::from_secs(120)).ok();
    let tvtms = PathBuf::from("data/sources/stepbible/TVTMS.txt");
    let n = import_tvtms(&conn, &tvtms).expect("tvtms");
    println!("TVTMS rows: {n}");
    let u = overlay_sblgnt_lexical_from_step(&conn).expect("overlay");
    println!("Greek overlay updates: {u}");
}