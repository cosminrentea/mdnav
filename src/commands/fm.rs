use std::collections::BTreeSet;

use super::Outcome;
use crate::cli::{FmArgs, OutputFormat};
use crate::error::{MdnavError, Result};
use crate::output::{self, FmOutput, Streams};
use crate::parse::MdFile;
use crate::parse::frontmatter::field_as_string;
use crate::query::{self, Options};

pub fn run(
    args: &FmArgs,
    format: OutputFormat,
    opts: Options,
    streams: &mut Streams<'_>,
) -> Result<Outcome> {
    let FmArgs { path, list_values } = args;
    if !path.exists() {
        return Err(MdnavError::FileNotFound { path: path.clone() });
    }

    if let Some(field) = list_values {
        return list_field_values(path, field, format, opts, streams);
    }

    show_frontmatter(path, format, opts, streams)
}

fn list_field_values(
    path: &std::path::Path,
    field: &str,
    format: OutputFormat,
    opts: Options,
    streams: &mut Streams<'_>,
) -> Result<Outcome> {
    let mut values = BTreeSet::new();

    if path.is_file() {
        collect_field_values(&query::parse_checked(path, opts)?, field, &mut values);
    } else {
        for (_, md) in &query::scan(path, opts)?.parsed {
            collect_field_values(md, field, &mut values);
        }
    }

    if values.is_empty() {
        return Ok(Outcome::NothingFound(format!(
            "no values found for field '{field}'"
        )));
    }
    let view = FmOutput::Values {
        field,
        values: &values,
    };
    output::emit(format, &view, streams)?;
    writeln!(streams.err, "\n{} unique values", values.len()).map_err(MdnavError::Output)?;

    Ok(Outcome::Found)
}

fn collect_field_values(md: &MdFile, field: &str, values: &mut BTreeSet<String>) {
    for entry in &md.entries {
        if let Some(ref fm) = entry.frontmatter
            && let Some(val) = field_as_string(fm, field)
        {
            values.insert(val);
        }
    }
}

fn show_frontmatter(
    path: &std::path::Path,
    format: OutputFormat,
    opts: Options,
    streams: &mut Streams<'_>,
) -> Result<Outcome> {
    if path.is_file() {
        let md = query::parse_checked(path, opts)?;
        let fields: Vec<(&str, &serde_norway::Value)> = md
            .entries
            .iter()
            .filter_map(|entry| entry.frontmatter.as_ref())
            .flat_map(|fm| fm.fields.iter().map(|(key, val)| (key.as_str(), val)))
            .collect();
        if fields.is_empty() {
            return Ok(Outcome::NothingFound(format!(
                "no frontmatter in {}",
                path.display()
            )));
        }
        output::emit(format, &FmOutput::Fields { path, fields }, streams)?;
    } else {
        let scan = query::scan(path, opts)?;

        let count = u32::try_from(scan.walked).unwrap_or(u32::MAX);
        let mut with_fm = 0;
        for (_, md) in &scan.parsed {
            let has_fm = md.entries.iter().any(|e| e.frontmatter.is_some());
            if has_fm {
                with_fm += 1;
            }
        }
        let nothing_found = scan.walked == 0;
        output::emit_report(
            format,
            &FmOutput::Coverage {
                path,
                with_frontmatter: with_fm,
                files: count,
            },
            streams,
            nothing_found,
        )?;
        if nothing_found {
            return Ok(Outcome::NothingFound(format!(
                "no Markdown files in {}",
                path.display()
            )));
        }
    }
    Ok(Outcome::Found)
}
