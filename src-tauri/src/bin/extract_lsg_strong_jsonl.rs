//! Emit LSG 1910 word-level Strong JSONL from USFM sources only (no scripture.sqlite rebuild).
use std::env;
use std::path::PathBuf;
use versefolio_lib::import::lexical_extract::{extract_lexical_spans_from_usfm, write_lexical_jsonl, VerseLexicalRecord};
use versefolio_lib::import::usfm_parse::parse_usfm_file;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut lsg = PathBuf::from("data/sources/usfm/fraLSG_usfm");
    let mut out = PathBuf::from("data/generated/lsg_strong_markup.jsonl");
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--lsg" => {
                i += 1;
                lsg = PathBuf::from(&args[i]);
            }
            "--out" => {
                i += 1;
                out = PathBuf::from(&args[i]);
            }
            _ => {}
        }
        i += 1;
    }
  if !lsg.is_dir() {
        eprintln!("LSG USFM directory not found: {}", lsg.display());
        std::process::exit(1);
    }
    let mut records = Vec::new();
    let mut files: Vec<PathBuf> = std::fs::read_dir(&lsg)
        .expect("read lsg dir")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .and_then(|x| x.to_str())
                .map(|x| x.eq_ignore_ascii_case("usfm") || x.eq_ignore_ascii_case("sfm"))
                .unwrap_or(false)
        })
        .collect();
    files.sort();
    for path in files {
        let book = parse_usfm_file(&path).expect("parse usfm");
        for v in book.verses {
            let spans = extract_lexical_spans_from_usfm(&v.raw_usfm);
            if spans.is_empty() {
                continue;
            }
            records.push(VerseLexicalRecord {
                edition_id: "LSG1910".into(),
                osis_id: v.osis_id,
                chapter: v.chapter,
                verse_label: v.verse_label,
                spans,
                raw_segment_len: v.raw_usfm.len(),
            });
        }
    }
    write_lexical_jsonl(&out, &records).expect("write jsonl");
    let words: usize = records.iter().map(|r| r.spans.len()).sum();
    println!(
        "Wrote {} verse records ({} source spans) → {}",
        records.len(),
        words,
        out.display()
    );
}