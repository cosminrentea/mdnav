use super::Outcome;
use crate::cli::{FindArgs, OutputFormat};
use crate::error::{MdnavError, Result};
use crate::output::{self, FindFile, FindOutput, Streams};
use crate::parse::Section;
use crate::query;
use crate::query::Options;
use crate::query::filter::Filter;

pub fn run(
    args: &FindArgs,
    format: OutputFormat,
    opts: Options,
    streams: &mut Streams<'_>,
) -> Result<Outcome> {
    let dir = &args.dir;
    if !dir.exists() {
        return Err(MdnavError::FileNotFound { path: dir.clone() });
    }

    let filter = args.filter();
    let parsed = query::scan(dir, opts)?.parsed;
    let mut files: Vec<FindFile> = Vec::new();

    for (file_path, md) in &parsed {
        if let Some(cutoff) = args.newer_than
            && md.mtime < cutoff
        {
            continue;
        }

        let sections = find_matching_sections(md, &filter);

        if sections.is_empty() {
            continue;
        }

        files.push(FindFile {
            rel_path: file_path.strip_prefix(dir).unwrap_or(file_path),
            total_lines: md.total_lines,
            byte_size: md.byte_size,
            sections,
        });
    }

    if files.is_empty() {
        return Ok(Outcome::NothingFound(
            "no files matched the given filters".to_owned(),
        ));
    }
    let match_count = files.len();
    output::emit(format, &FindOutput { root: dir, files }, streams)?;
    writeln!(streams.err, "\n{match_count} files matched").map_err(MdnavError::Output)?;

    Ok(Outcome::Found)
}

fn find_matching_sections<'a>(md: &'a crate::parse::MdFile, filter: &Filter) -> Vec<&'a Section> {
    let mut results: Vec<&Section> = Vec::new();

    for entry in &md.entries {
        if !filter.matches_entry(entry) {
            continue;
        }

        for section in &entry.sections {
            if !filter.matches_section(section) {
                continue;
            }
            results.push(section);
        }
    }

    results
}
