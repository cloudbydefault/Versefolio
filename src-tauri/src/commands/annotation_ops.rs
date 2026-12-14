use crate::annotation_operation::{
    AnnotationOpKind, AnnotationOperationHub, AnnotationOperationProgress, PROGRESS_EVENT,
};
use crate::db::translation_annotations_job::{
    activate_staging_replacement, file_digest, remove_edition_job, scan_jsonl,
};
use crate::models::TranslationAnnotationValidation;
use crate::state::AppState;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};

fn new_op_id() -> String {
    format!(
        "op-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    )
}

fn emit_progress(app: &AppHandle, progress: &AnnotationOperationProgress) {
    let _ = app.emit(PROGRESS_EVENT, progress);
}

#[tauri::command]
pub fn annotation_operation_status(
    hub: State<'_, Arc<AnnotationOperationHub>>,
) -> Result<Option<AnnotationOperationProgress>, String> {
    Ok(hub.snapshot())
}

#[tauri::command]
pub fn annotation_operation_cancel(hub: State<'_, Arc<AnnotationOperationHub>>) -> Result<(), String> {
    if !hub.is_running() {
        return Err("No annotation operation is running.".into());
    }
    hub.request_cancel();
    Ok(())
}

#[tauri::command]
pub async fn annotation_operation_validate(
    app: AppHandle,
    hub: State<'_, Arc<AnnotationOperationHub>>,
    state: State<'_, AppState>,
    edition_id: String,
    path: String,
) -> Result<String, String> {
    let op_id = new_op_id();
    let cancel = hub
        .try_begin(&op_id, AnnotationOpKind::Validate)
        .map_err(|e| e.to_string())?;
    let scripture_path = state.scripture_path.clone();
    let jsonl = path.clone();
    let app_blocking = app.clone();
    let app_async = app.clone();
    let hub_arc = Arc::clone(&hub);
    let op_id_return = op_id.clone();

    tauri::async_runtime::spawn(async move {
        let op_id_worker = op_id.clone();
        let op_id_err = op_id.clone();
        let result = tauri::async_runtime::spawn_blocking(move || {
            let mut last = AnnotationOperationProgress {
                operation_id: op_id_worker.clone(),
                kind: "validate".into(),
                stage: "Reading source".into(),
                processed: 0,
                total: None,
                matched: 0,
                unmatched: 0,
                ambiguous: 0,
                elapsed_ms: 0,
                cancellable: true,
                done: false,
                success: false,
                error: None,
                validation_digest: None,
            };
            let stats = scan_jsonl(
                &scripture_path,
                &edition_id,
                std::path::Path::new(&jsonl),
                &op_id_worker,
                "validate",
                true,
                cancel.clone(),
                |p| {
                    last = p;
                    emit_progress(&app_blocking, &last);
                },
            );
            (stats, last)
        })
        .await;

        hub_arc.finish();
        match result {
            Ok((Ok(stats), mut last)) => {
                if stats.validation.valid {
                    hub_arc.set_pending_replace(path.clone(), stats.digest.clone(), stats.clone());
                } else {
                    hub_arc.clear_pending_replace();
                }
                last.done = true;
                last.success = stats.validation.valid;
                last.stage = if stats.validation.valid {
                    "Complete".into()
                } else {
                    "Failed".into()
                };
                last.validation_digest = Some(stats.digest);
                last.cancellable = false;
                hub_arc.set_progress(last.clone());
                emit_progress(&app_async, &last);
            }
            Ok((Err(e), mut last)) => {
                hub_arc.clear_pending_replace();
                last.done = true;
                last.success = false;
                last.stage = "Failed".into();
                last.error = Some(e.to_string());
                last.cancellable = false;
                hub_arc.set_progress(last.clone());
                emit_progress(&app_async, &last);
            }
            Err(_) => {
                let progress = AnnotationOperationProgress {
                    operation_id: op_id_err,
                    kind: "validate".into(),
                    stage: "Failed".into(),
                    processed: 0,
                    total: None,
                    matched: 0,
                    unmatched: 0,
                    ambiguous: 0,
                    elapsed_ms: 0,
                    cancellable: false,
                    done: true,
                    success: false,
                    error: Some("Annotation validation task failed".into()),
                    validation_digest: None,
                };
                hub_arc.set_progress(progress.clone());
                emit_progress(&app_async, &progress);
            }
        }
    });

    Ok(op_id_return)
}

#[tauri::command]
pub async fn annotation_operation_replace(
    app: AppHandle,
    hub: State<'_, Arc<AnnotationOperationHub>>,
    state: State<'_, AppState>,
    edition_id: String,
    path: String,
) -> Result<String, String> {
    let op_id = new_op_id();
    let cancel = hub
        .try_begin(&op_id, AnnotationOpKind::Replace)
        .map_err(|e| e.to_string())?;
    let scripture_path = state.scripture_path.clone();
    let workspace_path = state.workspace_path.clone();
    let jsonl = path.clone();
    let app_blocking = app.clone();
    let app_async = app.clone();
    let hub_arc = Arc::clone(&hub);
    let op_id_return = op_id.clone();

    tauri::async_runtime::spawn(async move {
        let digest = file_digest(std::path::Path::new(&jsonl)).unwrap_or_default();
        let pending = hub_arc.take_pending_replace(&path, &digest);
        let op_id_blocking = op_id.clone();
        let op_id_progress = op_id.clone();

        let result = tauri::async_runtime::spawn_blocking(move || {
            let stats = if let Some(stats) = pending {
                stats
            } else {
                scan_jsonl(
                    &scripture_path,
                    &edition_id,
                    std::path::Path::new(&jsonl),
                    &op_id_blocking,
                    "replace",
                    true,
                    cancel.clone(),
                    |p| emit_progress(&app_blocking, &p),
                )?
            };
            if !stats.validation.valid {
                return Err(crate::error::AppError::msg(
                    "Validation required before replacement",
                ));
            }
            let n = activate_staging_replacement(
                &scripture_path,
                &workspace_path,
                &edition_id,
                std::path::Path::new(&jsonl),
                &stats,
                &op_id_blocking,
                cancel,
                |p| emit_progress(&app_blocking, &p),
            )?;
            Ok((n, stats))
        })
        .await;

        hub_arc.finish();
        match result {
            Ok(Ok((n, stats))) => {
                hub_arc.clear_pending_replace();
                let progress = AnnotationOperationProgress {
                    operation_id: op_id_progress.clone(),
                    kind: "replace".into(),
                    stage: "Complete".into(),
                    processed: n,
                    total: Some(n),
                    matched: stats.corpus_check.matched_words,
                    unmatched: stats.corpus_check.unmatched_words,
                    ambiguous: stats.corpus_check.ambiguous_words,
                    elapsed_ms: 0,
                    cancellable: false,
                    done: true,
                    success: true,
                    error: None,
                    validation_digest: Some(stats.digest),
                };
                hub_arc.set_progress(progress.clone());
                emit_progress(&app_async, &progress);
                if let Some(s) = app_async.try_state::<AppState>() {
                    let _ = s.after_annotation_mutation();
                }
            }
            Ok(Err(e)) => fail_emit(&app_async, &hub_arc, op_id_progress, "replace", e.to_string()),
            Err(_) => fail_emit(
                &app_async,
                &hub_arc,
                op_id_progress,
                "replace",
                "Replacement task failed".into(),
            ),
        }
    });

    Ok(op_id_return)
}

#[tauri::command]
pub async fn annotation_operation_remove(
    app: AppHandle,
    hub: State<'_, Arc<AnnotationOperationHub>>,
    state: State<'_, AppState>,
    edition_id: String,
) -> Result<String, String> {
    let op_id = new_op_id();
    hub.try_begin(&op_id, AnnotationOpKind::Remove)
        .map_err(|e| e.to_string())?;
    let scripture_path = state.scripture_path.clone();
    let workspace_path = state.workspace_path.clone();
    let app_blocking = app.clone();
    let app_async = app.clone();
    let hub_arc = Arc::clone(&hub);
    let op_id_return = op_id.clone();

    tauri::async_runtime::spawn(async move {
        let op_id_blocking = op_id.clone();
        let op_id_progress = op_id.clone();
        let result = tauri::async_runtime::spawn_blocking(move || {
            remove_edition_job(
                &scripture_path,
                &workspace_path,
                &edition_id,
                &op_id_blocking,
                |p| emit_progress(&app_blocking, &p),
            )
        })
        .await;

        hub_arc.finish();
        match result {
            Ok(Ok(n)) => {
                hub_arc.clear_pending_replace();
                let progress = AnnotationOperationProgress {
                    operation_id: op_id_progress.clone(),
                    kind: "remove".into(),
                    stage: "Complete".into(),
                    processed: n,
                    total: Some(n),
                    matched: 0,
                    unmatched: 0,
                    ambiguous: 0,
                    elapsed_ms: 0,
                    cancellable: false,
                    done: true,
                    success: true,
                    error: None,
                    validation_digest: None,
                };
                hub_arc.set_progress(progress.clone());
                emit_progress(&app_async, &progress);
                if let Some(s) = app_async.try_state::<AppState>() {
                    let _ = s.after_annotation_mutation();
                }
            }
            Ok(Err(e)) => fail_emit(&app_async, &hub_arc, op_id_progress, "remove", e.to_string()),
            Err(_) => fail_emit(
                &app_async,
                &hub_arc,
                op_id_progress,
                "remove",
                "Removal task failed".into(),
            ),
        }
    });

    Ok(op_id_return)
}

fn fail_emit(
    app: &AppHandle,
    hub: &AnnotationOperationHub,
    operation_id: String,
    kind: &str,
    error: String,
) {
    let progress = AnnotationOperationProgress {
        operation_id,
        kind: kind.to_string(),
        stage: "Failed".into(),
        processed: 0,
        total: None,
        matched: 0,
        unmatched: 0,
        ambiguous: 0,
        elapsed_ms: 0,
        cancellable: false,
        done: true,
        success: false,
        error: Some(error),
        validation_digest: None,
    };
    hub.set_progress(progress.clone());
    emit_progress(app, &progress);
}

#[tauri::command]
pub fn annotation_operation_last_validation(
    hub: State<'_, Arc<AnnotationOperationHub>>,
) -> Result<Option<TranslationAnnotationValidation>, String> {
    Ok(hub.pending_validation())
}