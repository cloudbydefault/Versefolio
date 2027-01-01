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
    #[serde(default)]
    pub verse_label: String,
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
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub parent_id: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default = "default_true")]
    pub is_expanded: bool,
    pub item_count: u32,
    #[serde(default)]
    pub child_count: u32,
    pub updated_at: String,
    #[serde(default)]
    pub created_at: Option<String>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpaceDeletePlan {
    pub space_id: String,
    pub child_count: u64,
    pub item_count: u64,
    pub descendant_space_count: u64,
    pub descendant_item_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpaceItemVerse {
    pub edition_id: String,
    pub osis_id: String,
    pub book_name: String,
    pub chapter: u32,
    pub verse: u32,
    pub display_text: String,
    #[serde(default)]
    pub text_unresolved: bool,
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
    #[serde(default = "default_item_kind")]
    pub item_kind: String,
    pub lexical_strong: Option<String>,
    pub lexical_lemma: Option<String>,
    pub lexical_language: Option<String>,
    pub lexical_label: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub body_markdown: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub note_refs: Vec<SpaceNoteRef>,
    #[serde(default)]
    pub reference_kind: Option<String>,
    #[serde(default)]
    pub reference_entity_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpaceNoteRef {
    pub ref_kind: String,
    pub edition_id: Option<String>,
    pub osis_id: Option<String>,
    pub chapter: Option<u32>,
    pub verse: Option<u32>,
    pub strong_id: Option<String>,
    pub linked_item_id: Option<String>,
}

fn default_item_kind() -> String {
    "passage".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PassageMutationUndo {
    pub space_id: String,
    pub items_before: Vec<SpaceItemDetail>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PassageMutationResult {
    pub item: SpaceItemDetail,
    pub undo: PassageMutationUndo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppInitStatus {
    pub app_version: String,
    pub scripture_path: String,
    pub workspace_path: String,
    pub reference_path: String,
    pub isolated_app_data: bool,
    pub demo_workspace: bool,
    pub bundled_corpus_path: Option<String>,
    pub fts5_available: bool,
    pub corpus_label: String,
    pub is_demo_fixture: bool,
    pub default_edition_id: String,
    pub corpus_upgrade_message: Option<String>,
    pub executable_path: String,
    pub build_git_commit: String,
    pub build_timestamp_utc: String,
    pub frontend_main_sha256: String,
    pub frontend_ui_marker: String,
    pub workspace_schema_version: i64,
    pub workspace_schema_target: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryDiagnostics {
    pub editions: Vec<EditionStats>,
    pub parser_version: Option<String>,
    pub source_zip_note: Option<String>,
    pub content_fingerprint: String,
    pub scripture_schema_version: u32,
    pub is_demo_fixture: bool,
    pub bundled_corpus_path: Option<String>,
    pub active_corpus_path: String,
    pub bundled_content_fingerprint: Option<String>,
    pub bundled_matches_installed: bool,
    pub hebrew_token_count: u64,
    pub greek_token_count: u64,
    pub greek_strong_annotated_tokens: u64,
    pub translation_annotations: Vec<TranslationAnnotationEditionStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationAnnotationEditionStatus {
    pub edition_id: String,
    /// Rows in `translation_word_annotations` (reader-verified word spans).
    pub annotation_count: u64,
    pub annotated_verse_count: u64,
    /// Source JSONL span records at last import (if recorded).
    pub source_annotation_records: Option<u64>,
    pub reader_usable_words: u64,
    pub source_ref: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationAnnotationValidation {
    pub path: String,
    pub edition_id: String,
    pub lines_ok: u64,
    pub lines_skipped_edition: u64,
    pub annotated_word_count: u64,
    pub annotated_verse_count: u64,
    pub errors: Vec<String>,
    pub valid: bool,
    pub corpus_check: Option<TranslationAnnotationCorpusCheck>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationAnnotationCorpusCheck {
    pub compatible: bool,
    pub matched_verses: u64,
    pub unmatched_verses: u64,
    /// Lexical span records in JSONL (source annotations).
    pub source_annotation_records: u64,
    /// Spans aligned to a display-text word (reader-usable).
    pub matched_words: u64,
    pub unmatched_words: u64,
    pub ambiguous_words: u64,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditionStats {
    pub edition_id: String,
    pub verse_count: u64,
    pub book_count: u64,
    pub chapter_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchPageResult {
    pub hits: Vec<SearchHit>,
    pub total_estimate: u32,
    pub match_terms: Vec<String>,
    #[serde(default)]
    pub suggestions: Vec<SearchSuggestion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchSuggestion {
    pub text: String,
    pub kind: String,
    pub rank: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerseLabelMeta {
    pub verse: u32,
    pub verse_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterNavResult {
    pub osis_id: String,
    pub chapter: u32,
    pub chapters: Vec<ChapterMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterMeta {
    pub chapter: u32,
    pub verse_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UndoPayload {
    pub space_id: String,
    pub removed_item: SpaceItemDetail,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpaceSearchHit {
    pub space_id: String,
    pub space_name: String,
    pub item_id: Option<String>,
    pub item_kind: String,
    pub title: String,
    pub snippet: String,
    pub score: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LexiconEntry {
    pub strong_extended: String,
    pub strong_classical: String,
    pub language: String,
    pub lemma: String,
    pub transliteration: String,
    pub pos: String,
    pub gloss_brief: String,
    pub definition: String,
    pub source_dataset: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LexiconOccurrence {
    pub edition_id: String,
    pub word_count: u64,
    pub verse_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationWordAnnotation {
    pub annotation_key: String,
    pub edition_id: String,
    pub osis_id: String,
    pub chapter: u32,
    pub verse_label: String,
    pub word_index: u32,
    pub surface: String,
    /// One or more Strong ids from source, comma-separated when multiple.
    pub strong_ids: String,
    pub source_ref: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerseHighlight {
    pub id: String,
    pub edition_id: String,
    pub osis_id: String,
    pub chapter: u32,
    pub verse: u32,
    pub color: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeSearchHit {
    pub doc_key: String,
    pub doc_type: String,
    pub space_id: Option<String>,
    pub item_id: Option<String>,
    pub title: String,
    pub snippet: String,
    pub ref_label: String,
    pub updated_at: String,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeObjectPick {
    pub doc_key: String,
    pub object_kind: String,
    pub title: String,
    pub space_id: Option<String>,
    pub item_id: Option<String>,
    pub ref_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelatedStudyItem {
    pub kind: String,
    pub title: String,
    pub space_id: Option<String>,
    pub item_id: Option<String>,
    pub highlight_id: Option<String>,
    pub edition_id: Option<String>,
    pub osis_id: Option<String>,
    pub chapter: Option<u32>,
    pub verse: Option<u32>,
    pub strong_id: Option<String>,
    pub deleted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceExportPreview {
    pub destination: String,
    pub space_count: u32,
    pub note_count: u32,
    pub passage_count: u32,
    pub lexical_count: u32,
    pub highlight_count: u32,
    pub expected_files: u32,
    #[serde(default)]
    pub prayer_card_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrayerCardFilter {
    Ongoing,
    Answered,
    Archived,
    All,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrayerCardSummary {
    pub id: String,
    pub title: String,
    pub purpose: String,
    pub theme: String,
    pub color: String,
    #[serde(default)]
    pub country: Option<String>,
    #[serde(default)]
    pub city: Option<String>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
    pub prayer_count: u32,
    pub journal_entry_count: u32,
    pub answered_prayer_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrayerItem {
    pub id: String,
    pub card_id: String,
    pub title: String,
    pub body: String,
    pub is_answered: bool,
    #[serde(default)]
    pub answered_at: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
    #[serde(default)]
    pub city: Option<String>,
    pub sort_order: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrayerJournalEntry {
    pub id: String,
    pub card_id: String,
    pub entry_kind: String,
    pub body: String,
    pub entry_date: String,
    #[serde(default)]
    pub country: Option<String>,
    #[serde(default)]
    pub city: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub scripture_refs: Vec<VerseRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrayerCardDetail {
    pub summary: PrayerCardSummary,
    pub prayers: Vec<PrayerItem>,
    pub journal: Vec<PrayerJournalEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrayerCustomTheme {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub default_color: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptureCitationParseResult {
    pub refs: Vec<VerseRef>,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossReferenceHit {
    pub to_ref: String,
    pub votes: i64,
    pub osis_id: String,
    pub chapter: u32,
    pub verse: u32,
    pub verse_end: u32,
    pub direction: String,
    #[serde(default)]
    pub display_text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceEntityHit {
    pub entity_kind: String,
    pub entity_id: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceSearchHit {
    pub entity_kind: String,
    pub entity_id: String,
    pub title: String,
    pub snippet: String,
    pub score: f64,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub source_label: String,
    #[serde(default)]
    pub match_note: String,
    #[serde(default)]
    pub has_map: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceEntityBreakdown {
    pub theographic_unique_people: u64,
    pub theographic_people_groups: u64,
    pub theographic_events: u64,
    pub theographic_places: u64,
    pub tipnr_people: u64,
    pub tipnr_places: u64,
    pub person_aliases: u64,
    pub person_scripture_associations: u64,
    pub place_scripture_associations: u64,
    pub event_scripture_associations: u64,
    pub entity_crosswalk_rows: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceDiagnostics {
    pub reference_schema_version: i64,
    pub cross_reference_edges: u64,
    pub cross_reference_unresolved: u64,
    pub biblical_people: u64,
    pub biblical_places: u64,
    pub biblical_events: u64,
    pub scripture_entity_refs: u64,
    pub entity_breakdown: ReferenceEntityBreakdown,
    pub source_datasets: Vec<ReferenceSourceSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceSourceSummary {
    pub id: String,
    pub license: String,
    pub attribution: String,
    pub imported_row_count: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferencePersonDetail {
    pub id: String,
    pub display_name: String,
    pub gender: Option<String>,
    pub birth_year: Option<i64>,
    pub death_year: Option<i64>,
    pub description: Option<String>,
    pub aliases: Vec<String>,
    pub scripture_refs: Vec<ReferenceScriptureRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferencePlaceDetail {
    pub id: String,
    pub display_name: String,
    pub place_type: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub description: Option<String>,
    pub source_dataset: String,
    pub confidence: Option<f64>,
    pub aliases: Vec<String>,
    pub scripture_refs: Vec<ReferenceScriptureRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceEventDetail {
    pub id: String,
    pub title: String,
    pub start_year: Option<i64>,
    pub end_year: Option<i64>,
    pub date_precision: Option<String>,
    pub description: Option<String>,
    pub period_id: Option<String>,
    pub start_date_raw: Option<String>,
    pub sort_key: Option<f64>,
    pub duration_label: Option<String>,
    pub chronology_model: Option<String>,
    pub predecessor_title: Option<String>,
    pub part_of_title: Option<String>,
    #[serde(default)]
    pub scripture_refs: Vec<ReferenceScriptureRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceScriptureRef {
    pub osis_id: String,
    pub chapter: u32,
    pub verse: u32,
    pub verse_end: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferencePlaceMapPoint {
    pub id: String,
    pub display_name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub confidence: Option<f64>,
    pub source_dataset: String,
    pub scripture_ref_count: u32,
    pub label_priority: u32,
    pub coord_precision: Option<String>,
    pub location_group_key: String,
    pub place_type: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelinePeriodCount {
    pub period_id: String,
    pub count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceHistoricalPeriod {
    pub id: String,
    pub label: String,
    pub sort_order: i32,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceExportResult {
    pub destination: String,
    pub files_written: u32,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OlToken {
    pub token_key: String,
    pub edition_id: String,
    pub osis_id: String,
    pub chapter: u32,
    pub verse: u32,
    #[serde(default)]
    pub verse_label: String,
    pub position: String,
    pub surface_text: String,
    pub transliteration: String,
    pub gloss_en: String,
    pub strong_classical: String,
    pub strong_extended: String,
    pub morphology: String,
    pub language: String,
    #[serde(default)]
    pub alignment_status: String,
    #[serde(default)]
    pub alignment_source_key: String,
}