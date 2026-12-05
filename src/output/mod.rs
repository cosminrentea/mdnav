pub mod agent;
pub mod human;
pub mod json;
mod text;
mod view;

use crate::cli::OutputFormat;
use crate::error::{MdnavError, Result};
use crate::parse::{ContentFeatures, Section};
use std::io::{self, IsTerminal, Write};

pub use view::{
    AggOutput, AggSection, AtOutput, FindFile, FindOutput, FmOutput, HotFile, LinkRow, LinkStatus,
    LinksOutput, MapOutput, PartsEntry, PartsOutput, SecMatch, SecOutput, StatsOutput,
    StructureRow, TocDirEntry, TocDirOutput, TocFileOutput,
};

/// The two output streams of a command: results on `out`, notices on `err`.
///
/// `main` passes the unbuffered process stderr so that its lines keep their order relative to stdout.
pub struct Streams<'a> {
    pub out: &'a mut dyn Write,
    pub err: &'a mut dyn Write,
}

/// A command's output as typed data. Each output format renders it to the streams.
pub trait Render {
    fn human(&self, s: &mut Streams<'_>) -> io::Result<()>;
    fn agent(&self, s: &mut Streams<'_>) -> io::Result<()>;
    fn json(&self, s: &mut Streams<'_>) -> io::Result<()>;
}

/// Renders `view` in `format` to `s`. A failed write is [`MdnavError::Output`].
pub fn emit(format: OutputFormat, view: &dyn Render, s: &mut Streams<'_>) -> Result<()> {
    match format {
        OutputFormat::Human => view.human(s),
        OutputFormat::Agent => view.agent(s),
        OutputFormat::Json => view.json(s),
    }
    .map_err(MdnavError::Output)?;
    Ok(())
}

/// [`emit`] for a report that human and agent print even when the command found nothing.
/// JSON prints nothing then: the command's exit code and stderr line say so.
pub fn emit_report(
    format: OutputFormat,
    view: &dyn Render,
    s: &mut Streams<'_>,
    nothing_found: bool,
) -> Result<()> {
    if nothing_found && matches!(format, OutputFormat::Json) {
        return Ok(());
    }
    emit(format, view, s)
}

pub fn resolve_format(explicit: Option<OutputFormat>) -> OutputFormat {
    match explicit {
        Some(f) => f,
        None => {
            if io::stdout().is_terminal() {
                OutputFormat::Human
            } else {
                OutputFormat::Agent
            }
        }
    }
}

// -- Shared helpers --

/// ` {# First, ## Second}` after an entry, or nothing when it has no headings.
fn headings_suffix(headings: &[&Section]) -> String {
    if headings.is_empty() {
        return String::new();
    }
    let list: Vec<String> = headings
        .iter()
        .map(|s| format!("{} {}", "#".repeat(s.level as usize), s.title))
        .collect();
    format!(" {{{}}}", list.join(", "))
}

pub fn format_signature(features: &ContentFeatures) -> String {
    let mut parts = Vec::new();
    if features.has_table {
        parts.push("tables:1".to_owned());
    }
    if features.has_code_block {
        let langs = if features.code_languages.is_empty() {
            "1".to_owned()
        } else {
            features.code_languages.join(",")
        };
        parts.push(format!("code:{langs}"));
    }
    if features.has_list {
        parts.push(format!("lists:{}", features.list_item_count));
    }
    if features.word_count > 0 {
        parts.push(format!("words:{}", features.word_count));
    }
    if features.link_count > 0 {
        parts.push(format!("links:{}", features.link_count));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!("{{{}}}", parts.join(", "))
    }
}

/// ` {signature}` after a heading line, or nothing when the section has no features.
pub fn signature_suffix(features: &ContentFeatures) -> String {
    let sig = format_signature(features);
    if sig.is_empty() {
        sig
    } else {
        format!(" {sig}")
    }
}

/// `(offset=N, limit=M)`, the human format's pointer into the file.
fn range_label(offset: usize, limit: usize) -> String {
    format!("(offset={offset}, limit={limit})")
}

pub fn fmt_size(nbytes: usize) -> String {
    if nbytes >= 1024 * 1024 {
        format!("{:.1}M", nbytes as f64 / (1024.0 * 1024.0))
    } else if nbytes >= 1024 {
        format!("{}K", nbytes / 1024)
    } else {
        format!("{nbytes}B")
    }
}

#[cfg(test)]
mod render_tests;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::parse::Section;

    fn section(level: u8, title: &str) -> Section {
        Section {
            level,
            title: title.to_owned(),
            offset: 3,
            limit: 5,
            features: ContentFeatures {
                word_count: 7,
                ..ContentFeatures::default()
            },
        }
    }

    #[test]
    fn emit_renders_a_view_model_into_a_byte_buffer() {
        let sections = [section(1, "Top"), section(2, "Sub")];
        let view = TocFileOutput {
            path: Path::new("d/a.md"),
            sections: sections.iter().collect(),
            min_level: 1,
        };
        let (mut buf, mut err) = (Vec::new(), Vec::new());
        let mut streams = Streams {
            out: &mut buf,
            err: &mut err,
        };
        emit(OutputFormat::Agent, &view, &mut streams).unwrap();
        assert_eq!(
            String::from_utf8(buf).unwrap(),
            "[d/a.md:3,5] # Top {words:7}\n  [d/a.md:3,5] ## Sub {words:7}\n"
        );
    }
}
