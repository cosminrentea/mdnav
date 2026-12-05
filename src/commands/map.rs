use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::Outcome;
use crate::cli::{MapArgs, OutputFormat};
use crate::error::{MdnavError, Result};
use crate::output::{self, HotFile, MapOutput, Streams, StructureRow};
use crate::parse::MdFile;
use crate::parse::frontmatter::field_as_string;
use crate::query::{self, Options};

pub fn run(
    args: &MapArgs,
    format: OutputFormat,
    opts: Options,
    streams: &mut Streams<'_>,
) -> Result<Outcome> {
    let path = &args.path;
    if !path.exists() {
        return Err(MdnavError::FileNotFound { path: path.clone() });
    }
    if !path.is_dir() {
        return Err(MdnavError::NotADirectory { path: path.clone() });
    }

    let scan = query::scan(path, opts)?;

    let nothing_found = scan.walked == 0;
    output::emit_report(
        format,
        &build(path, &scan.parsed, SystemTime::now()),
        streams,
        nothing_found,
    )?;

    if nothing_found {
        return Ok(Outcome::NothingFound(format!(
            "no Markdown files in {}",
            path.display()
        )));
    }
    Ok(Outcome::Found)
}

/// The report for the parsed files of `path`; files modified in the 3 days before `now` are HOT.
fn build<'a>(path: &'a Path, parsed: &'a [(PathBuf, MdFile)], now: SystemTime) -> MapOutput<'a> {
    let three_days_ago = now - Duration::from_secs(3 * 24 * 3600);

    let total_lines: usize = parsed.iter().map(|(_, md)| md.total_lines).sum();

    // Collect hot files (modified in last 3 days)
    let mut hot_files: Vec<(&Path, &MdFile)> = parsed
        .iter()
        .filter(|(_, md)| md.mtime >= three_days_ago)
        .map(|(fp, md)| (fp.as_path(), md))
        .collect();
    hot_files.sort_by_key(|item| Reverse(item.1.mtime));

    // Directory structure stats
    let mut dir_stats: BTreeMap<&str, DirInfo> = BTreeMap::new();
    let mut topic_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut total_with_tables = 0usize;
    let mut total_with_code = 0usize;

    for (fp, md) in parsed {
        let rel = fp.strip_prefix(path).unwrap_or(fp);
        let dir_name = rel.parent().and_then(Path::to_str).unwrap_or(".");

        let info = dir_stats.entry(dir_name).or_default();
        info.file_count += 1;

        let has_fm = md.entries.iter().any(|e| e.frontmatter.is_some());
        if has_fm {
            info.with_frontmatter += 1;
        }

        for entry in &md.entries {
            if let Some(ref fm) = entry.frontmatter {
                info.fm_fields.extend(fm.fields.keys().map(String::as_str));
                if let Some(topic) = field_as_string(fm, "topic") {
                    *topic_counts.entry(topic).or_insert(0) += 1;
                }
            }
            for section in &entry.sections {
                total_with_tables += usize::from(section.features.has_table);
                total_with_code += usize::from(section.features.has_code_block);
            }
        }
    }

    let dir_display = path
        .file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned();

    let hot = hot_files
        .iter()
        .take(10)
        .map(|(fp, md)| HotFile {
            rel_path: fp.strip_prefix(path).unwrap_or(fp),
            total_lines: md.total_lines,
            topic: md
                .entries
                .iter()
                .filter_map(|e| e.frontmatter.as_ref())
                .find_map(|fm| field_as_string(fm, "topic")),
            headings: md
                .entries
                .iter()
                .flat_map(|e| &e.sections)
                .skip(1)
                .take(3)
                .map(|s| s.title.as_str())
                .collect(),
        })
        .collect();

    let structure = if dir_stats.len() > 1 {
        dir_stats
            .iter()
            .filter(|(dir, _)| **dir != ".")
            .map(|(dir, info)| StructureRow {
                dir,
                file_count: info.file_count,
                with_frontmatter: info.with_frontmatter,
                fm_fields: info.fm_fields.iter().copied().collect(),
            })
            .collect()
    } else {
        Vec::new()
    };

    let mut top_topics: Vec<(String, usize)> = topic_counts.into_iter().collect();
    top_topics.sort_by_key(|topic| Reverse(topic.1));
    top_topics.truncate(8);

    MapOutput {
        root: path,
        dir_display,
        file_count: parsed.len(),
        total_lines,
        hot,
        structure,
        top_topics,
        with_tables: total_with_tables,
        with_code: total_with_code,
    }
}

