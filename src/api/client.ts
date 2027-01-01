import { invoke } from "@tauri-apps/api/core";
import { spacesCreateChildPayload } from "../lib/spacesCreateChild";
import type {
  AppInitStatus,
  BookInfo,
  ChapterMeta,
  EditionInfo,
  LibraryDiagnostics,
  SearchHit,
  SearchPageResult,
  SearchSuggestion,
  PassageMutationResult,
  PassageMutationUndo,
  SpaceDeletePlan,
  SpaceItemDetail,
  SpaceSearchHit,
  SpaceSummary,
  TagInfo,
  WorkspaceBackupManifest,
  LexiconEntry,
  LexiconOccurrence,
  OlToken,
  AnnotationOperationProgress,
  TranslationAnnotationEditionStatus,
  TranslationAnnotationValidation,
  TranslationWordAnnotation,
  VerseDetail,
  VerseHighlight,
  VerseRef,
  KnowledgeSearchHit,
  KnowledgeObjectPick,
  RelatedStudyItem,
  WorkspaceExportPreview,
  WorkspaceExportResult,
  CrossReferencePage,
  ReferenceEntityHit,
  ReferenceSearchHit,
  ReferenceDiagnostics,
  ReferencePersonDetail,
  ReferencePlaceDetail,
  ReferenceEventDetail,
  ReferencePlaceMapPoint,
  ReferenceHistoricalPeriod,
  TimelinePeriodCount,
  PrayerCardFilter,
  PrayerCardSummary,
  PrayerCardDetail,
  PrayerItem,
  PrayerJournalEntry,
} from "../types";

