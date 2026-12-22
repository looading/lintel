//! Document-start scripts injected into the main frame before page scripts run.
//!
//! A script is either inline [`DocumentStartScript::Source`] or a
//! [`DocumentStartScript::File`] whose contents are read at launch. Multiple
//! scripts are resolved and concatenated in order into a single source string
//! that is handed to the renderer process.

use std::path::{Path, PathBuf};

use anyhow::Context;

/// A single document-start script entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentStartScript {
  /// Inline JavaScript source.
  Source(String),
  /// Path to a JavaScript file. The file is read as UTF-8 at launch.
  File(PathBuf),
}

impl DocumentStartScript {
  /// Creates an inline source script.
  pub fn source(js: impl Into<String>) -> Self {
    Self::Source(js.into())
  }

  /// Creates a file-backed script.
  pub fn file(path: impl Into<PathBuf>) -> Self {
    Self::File(path.into())
  }

  /// Resolves this entry to its JavaScript source.
  pub fn resolve(&self) -> anyhow::Result<String> {
    match self {
      Self::Source(source) => Ok(source.clone()),
      Self::File(path) => std::fs::read_to_string(path)
        .with_context(|| format!("cannot read document-start script file {}", path.display())),
    }
  }
}

impl From<String> for DocumentStartScript {
  fn from(source: String) -> Self {
    Self::Source(source)
  }
}

impl From<&str> for DocumentStartScript {
  fn from(source: &str) -> Self {
    Self::Source(source.to_owned())
  }
}

impl From<PathBuf> for DocumentStartScript {
  fn from(path: PathBuf) -> Self {
    Self::File(path)
  }
}

impl From<&Path> for DocumentStartScript {
  fn from(path: &Path) -> Self {
    Self::File(path.to_path_buf())
  }
}

/// Resolves every script and concatenates the sources in order.
///
/// Entries are joined with a newline + semicolon so a script that omits a
/// trailing semicolon cannot merge with the next one into a syntax error.
pub fn merge_document_start_scripts(scripts: &[DocumentStartScript]) -> anyhow::Result<String> {
  let mut merged = String::new();
  for (index, script) in scripts.iter().enumerate() {
    let source = script
      .resolve()
      .with_context(|| format!("document-start script entry #{index}"))?;
    if !merged.is_empty() {
      merged.push_str("\n;\n");
    }
    merged.push_str(&source);
  }
  Ok(merged)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn source_entries_concatenate_in_order() {
    let scripts = vec![DocumentStartScript::source("const a=1"), DocumentStartScript::source("const b=2;")];
    let merged = merge_document_start_scripts(&scripts).unwrap();
    assert!(merged.contains("const a=1"));
    assert!(merged.contains("const b=2;"));
    assert!(merged.find("const a=1").unwrap() < merged.find("const b=2;").unwrap());
    // Separator guards against ASI hazards.
    assert!(merged.contains("\n;\n"));
  }

  #[test]
  fn file_entry_is_read_and_merged() {
    let dir = std::env::temp_dir().join(format!("lintel-doc-script-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("preload.js");
    std::fs::write(&path, "window.__fromFile = true;").unwrap();

    let scripts = vec![
      DocumentStartScript::source("window.__first = 1;"),
      DocumentStartScript::file(&path),
    ];
    let merged = merge_document_start_scripts(&scripts).unwrap();
    assert!(merged.contains("window.__first = 1;"));
    assert!(merged.contains("window.__fromFile = true;"));

    let _ = std::fs::remove_dir_all(&dir);
  }

  #[test]
  fn missing_file_reports_context() {
    let missing = std::env::temp_dir().join(format!("lintel-missing-{}.js", std::process::id()));
    let err = merge_document_start_scripts(&[DocumentStartScript::file(&missing)]).unwrap_err();
    let chain = format!("{err:#}");
    assert!(chain.contains("cannot read document-start script file"), "{chain}");
    assert!(chain.contains("document-start script entry #0"), "{chain}");
  }

  #[test]
  fn empty_list_merges_to_empty_string() {
    assert_eq!(merge_document_start_scripts(&[]).unwrap(), "");
  }
}
