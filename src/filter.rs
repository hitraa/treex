use globset::{Glob, GlobSet, GlobSetBuilder};

use crate::error::TreexError;

/// Compiled include/ignore glob filters.
#[derive(Debug, Clone)]
pub struct PatternFilter {
    ignore: Option<GlobSet>,
    include: Option<GlobSet>,
}

impl PatternFilter {
    /// Build a `PatternFilter` from raw `-I` and `-P` pattern strings.
    ///
    /// Supports both single globs (`*.log`) and pipe-separated parenthesized
    /// groups (`(node_modules|*.log|build)`).
    pub fn new(
        ignore_patterns: &[String],
        include_patterns: &[String],
    ) -> Result<Self, TreexError> {
        let ignore = build_globset(ignore_patterns)?;
        let include = build_globset(include_patterns)?;
        Ok(Self { ignore, include })
    }

    /// Returns `true` if the relative path or entry name should be ignored.
    pub fn is_ignored(&self, rel_path: &str, name: &str) -> bool {
        let Some(set) = &self.ignore else {
            return false;
        };
        set.is_match(name) || set.is_match(rel_path)
    }

    /// Returns `true` if a file matches the include filter (or if no include filter is set).
    pub fn is_included(&self, rel_path: &str, name: &str) -> bool {
        let Some(set) = &self.include else {
            return true;
        };
        set.is_match(name) || set.is_match(rel_path)
    }

    /// Returns `true` if an include filter is active.
    pub fn has_include_filter(&self) -> bool {
        self.include.is_some()
    }
}

/// Expand `'(a|b|c)'` or `'a|b'` syntax into individual trimmed glob strings.
pub fn expand_patterns(raw: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for item in raw {
        let trimmed = item.trim();
        let inner = if trimmed.starts_with('(') && trimmed.ends_with(')') && trimmed.len() >= 2 {
            &trimmed[1..trimmed.len() - 1]
        } else {
            trimmed
        };
        for part in inner.split('|') {
            let clean = part.trim().trim_end_matches('/');
            if !clean.is_empty() {
                out.push(clean.to_string());
            }
        }
    }
    out
}

fn build_globset(raw: &[String]) -> Result<Option<GlobSet>, TreexError> {
    let expanded = expand_patterns(raw);
    if expanded.is_empty() {
        return Ok(None);
    }
    let mut builder = GlobSetBuilder::new();
    for pat in expanded {
        let glob =
            Glob::new(&pat).map_err(|e| TreexError::InvalidPattern(format!("'{pat}': {e}")))?;
        builder.add(glob);
    }
    let set = builder
        .build()
        .map_err(|e| TreexError::InvalidPattern(e.to_string()))?;
    Ok(Some(set))
}
