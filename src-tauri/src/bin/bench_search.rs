use std::path::PathBuf;
use std::time::Instant;
use versefolio_lib::db::open_connection;
use versefolio_lib::db::scripture::{get_chapter, migrate_scripture, search_page};
use versefolio_lib::search::suggest::suggest;

fn percentile(mut v: Vec<f64>, p: f64) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let idx = ((v.len() as f64 - 1.0) * p).round() as usize;
    v[idx]
}

fn main() {
    let db = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("resources/scripture.sqlite"));
    let conn = open_connection(&db).expect("open corpus");
    migrate_scripture(&conn).unwrap();

    let queries = [
        ("exact", "foi", false),
        ("prefix", "amou", false),
        ("substring", "lised", false),
        ("phrase", "\"ne crains point\"", false),
        ("boolean", "foi AND amour", false),
        ("reference", "Jean 3:16", false),
    ];

    println!("Bench machine: {:?}, db: {:?}", std::env::consts::ARCH, db);
    for (label, q, canonical) in queries {
        for _ in 0..5 {
            let _ = search_page(&conn, q, Some("LSG1910"), None, None, 0, 50, canonical).unwrap();
        }
        let mut ms = Vec::new();
        for _ in 0..40 {
            let t = Instant::now();
            let _ = search_page(&conn, q, Some("LSG1910"), None, None, 0, 50, canonical).unwrap();
            ms.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        println!(
            "{label}: p50={:.1}ms p95={:.1}ms",
            percentile(ms.clone(), 0.5),
            percentile(ms, 0.95)
        );
    }

    let mut sug = Vec::new();
    for _ in 0..40 {
        let t = Instant::now();
        let _ = suggest(&conn, "melchised", Some("LSG1910"), 12).unwrap();
        sug.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    println!(
        "suggest: p50={:.1}ms p95={:.1}ms",
        percentile(sug.clone(), 0.5),
        percentile(sug, 0.95)
    );

    let mut ch = Vec::new();
    for _ in 0..40 {
        let t = Instant::now();
        let _ = get_chapter(&conn, "BSB", "John", 3).unwrap();
        ch.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    println!(
        "chapter: p50={:.1}ms p95={:.1}ms",
        percentile(ch.clone(), 0.5),
        percentile(ch, 0.95)
    );
}