export const api = {
  init: () => invoke<AppInitStatus>("get_init_status"),
  editions: () => invoke<EditionInfo[]>("get_editions"),
  books: () => invoke<BookInfo[]>("get_books"),
  readChapter: (editionId: string, osisId: string, chapter: number) =>
    invoke<VerseDetail[]>("read_chapter", {
      editionId,
      osisId,
      chapter,
    }),
  search: (query: string, editionId?: string) =>
    invoke<SearchHit[]>("search_verses", {
      query,
      editionId: editionId ?? null,
      limit: 50,
    }),
  searchPage: (
    query: string,
    editionId?: string,
    offset = 0,
    limit = 50,
    opts?: { testament?: string; bookOsis?: string; sort?: "relevance" | "canonical" },
  ) =>
    invoke<SearchPageResult>("search_verses_page", {
      query,
      editionId: editionId ?? null,
      testament: opts?.testament ?? null,
      bookOsis: opts?.bookOsis ?? null,
      sort: opts?.sort ?? null,
      offset,
      limit,
    }),
  searchSuggest: (prefix: string, editionId?: string) =>
    invoke<SearchSuggestion[]>("search_suggest", {
      prefix,
      editionId: editionId ?? null,
      limit: 12,
    }),
  getVerseLabels: (editionId: string, osisId: string, chapter: number) =>
    invoke<{ verse: number; verse_label: string }[]>("get_verse_labels", {
      editionId,
      osisId,
      chapter,
    }),
  getBookChapters: (editionId: string, osisId: string) =>
    invoke<ChapterMeta[]>("get_book_chapters", { editionId, osisId }),
  navigateChapter: (
    editionId: string,
    osisId: string,
    chapter: number,
    delta: number,
  ) =>
    invoke<{ osis_id: string; chapter: number } | null>("navigate_chapter", {
      editionId,
      osisId,
      chapter,
      delta,
    }),
  libraryDiagnostics: () =>
    invoke<LibraryDiagnostics>("get_library_diagnostics"),
  lexiconLookup: (strong: string) =>
    invoke<LexiconEntry | null>("lexicon_entry_lookup", { strong }),
  lexiconSearch: (query: string, language?: string, limit?: number) =>
    invoke<LexiconEntry[]>("lexicon_entries_search", {
      query,
      language: language ?? null,
      limit: limit ?? 30,
    }),
  lexiconOccurrences: (strongExtended: string) =>
    invoke<LexiconOccurrence[]>("lexicon_entry_occurrences", { strongExtended }),
  readOlChapter: (
    editionId: string,
    osisId: string,
    chapter: number,
    translationEditionId?: string,
  ) =>
    invoke<OlToken[]>("read_ol_chapter", {
      editionId,
      osisId,
      chapter,
      translationEditionId: translationEditionId ?? null,
    }),
  searchStrong: (strong: string, editionId?: string, offset?: number, limit?: number) =>
    invoke<OlToken[]>("search_strong_occurrences", {
      strong,
      editionId: editionId ?? null,
      offset: offset ?? 0,
      limit: limit ?? 50,
    }),
  editionHasTranslationStrong: (editionId: string) =>
    invoke<boolean>("edition_has_translation_strong", { editionId }),
  readTranslationAnnotations: (editionId: string, osisId: string, chapter: number) =>
    invoke<TranslationWordAnnotation[]>("read_translation_annotations", {
      editionId,
      osisId,
      chapter,
    }),
  annotationOperationStatus: () =>
    invoke<AnnotationOperationProgress | null>("annotation_operation_status"),
  annotationOperationValidate: (editionId: string, path: string) =>
    invoke<string>("annotation_operation_validate", { editionId, path }),
  annotationOperationReplace: (editionId: string, path: string) =>
    invoke<string>("annotation_operation_replace", { editionId, path }),
  annotationOperationRemove: (editionId: string) =>
    invoke<string>("annotation_operation_remove", { editionId }),
  annotationOperationCancel: () => invoke<void>("annotation_operation_cancel"),
  annotationOperationLastValidation: () =>
    invoke<TranslationAnnotationValidation | null>("annotation_operation_last_validation"),
  translationAnnotationsStatus: (editionId: string) =>
    invoke<TranslationAnnotationEditionStatus>("translation_annotations_status", { editionId }),
  spacesList: () => invoke<SpaceSummary[]>("spaces_list"),
  spacesCreate: (name: string, note?: string) =>
    invoke<SpaceSummary>("spaces_create", { name, note: note ?? null }),
  spacesUpdate: (spaceId: string, name?: string, note?: string) =>
    invoke<void>("spaces_update", {
      spaceId,
      name: name ?? null,
      note: note ?? null,
    }),
  spacesDelete: (spaceId: string) => invoke<void>("spaces_delete", { spaceId }),
  spacesItems: (spaceId: string) =>
    invoke<SpaceItemDetail[]>("spaces_items", { spaceId }),
  spacesAddItem: (spaceId: string, verses: VerseRef[], note?: string) =>
    invoke<SpaceItemDetail>("spaces_add_item", {
      spaceId,
      verses,
      note: note ?? null,
    }),
  spacesAddLexicalItem: (
    spaceId: string,
    strong: string,
    lemma?: string,
    language?: string,
    label?: string,
    note?: string,
  ) =>
    invoke<SpaceItemDetail>("spaces_add_lexical_item", {
      spaceId,
      strong,
      lemma: lemma ?? null,
      language: language ?? null,
      label: label ?? null,
      note: note ?? null,
    }),
  morphologyExpansion: (code: string, language: string) =>
    invoke<string | null>("morphology_expansion_lookup", { code, language }),
  spacesUpdateItemNote: (itemId: string, note: string | null) =>
    invoke<void>("spaces_update_item_note", { itemId, note }),
  spacesRemoveItem: (itemId: string) =>
    invoke<SpaceItemDetail>("spaces_remove_item", { itemId }),
  spacesRestoreItem: (item: SpaceItemDetail) =>
    invoke<void>("spaces_restore_item", { item }),
  tagsList: () => invoke<TagInfo[]>("tags_list"),
  spacesSetTags: (spaceId: string, tags: string[]) =>
    invoke<void>("spaces_set_tags", { spaceId, tags }),
  itemSetTags: (itemId: string, tags: string[]) =>
    invoke<void>("item_set_tags", { itemId, tags }),
  spacesGetTags: (spaceId: string) =>
    invoke<string[]>("spaces_get_tags", { spaceId }),
  spacesCreateChild: (parentId: string, name: string, description?: string) =>
    invoke<SpaceSummary>("spaces_create_child", spacesCreateChildPayload(parentId, name, description)),
  spacesMove: (spaceId: string, parentId: string | null, sortOrder?: number) =>
    invoke<void>("spaces_move", {
      spaceId,
      parentId,
      sortOrder: sortOrder ?? null,
    }),
  spacesReorder: (orderedIds: string[]) =>
    invoke<void>("spaces_reorder", { orderedIds }),
  spacesSetExpanded: (spaceId: string, expanded: boolean) =>
    invoke<void>("spaces_set_expanded", { spaceId, expanded }),
  spacesUpdateMeta: (
    spaceId: string,
    fields: {
      name?: string;
      note?: string;
      description?: string;
      icon?: string;
      color?: string;
    },
  ) =>
    invoke<SpaceSummary>("spaces_update_meta", {
      spaceId,
      name: fields.name ?? null,
      note: fields.note ?? null,
      description: fields.description ?? null,
      icon: fields.icon ?? null,
      color: fields.color ?? null,
    }),
  spacesDeletePlan: (spaceId: string) =>
    invoke<SpaceDeletePlan>("spaces_delete_plan", { spaceId }),
  spacesDeleteWithStrategy: (
    spaceId: string,
    strategy: string,
    moveItemsTo?: string,
  ) =>
    invoke<void>("spaces_delete_with_strategy", {
      spaceId,
      strategy,
      moveItemsTo: moveItemsTo ?? null,
    }),
  spacesBreadcrumb: (spaceId: string) =>
    invoke<SpaceSummary[]>("spaces_breadcrumb", { spaceId }),
  spacesItemsReorder: (spaceId: string, orderedIds: string[]) =>
    invoke<void>("spaces_items_reorder", { spaceId, orderedIds }),
  spacesItemsMove: (itemIds: string[], destSpaceId: string, mode: "move" | "copy") =>
    invoke<SpaceItemDetail[]>("spaces_items_move", { itemIds, destSpaceId, mode }),
  spacesItemsBulkTags: (itemIds: string[], tags: string[]) =>
    invoke<void>("spaces_items_bulk_tags", { itemIds, tags }),
  spacesPassageExtend: (itemId: string, verses: import("../types").VerseRef[]) =>
    invoke<PassageMutationResult>("spaces_passage_extend", { itemId, verses }),
  spacesPassageSetVerses: (itemId: string, verses: import("../types").VerseRef[]) =>
    invoke<PassageMutationResult>("spaces_passage_set_verses", { itemId, verses }),
  spacesPassageMerge: (primaryId: string, otherIds: string[]) =>
    invoke<PassageMutationResult>("spaces_passage_merge", { primaryId, otherIds }),
  spacesPassageUndo: (undo: PassageMutationUndo) =>
    invoke<void>("spaces_passage_undo", { undo }),
  spacesNoteCreate: (spaceId: string, title: string) =>
    invoke<SpaceItemDetail>("spaces_note_create", { spaceId, title }),
  spacesNoteUpdate: (
    itemId: string,
    fields: { title?: string; bodyMarkdown?: string; refs?: import("../types").SpaceNoteRef[] },
  ) =>
    invoke<SpaceItemDetail>("spaces_note_update", {
      itemId,
      title: fields.title ?? null,
      bodyMarkdown: fields.bodyMarkdown ?? null,
      refs: fields.refs ?? null,
    }),
  spacesSearch: (spaceId: string, query: string, includeDescendants: boolean) =>
    invoke<SpaceSearchHit[]>("spaces_search", {
      spaceId,
      query,
      includeDescendants,
    }),
  workspaceCreateBackup: (destPath: string, uiPrefs?: Record<string, unknown>) =>
    invoke<WorkspaceBackupManifest>("workspace_create_backup", {
      destPath,
      uiPrefs: uiPrefs ?? null,
    }),
  workspaceRestorePreview: (backupPath: string) =>
    invoke<{ compatible: boolean; manifest: WorkspaceBackupManifest; warnings: string[] }>(
      "workspace_restore_preview",
      { backupPath },
    ),
  workspaceRestore: (backupPath: string) =>
    invoke<string>("workspace_restore", { backupPath }),
  settingsGet: (key: string) => invoke<string | null>("settings_get", { key }),
  settingsSet: (key: string, value: string) =>
    invoke<void>("settings_set", { key, value }),
  highlightsUpsert: (
    editionId: string,
    osisId: string,
    chapter: number,
    verses: number[],
    color: string,
  ) =>
    invoke<VerseHighlight[]>("highlights_upsert", {
      editionId,
      osisId,
      chapter,
      verses,
      color,
    }),
  highlightsRemove: (editionId: string, osisId: string, chapter: number, verses: number[]) =>
    invoke<number>("highlights_remove", { editionId, osisId, chapter, verses }),
  highlightsList: (editionId?: string, color?: string, limit?: number) =>
    invoke<VerseHighlight[]>("highlights_list", {
      editionId: editionId ?? null,
      color: color ?? null,
      limit: limit ?? 200,
    }),
  highlightsForChapter: (editionId: string, osisId: string, chapter: number) =>
    invoke<VerseHighlight[]>("highlights_for_chapter_cmd", { editionId, osisId, chapter }),
  highlightsSetColor: (highlightId: string, color: string) =>
    invoke<VerseHighlight>("highlights_set_color", { highlightId, color }),
  knowledgeSearch: (
    query: string,
    opts?: {
      spaceId?: string;
      docTypes?: string[];
      sort?: string;
      limit?: number;
    },
  ) =>
    invoke<KnowledgeSearchHit[]>("knowledge_search", {
      query,
      spaceId: opts?.spaceId ?? null,
      docTypes: opts?.docTypes ?? null,
      sort: opts?.sort ?? null,
      limit: opts?.limit ?? 50,
    }),
  knowledgePickObjects: (query: string, limit?: number) =>
    invoke<KnowledgeObjectPick[]>("knowledge_pick_objects", { query, limit: limit ?? 30 }),
  knowledgeTouchItem: (itemId: string) => invoke<void>("knowledge_touch_item", { itemId }),
  knowledgeTouchSpace: (spaceId: string) => invoke<void>("knowledge_touch_space", { spaceId }),
  relatedStudiesVerse: (editionId: string, osisId: string, chapter: number, verse: number) =>
    invoke<RelatedStudyItem[]>("related_studies_verse", {
      editionId,
      osisId,
      chapter,
      verse,
    }),
  relatedStudiesStrong: (strongId: string) =>
    invoke<RelatedStudyItem[]>("related_studies_strong", { strongId }),
  backlinksForNote: (noteItemId: string) =>
    invoke<RelatedStudyItem[]>("backlinks_for_note_cmd", { noteItemId }),
  workspaceExportPreview: (
    destination: string,
    spaceId?: string,
    includeDescendants?: boolean,
  ) =>
    invoke<WorkspaceExportPreview>("workspace_export_preview_cmd", {
      destination,
      spaceId: spaceId ?? null,
      includeDescendants: includeDescendants ?? null,
    }),
  workspaceExportRun: (destination: string, spaceId?: string, includeDescendants?: boolean) =>
    invoke<WorkspaceExportResult>("workspace_export_run", {
      destination,
      spaceId: spaceId ?? null,
      includeDescendants: includeDescendants ?? null,
    }),
  referenceCrossReferences: (
    osisId: string,
    chapter: number,
    verse: number,
    editionId: string,
    opts?: { sort?: "votes" | "canonical"; offset?: number; limit?: number },
  ) =>
    invoke<CrossReferencePage>("reference_cross_references", {
      osisId,
      chapter,
      verse,
      editionId,
      sort: opts?.sort ?? null,
      offset: opts?.offset ?? null,
      limit: opts?.limit ?? null,
    }),
  referenceCrossReferencesIncoming: (
    osisId: string,
    chapter: number,
    verse: number,
    limit?: number,
  ) =>
    invoke<import("../types").CrossReferenceHit[]>("reference_cross_references_incoming", {
      osisId,
      chapter,
      verse,
      limit: limit ?? null,
    }),
  referenceEntitiesAtVerse: (
    osisId: string,
    chapter: number,
    verse: number,
    entityKind?: string,
  ) =>
    invoke<ReferenceEntityHit[]>("reference_entities_at_verse", {
      osisId,
      chapter,
      verse,
      entityKind: entityKind ?? null,
    }),
  referenceExplorerSearch: (query: string, kinds?: string[], limit?: number) =>
    invoke<ReferenceSearchHit[]>("reference_explorer_search", {
      query,
      kinds: kinds ?? null,
      limit: limit ?? null,
    }),
  referenceDiagnostics: () => invoke<ReferenceDiagnostics>("reference_diagnostics"),
  referencePersonDetail: (id: string) =>
    invoke<ReferencePersonDetail | null>("reference_person_detail", { id }),
  referencePlaceDetail: (id: string) =>
    invoke<ReferencePlaceDetail | null>("reference_place_detail", { id }),
  referenceEventDetail: (id: string) =>
    invoke<ReferenceEventDetail | null>("reference_event_detail", { id }),
  referencePlacesMapPoints: (limit?: number) =>
    invoke<ReferencePlaceMapPoint[]>("reference_places_map_points", { limit: limit ?? null }),
  referencePlacesMapSearch: (query: string, limit?: number) =>
    invoke<ReferencePlaceMapPoint[]>("reference_places_map_search", { query, limit: limit ?? null }),
  referenceEntityBrowse: (entityKind: string, query?: string, limit?: number) =>
    invoke<ReferenceSearchHit[]>("reference_entity_browse", {
      entityKind,
      query: query ?? null,
      limit: limit ?? null,
    }),
  referenceTimelinePeriods: () =>
    invoke<ReferenceHistoricalPeriod[]>("reference_timeline_periods"),
  referenceTimelinePeriodCounts: () =>
    invoke<TimelinePeriodCount[]>("reference_timeline_period_counts"),
  referenceTimelineEvents: (
    limit?: number,
    narrative?: boolean,
    periodId?: string,
    query?: string,
  ) =>
    invoke<ReferenceEventDetail[]>("reference_timeline_events", {
      limit: limit ?? null,
      narrative: narrative ?? true,
      periodId: periodId?.trim() ? periodId : null,
      query: query?.trim() ? query : null,
    }),
  spacesAddReferenceItem: (
    spaceId: string,
    referenceKind: string,
    referenceEntityId: string,
    title?: string,
    note?: string,
  ) =>
    invoke<SpaceItemDetail>("spaces_add_reference_item", {
      spaceId,
      referenceKind,
      referenceEntityId,
      title: title ?? null,
      note: note ?? null,
    }),
  prayerCardsList: (filter: PrayerCardFilter, search?: string) =>
    invoke<PrayerCardSummary[]>("prayer_cards_list", { filter, search: search ?? null }),
  prayerCardGet: (cardId: string) => invoke<PrayerCardDetail>("prayer_card_get", { cardId }),
  prayerCardCreate: (payload: {
    title: string;
    purpose: string;
    theme: string;
    color: string;
    country?: string;
    city?: string;
  }) => invoke<PrayerCardSummary>("prayer_card_create", { ...payload, country: payload.country ?? null, city: payload.city ?? null }),
  prayerCardUpdate: (payload: {
    cardId: string;
    title: string;
    purpose: string;
    theme: string;
    color: string;
    country?: string;
    city?: string;
  }) =>
    invoke<PrayerCardSummary>("prayer_card_update", {
      cardId: payload.cardId,
      title: payload.title,
      purpose: payload.purpose,
      theme: payload.theme,
      color: payload.color,
      country: payload.country ?? null,
      city: payload.city ?? null,
    }),
  prayerCardSetArchived: (cardId: string, archived: boolean) =>
    invoke<void>("prayer_card_set_archived", { cardId, archived }),
  prayerCardDelete: (cardId: string) => invoke<void>("prayer_card_delete", { cardId }),
  prayerItemCreate: (payload: {
    cardId: string;
    title: string;
    body: string;
    country?: string;
    city?: string;
  }) =>
    invoke<PrayerItem>("prayer_item_create", {
      ...payload,
      country: payload.country ?? null,
      city: payload.city ?? null,
    }),
  prayerItemUpdate: (payload: {
    itemId: string;
    title: string;
    body: string;
    country?: string;
    city?: string;
    requestDate?: string;
    isAnswered?: boolean;
  }) =>
    invoke<PrayerItem>("prayer_item_update", {
      itemId: payload.itemId,
      title: payload.title,
      body: payload.body,
      country: payload.country ?? null,
      city: payload.city ?? null,
      requestDate: payload.requestDate ?? null,
      isAnswered: payload.isAnswered ?? null,
    }),
  prayerItemSetAnswered: (itemId: string, answered: boolean) =>
    invoke<PrayerItem>("prayer_item_set_answered", { itemId, answered }),
  prayerItemDelete: (itemId: string) => invoke<void>("prayer_item_delete", { itemId }),
  prayerJournalCreate: (payload: {
    cardId: string;
    entryKind: string;
    body: string;
    entryDate: string;
    country?: string;
    city?: string;
    scriptureRefs: VerseRef[];
  }) =>
    invoke<PrayerJournalEntry>("prayer_journal_create", {
      cardId: payload.cardId,
      entryKind: payload.entryKind,
      body: payload.body,
      entryDate: payload.entryDate,
      country: payload.country ?? null,
      city: payload.city ?? null,
      scriptureRefs: payload.scriptureRefs,
    }),
  prayerJournalUpdate: (payload: {
    entryId: string;
    entryKind: string;
    body: string;
    entryDate: string;
    country?: string;
    city?: string;
    scriptureRefs: VerseRef[];
  }) =>
    invoke<PrayerJournalEntry>("prayer_journal_update", {
      entryId: payload.entryId,
      entryKind: payload.entryKind,
      body: payload.body,
      entryDate: payload.entryDate,
      country: payload.country ?? null,
      city: payload.city ?? null,
      scriptureRefs: payload.scriptureRefs,
    }),
  prayerJournalDelete: (entryId: string) => invoke<void>("prayer_journal_delete", { entryId }),
  prayerCardAttachScripture: (cardId: string, scriptureRefs: VerseRef[]) =>
    invoke<PrayerJournalEntry>("prayer_card_attach_scripture", { cardId, scriptureRefs }),
  prayerCustomThemesList: () => invoke<import("../types").PrayerCustomTheme[]>("prayer_custom_themes_list"),
  prayerCustomThemeCreate: (name: string, defaultColor?: string) =>
    invoke<import("../types").PrayerCustomTheme>("prayer_custom_theme_create", {
      name,
      defaultColor: defaultColor ?? null,
    }),
  prayerCustomThemeRename: (themeId: string, name: string) =>
    invoke<import("../types").PrayerCustomTheme>("prayer_custom_theme_rename", { themeId, name }),
  prayerCustomThemeSetColor: (themeId: string, defaultColor?: string) =>
    invoke<import("../types").PrayerCustomTheme>("prayer_custom_theme_set_color", {
      themeId,
      defaultColor: defaultColor ?? null,
    }),
  prayerCustomThemeUsage: (themeId: string) =>
    invoke<number>("prayer_custom_theme_usage", { themeId }),
  prayerCustomThemeDelete: (themeId: string, reassignTo?: string, clearAssociation = false) =>
    invoke<void>("prayer_custom_theme_delete", {
      themeId,
      reassignTo: reassignTo ?? null,
      clearAssociation,
    }),
  scriptureParseCitations: (query: string, editionId: string) =>
    invoke<{ refs: VerseRef[]; label: string }>("scripture_parse_citations", { query, editionId }),
  scriptureLabelVerseRefs: (refs: VerseRef[]) =>
    invoke<string>("scripture_label_verse_refs", { refs }),
  updaterPrepareWorkspaceBackup: () =>
    invoke<{ backup_path: string }>("updater_prepare_workspace_backup"),
};