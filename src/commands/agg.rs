use std::time::SystemTime;

use super::Outcome;
use crate::cli::{AggArgs, OutputFormat};
use crate::error::{MdnavError, Result};
use crate::output::{self, AggOutput, AggSection, Streams};
use crate::query::{self, Options};

pub fn run(
    args: &AggArgs,
    format: OutputFormat,
    opts: Options,
    streams: &mut Streams<'_>,
) -> Result<Outcome> {
    let dir = &args.dir;
    let budget = args.budget;
    if !dir.exists() {
        return Err(MdnavError::FileNotFound { path: dir.clone() });
    }

    let filter = args.filter();
    let parsed = query::scan(dir, opts)?.parsed;

    // Collect all matching sections with their content
    let mut matches: Vec<(SystemTime, AggSection)> = Vec::new();

    for (file_path, md) in &parsed {
        let lines: Vec<&str> = md.source.lines().collect();
        let rel_path = file_path.strip_prefix(dir).unwrap_or(file_path);

        for entry in &md.entries {
            if !filter.matches_entry(entry) {
                continue;
            }

            for section in &entry.sections {
                if !filter.matches_section(section) {
                    continue;
                }

                matches.push((
                    md.mtime,
                    AggSection {
                        rel_path,
                        section,
                        content: section.slice(&lines),
                    },
                ));
            }
        }
    }

    if matches.is_empty() {
        return Ok(Outcome::NothingFound(
            "no sections matched the given filters".to_owned(),
        ));
    }

    // Sort: freshest files first, then shorter sections first (more focused)
    matches.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.section.limit.cmp(&b.1.section.limit))
    });

    // Keep sections until budget exhausted
    let mut lines_used = 0usize;
    let mut sections: Vec<AggSection> = Vec::new();
    let mut rest = matches.into_iter().map(|(_, m)| m).peekable();
    while let Some(m) = rest.peek() {
        if lines_used + m.section.limit > budget && !sections.is_empty() {
            break;
        }
        lines_used += m.section.limit;
        sections.extend(rest.next());
    }
    let emitted = sections.len();

    let (remaining, remaining_lines) = rest.fold((0usize, 0usize), |(n, lines), m| {
        (n + 1, lines + m.section.limit)
    });
    let view = AggOutput {
        root: dir,
        sections,
        lines: lines_used,
        truncated_sections: remaining,
        truncated_lines: remaining_lines,
    };
    output::emit(format, &view, streams)?;

    // Truncation notice
    if remaining > 0 {
        writeln!(
            streams.err,
            "--- ({remaining} more sections, {remaining_lines} lines truncated) ---"
        )
        .map_err(MdnavError::Output)?;
    }

    writeln!(
        streams.err,
        "{emitted} sections emitted ({lines_used} lines)"
    )
    .map_err(MdnavError::Output)?;

    Ok(Outcome::Found)
}
