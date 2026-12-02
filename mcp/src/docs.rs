//! Full-text search over the Markdown docs that `laravel-rust` ships in its crate (`docs/*.md`).
//!
//! Each page is split into sections at its headings; sections are ranked with BM25, heading and
//! page-title terms weighted above body terms.

use std::collections::HashMap;
use std::path::Path;

use rmcp::schemars;
use serde::Serialize;

const SITE: &str = "https://laravel.com/rust/docs/";
/// The docs navigation: a list of links, not a page of the site.
const NAV_PAGE: &str = "documentation";
const HEADING_WEIGHT: u32 = 4;
const TITLE_WEIGHT: u32 = 2;
const K1: f64 = 1.2;
const B: f64 = 0.75;
const FULL_TEXT_HITS: usize = 3;
const FULL_TEXT_CHARS: usize = 3000;
const SNIPPET_CHARS: usize = 300;

const STOP_WORDS: &[&str] = &[
    "a", "an", "and", "are", "as", "at", "be", "by", "can", "do", "doe", "for", "from", "how", "i",
    "in", "is", "it", "my", "of", "on", "or", "the", "thi", "that", "to", "what", "when", "with",
    "you", "your",
];

#[derive(Debug)]
struct Section {
    page: String,
    /// Headings from the page title down to this section.
    trail: Vec<String>,
    line: usize,
    anchor: Option<String>,
    text: String,
    terms: HashMap<String, u32>,
    len: u32,
}

#[derive(Debug)]
pub struct Docs {
    laravel_rust: String,
    sections: Vec<Section>,
    doc_freq: HashMap<String, u32>,
    avg_len: f64,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct DocSearch {
    pub laravel_rust: String,
    pub query: String,
    /// Number of sections matching at least one term.
    pub total: usize,
    pub results: Vec<DocHit>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct DocHit {
    /// Path inside the crate, such as `docs/routing.md`.
    pub file: String,
    pub line: usize,
    /// Page title and headings down to the section, joined with ` > `.
    pub heading: String,
    /// The page on laravel.com, which documents the latest release rather than the locked one.
    pub url: String,
    pub score: f64,
    /// The section's Markdown: in full (up to a few thousand characters) for the first hits, its
    /// opening for the others.
    pub text: String,
    /// True when `text` stops before the end of the section.
    pub truncated: bool,
}

impl Docs {
    /// Reads every page of `docs_dir`.
    pub fn load(laravel_rust: &str, docs_dir: &Path) -> Result<Docs, String> {
        let entries = std::fs::read_dir(docs_dir).map_err(|e| {
            format!(
                "cannot read {}: {e}; laravel-rust ships its docs in the crate since 0.1.4",
                docs_dir.display()
            )
        })?;
        let mut paths: Vec<_> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
            .collect();
        paths.sort();
        let mut sections = Vec::new();
        for path in paths {
            let page = path
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_default();
            if page == NAV_PAGE {
                continue;
            }
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
            sections.extend(split_page(&page, &text));
        }
        if sections.is_empty() {
            return Err(format!("no Markdown pages in {}", docs_dir.display()));
        }
        let mut doc_freq: HashMap<String, u32> = HashMap::new();
        for section in &sections {
            for term in section.terms.keys() {
                *doc_freq.entry(term.clone()).or_default() += 1;
            }
        }
        let total_len: u64 = sections.iter().map(|s| u64::from(s.len)).sum();
        let avg_len = total_len as f64 / sections.len() as f64;
        Ok(Docs {
            laravel_rust: laravel_rust.to_owned(),
            sections,
            doc_freq,
            avg_len,
        })
    }

    pub fn section_count(&self) -> usize {
        self.sections.len()
    }

    pub fn search(&self, query: &str, limit: usize) -> Result<DocSearch, String> {
        let mut terms = tokens(query);
        terms.sort();
        terms.dedup();
        if terms.is_empty() {
            return Err(format!("no searchable word in {query:?}"));
        }
        let count = self.sections.len() as f64;
        let idf: Vec<(&str, f64)> = terms
            .iter()
            .filter_map(|term| {
                let df = f64::from(*self.doc_freq.get(term)?);
                Some((term.as_str(), ((count - df + 0.5) / (df + 0.5) + 1.0).ln()))
            })
            .collect();
        let mut scored: Vec<(f64, usize, &Section)> = self
            .sections
            .iter()
            .filter_map(|section| {
                let norm = K1 * (1.0 - B + B * f64::from(section.len) / self.avg_len);
                let mut score = 0.0;
                let mut matched = 0;
                for (term, idf) in &idf {
                    if let Some(&tf) = section.terms.get(*term) {
                        let tf = f64::from(tf);
                        score += idf * tf * (K1 + 1.0) / (tf + norm);
                        matched += 1;
                    }
                }
                (matched > 0).then_some((score, matched, section))
            })
            .collect();
        // Sections matching more of the query's words come first, then by score.
        scored.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.total_cmp(&a.0)));
        let total = scored.len();
        let results = scored
            .into_iter()
            .take(limit)
            .enumerate()
            .map(|(rank, (score, _, section))| {
                let max = if rank < FULL_TEXT_HITS {
                    FULL_TEXT_CHARS
                } else {
                    SNIPPET_CHARS
                };
                let (text, truncated) = excerpt(&section.text, max);
                let url = match &section.anchor {
                    Some(anchor) => format!("{SITE}{}#{anchor}", section.page),
                    None => format!("{SITE}{}", section.page),
                };
                DocHit {
                    file: format!("docs/{}.md", section.page),
                    line: section.line,
                    heading: section.trail.join(" > "),
                    url,
                    score: (score * 100.0).round() / 100.0,
                    text,
                    truncated,
                }
            })
            .collect();
        Ok(DocSearch {
            laravel_rust: self.laravel_rust.clone(),
            query: query.to_owned(),
            total,
            results,
        })
    }
}

