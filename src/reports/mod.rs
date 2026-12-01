//! Diagnostic report generation and export functionality.

use serde::Serialize;
use std::fs::File;
use std::io::{self, BufWriter};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const REPORT_SCHEMA_VERSION: u32 = 1;

#[derive(Serialize)]
struct DiagnosticReport<'a, T: Serialize> {
    schema_version: u32,
    generated_at_unix: u64,
    system: &'a T,
}

/// Export a system overview as a versioned JSON diagnostic report.
pub fn export_json<T: Serialize>(system: &T, path: &Path) -> io::Result<()> {
    let generated_at_unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_secs();

    let report = DiagnosticReport {
        schema_version: REPORT_SCHEMA_VERSION,
        generated_at_unix,
        system,
    };

    let file = File::create(path)?;
    serde_json::to_writer_pretty(BufWriter::new(file), &report).map_err(io::Error::other)
}
