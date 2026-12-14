use crate::models::LibraryDiagnostics;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

pub struct DiagnosticsCache {
    revision: AtomicU64,
    entry: Mutex<Option<LibraryDiagnostics>>,
}

impl DiagnosticsCache {
    pub fn new() -> Self {
        Self {
            revision: AtomicU64::new(0),
            entry: Mutex::new(None),
        }
    }

    pub fn invalidate(&self) {
        self.revision.fetch_add(1, Ordering::SeqCst);
        if let Ok(mut g) = self.entry.lock() {
            *g = None;
        }
    }

    pub fn get(&self) -> Option<LibraryDiagnostics> {
        self.entry.lock().ok().and_then(|g| g.clone())
    }

    pub fn store(&self, diag: LibraryDiagnostics) {
        if let Ok(mut g) = self.entry.lock() {
            *g = Some(diag);
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::SeqCst)
    }
}