/// Splits a page at its headings (those outside code blocks). A heading without its own
/// `<a name>` takes the page's previous anchor, the closest one the site can scroll to.
fn split_page(page: &str, text: &str) -> Vec<Section> {
    struct Open {
        trail: Vec<String>,
        line: usize,
        anchor: Option<String>,
        body: Vec<String>,
    }
    let mut sections = Vec::new();
    let mut stack: Vec<(usize, String)> = Vec::new();
    let mut fence: Option<&str> = None;
    let mut pending_anchor: Option<String> = None;
    let mut last_anchor: Option<String> = None;
    let mut open: Option<Open> = None;
    let mut title = String::new();

    for (number, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if let Some(marker) = fence {
            if trimmed.starts_with(marker) {
                fence = None;
            }
        } else if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = Some(&trimmed[..3]);
        } else if let Some(name) = anchor_name(trimmed) {
            pending_anchor = Some(name);
            continue;
        } else if let Some((level, heading)) = heading(line) {
            if let Some(done) = open.take() {
                sections.push(finish(page, &title, done));
            }
            if level == 1 && title.is_empty() {
                title = heading.clone();
            }
            stack.retain(|(open_level, _)| *open_level < level);
            stack.push((level, heading));
            let anchor = match pending_anchor.take() {
                Some(name) => Some(name),
                None if level == 1 => None,
                None => last_anchor.clone(),
            };
            last_anchor.clone_from(&anchor);
            open = Some(Open {
                trail: stack.iter().map(|(_, h)| h.clone()).collect(),
                line: number + 1,
                anchor,
                body: Vec::new(),
            });
            continue;
        } else if is_toc_line(trimmed) {
            continue;
        }
        if !trimmed.is_empty() {
            pending_anchor = None;
        }
        if let Some(open) = open.as_mut() {
            open.body.push(line.to_owned());
        }
    }
    if let Some(done) = open.take() {
        sections.push(finish(page, &title, done));
    }

    fn finish(page: &str, title: &str, open: Open) -> Section {
        let text = open.body.join("\n").trim().to_owned();
        let mut terms: HashMap<String, u32> = HashMap::new();
        let mut add = |source: &str, weight: u32| {
            for token in tokens(source) {
                *terms.entry(token).or_default() += weight;
            }
        };
        add(&text, 1);
        if let Some(heading) = open.trail.last() {
            add(heading, HEADING_WEIGHT);
        }
        add(title, TITLE_WEIGHT);
        add(&page.replace('-', " "), TITLE_WEIGHT);
        let len = terms.values().sum();
        Section {
            page: page.to_owned(),
            trail: open.trail,
            line: open.line,
            anchor: open.anchor,
            text,
            terms,
            len,
        }
    }

    sections
}

