use super::Outcome;
use super::sec::clean_pattern;
use crate::cli::{OutputFormat, TocArgs};
use crate::error::Result;
use crate::output::{self, Streams, TocDirEntry, TocDirOutput, TocFileOutput};
use crate::parse::Section;
use crate::query::{self, Options};

pub fn run(
    args: &TocArgs,
    format: OutputFormat,
    opts: Options,
    streams: &mut Streams<'_>,
) -> Result<Outcome> {
    if args.path.is_dir() {
        run_dir(&args.path, args.pattern.as_deref(), format, opts, streams)
    } else {
        run_file(&args.path, args.pattern.as_deref(), format, opts, streams)
    }
}

fn run_file(
    path: &std::path::Path,
    pattern: Option<&str>,
    format: OutputFormat,
    opts: Options,
    streams: &mut Streams<'_>,
) -> Result<Outcome> {
    let md = query::parse_checked(path, opts)?;
    let all_sections: Vec<&Section> = md.entries.iter().flat_map(|e| &e.sections).collect();

    if all_sections.is_empty() {
        return Ok(Outcome::NothingFound(format!(
            "no headings found in {}",
            path.display()
        )));
    }

    let filtered: Vec<&Section> = if let Some(pat) = pattern {
        let pat_lower = clean_pattern(pat).to_lowercase();
        let matches: Vec<&Section> = all_sections
            .into_iter()
            .filter(|s| s.title.to_lowercase().contains(&pat_lower))
            .collect();
        if matches.is_empty() {
            return Ok(no_matching_sections(pat));
        }
        matches
    } else {
        all_sections
    };

    let min_level = filtered.iter().map(|s| s.level).min().unwrap_or(1);

    output::emit(
        format,
        &TocFileOutput {
            path,
            sections: filtered,
            min_level,
        },
        streams,
    )?;

    Ok(Outcome::Found)
}

fn no_matching_sections(pattern: &str) -> Outcome {
    Outcome::NothingFound(format!("no matching sections for pattern: {pattern}"))
}

fn run_dir(
    dir: &std::path::Path,
    pattern: Option<&str>,
    format: OutputFormat,
    opts: Options,
    streams: &mut Streams<'_>,
) -> Result<Outcome> {
    let scan = query::scan(dir, opts)?;

    let pat_lower = pattern.map(|p| clean_pattern(p).to_lowercase());
    let mut dir_entries: Vec<TocDirEntry> = Vec::new();

    for (file_path, md) in &scan.parsed {
        let all_sections: Vec<&Section> = md.entries.iter().flat_map(|e| &e.sections).collect();

        let first_heading = all_sections
            .first()
            .map_or_else(|| "(no headings)".to_owned(), |s| s.title.clone());

        let min_level = all_sections.iter().map(|s| s.level).min().unwrap_or(1);
        let sub_headings: Vec<Section> = all_sections
            .iter()
            .skip(1)
            .filter(|s| s.level - min_level <= 1)
            .map(|s| (*s).clone())
            .collect();

        if let Some(ref pat) = pat_lower {
            let rel = file_path
                .strip_prefix(dir)
                .unwrap_or(file_path)
                .to_string_lossy()
                .to_lowercase();
            let heading_match = first_heading.to_lowercase().contains(pat.as_str());
            let sub_match = sub_headings
                .iter()
                .any(|s| s.title.to_lowercase().contains(pat.as_str()));
            if !rel.contains(pat.as_str()) && !heading_match && !sub_match {
                continue;
            }
        }

        let rel_path = file_path.strip_prefix(dir).unwrap_or(file_path).to_owned();
        dir_entries.push(TocDirEntry {
            rel_path,
            total_lines: md.total_lines,
            byte_size: md.source.len(),
            first_heading,
            sub_headings,
            min_level,
        });
    }

    let total_files = dir_entries.len();
    if total_files == 0
        && let Some(pat) = pattern
    {
        return Ok(no_matching_sections(pat));
    }

    let nothing_found = scan.walked == 0;
    output::emit_report(
        format,
        &TocDirOutput {
            root: dir,
            entries: dir_entries,
            total_files,
        },
        streams,
        nothing_found,
    )?;

    if nothing_found {
        return Ok(Outcome::NothingFound(format!(
            "no Markdown files in {}",
            dir.display()
        )));
    }
    Ok(Outcome::Found)
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;
    use crate::error::MdnavError;

    struct FailingWriter;

    impl Write for FailingWriter {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("sink closed"))
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_failed_write_is_an_output_error() {
        let args = TocArgs {
            path: "tests/fixtures/simple.md".into(),
            pattern: None,
        };
        let opts = Options {
            strict: false,
            all_files: false,
        };
        let mut streams = Streams {
            out: &mut FailingWriter,
            err: &mut Vec::new(),
        };
        let err = run(&args, OutputFormat::Agent, opts, &mut streams).unwrap_err();
        assert!(matches!(err, MdnavError::Output(_)), "{err:?}");
    }
}
