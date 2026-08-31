use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;
use ignore::WalkBuilder;
use std::path::{Path, PathBuf};

pub fn build_cache(root: &Path) -> Vec<PathBuf> {
    let walker = WalkBuilder::new(root)
        .hidden(true)
        .ignore(true)
        .git_ignore(true)
        .build();

    walker
        .filter_map(Result::ok)
        .map(|r| r.into_path())
        .filter(|p| p.is_file())
        .collect()
}

pub fn search_cache(root: &Path, cache: &[PathBuf], query: &str) -> Vec<PathBuf> {
    if query.is_empty() {
        return vec![];
    }

    let matcher = SkimMatcherV2::default();
    let mut matches = Vec::new();

    for path in cache {
        let relative_path = match path.strip_prefix(root) {
            Ok(p) => p,
            Err(_) => path.as_path(),
        };

        if let Some(path_str) = relative_path.to_str() {
            // We match against the relative path
            if let Some(score) = matcher.fuzzy_match(path_str, query) {
                matches.push((score, path.clone()));
            }
        }
    }

    // Sort by highest score
    matches.sort_by(|a, b| b.0.cmp(&a.0));

    // Return top 50 results to keep the UI snappy
    matches.into_iter().take(50).map(|(_, path)| path).collect()
}
