use std::env;
use std::path::PathBuf;
use versefolio_lib::reference_data::build::{build_reference, verify_reference_db, BuildReferenceOptions};

fn main() {
    let mut sources = PathBuf::from("data/sources/reference");
    let mut out = PathBuf::from("src-tauri/resources/reference.sqlite");
    let mut verify_only = false;
    let mut args = env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--sources" => sources = PathBuf::from(args.next().expect("--sources path")),
            "--out" => out = PathBuf::from(args.next().expect("--out path")),
            "--verify" => verify_only = true,
            _ => {}
        }
    }
    if verify_only {
        verify_reference_db(&out).expect("reference verification failed");
        println!("Verified {}", out.display());
        return;
    }
    let report = build_reference(&BuildReferenceOptions { sources_dir: sources, out_path: out.clone() })
        .expect("reference build failed");
    verify_reference_db(&out).expect("post-build verification failed");
    println!(
        "Built {} schema={} xrefs={} unresolved={} people={} geo_places={} events={}",
        out.display(),
        report.schema_version,
        report.xref_imported,
        report.xref_unresolved,
        report.people,
        report.places_geo,
        report.events
    );
}