use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use super::Outcome;
use crate::cli::{MapArgs, OutputFormat};
use crate::error::{MddError, Result};
use crate::output::{self, HotFile, MapOutput, StructureRow};
use crate::parse::MdFile;
use crate::parse::frontmatter::field_as_string;
use crate::query::{self, Options};

pub fn run(
    args: &MapArgs,
    format: OutputFormat,
    opts: Options,
    out: &mut dyn Write,
) -> Result<Outcome> {
    let path = &args.path;
    if !path.exists() {
        return Err(MddError::FileNotFound { path: path.clone() });
    }
    if !path.is_dir() {
        return Err(MddError::NotADirectory { path: path.clone() });
    }

    let scan = query::scan(path, opts)?;

    let now = SystemTime::now();
    let three_days_ago = now - Duration::from_secs(3 * 24 * 3600);

    let mut total_lines: usize = 0;
    let mut hot_files: Vec<(PathBuf, &MdFile)> = Vec::new();

    let parsed = &scan.parsed;
    for (_, md) in parsed {
        total_lines += md.total_lines;
    }

    // Collect hot files (modified in last 3 days)
    for (fp, md) in parsed {
        if md.mtime >= three_days_ago {
            hot_files.push((fp.clone(), md));
        }
    }
    hot_files.sort_by_key(|item| Reverse(item.1.mtime));

    // Directory structure stats
    let mut dir_stats: BTreeMap<String, DirInfo> = BTreeMap::new();
    let mut topic_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut total_with_tables = 0usize;
    let mut total_with_code = 0usize;

    for (fp, md) in parsed {
        let rel = fp.strip_prefix(path).unwrap_or(fp);
        let dir_name = rel
            .parent()
            .and_then(|p| p.to_str())
            .unwrap_or(".")
            .to_owned();

        let info = dir_stats.entry(dir_name).or_default();
        info.file_count += 1;

        let has_fm = md.entries.iter().any(|e| e.frontmatter.is_some());
        if has_fm {
            info.with_frontmatter += 1;
        }

        for entry in &md.entries {
            if let Some(ref fm) = entry.frontmatter {
                for key in fm.fields.keys() {
                    info.fm_fields.insert(key.clone());
                }
                if let Some(topic) = field_as_string(fm, "topic") {
                    *topic_counts.entry(topic).or_insert(0) += 1;
                }
            }
            for section in &entry.sections {
                if section.features.has_table {
                    total_with_tables += 1;
                }
                if section.features.has_code_block {
                    total_with_code += 1;
                }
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
            .filter(|(dir, _)| *dir != ".")
            .map(|(dir, info)| StructureRow {
                dir,
                file_count: info.file_count,
                with_frontmatter: info.with_frontmatter,
                fm_fields: info.fm_fields.iter().map(String::as_str).collect(),
            })
            .collect()
    } else {
        Vec::new()
    };

    let mut sorted_topics: Vec<(&String, &usize)> = topic_counts.iter().collect();
    sorted_topics.sort_by(|a, b| b.1.cmp(a.1));
    let top_topics = sorted_topics
        .into_iter()
        .take(8)
        .map(|(k, v)| (k.as_str(), *v))
        .collect();

    output::emit(
        format,
        &MapOutput {
            dir_display,
            file_count: parsed.len(),
            total_lines,
            hot,
            structure,
            top_topics,
            with_tables: total_with_tables,
            with_code: total_with_code,
        },
        out,
    )?;

    if scan.walked == 0 {
        return Ok(Outcome::NothingFound(format!(
            "no Markdown files in {}",
            path.display()
        )));
    }
    Ok(Outcome::Found)
}

#[derive(Default)]
struct DirInfo {
    file_count: usize,
    with_frontmatter: usize,
    fm_fields: BTreeSet<String>,
}
