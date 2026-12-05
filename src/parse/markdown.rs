// Core Markdown parser: converts raw file content into our MdFile data model.
//
// Uses pulldown-cmark's OffsetIter for a single streaming pass through the
// document. The key insight: pulldown-cmark emits (Event, Range<usize>) pairs
// where the Range is the byte offset span in the source string. We convert
// byte offsets to 1-based line numbers using a pre-computed lookup table.

use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use pulldown_cmark::{
    Event, HeadingLevel, LinkType, MetadataBlockKind, Options, Parser, Tag, TagEnd,
};

use super::features::FeatureAccumulator;
use super::frontmatter::parse_frontmatter;
use super::links::make_link;
use super::{ContentFeatures, DocEntry, Frontmatter, InvalidFrontmatter, Link, MdFile, Section};
use crate::error::{MdnavError, Result};

// ─── Public API ───────────────────────────────────────────────────────────────

/// Parse a Markdown file from disk into an `MdFile` struct.
///
/// Reads the file (kept as-is in `MdFile::source`), gets mtime, then parses the text.
pub fn parse_file(path: &Path) -> Result<MdFile> {
    if !path.exists() {
        return Err(MdnavError::FileNotFound {
            path: path.to_owned(),
        });
    }

    let content = fs::read_to_string(path).map_err(|e| MdnavError::Io {
        path: path.to_owned(),
        source: e,
    })?;

    let metadata = fs::metadata(path).map_err(|e| MdnavError::Io {
        path: path.to_owned(),
        source: e,
    })?;

    let mtime = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);

    let byte_size = metadata.len();

    // Links resolve against the file's own directory.
    let file_dir = path.parent().unwrap_or(Path::new("."));
    let mut md_file = parse_owned(content, file_dir, path.to_owned(), mtime);
    md_file.byte_size = byte_size;

    Ok(md_file)
}

/// Parse a Markdown string into an `MdFile` struct (no filesystem access).
///
/// This is the workhorse function. It:
/// 1. Builds a `line_starts` lookup table
/// 2. Iterates pulldown-cmark events with byte offsets
/// 3. Detects entry boundaries (`MetadataBlock` events)
/// 4. Tracks headings and their hierarchical relationships
/// 5. Accumulates `ContentFeatures` per section
/// 6. Collects the links (resolved against an empty directory)
///
/// Returns an `MdFile` with path set to an empty `PathBuf`, mtime set to the Unix epoch
/// and `source` set to a copy of `content`. Only the unit tests parse text that did
/// not come from a file.
#[cfg(test)]
pub fn parse_content(content: &str) -> MdFile {
    parse_owned(
        content.to_owned(),
        Path::new(""),
        PathBuf::new(),
        SystemTime::UNIX_EPOCH,
    )
}

/// `parse_content` for a caller that already owns the text: it is moved into
/// `MdFile::source` instead of being copied. Link targets are resolved against `file_dir`;
/// `path` and `mtime` go into the result as given.
fn parse_owned(source: String, file_dir: &Path, path: PathBuf, mtime: SystemTime) -> MdFile {
    let content = source.as_str();
    // Pre-compute a table mapping line numbers to byte offsets.
    // Index 0 = byte offset of line 1's start (always 0).
    // Index 1 = byte offset of line 2's start (position after first \n).
    let line_starts: Vec<usize> = std::iter::once(0)
        .chain(content.match_indices('\n').map(|(i, _)| i + 1))
        .collect();

    // Total lines = number of actual text lines.
    // A trailing newline does NOT create an additional line.
    // "a\nb\n" = 2 lines; "a\nb" = 2 lines; "" = 0 lines.
    let total_lines = if content.is_empty() {
        0
    } else if content.ends_with('\n') {
        line_starts.len() - 1
    } else {
        line_starts.len()
    };

    // Configure pulldown-cmark with GFM extensions + YAML metadata blocks.
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    opts.insert(Options::ENABLE_YAML_STYLE_METADATA_BLOCKS);

    let parser = Parser::new_ext(content, opts);
    let mut builder = DocBuilder::new(line_starts, file_dir);
    for (event, range) in parser.into_offset_iter() {
        builder.on_event(&event, range);
    }
    let (entries, links, invalid_frontmatter) = builder.finish(total_lines);

    MdFile {
        path,
        entries,
        links,
        invalid_frontmatter,
        total_lines,
        byte_size: content.len() as u64,
        mtime,
        source,
    }
}

