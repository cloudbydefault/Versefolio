use crate::db::translation_annotations_job::JsonlScanStats;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub const PROGRESS_EVENT: &str = "annotation-operation-progress";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnotationOperationProgress {
    pub operation_id: String,
    pub kind: String,
    pub stage: String,
    pub processed: u64,
    pub total: Option<u64>,
    pub matched: u64,
    pub unmatched: u64,
    pub ambiguous: u64,
    pub elapsed_ms: u64,
    pub cancellable: bool,
    pub done: bool,
    pub success: bool,
    pub error: Option<String>,
    pub validation_digest: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnnotationOpKind {
    Validate,
    Replace,
    Remove,
}

impl AnnotationOpKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Validate => "validate",
            Self::Replace => "replace",
            Self::Remove => "remove",
        }
    }
}

pub struct AnnotationOperationHub {
    cancel: Arc<AtomicBool>,
    running: Mutex<Option<(String, AnnotationOpKind)>>,
    last_progress: Mutex<Option<AnnotationOperationProgress>>,
    pending_replace: Mutex<Option<(String, String, JsonlScanStats)>>,
}

impl AnnotationOperationHub {
    pub fn new() -> Self {
        Self {
            cancel: Arc::new(AtomicBool::new(false)),
            running: Mutex::new(None),
            last_progress: Mutex::new(None),
            pending_replace: Mutex::new(None),
        }
    }

    pub fn set_pending_replace(&self, path: String, digest: String, stats: JsonlScanStats) {
        if let Ok(mut g) = self.pending_replace.lock() {
            *g = Some((path, digest, stats));
        }
    }

    pub fn take_pending_replace(
        &self,
        path: &str,
        digest: &str,
    ) -> Option<JsonlScanStats> {
        let mut g = self.pending_replace.lock().ok()?;
        match g.as_ref() {
            Some((p, d, _)) if p == path && d == digest => {
                let (_, _, stats) = g.take().unwrap();
                Some(stats)
            }
            _ => None,
        }
    }

    pub fn clear_pending_replace(&self) {
        if let Ok(mut g) = self.pending_replace.lock() {
            *g = None;
        }
    }

    pub fn pending_validation(&self) -> Option<crate::models::TranslationAnnotationValidation> {
        self.pending_replace
            .lock()
            .ok()?
            .as_ref()
            .map(|(_, _, s)| s.validation.clone())
    }

    pub fn try_begin(&self, operation_id: &str, kind: AnnotationOpKind) -> Result<Arc<AtomicBool>, String> {
        let mut guard = self.running.lock().map_err(|e| e.to_string())?;
        if guard.is_some() {
            return Err("Another annotation operation is already running.".into());
        }
        self.cancel.store(false, Ordering::SeqCst);
        *guard = Some((operation_id.to_string(), kind));
        Ok(Arc::clone(&self.cancel))
    }

    pub fn finish(&self) {
        if let Ok(mut g) = self.running.lock() {
            *g = None;
        }
        self.cancel.store(false, Ordering::SeqCst);
    }

    pub fn is_running(&self) -> bool {
        self.running.lock().map(|g| g.is_some()).unwrap_or(false)
    }

    pub fn request_cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }

    pub fn set_progress(&self, progress: AnnotationOperationProgress) {
        if let Ok(mut g) = self.last_progress.lock() {
            *g = Some(progress);
        }
    }

    pub fn snapshot(&self) -> Option<AnnotationOperationProgress> {
        self.last_progress.lock().ok().and_then(|g| g.clone())
    }
}

pub struct ProgressReporter {
    started: Instant,
    last_emit: Mutex<Instant>,
    throttle_ms: u128,
}

impl ProgressReporter {
    pub fn new(throttle_ms: u128) -> Self {
        let now = Instant::now();
        Self {
            started: now,
            last_emit: Mutex::new(now),
            throttle_ms,
        }
    }

    pub fn elapsed_ms(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }

    pub fn should_emit(&self, force: bool) -> bool {
        if force {
            return true;
        }
        let Ok(mut last) = self.last_emit.lock() else {
            return true;
        };
        if last.elapsed().as_millis() >= self.throttle_ms {
            *last = Instant::now();
            true
        } else {
            false
        }
    }
}