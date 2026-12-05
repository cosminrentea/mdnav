use super::Outcome;
use crate::cli::{OutputFormat, PartsArgs};
use crate::error::{MdnavError, Result};
use crate::output::{self, PartsEntry, PartsOutput, Streams};
use crate::parse::frontmatter::field_as_string;
use crate::query::{self, Options};

pub fn run(
    args: &PartsArgs,
    format: OutputFormat,
    opts: Options,
    streams: &mut Streams<'_>,
) -> Result<Outcome> {
    let PartsArgs { path, filter } = args;
    if !path.exists() {
        return Err(MdnavError::FileNotFound { path: path.clone() });
    }

    let md = query::parse_checked(path, opts)?;

    if md.entries.is_empty() {
        return Ok(Outcome::NothingFound(format!(
            "no entries found in {}",
            path.display()
        )));
    }

    // Parse filter: "key=value"
    let filter_kv: Option<(&str, &str)> = filter.as_deref().and_then(|f| f.split_once('='));

    let rel_path = path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().to_string(),
    );

    let mut entries: Vec<PartsEntry> = Vec::new();

    for (i, entry) in md.entries.iter().enumerate() {
        // Apply filter if specified
        if let Some((key, value)) = filter_kv {
            match &entry.frontmatter {
                Some(fm) => {
                    let field_val = field_as_string(fm, key).unwrap_or_default();
                    if !field_val.eq_ignore_ascii_case(value) {
                        continue;
                    }
                }
                None => continue,
            }
        }

        // Collect frontmatter summary
        let fields: Vec<(&str, &serde_norway::Value)> = entry
            .frontmatter
            .as_ref()
            .map(|fm| {
                fm.fields
                    .iter()
                    .filter(|(k, _)| !matches!(k.as_str(), "weight" | "weight-reason" | "agent"))
                    .map(|(k, v)| (k.as_str(), v))
                    .collect()
            })
            .unwrap_or_default();
        let frontmatter = fields
            .iter()
            .map(|(k, v)| {
                let val = match v {
                    serde_norway::Value::String(s) => s.clone(),
                    other => format!("{other:?}"),
                };
                format!("{k}={val}")
            })
            .collect::<Vec<_>>()
            .join(", ");

        entries.push(PartsEntry {
            index: i + 1,
            offset: entry.offset,
            limit: entry.end_offset.saturating_sub(entry.offset) + 1,
            frontmatter,
            fields,
            // The first three headings of this entry
            headings: entry.sections.iter().take(3).collect(),
        });
    }

    let shown = entries.len();
    output::emit_report(
        format,
        &PartsOutput {
            file: rel_path,
            path,
            entries,
            total: md.entries.len(),
        },
        streams,
        shown == 0,
    )?;

    if shown == 0 {
        return Ok(Outcome::NothingFound(format!(
            "0 entries shown (of {} total)",
            md.entries.len()
        )));
    }
    writeln!(
        streams.err,
        "{} entries shown (of {} total)",
        shown,
        md.entries.len()
    )
    .map_err(MdnavError::Output)?;
    Ok(Outcome::Found)
}
