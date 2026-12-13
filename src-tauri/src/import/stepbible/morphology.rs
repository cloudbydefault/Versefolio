use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub fn import_tehmc_tegmc(conn: &Connection, tehmc: &Path, tegmc: &Path) -> AppResult<u64> {
    conn.execute("DELETE FROM morphology_expansions", [])?;
    let h = import_morph_file(conn, tehmc, "heb")?;
    let g = import_morph_file(conn, tegmc, "grc")?;
    Ok(h + g)
}

fn import_morph_file(conn: &Connection, path: &Path, language: &str) -> AppResult<u64> {
    let f = File::open(path).map_err(|e| AppError::msg(format!("open {path:?}: {e}")))?;
    let reader = BufReader::new(f);
    let tx = conn.unchecked_transaction()?;
    let mut count = 0u64;
    {
        let mut stmt = tx.prepare(
            "INSERT OR REPLACE INTO morphology_expansions (code, language, expansion)
             VALUES (?1, ?2, ?3)",
        )?;
        for line in reader.lines() {
            let line = line?;
            let line = line.trim();
            if line.is_empty() || line.starts_with('$') || line.starts_with('=') {
                continue;
            }
            let Some((code, rest)) = line.split_once('\t') else {
                continue;
            };
            let code = code.trim();
            if code.is_empty() || code.contains(' ') {
                continue;
            }
            let expansion = rest.trim();
            if expansion.is_empty() {
                continue;
            }
            stmt.execute(params![code, language, expansion])?;
            count += 1;
        }
    }
    tx.commit()?;
    Ok(count)
}