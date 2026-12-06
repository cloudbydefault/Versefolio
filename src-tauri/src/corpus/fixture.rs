use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct FixtureCorpus {
    pub manifest: FixtureManifest,
    pub books: Vec<FixtureBook>,
    pub aliases: Vec<FixtureAlias>,
    pub verses: Vec<FixtureVerse>,
}

#[derive(Debug, Deserialize)]
pub struct FixtureManifest {
    pub label: String,
    #[serde(default)]
    pub warning: String,
    pub editions: Vec<FixtureEdition>,
}

#[derive(Debug, Deserialize)]
pub struct FixtureEdition {
    pub id: String,
    pub label: String,
    pub language: String,
    pub versification: String,
    pub license: String,
    pub source_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct FixtureBook {
    pub osis_id: String,
    pub name_en: String,
    pub name_fr: String,
    pub testament: String,
    pub order_index: i32,
}

#[derive(Debug, Deserialize)]
pub struct FixtureAlias {
    pub alias: String,
    pub osis_id: String,
    pub language: String,
}

#[derive(Debug, Deserialize)]
pub struct FixtureVerse {
    pub edition_id: String,
    pub osis_id: String,
    pub chapter: u32,
    pub verse: u32,
    pub display_text: String,
    #[serde(default)]
    pub attribution: String,
}

impl FixtureCorpus {
    pub fn embedded() -> crate::error::AppResult<Self> {
        let raw = include_str!("../../../fixtures/corpus/demo-verses.json");
        Ok(serde_json::from_str(raw)?)
    }
}