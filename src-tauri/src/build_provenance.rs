use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildProvenance {
    pub app_version: String,
    pub git_commit: String,
    pub build_timestamp_utc: String,
    pub frontend_main_file: String,
    pub frontend_main_sha256: String,
    pub frontend_app_css_sha256: Option<String>,
    pub frontend_ui_marker: String,
}

pub fn embedded_build_provenance() -> BuildProvenance {
  const RAW: &str = include_str!("../gen/build_provenance.json");
    match serde_json::from_str(RAW) {
        Ok(p) => p,
        Err(_) => BuildProvenance {
            app_version: env!("CARGO_PKG_VERSION").into(),
            git_commit: "unknown".into(),
            build_timestamp_utc: "unknown".into(),
            frontend_main_file: "unknown".into(),
            frontend_main_sha256: "unknown".into(),
            frontend_app_css_sha256: None,
            frontend_ui_marker: "unknown".into(),
        },
    }
}