/// The heading whose text is being collected (between its start and end events).
struct HeadingState {
    level: u8,
    text: String,
    byte_start: usize,
}

/// The YAML metadata block whose text is being collected.
struct MetadataState {
    text: String,
    byte_start: usize,
}

/// The entry being built: everything after the latest metadata block, or the whole
/// file when it has none.
struct EntryState {
    sections: Vec<Section>,
    frontmatter: Option<Frontmatter>,
    start_line: usize,
}

/// The parser state machine: fed one pulldown-cmark event at a time, it builds the entries,
/// sections, links and invalid-frontmatter records of a document.
struct DocBuilder<'a> {
    line_starts: Vec<usize>,
    file_dir: &'a Path,
    entries: Vec<DocEntry>,
    entry: EntryState,
    seen_metadata_block: bool,
    heading: Option<HeadingState>,
    metadata: Option<MetadataState>,
    // Feature accumulation for the current section
    features: FeatureAccumulator,
    links: Vec<Link>,
    invalid_frontmatter: Vec<InvalidFrontmatter>,
}

impl<'a> DocBuilder<'a> {
    fn new(line_starts: Vec<usize>, file_dir: &'a Path) -> Self {
        Self {
            line_starts,
            file_dir,
            entries: Vec::new(),
            entry: EntryState {
                sections: Vec::new(),
                frontmatter: None,
                start_line: 1,
            },
            seen_metadata_block: false,
            heading: None,
            metadata: None,
            features: FeatureAccumulator::new(),
            links: Vec::new(),
            invalid_frontmatter: Vec::new(),
        }
    }

    fn on_event(&mut self, event: &Event, range: Range<usize>) {
        // Links are recorded before the state machine so that no state (heading,
        // metadata) can hide one. Images and autolinks are other event kinds.
        if let Event::Start(Tag::Link {
            link_type:
                LinkType::Inline | LinkType::Reference | LinkType::Collapsed | LinkType::Shortcut,
            dest_url,
            ..
        }) = event
        {
            self.on_link(dest_url, range.start);
        }

        match event {
            Event::Start(Tag::MetadataBlock(MetadataBlockKind::YamlStyle)) => {
                self.start_metadata(range.start);
            }
            Event::End(TagEnd::MetadataBlock(MetadataBlockKind::YamlStyle)) => {
                self.end_metadata();
            }
            Event::Start(Tag::Heading { level, .. }) => {
                self.start_heading(*level, range.start);
            }
            Event::End(TagEnd::Heading(_)) => self.end_heading(),
            _ => self.on_content(event),
        }
    }

    fn on_link(&mut self, dest_url: &str, byte_offset: usize) {
        let line = byte_to_line(&self.line_starts, byte_offset);
        self.links.extend(make_link(dest_url, line, self.file_dir));
    }

    // ─── MetadataBlock (entry boundary) ───────────────────────────────────────

    fn start_metadata(&mut self, byte_start: usize) {
        self.metadata = Some(MetadataState {
            text: String::new(),
            byte_start,
        });
    }

