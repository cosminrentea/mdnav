use std::collections::BTreeMap;

use super::Outcome;
use crate::cli::{OutputFormat, StatsArgs};
use crate::error::{MdnavError, Result};
use crate::output::{self, StatsOutput, Streams};
use crate::parse::frontmatter::field_as_string;
use crate::query::{self, Options};

pub fn run(
    args: &StatsArgs,
    format: OutputFormat,
    opts: Options,
    streams: &mut Streams<'_>,
) -> Result<Outcome> {
    let dir = &args.dir;
    if !dir.exists() {
        return Err(MdnavError::FileNotFound { path: dir.clone() });
    }
    if !dir.is_dir() {
        return Err(MdnavError::NotADirectory { path: dir.clone() });
    }

    let parsed = query::scan(dir, opts)?.parsed;

    if parsed.is_empty() {
        return Ok(Outcome::NothingFound(format!(
            "no Markdown files in {}",
            dir.display()
        )));
    }

    let mut total_lines = 0usize;
    let mut total_bytes = 0u64;
    let mut with_frontmatter = 0usize;
    let mut with_tables = 0usize;
    let mut with_code = 0usize;
    let mut with_lists = 0usize;
    let mut total_sections = 0usize;
    let mut max_depth: u8 = 0;
    let mut type_counts: BTreeMap<String, usize> = BTreeMap::new();

    for (_path, md) in &parsed {
        total_lines += md.total_lines;
        total_bytes += md.byte_size;

        let has_fm = md.entries.iter().any(|e| e.frontmatter.is_some());
        if has_fm {
            with_frontmatter += 1;
        }

        let mut file_has_table = false;
        let mut file_has_code = false;
        let mut file_has_list = false;

        for entry in &md.entries {
            if let Some(ref fm) = entry.frontmatter
                && let Some(t) = field_as_string(fm, "type")
            {
                *type_counts.entry(t).or_insert(0) += 1;
            }
            for section in &entry.sections {
                total_sections += 1;
                if section.level > max_depth {
                    max_depth = section.level;
                }
                if section.features.has_table {
                    file_has_table = true;
                }
                if section.features.has_code_block {
                    file_has_code = true;
                }
                if section.features.has_list {
                    file_has_list = true;
                }
            }
        }

        if file_has_table {
            with_tables += 1;
        }
        if file_has_code {
            with_code += 1;
        }
        if file_has_list {
            with_lists += 1;
        }
    }

    let file_count = parsed.len();
    let avg_sections = if file_count > 0 {
        total_sections as f64 / file_count as f64
    } else {
        0.0
    };

    let dir_display = dir
        .file_name()
        .unwrap_or(dir.as_os_str())
        .to_string_lossy()
        .into_owned();

    let mut types: Vec<(&String, &usize)> = type_counts.iter().collect();
    types.sort_by(|a, b| b.1.cmp(a.1));

    output::emit(
        format,
        &StatsOutput {
            root: dir,
            dir_display,
            file_count,
            total_lines,
            total_bytes,
            with_frontmatter,
            types: types.into_iter().map(|(k, v)| (k.as_str(), *v)).collect(),
            with_tables,
            with_code,
            with_lists,
            avg_sections,
            max_depth,
        },
        streams,
    )?;

    Ok(Outcome::Found)
}
