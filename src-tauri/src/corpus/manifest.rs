use crate::error::{AppError, AppResult};
use rusqlite::Connection;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusManifest {
    pub parser_version: String,
    pub content_fingerprint: String,
    pub corpus_generation: i64,
    pub is_demo: bool,
}

pub fn read_corpus_manifest(conn: &Connection) -> AppResult<CorpusManifest> {
    let (parser_version, content_fingerprint, corpus_generation, is_demo): (
        Option<String>,
        String,
        i64,
        i64,
    ) = conn.query_row(
        "SELECT parser_version, fixture_sha256, corpus_generation, is_demo_fixture
         FROM import_manifest WHERE id = 1",
        [],
        |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
            ))
        },
    )?;
    Ok(CorpusManifest {
        parser_version: parser_version.unwrap_or_default(),
        content_fingerprint,
        corpus_generation,
        is_demo: is_demo == 1,
    })
}

pub fn manifests_differ(installed: &CorpusManifest, bundled: &CorpusManifest) -> bool {
    if bundled.is_demo {
        return false;
    }
    installed.is_demo
        || installed.parser_version != bundled.parser_version
        || installed.content_fingerprint != bundled.content_fingerprint
}

pub fn ensure_manifest_readable(conn: &Connection) -> AppResult<()> {
    read_corpus_manifest(conn)
        .map(|_| ())
        .map_err(|_| AppError::msg("Corpus import_manifest missing"))
}