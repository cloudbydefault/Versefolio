use std::env;
use std::path::PathBuf;
use versefolio_lib::import::build::{build_corpus, BuildOptions};

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut bsb = PathBuf::from("data/sources/usfm/bsb_usfm");
    let mut lsg = PathBuf::from("data/sources/usfm/fraLSG_usfm");
    let mut out = PathBuf::from("src-tauri/resources/scripture.sqlite");
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--bsb" => {
                i += 1;
                bsb = PathBuf::from(&args[i]);
            }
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
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let lexical = PathBuf::from("data/generated/lsg_strong_markup.jsonl");
    let stats = build_corpus(&BuildOptions {
        bsb_dir: bsb,
        lsg_dir: lsg,
        out_path: out.clone(),
        lexical_out: Some(lexical),
    })
    .expect("corpus build failed");
    println!(
        "Built {} — {} verses, {:?}",
        out.display(),
        stats.verse_count,
        stats.edition_verse_counts
    );
}