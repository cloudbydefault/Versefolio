//! Greek SBLGNT alignment statistics for docs/GREEK_ALIGNMENT_AUDIT.md support.
use rusqlite::Connection;
use std::env;
use std::path::PathBuf;
use versefolio_lib::db::open_connection;

fn main() {
    let path = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("src-tauri/resources/scripture.sqlite"));
    let conn = open_connection(&path).expect("open db");
    println!("# Greek alignment audit\nDB: {}\n", path.display());
    print_global(&conn);
    println!("\n## Per-book (SBLGNT)\n");
  print_book_table(&conn);
    println!("\n## Spot verses\n");
    for (osis, ch, v) in [
        ("John", 1, 1),
        ("John", 3, 16),
        ("Rom", 8, 1),
        ("Rev", 22, 1),
    ] {
        spot(&conn, osis, ch, v);
    }
}

fn print_global(conn: &Connection) {
    let (tok, strong, morph): (i64, i64, i64) = conn
        .query_row(
            "SELECT COUNT(*),
              SUM(CASE WHEN strong_extended!='' THEN 1 ELSE 0 END),
              SUM(CASE WHEN morphology!='' THEN 1 ELSE 0 END)
             FROM ol_tokens WHERE edition_id='SBLGNT'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT alignment_status, COUNT(*) FROM ol_tokens
             WHERE edition_id='SBLGNT' GROUP BY alignment_status ORDER BY 2 DESC",
        )
        .unwrap();
    println!("Total tokens: {tok}");
    println!("With Strong: {strong}");
    println!("With morphology: {morph}");
    println!("\nAlignment status:");
    for row in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))).unwrap() {
        let (s, n) = row.unwrap();
        let label = if s.is_empty() { "(empty/unmatched)".into() } else { s };
        println!("  {label}: {n}");
    }
    let amb: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM ol_tokens WHERE edition_id='SBLGNT' AND alignment_status='ambiguous'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    println!("\nAmbiguous (must not carry new Strong): {amb}");
}

fn print_book_table(conn: &Connection) {
    let mut stmt = conn
        .prepare(
            "SELECT osis_id, COUNT(*) total,
              SUM(CASE WHEN alignment_status='exact' THEN 1 ELSE 0 END) exact,
              SUM(CASE WHEN alignment_status='normalized' THEN 1 ELSE 0 END) norm,
              SUM(CASE WHEN strong_extended!='' THEN 1 ELSE 0 END) strong
             FROM ol_tokens WHERE edition_id='SBLGNT'
             GROUP BY osis_id ORDER BY osis_id",
        )
        .unwrap();
    println!("| OSIS | tokens | exact | normalized | with Strong |");
    println!("|------|-------:|------:|-----------:|------------:|");
    for row in stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, i64>(1)?,
            r.get::<_, i64>(2)?,
            r.get::<_, i64>(3)?,
            r.get::<_, i64>(4)?,
        ))
    }).unwrap() {
        let (o, t, e, n, s) = row.unwrap();
        println!("| {o} | {t} | {e} | {n} | {s} |");
    }
}

fn spot(conn: &Connection, osis: &str, ch: u32, v: u32) {
    println!("### {osis} {ch}:{v}");
    let mut stmt = conn
        .prepare(
            "SELECT position, surface_text, strong_extended, alignment_status
             FROM ol_tokens WHERE edition_id='SBLGNT' AND osis_id=?1 AND chapter=?2 AND verse=?3
             ORDER BY position",
        )
        .unwrap();
    for row in stmt
        .query_map(rusqlite::params![osis, ch, v], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })
        .unwrap()
    {
        let (pos, surf, strong, st) = row.unwrap();
        println!("  {pos}: {surf} strong={strong} [{st}]");
    }
}