    fn end_metadata(&mut self) {
        let Some(metadata) = self.metadata.take() else {
            return;
        };
        let fm_line = byte_to_line(&self.line_starts, metadata.byte_start);

        if self.seen_metadata_block {
            self.close_entry(fm_line);
        }

        self.seen_metadata_block = true;
        self.entry.start_line = fm_line;
        self.entry.frontmatter = match parse_frontmatter(&metadata.text) {
            Ok(fm) => fm,
            Err(reason) => {
                self.invalid_frontmatter.push(InvalidFrontmatter {
                    line: fm_line,
                    reason,
                });
                None
            }
        };

        // Any headings collected before the first metadata block
        // precede the first entry and belong to no entry. Discard them.
        if self.entries.is_empty() && !self.entry.sections.is_empty() {
            self.entry.sections.clear();
            self.features = FeatureAccumulator::new();
        }
    }

    /// Finalize the entry that ends right before the metadata block at `next_fm_line`.
    fn close_entry(&mut self, next_fm_line: usize) {
        let prev_end = if next_fm_line > 1 {
            next_fm_line - 1
        } else {
            1
        };
        finalize_sections(
            &mut self.entry.sections,
            prev_end,
            std::mem::take(&mut self.features),
        );
        self.entries.push(DocEntry {
            frontmatter: self.entry.frontmatter.take(),
            sections: std::mem::take(&mut self.entry.sections),
            offset: self.entry.start_line,
            end_offset: prev_end,
        });
    }

    // ─── Headings ─────────────────────────────────────────────────────────────

    fn start_heading(&mut self, level: HeadingLevel, byte_start: usize) {
        self.heading = Some(HeadingState {
            level: heading_level_to_u8(level),
            text: String::new(),
            byte_start,
        });
    }

    fn end_heading(&mut self) {
        let Some(heading) = self.heading.take() else {
            return;
        };
        let line = byte_to_line(&self.line_starts, heading.byte_start);

        // Store the accumulated features for the previous section (if any); the new
        // section starts with a fresh accumulator.
        store_features(
            self.entry.sections.last_mut(),
            std::mem::take(&mut self.features),
        );

        self.entry.sections.push(Section {
            level: heading.level,
            title: heading.text,
            offset: line,
            limit: 0, // computed post-hoc by compute_limits()
            features: ContentFeatures::default(),
        });
    }

    // ─── Everything else ──────────────────────────────────────────────────────

    /// Text inside a metadata block or heading is collected there; any other event
    /// outside both is fed to the feature accumulator.
    fn on_content(&mut self, event: &Event) {
        if let Some(metadata) = self.metadata.as_mut() {
            if let Event::Text(text) = event {
                metadata.text.push_str(text);
            }
        } else if let Some(heading) = self.heading.as_mut() {
            if let Event::Text(text) | Event::Code(text) = event {
                heading.text.push_str(text);
            }
        } else {
            self.features.process_event(event);
        }
    }