fn heading(line: &str) -> Option<(usize, String)> {
    let level = line.bytes().take_while(|&b| b == b'#').count();
    let rest = line[level..].strip_prefix(' ')?;
    (1..=6)
        .contains(&level)
        .then(|| (level, rest.trim().to_owned()))
}

/// The name of an `<a name="..."></a>` line.
fn anchor_name(line: &str) -> Option<String> {
    let rest = line.strip_prefix("<a name=\"")?;
    let end = rest.find('"')?;
    Some(rest[..end].to_owned())
}

/// A line of a page's table of contents: `- [Text](#anchor)`.
fn is_toc_line(line: &str) -> bool {
    line.strip_prefix("- [")
        .and_then(|rest| rest.split_once("](#"))
        .is_some_and(|(_, rest)| rest.trim_end().ends_with(')'))
}

/// Lower-cased words, split at anything that is not a letter or digit (so `mail::fake` and
/// `with_count` give two words), lightly stemmed, without stop words.
fn tokens(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| stem(&word.to_lowercase()))
        .filter(|word| !STOP_WORDS.contains(&word.as_str()))
        .collect()
}

/// Strips one plural or verb ending, then a final `e`, so `fake`, `fakes` and `faking` meet.
fn stem(word: &str) -> String {
    const SUFFIXES: &[(&str, &str)] =
        &[("ies", "y"), ("ing", ""), ("ed", ""), ("es", ""), ("s", "")];
    let mut word = word.to_owned();
    for (suffix, replacement) in SUFFIXES {
        if *suffix == "s" && word.ends_with("ss") {
            break;
        }
        if let Some(stripped) = word.strip_suffix(suffix)
            && stripped.chars().count() >= 3
        {
            word = format!("{stripped}{replacement}");
            break;
        }
    }
    if word.chars().count() > 3 && word.ends_with('e') {
        word.pop();
    }
    word
}

/// At most `max` characters of `text`, cut at a line end when there is one in the second half.
fn excerpt(text: &str, max: usize) -> (String, bool) {
    let Some((cut, _)) = text.char_indices().nth(max) else {
        return (text.to_owned(), false);
    };
    let head = &text[..cut];
    let head = match head.rfind('\n') {
        Some(end) if end > cut / 2 => &head[..end],
        _ => head,
    };
    (format!("{}…", head.trim_end()), true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stems_meet() {
        for group in [
            &["fake", "fakes", "faking", "faked"][..],
            &["queue", "queues", "queued", "queueing"],
            &["migration", "migrations"],
            &["binding", "bind"],
            &["class", "classes"],
            &["policy", "policies"],
        ] {
            let stems: Vec<_> = group.iter().map(|w| stem(w)).collect();
            assert!(
                stems.windows(2).all(|w| w[0] == w[1]),
                "{group:?}: {stems:?}"
            );
        }
    }

    #[test]
    fn splits_outside_code_and_keeps_anchors() {
        let page = "# Title\n\n- [Intro](#intro)\n\nlead\n\n<a name=\"intro\"></a>\n## Intro\n\n```rust\n#[model]\nstruct Post;\n```\n\n#### Detail\n\ntext\n";
        let sections = split_page("demo", page);
        let trails: Vec<_> = sections.iter().map(|s| s.trail.join(" > ")).collect();
        assert_eq!(trails, ["Title", "Title > Intro", "Title > Intro > Detail"]);
        assert_eq!(sections[0].text, "lead");
        assert_eq!(sections[0].anchor, None);
        assert_eq!(sections[1].anchor.as_deref(), Some("intro"));
        assert_eq!(sections[2].anchor.as_deref(), Some("intro"));
        assert_eq!(sections[2].line, 15);
        assert!(sections[1].text.contains("#[model]"));
    }
}
