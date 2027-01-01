export type ThemeMode = "system" | "light" | "dark";

/** Primary center workspace modes */
export type CenterView =
  | "search"
  | "scripture"
  | "tags"
  | "about"
  | "space"
  | "lexicon"
  | "knowledge"
  | "highlights"
  | "prayer"
  | "explorer"
  | "person"
  | "place"
  | "event"
  | "map";

export type ExplorerSubview = "people" | "places" | "maps" | "timeline" | "search";

export type ResearchTabKind =
  | "scripture"
  | "search"
  | "lexicon"
  | "space"
  | "knowledge"
  | "highlights"
  | "explorer"
  | "person"
  | "place"
  | "event"
  | "map";

export const HIGHLIGHT_COLORS = ["gold", "blue", "sage", "rose", "lavender"] as const;
export type HighlightColor = (typeof HIGHLIGHT_COLORS)[number];

export interface VerseHighlight {
  id: string;
  edition_id: string;
  osis_id: string;
  chapter: number;
  verse: number;
  color: string;
  created_at: string;
  updated_at: string;
}

export interface KnowledgeSearchHit {
  doc_key: string;
  doc_type: string;
  space_id: string | null;
  item_id: string | null;
  title: string;
  snippet: string;
  ref_label: string;
  updated_at: string;
  score: number;
}

export interface KnowledgeObjectPick {
  doc_key: string;
  object_kind: string;
  title: string;
  space_id: string | null;
  item_id: string | null;
  ref_label: string;
}

export interface CrossReferenceHit {
  to_ref: string;
  votes: number;
  osis_id: string;
  chapter: number;
  verse: number;
  verse_end: number;
  direction: string;
  display_text?: string | null;
}

export interface CrossReferencePage {
  hits: CrossReferenceHit[];
  total: number;
}

export interface ReferenceEntityHit {
  entity_kind: string;
  entity_id: string;
  title: string;
}

export interface ReferenceSearchHit {
  entity_kind: string;
  entity_id: string;
  title: string;
  snippet: string;
  score: number;
  subtitle?: string;
  source_label?: string;
  match_note?: string;
  has_map?: boolean;
}

export interface ReferenceScriptureRef {
  osis_id: string;
  chapter: number;
  verse: number;
  verse_end?: number | null;
}

export interface ReferencePersonDetail {
  id: string;
  display_name: string;
  gender?: string | null;
  birth_year?: number | null;
  death_year?: number | null;
  description?: string | null;
  aliases: string[];
  scripture_refs: ReferenceScriptureRef[];
}

export interface ReferencePlaceDetail {
  id: string;
  display_name: string;
  place_type?: string | null;
  latitude?: number | null;
  longitude?: number | null;
  description?: string | null;
  source_dataset: string;
  confidence?: number | null;
  aliases: string[];
  scripture_refs: ReferenceScriptureRef[];
}

export interface ReferenceEventDetail {
  id: string;
  title: string;
  start_year?: number | null;
  end_year?: number | null;
  date_precision?: string | null;
  description?: string | null;
  period_id?: string | null;
  start_date_raw?: string | null;
  sort_key?: number | null;
  duration_label?: string | null;
  chronology_model?: string | null;
  predecessor_title?: string | null;
  part_of_title?: string | null;
  scripture_refs?: ReferenceScriptureRef[];
}

export interface TimelinePeriodCount {
  period_id: string;
  count: number;
}

export interface ReferencePlaceMapPoint {
  id: string;
  display_name: string;
  latitude: number;
  longitude: number;
  confidence?: number | null;
  source_dataset: string;
  scripture_ref_count: number;
  label_priority: number;
  coord_precision?: string | null;
  location_group_key: string;
  place_type?: string | null;
  description?: string | null;
}

export interface ReferenceHistoricalPeriod {
  id: string;
  label: string;
  sort_order: number;
  description?: string | null;
}

