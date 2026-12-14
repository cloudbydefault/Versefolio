use std::path::PathBuf;
use std::time::Instant;
use versefolio_lib::db::lexical::{
    get_ol_chapter, get_ol_chapter_for_translation, lexicon_lookup, lexicon_search,
    search_strong_occurrences,
};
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

fn bench<F: FnMut()>(label: &str, mut f: F) {
    for _ in 0..5 {
        f();
    }
    let mut ms = Vec::new();
    for _ in 0..40 {
        let t = Instant::now();
        f();
        ms.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    println!(
        "{label}: p50={:.1}ms p95={:.1}ms",
        percentile(ms.clone(), 0.5),
        percentile(ms, 0.95)
    );
}

fn main() {
    let db = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("resources/scripture.sqlite"));
    let conn = open_connection(&db).expect("open corpus");
    migrate_scripture(&conn).unwrap();

    println!("Bench machine: {:?}, db: {:?}", std::env::consts::ARCH, db);

    bench("exact", || {
        let _ = search_page(&conn, "foi", Some("LSG1910"), None, None, 0, 50, false).unwrap();
    });
    bench("prefix", || {
        let _ = search_page(&conn, "amou", Some("LSG1910"), None, None, 0, 50, false).unwrap();
    });
    bench("substring", || {
        let _ = search_page(&conn, "lised", Some("LSG1910"), None, None, 0, 50, false).unwrap();
    });
    bench("phrase", || {
        let _ =
            search_page(&conn, "\"ne crains point\"", Some("LSG1910"), None, None, 0, 50, false)
                .unwrap();
    });
    bench("boolean", || {
        let _ =
            search_page(&conn, "foi AND amour", Some("LSG1910"), None, None, 0, 50, false).unwrap();
    });
    bench("reference", || {
        let _ = search_page(&conn, "Jean 3:16", Some("LSG1910"), None, None, 0, 50, false).unwrap();
    });
    bench("suggest", || {
        let _ = suggest(&conn, "melchised", Some("LSG1910"), 12).unwrap();
    });
    bench("chapter_bsb", || {
        let _ = get_chapter(&conn, "BSB", "John", 3).unwrap();
    });
    bench("strong_occurrence", || {
        let _ = search_strong_occurrences(&conn, "G3056", Some("SBLGNT"), 0, 50).unwrap();
    });
    bench("strong_occurrence_g25", || {
        let _ = search_strong_occurrences(&conn, "G25", Some("SBLGNT"), 0, 50).unwrap();
    });
    bench("lexicon_lookup", || {
        let _ = lexicon_lookup(&conn, "H7225H").unwrap();
    });
    bench("lexicon_search", || {
        let _ = lexicon_search(&conn, "love", Some("grc"), 30).unwrap();
    });
    bench("ol_chapter_tahot", || {
        let _ = get_ol_chapter(&conn, "TAHOT", "Gen", 1).unwrap();
    });
    bench("ol_chapter_sblgnt", || {
        let _ = get_ol_chapter(&conn, "SBLGNT", "John", 1).unwrap();
    });
    bench("parallel_ol_mapped", || {
        let _ =
            get_ol_chapter_for_translation(&conn, "TAHOT", "LSG1910", "Ps", 51).unwrap();
    });
}