#[derive(Default)]
struct DirInfo<'a> {
    file_count: usize,
    with_frontmatter: usize,
    fm_fields: BTreeSet<&'a str>,
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::parse::{ContentFeatures, DocEntry, Frontmatter, Section};

    const DAY: Duration = Duration::from_secs(24 * 3600);

    fn now() -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000)
    }

    fn section(title: &str, features: ContentFeatures) -> Section {
        Section {
            level: 1,
            title: title.to_owned(),
            offset: 1,
            limit: 1,
            features,
        }
    }

    fn entry(topic: Option<&str>, sections: Vec<Section>) -> DocEntry {
        DocEntry {
            frontmatter: topic.map(|t| Frontmatter {
                fields: BTreeMap::from([(
                    "topic".to_owned(),
                    serde_norway::Value::String(t.to_owned()),
                )]),
            }),
            sections,
            offset: 1,
            end_offset: 1,
        }
    }

    fn file(path: &str, age: Duration, lines: usize, entries: Vec<DocEntry>) -> (PathBuf, MdFile) {
        let md = MdFile {
            path: PathBuf::from(path),
            entries,
            links: Vec::new(),
            invalid_frontmatter: Vec::new(),
            total_lines: lines,
            byte_size: 0,
            mtime: now() - age,
            source: String::new(),
        };
        (PathBuf::from(path), md)
    }

    fn plain(path: &str, age: Duration) -> (PathBuf, MdFile) {
        file(path, age, 1, Vec::new())
    }

    fn hot_paths(output: &MapOutput<'_>) -> Vec<String> {
        output
            .hot
            .iter()
            .map(|h| h.rel_path.display().to_string())
            .collect()
    }

    #[test]
    fn a_file_modified_just_inside_three_days_is_hot_and_just_outside_is_not() {
        let three_days = 3 * 24 * 3600;
        let parsed = vec![
            plain("d/inside.md", Duration::from_secs(three_days - 1)),
            plain("d/outside.md", Duration::from_secs(three_days + 1)),
        ];
        let output = build(Path::new("d"), &parsed, now());
        assert_eq!(hot_paths(&output), ["inside.md"]);
    }

    #[test]
    fn a_file_modified_exactly_three_days_ago_is_hot() {
        let parsed = vec![plain("d/edge.md", 3 * DAY)];
        assert_eq!(
            hot_paths(&build(Path::new("d"), &parsed, now())),
            ["edge.md"]
        );
    }

    #[test]
    fn a_file_modified_in_the_future_is_hot() {
        let parsed = vec![plain("d/new.md", Duration::ZERO)];
        assert_eq!(
            hot_paths(&build(Path::new("d"), &parsed, now())),
            ["new.md"]
        );
    }

    #[test]
    fn hot_files_are_newest_first_and_ties_keep_path_order() {
        let parsed = vec![
            plain("d/a-old.md", 2 * DAY),
            plain("d/b-tie.md", DAY),
            plain("d/c-tie.md", DAY),
            plain("d/d-new.md", Duration::from_secs(5)),
            plain("d/e-stale.md", 4 * DAY),
        ];
        let output = build(Path::new("d"), &parsed, now());
        assert_eq!(
            hot_paths(&output),
            ["d-new.md", "b-tie.md", "c-tie.md", "a-old.md"]
        );
    }

    #[test]
    fn at_most_ten_hot_files_are_listed() {
        let parsed: Vec<_> = (0..12)
            .map(|i| plain(&format!("d/f{i:02}.md"), Duration::from_secs(i)))
            .collect();
        let output = build(Path::new("d"), &parsed, now());
        assert_eq!(output.hot.len(), 10);
        assert_eq!(output.file_count, 12);
    }

    #[test]
    fn a_hot_file_shows_its_topic_and_its_second_to_fourth_headings() {
        let plain_section = || ContentFeatures::default();
        let parsed = vec![file(
            "d/a.md",
            DAY,
            40,
            vec![entry(
                Some("t"),
                (1..=6)
                    .map(|i| section(&format!("H{i}"), plain_section()))
                    .collect(),
            )],
        )];
        let output = build(Path::new("d"), &parsed, now());
        let hot = &output.hot[0];
        assert_eq!(hot.topic.as_deref(), Some("t"));
        assert_eq!(hot.headings, ["H2", "H3", "H4"]);
        assert_eq!(hot.total_lines, 40);
    }

    #[test]
    fn totals_structure_and_topics_come_from_the_parsed_files() {
        let table = ContentFeatures {
            has_table: true,
            ..ContentFeatures::default()
        };
        let code = ContentFeatures {
            has_code_block: true,
            ..ContentFeatures::default()
        };
        let parsed = vec![
            file(
                "docs/a.md",
                10 * DAY,
                100,
                vec![entry(None, vec![section("A", table)])],
            ),
            file(
                "docs/sub/b.md",
                10 * DAY,
                200,
                vec![entry(Some("x"), vec![section("B", code)])],
            ),
            file(
                "docs/sub/c.md",
                10 * DAY,
                300,
                vec![entry(Some("x"), Vec::new())],
            ),
            file(
                "docs/other/d.md",
                10 * DAY,
                400,
                vec![entry(Some("y"), Vec::new())],
            ),
        ];
        let output = build(Path::new("docs"), &parsed, now());
        assert_eq!(output.dir_display, "docs");
        assert_eq!((output.file_count, output.total_lines), (4, 1000));
        assert_eq!((output.with_tables, output.with_code), (1, 1));
        assert!(output.hot.is_empty());
        let rows: Vec<_> = output
            .structure
            .iter()
            .map(|r| (r.dir, r.file_count, r.with_frontmatter, r.fm_fields.clone()))
            .collect();
        // Files directly in the directory land in a row named "" (the "." filter never
        // applies to them): pinned as is, the output must not change in this step.
        assert_eq!(
            rows,
            [
                ("", 1, 0, vec![]),
                ("other", 1, 1, vec!["topic"]),
                ("sub", 2, 2, vec!["topic"]),
            ]
        );
        assert_eq!(
            output.top_topics,
            [("x".to_owned(), 2), ("y".to_owned(), 1)]
        );
    }

    #[test]
    fn a_directory_without_subdirectories_has_no_structure_rows() {
        let parsed = vec![plain("docs/a.md", 10 * DAY), plain("docs/b.md", 10 * DAY)];
        let output = build(Path::new("docs"), &parsed, now());
        assert!(output.structure.is_empty());
    }

    #[test]
    fn only_the_eight_most_frequent_topics_are_kept_ties_in_name_order() {
        let mut parsed = Vec::new();
        for (i, topic) in ["g", "f", "e", "d", "c", "b", "a", "h", "i"]
            .iter()
            .enumerate()
        {
            parsed.push(file(
                &format!("d/{i}.md"),
                10 * DAY,
                1,
                vec![entry(Some(topic), Vec::new())],
            ));
        }
        parsed.push(file(
            "d/z.md",
            10 * DAY,
            1,
            vec![entry(Some("i"), Vec::new())],
        ));
        let output = build(Path::new("d"), &parsed, now());
        let topics: Vec<_> = output
            .top_topics
            .iter()
            .map(|(t, n)| (t.as_str(), *n))
            .collect();
        assert_eq!(
            topics,
            [
                ("i", 2),
                ("a", 1),
                ("b", 1),
                ("c", 1),
                ("d", 1),
                ("e", 1),
                ("f", 1),
                ("g", 1)
            ]
        );
    }
}