export interface ReferenceEntityBreakdown {
  theographic_unique_people: number;
  theographic_people_groups: number;
  theographic_events: number;
  theographic_places: number;
  tipnr_people: number;
  tipnr_places: number;
  person_aliases: number;
  person_scripture_associations: number;
  place_scripture_associations: number;
  event_scripture_associations: number;
  entity_crosswalk_rows: number;
}

export interface ReferenceDiagnostics {
  reference_schema_version: number;
  cross_reference_edges: number;
  cross_reference_unresolved: number;
  biblical_people: number;
  biblical_places: number;
  biblical_events: number;
  scripture_entity_refs: number;
  entity_breakdown: ReferenceEntityBreakdown;
  source_datasets: { id: string; license: string; attribution: string; imported_row_count?: number | null }[];
}

export interface RelatedStudyItem {
  kind: string;
  title: string;
  space_id: string | null;
  item_id: string | null;
  highlight_id: string | null;
  edition_id: string | null;
  osis_id: string | null;
  chapter: number | null;
  verse: number | null;
  strong_id: string | null;
  deleted: boolean;
}

export interface WorkspaceExportPreview {
  destination: string;
  space_count: number;
  note_count: number;
  passage_count: number;
  lexical_count: number;
  highlight_count: number;
  expected_files: number;
  prayer_card_count?: number;
}

export type PrayerCardFilter = "ongoing" | "answered" | "archived" | "all";

export interface PrayerCardSummary {
  id: string;
  title: string;
  purpose: string;
  theme: string;
  color: string;
  country?: string | null;
  city?: string | null;
  status: string;
  created_at: string;
  updated_at: string;
  prayer_count: number;
  journal_entry_count: number;
  answered_prayer_count: number;
}

export interface PrayerItem {
  id: string;
  card_id: string;
  title: string;
  body: string;
  is_answered: boolean;
  answered_at?: string | null;
  country?: string | null;
  city?: string | null;
  sort_order: number;
  created_at: string;
  updated_at: string;
}

export interface PrayerJournalEntry {
  id: string;
  card_id: string;
  entry_kind: string;
  body: string;
  entry_date: string;
  country?: string | null;
  city?: string | null;
  created_at: string;
  updated_at: string;
  scripture_refs: VerseRef[];
}

export interface PrayerCardDetail {
  summary: PrayerCardSummary;
  prayers: PrayerItem[];
  journal: PrayerJournalEntry[];
}

export interface PrayerCustomTheme {
  id: string;
  name: string;
  default_color?: string | null;
  created_at: string;
  updated_at: string;
}

export interface WorkspaceExportResult {
  destination: string;
  files_written: number;
  warnings: string[];
}

export interface ResearchTabLexiconState {
  query: string;
  selectedStrong: string | null;
}

export interface ResearchTabKnowledgeState {
  query: string;
  docTypes: string[];
  sort: "relevance" | "modified";
  spaceId: string | null;
}

export interface ResearchTabHighlightsState {
  colorFilter: string;
  query: string;
}

export interface ResearchTabExplorerState {
  subview: ExplorerSubview;
  query: string;
}

export interface ResearchTabEntityState {
  entityId: string;
  title: string;
}

export interface ResearchTabSpaceState {
  spaceId: string | null;
  editingNoteId: string | null;
  itemFilter: "all" | "passage" | "lexical" | "note";
  searchQuery: string;
}

export interface ResearchTabSearchState {
  query: string;
  testament: "" | "OT" | "NT";
  sort: "relevance" | "canonical";
  offset: number;
  editionId: string;
}

export interface ResearchTabScriptureState {
  editionId: string;
  osisId: string;
  chapter: number;
}

