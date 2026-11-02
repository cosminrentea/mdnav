use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::Outcome;
use crate::cli::{MapArgs, OutputFormat};
use crate::error::{MddError, Result};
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
        return Err(MddError::FileNotFound { path: path.clone() });
    }
    if !path.is_dir() {
        return Err(MddError::NotADirectory { path: path.clone() });
    }

    let scan = query::scan(path, opts)?;

    output::emit(
        format,
        &build(path, &scan.parsed, SystemTime::now()),
        streams,
    )?;

    if scan.walked == 0 {
        return Ok(Outcome::NothingFound(format!(
            "no Markdown files in {}",
            path.display()
        )));
    }
    Ok(Outcome::Found)
}

/// The report for the parsed files of `path`; files modified in the 3 days before `now` are HOT.
fn build<'a>(path: &Path, parsed: &'a [(PathBuf, MdFile)], now: SystemTime) -> MapOutput<'a> {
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
