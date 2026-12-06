use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditionInfo {
    pub id: String,
    pub label: String,
    pub language: String,
    pub versification: String,
    pub license: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookInfo {
    pub osis_id: String,
    pub name_en: String,
    pub name_fr: String,
    pub testament: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerseRef {
    pub edition_id: String,
    pub osis_id: String,
    pub chapter: u32,
    pub verse: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerseDetail {
    pub edition_id: String,
    pub osis_id: String,
    pub book_name: String,
    pub chapter: u32,
    pub verse: u32,
    pub display_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub edition_id: String,
    pub osis_id: String,
    pub book_name: String,
    pub chapter: u32,
    pub verse: u32,
    pub display_text: String,
    pub match_mode: String,
    pub rank: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpaceSummary {
    pub id: String,
    pub name: String,
    pub note: Option<String>,
    pub item_count: u32,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpaceItemVerse {
    pub edition_id: String,
    pub osis_id: String,
    pub book_name: String,
    pub chapter: u32,
    pub verse: u32,
    pub display_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpaceItemDetail {
    pub id: String,
    pub space_id: String,
    pub sort_order: i32,
    pub edition_id: String,
    pub note: Option<String>,
    pub verses: Vec<SpaceItemVerse>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppInitStatus {
    pub scripture_path: String,
    pub workspace_path: String,
    pub fts5_available: bool,
    pub corpus_label: String,
    pub is_demo_fixture: bool,
    pub default_edition_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UndoPayload {
    pub space_id: String,
    pub removed_item: SpaceItemDetail,
}