export interface ResearchTab {
  id: string;
  kind: ResearchTabKind;
  title: string;
  scripture?: ResearchTabScriptureState;
  search?: ResearchTabSearchState;
  lexicon?: ResearchTabLexiconState;
  space?: ResearchTabSpaceState;
  knowledge?: ResearchTabKnowledgeState;
  highlights?: ResearchTabHighlightsState;
  explorer?: ResearchTabExplorerState;
  person?: ResearchTabEntityState;
  place?: ResearchTabEntityState;
  event?: ResearchTabEntityState;
  map?: { focusPlaceId: string | null };
}

export interface ResearchSessionV1 {
  version: 1;
  tabs: ResearchTab[];
  activeTabId: string;
  closedTabs: ResearchTab[];
}

export interface LexiconEntry {
  strong_extended: string;
  strong_classical: string;
  language: string;
  lemma: string;
  transliteration: string;
  pos: string;
  gloss_brief: string;
  definition: string;
  source_dataset: string;
}

export interface LexiconOccurrence {
  edition_id: string;
  word_count: number;
  verse_count: number;
}

export interface OlToken {
  token_key: string;
  edition_id: string;
  osis_id: string;
  chapter: number;
  verse: number;
  verse_label?: string;
  position: string;
  surface_text: string;
  transliteration: string;
  gloss_en: string;
  strong_classical: string;
  strong_extended: string;
  morphology: string;
  language: string;
  alignment_status?: string;
  alignment_source_key?: string;
}

export type ReadingMode =
  | "translation"
  | "original"
  | "parallel"
  | "interlinear"
  | "strongs";

export interface TranslationWordAnnotation {
  annotation_key: string;
  edition_id: string;
  osis_id: string;
  chapter: number;
  verse_label: string;
  word_index: number;
  surface: string;
  strong_ids: string;
  source_ref: string;
}

export interface VerseRef {
  edition_id: string;
  osis_id: string;
  chapter: number;
  verse: number;
}

export interface VerseDetail extends VerseRef {
  book_name: string;
  verse_label?: string;
  display_text: string;
}

export interface SearchHit extends VerseDetail {
  match_mode: string;
  rank: number;
}

export interface EditionInfo {
  id: string;
  label: string;
  language: string;
  versification: string;
  license: string;
}

export interface BookInfo {
  osis_id: string;
  name_en: string;
  name_fr: string;
  testament: string;
}

export interface SpaceSummary {
  id: string;
  name: string;
  note: string | null;
  description?: string | null;
  parent_id?: string | null;
  icon?: string | null;
  color?: string | null;
  sort_order?: number;
  is_expanded?: boolean;
  item_count: number;
  child_count?: number;
  updated_at: string;
  created_at?: string | null;
}

export interface SpaceItemVerse extends VerseDetail {
  text_unresolved?: boolean;
}

export interface PassageMutationUndo {
  space_id: string;
  items_before: SpaceItemDetail[];
}

export interface PassageMutationResult {
  item: SpaceItemDetail;
  undo: PassageMutationUndo;
}

export interface SpaceItemDetail {
  id: string;
  space_id: string;
  sort_order: number;
  edition_id: string;
  note: string | null;
  verses: SpaceItemVerse[];
  tags: string[];
  item_kind?: "passage" | "lexical" | "note" | "person" | "place" | "event";
  reference_kind?: string | null;
  reference_entity_id?: string | null;
  lexical_strong?: string | null;
  lexical_lemma?: string | null;
  lexical_language?: string | null;
  lexical_label?: string | null;
  title?: string | null;
  body_markdown?: string | null;
  updated_at?: string | null;
  note_refs?: SpaceNoteRef[];
}

export interface SpaceNoteRef {
  ref_kind: string;
  edition_id?: string | null;
  osis_id?: string | null;
  chapter?: number | null;
  verse?: number | null;
  strong_id?: string | null;
  linked_item_id?: string | null;
}

export interface SpaceSearchHit {
  space_id: string;
  space_name: string;
  item_id: string | null;
  item_kind: string;
  title: string;
  snippet: string;
  score: number;
}

export interface SpaceDeletePlan {
  space_id: string;
  child_count: number;
  item_count: number;
  descendant_space_count: number;
  descendant_item_count: number;
}

