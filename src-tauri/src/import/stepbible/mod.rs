pub mod lexicon;
pub mod morphology;
pub mod osis_map;
pub mod tahot_ref;
pub mod tokens;
pub mod versification;

use crate::error::{AppError, AppResult};
use rusqlite::Connection;
use std::path::{Path, PathBuf};

pub struct StepBibleImportReport {
    pub lexicon_hebrew: u64,
    pub lexicon_greek: u64,
    pub tokens_hebrew: u64,
    pub tokens_greek: u64,
    pub morphology_codes: u64,
    pub versification_rows: u64,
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
    let g_lex_tok = tokens::import_tagnt_sbl_lexical(conn, &tagnt)?;
    let mut g_tok = g_lex_tok;
    if std::env::var("VERSEFOLIO_IMPORT_TAGNT_NA28")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
    {
        g_tok = g_tok.saturating_add(tokens::import_tagnt_na28_research(conn, &tagnt)?);
    }
    let morph = morphology::import_tehmc_tegmc(
        conn,
        &dir.join("TEHMC.txt"),
        &dir.join("TEGMC.txt"),
    )
    .unwrap_or(0);
    let vers = versification::import_tvtms(conn, &dir.join("TVTMS.txt")).unwrap_or(0);

    let sblgnt_dir = crate::import::sblgnt::sblgnt_source_dir();
    if sblgnt_dir.is_dir() {
        let sbl_count = crate::import::sblgnt::import_sblgnt_xml(conn, &sblgnt_dir)?;
        tokens::overlay_sblgnt_lexical_from_step(conn)?;
        g_tok = sbl_count;
    }

    Ok(StepBibleImportReport {
        lexicon_hebrew: h_lex,
        lexicon_greek: g_lex,
        tokens_hebrew: h_tok,
        tokens_greek: g_tok,
        morphology_codes: morph,
        versification_rows: vers,
    })
}