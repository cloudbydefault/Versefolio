pub mod lexicon;
pub mod osis_map;
pub mod tokens;

use crate::error::{AppError, AppResult};
use rusqlite::Connection;
use std::path::{Path, PathBuf};

pub struct StepBibleImportReport {
    pub lexicon_hebrew: u64,
    pub lexicon_greek: u64,
    pub tokens_hebrew: u64,
    pub tokens_greek: u64,
}

pub fn stepbible_dir() -> PathBuf {
    PathBuf::from("data/sources/stepbible")
}

pub fn import_stepbible(conn: &Connection) -> AppResult<StepBibleImportReport> {
    let dir = stepbible_dir();
    let required = [
        "TBESH.txt",
        "TBESG.txt",
        "TAHOT-Gen-Deu.txt",
        "TAHOT-Jos-Est.txt",
        "TAHOT-Job-Sng.txt",
        "TAHOT-Isa-Mal.txt",
        "TAGNT-Mat-Jhn.txt",
        "TAGNT-Act-Rev.txt",
    ];
    for name in required {
        let p = dir.join(name);
        if !p.is_file() {
            return Err(AppError::msg(format!(
                "STEPBible source missing {p:?}; run scripts/acquire-stepbible.sh"
            )));
        }
    }
    let h_lex = lexicon::import_tbesh(conn, &dir.join("TBESH.txt"))?;
    let g_lex = lexicon::import_tbesg(conn, &dir.join("TBESG.txt"))?;
    let tahot: Vec<PathBuf> = [
        "TAHOT-Gen-Deu.txt",
        "TAHOT-Jos-Est.txt",
        "TAHOT-Job-Sng.txt",
        "TAHOT-Isa-Mal.txt",
    ]
    .iter()
    .map(|n| dir.join(n))
    .collect();
    let tagnt: Vec<PathBuf> = ["TAGNT-Mat-Jhn.txt", "TAGNT-Act-Rev.txt"]
        .iter()
        .map(|n| dir.join(n))
        .collect();
    let h_tok = tokens::import_tahot_files(conn, &tahot)?;
    let g_tok = tokens::import_tagnt_files(conn, &tagnt)?;
    Ok(StepBibleImportReport {
        lexicon_hebrew: h_lex,
        lexicon_greek: g_lex,
        tokens_hebrew: h_tok,
        tokens_greek: g_tok,
    })
}