export type ThemeMode = "system" | "light" | "dark";

/** Primary center workspace modes */
export type CenterView = "search" | "scripture" | "tags" | "about" | "space" | "lexicon";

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
  item_count: number;
  updated_at: string;
}

export interface SpaceItemVerse extends VerseDetail {
  text_unresolved?: boolean;
}

export interface SpaceItemDetail {
  id: string;
  space_id: string;
  sort_order: number;
  edition_id: string;
  note: string | null;
  verses: SpaceItemVerse[];
  tags: string[];
  item_kind?: "passage" | "lexical";
  lexical_strong?: string | null;
  lexical_lemma?: string | null;
  lexical_language?: string | null;
  lexical_label?: string | null;
}

export interface TagInfo {
  id: string;
  name: string;
}

export interface AppInitStatus {
  app_version: string;
  scripture_path: string;
  workspace_path: string;
  bundled_corpus_path?: string | null;
  fts5_available: boolean;
  corpus_label: string;
  is_demo_fixture: boolean;
  default_edition_id: string;
  corpus_upgrade_message?: string | null;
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

/** @deprecated use CenterView */
export type NavSection = CenterView;