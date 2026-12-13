//! Corpus-wide integrity audit: residual markup, OL counts, John 3:16 LSG spot check.
use rusqlite::params;
use std::env;
use std::path::PathBuf;
use versefolio_lib::db::open_connection;
use versefolio_lib::import::validate::{display_text_has_residual, scan_residual_markup};

fn main() {
    let path = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("src-tauri/resources/scripture.sqlite"));
    let conn = match open_connection(&path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("open {:?}: {e}", path);
            std::process::exit(1);
        }
    };

    println!("# Versefolio corpus audit\nPath: {}\n", path.display());

    match scan_residual_markup(&conn) {
        Ok(0) => println!("Residual USFM/markup verses: 0 (pass)"),
        Ok(n) => {
            println!("Residual USFM/markup verses: {n} (FAIL)");
            let mut stmt = conn
                .prepare(
                    "SELECT edition_id, osis_id, chapter, verse, display_text FROM verses",
                )
                .unwrap();
            let mut shown = 0;
            for row in stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, u32>(2)?,
                    r.get::<_, u32>(3)?,
                    r.get::<_, String>(4)?,
                ))
            }).unwrap() {
                let (ed, osis, ch, v, text) = row.unwrap();
                if display_text_has_residual(&text) && shown < 20 {
                    println!("  - {ed} {osis} {ch}:{v}: {:?}", text.chars().take(120).collect::<String>());
                    shown += 1;
                }
            }
        }
        Err(e) => println!("scan error: {e}"),
    }

    let jhn316: String = conn
        .query_row(
            "SELECT display_text FROM verses
             WHERE edition_id='LSG1910' AND osis_id='John' AND chapter=3 AND verse=16",
            [],
            |r| r.get(0),
        )
        .unwrap_or_default();
    println!("\nLSG John 3:16 display_text:\n{jhn316}\n");

    print_ol_stats(&conn);
}

fn print_ol_stats(conn: &rusqlite::Connection) {
    println!("## Original-language counts");
    let editions: Vec<String> = conn
        .prepare("SELECT DISTINCT edition_id FROM ol_tokens ORDER BY edition_id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .filter_map(Result::ok)
        .collect();
    for ed in editions {
        let tokens: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM ol_tokens WHERE edition_id=?1",
                params![ed],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let verses: i64 = conn
            .query_row(
                "SELECT COUNT(DISTINCT osis_id || ':' || chapter || ':' || verse)
                 FROM ol_tokens WHERE edition_id=?1",
                params![ed],
                |r| r.get(0),
            )
            .unwrap_or(0);
        println!("  {ed}: {tokens} tokens, {verses} verses");
    }

    let lex: i64 = conn
        .query_row("SELECT COUNT(*) FROM lexicon_senses", [], |r| r.get(0))
        .unwrap_or(0);
    let morph: i64 = conn
        .query_row("SELECT COUNT(*) FROM morphology_expansions", [], |r| r.get(0))
        .unwrap_or(0);
    let unresolved: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM ol_tokens WHERE strong_extended = '' OR strong_extended IS NULL",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    println!("  lexicon_senses: {lex}");
    println!("  morphology_expansions: {morph}");
    println!("  ol_tokens without strong_extended: {unresolved}");
}