    /// Close the last entry and hand back everything collected.
    fn finish(mut self, total_lines: usize) -> (Vec<DocEntry>, Vec<Link>, Vec<InvalidFrontmatter>) {
        finalize_sections(&mut self.entry.sections, total_lines, self.features);

        if self.seen_metadata_block {
            self.entries.push(DocEntry {
                frontmatter: self.entry.frontmatter,
                sections: self.entry.sections,
                offset: self.entry.start_line,
                end_offset: total_lines,
            });
        } else {
            // No metadata block found -- treat entire file as a single entry with no frontmatter.
            self.entries.push(DocEntry {
                frontmatter: None,
                sections: self.entry.sections,
                offset: 1,
                end_offset: total_lines,
            });
        }

        (self.entries, self.links, self.invalid_frontmatter)
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

/// Convert a byte offset in the source string to a 1-based line number.
///
/// Uses binary search (`partition_point`) on the pre-computed `line_starts` table.
/// This is O(log n) where n = number of lines.
///
/// For `line_starts` sorted ascending, `partition_point` gives the count of line
/// starts that are <= our byte offset, which equals the 1-based line number.
fn byte_to_line(line_starts: &[usize], byte_offset: usize) -> usize {
    line_starts.partition_point(|&start| start <= byte_offset)
}

/// Convert pulldown-cmark's `HeadingLevel` enum to a u8 (1-6).
fn heading_level_to_u8(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

/// Compute section limits post-hoc (matching the Python prototype semantics).
///
/// For each section at level L, its limit extends until:
/// - The next heading at level <= L (same or higher importance), minus 1
/// - Or the end of the entry if no such heading follows.
///
/// This means parent sections INCLUDE their children's ranges.
fn compute_limits(sections: &mut [Section], end_of_entry: usize) {
    for i in 0..sections.len() {
        let level = sections[i].level;
        let offset = sections[i].offset;

        // Look forward for the next heading at the same or higher level.
        let end_line = sections[i + 1..]
            .iter()
            .find(|s| s.level <= level)
            .map_or(end_of_entry, |s| s.offset - 1);

        sections[i].limit = end_line - offset + 1;
    }
}

/// Give `section` the accumulated `features`, unless it already has some.
fn store_features(section: Option<&mut Section>, features: FeatureAccumulator) {
    if let Some(section) = section
        && section.features.word_count == 0
        && !section.features.has_table
        && !section.features.has_code_block
        && !section.features.has_list
    {
        section.features = features.finish();
    }
}

/// Store trailing features on the last section and compute all limits.
fn finalize_sections(
    sections: &mut [Section],
    end_of_entry: usize,
    current_features: FeatureAccumulator,
) {
    // Give the last section any trailing features.
    store_features(sections.last_mut(), current_features);
    compute_limits(sections, end_of_entry);
}

#[cfg(test)]
#[path = "../../tests/common/mod.rs"]
mod strategies;

// ─── Unit Tests ───────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::strategies::{arb_level_drop_doc, arb_markdown_doc};
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn source_is_the_raw_text_that_was_parsed() {
        let raw = "\u{feff}---\r\ntype: a\r\n---\r\n\r\n# T\r\n";
        assert_eq!(parse_content(raw).source, raw);
        assert_eq!(parse_content("").source, "");

        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("raw.md");
        std::fs::write(&path, raw).unwrap();
        assert_eq!(parse_file(&path).unwrap().source, raw);
    }

    #[test]
    fn byte_to_line_basic() {
        // "line1\nline2\nline3\n"
        // Byte offsets: line1 starts at 0, line2 at 6, line3 at 12
        let content = "line1\nline2\nline3\n";
        let line_starts: Vec<usize> = std::iter::once(0)
            .chain(content.match_indices('\n').map(|(i, _)| i + 1))
            .collect();

        assert_eq!(byte_to_line(&line_starts, 0), 1); // start of line 1
        assert_eq!(byte_to_line(&line_starts, 3), 1); // middle of line 1
        assert_eq!(byte_to_line(&line_starts, 6), 2); // start of line 2
        assert_eq!(byte_to_line(&line_starts, 12), 3); // start of line 3
    }

    #[test]
    fn parses_simple_file_with_frontmatter() {
        let content = "---\ntype: reference\ntopic: testing\n---\n\n# Title\n\n## Section One\n\nContent here.\n";
        let md = parse_content(content);

        assert_eq!(md.entries.len(), 1);
        let entry = &md.entries[0];

        // Should have parsed frontmatter
        let fm = entry.frontmatter.as_ref().expect("should have frontmatter");
        assert_eq!(
            fm.fields.get("type").and_then(|v| v.as_str()),
            Some("reference")
        );

        // Should have 2 sections: # Title and ## Section One
        assert_eq!(entry.sections.len(), 2);
        assert_eq!(entry.sections[0].title, "Title");
        assert_eq!(entry.sections[0].level, 1);
        assert_eq!(entry.sections[1].title, "Section One");
        assert_eq!(entry.sections[1].level, 2);
    }

    #[test]
    fn parses_file_without_frontmatter() {
        let content = "# Document Without Frontmatter\n\n## First Heading\n\nSome content.\n\n## Second Heading\n\nMore content.\n";
        let md = parse_content(content);

        assert_eq!(md.entries.len(), 1);
        assert!(md.entries[0].frontmatter.is_none());
        assert_eq!(md.entries[0].sections.len(), 3);
        assert_eq!(
            md.entries[0].sections[0].title,
            "Document Without Frontmatter"
        );
        assert_eq!(md.entries[0].sections[1].title, "First Heading");
        assert_eq!(md.entries[0].sections[2].title, "Second Heading");
    }

    #[test]
    fn section_offsets_and_limits() {
        let content = "---\ntype: test\n---\n\n# Title\n\n## Section One\n\nLine 1.\nLine 2.\n\n## Section Two\n\nLine 3.\n";
        let md = parse_content(content);
        let sections = &md.entries[0].sections;

        // # Title is H1 -- it extends to end of file (no other H1 follows).
        // This matches the Python prototype: parent sections encompass their children.
        assert_eq!(sections[0].title, "Title");
        assert_eq!(sections[0].offset, 5);
        assert_eq!(sections[0].limit, 10); // lines 5-14 (entire content after FM)

        // ## Section One: extends until ## Section Two (line 12), so lines 7-11
        assert_eq!(sections[1].title, "Section One");
        assert_eq!(sections[1].offset, 7);
        assert_eq!(sections[1].limit, 5); // lines 7-11

        // ## Section Two: no more H2 follows, so extends to end (line 14)
        assert_eq!(sections[2].title, "Section Two");
        assert_eq!(sections[2].offset, 12);
        assert_eq!(sections[2].limit, 3); // lines 12-14
    }

    #[test]
    fn frontmatter_offset_is_the_one_based_line_of_the_opening_delimiter() {
        let content = include_str!("../../tests/fixtures/multipart-lrn.md");
        let md = parse_content(content);
        let lines: Vec<&str> = content.lines().collect();

        let offsets: Vec<usize> = md
            .entries
            .iter()
            .filter(|e| e.frontmatter.is_some())
            .map(|e| e.offset)
            .collect();
        assert_eq!(offsets, vec![3, 28, 45]);
        for offset in offsets {
            assert_eq!(lines[offset - 1], "---");
        }
    }

    #[test]
    fn section_limits_stay_within_their_entry() {
        let content = include_str!("../../tests/fixtures/multipart-lrn.md");
        let md = parse_content(content);

        assert_eq!(md.entries.len(), 3);
        assert_eq!(md.entries[0].end_offset, 27);
        assert_eq!(md.entries.last().unwrap().end_offset, md.total_lines);

        for entry in &md.entries {
            for s in &entry.sections {
                assert!(
                    s.offset >= entry.offset && s.offset + s.limit - 1 <= entry.end_offset,
                    "section {:?} (offset {}, limit {}) escapes entry {}..={}",
                    s.title,
                    s.offset,
                    s.limit,
                    entry.offset,
                    entry.end_offset
                );
            }
        }

        let thread_pool = &md.entries[0].sections[1];
        assert_eq!(thread_pool.title, "Thread Pool Utilization");
        assert_eq!((thread_pool.offset, thread_pool.limit), (21, 7));
        let last = md.entries[2].sections.last().unwrap();
        assert_eq!(last.offset + last.limit - 1, md.total_lines);
    }

    #[test]
    fn multi_part_document() {
        let content = "\
# Daily 2026-05-10

---
type: reference
topic: testing
weight: 0.8
---

### First Entry

Content of the first entry.

---
type: note
topic: parser
weight: 0.5
---

### Second Entry

Content of the second entry.
";
        let md = parse_content(content);

        // Should have 2 entries (one per metadata block)
        assert_eq!(md.entries.len(), 2);

        // First entry
        let e1 = &md.entries[0];
        let fm1 = e1.frontmatter.as_ref().unwrap();
        assert_eq!(
            fm1.fields.get("type").and_then(|v| v.as_str()),
            Some("reference")
        );
        assert_eq!(e1.sections.len(), 1);
        assert_eq!(e1.sections[0].title, "First Entry");

        // Second entry
        let e2 = &md.entries[1];
        let fm2 = e2.frontmatter.as_ref().unwrap();
        assert_eq!(
            fm2.fields.get("type").and_then(|v| v.as_str()),
            Some("note")
        );
        assert_eq!(e2.sections.len(), 1);
        assert_eq!(e2.sections[0].title, "Second Entry");
    }

    #[test]
    fn detects_content_features() {
        let content = "\
# Title

## Code Section

```rust
fn main() {}
```

## List Section

- item 1
- item 2
- item 3

## Table Section

| A | B |
|---|---|
| 1 | 2 |
";
        let md = parse_content(content);
        let sections = &md.entries[0].sections;

        // Code Section should detect rust code block
        let code_sec = &sections[1];
        assert_eq!(code_sec.title, "Code Section");
        assert!(code_sec.features.has_code_block);
        assert_eq!(code_sec.features.code_languages, vec!["rust"]);

        // List Section should detect list with 3 items
        let list_sec = &sections[2];
        assert_eq!(list_sec.title, "List Section");
        assert!(list_sec.features.has_list);
        assert_eq!(list_sec.features.list_item_count, 3);

        // Table Section should detect table
        let table_sec = &sections[3];
        assert_eq!(table_sec.title, "Table Section");
        assert!(table_sec.features.has_table);
    }

    #[test]
    fn total_lines_counted_correctly() {
        let content = "# One\n\n## Two\n\nThree lines total: five.\n";
        let md = parse_content(content);
        assert_eq!(md.total_lines, 5);
    }

    #[test]
    fn heading_with_inline_code() {
        let content = "# The `main` Function\n\nBody.\n";
        let md = parse_content(content);
        assert_eq!(md.entries[0].sections[0].title, "The main Function");
    }

    #[test]
    fn features_assigned_to_correct_section() {
        let content = "# Title\n\nPlain text.\n\n## With Code\n\n```python\nx = 1\n```\n\n## With List\n\n- a\n- b\n";
        let md = parse_content(content);
        let sections = &md.entries[0].sections;
        assert!(!sections[0].features.has_code_block);
        assert!(!sections[0].features.has_list);
        assert!(sections[1].features.has_code_block);
        assert!(!sections[1].features.has_list);
        assert!(!sections[2].features.has_code_block);
        assert!(sections[2].features.has_list);
        assert_eq!(sections[2].features.list_item_count, 2);
    }

    proptest! {
        #[test]
        fn parsed_sections_are_ordered_and_bounded_by_their_entry(
            doc in prop_oneof![arb_markdown_doc(), arb_level_drop_doc()]
        ) {
            let md = parse_content(&doc);
            prop_assert!(!md.entries.is_empty());
            prop_assert_eq!(md.entries.last().unwrap().end_offset, md.total_lines);

            let mut prev_offset = 0;
            for entry in &md.entries {
                prop_assert!(entry.end_offset <= md.total_lines);
                for s in &entry.sections {
                    prop_assert!(s.offset >= 1, "offset must be >= 1, got {}", s.offset);
                    prop_assert!(s.limit >= 1, "limit must be >= 1, got {}", s.limit);
                    prop_assert!(s.offset > prev_offset, "offsets must ascend: {} after {}", s.offset, prev_offset);
                    prop_assert!(
                        s.offset + s.limit - 1 <= entry.end_offset,
                        "section {:?} (offset {}, limit {}) escapes entry ending at {}",
                        s.title, s.offset, s.limit, entry.end_offset
                    );
                    prev_offset = s.offset;
                }
            }
        }
    }
}