export interface WorkspaceBackupManifest {
  versefolio_backup: string;
  created_at: string;
  workspace_schema_version: number;
  space_count: number;
  space_item_count: number;
  note_count: number;
  preferences_included: boolean;
}

export interface TagInfo {
  id: string;
  name: string;
}

export interface AppInitStatus {
  app_version: string;
  scripture_path: string;
  workspace_path: string;
  reference_path: string;
  isolated_app_data: boolean;
  demo_workspace: boolean;
  bundled_corpus_path?: string | null;
  fts5_available: boolean;
  corpus_label: string;
  is_demo_fixture: boolean;
  default_edition_id: string;
  corpus_upgrade_message?: string | null;
  executable_path: string;
  build_git_commit: string;
  build_timestamp_utc: string;
  frontend_main_sha256: string;
  frontend_ui_marker: string;
  workspace_schema_version: number;
  workspace_schema_target: number;
}

export interface SearchPageResult {
  hits: SearchHit[];
  total_estimate: number;
  match_terms: string[];
  suggestions?: SearchSuggestion[];
}

export interface SearchSuggestion {
  text: string;
  kind: string;
  rank: number;
}

export interface ChapterMeta {
  chapter: number;
  verse_count: number;
}

export interface TranslationAnnotationCorpusCheck {
  compatible: boolean;
  matched_verses: number;
  unmatched_verses: number;
  source_annotation_records: number;
  matched_words: number;
  unmatched_words: number;
  ambiguous_words: number;
  errors: string[];
}

export interface LibraryDiagnostics {
  editions: {
    edition_id: string;
    verse_count: number;
    book_count: number;
    chapter_count: number;
  }[];
  parser_version: string | null;
  source_zip_note: string | null;
  content_fingerprint: string;
  scripture_schema_version: number;
  is_demo_fixture: boolean;
  bundled_corpus_path: string | null;
  active_corpus_path: string;
  bundled_content_fingerprint: string | null;
  bundled_matches_installed: boolean;
  hebrew_token_count: number;
  greek_token_count: number;
  greek_strong_annotated_tokens: number;
  translation_annotations: TranslationAnnotationEditionStatus[];
}

export interface TranslationAnnotationEditionStatus {
  edition_id: string;
  annotation_count: number;
  annotated_verse_count: number;
  source_annotation_records?: number | null;
  reader_usable_words: number;
  source_ref: string | null;
}

export interface TranslationAnnotationValidation {
  corpus_check?: TranslationAnnotationCorpusCheck | null;
  path: string;
  edition_id: string;
  lines_ok: number;
  lines_skipped_edition: number;
  annotated_word_count: number;
  annotated_verse_count: number;
  errors: string[];
  valid: boolean;
}

export interface AnnotationOperationProgress {
  operationId: string;
  kind: string;
  stage: string;
  processed: number;
  total: number | null;
  matched: number;
  unmatched: number;
  ambiguous: number;
  elapsedMs: number;
  cancellable: boolean;
  done: boolean;
  success: boolean;
  error: string | null;
  validationDigest: string | null;
}

export function verseKey(ref: VerseRef): string {
  return `${ref.edition_id}:${ref.osis_id}:${ref.chapter}:${ref.verse}`;
}

export function parseVerseKey(key: string): VerseRef | null {
  const parts = key.split(":");
  if (parts.length !== 4) return null;
  const chapter = Number(parts[2]);
  const verse = Number(parts[3]);
  if (!Number.isFinite(chapter) || !Number.isFinite(verse)) return null;
  return {
    edition_id: parts[0],
    osis_id: parts[1],
    chapter,
    verse,
  };
}

export const DND_MIME = "application/vnd.versefolio.verse-refs+json";
export const DND_PAYLOAD_MIME = "application/vnd.versefolio.dnd+json";

/** @deprecated use CenterView */
export type NavSection = CenterView;