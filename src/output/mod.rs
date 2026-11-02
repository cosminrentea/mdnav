pub mod agent;
pub mod human;
pub mod json;
mod view;

use crate::cli::OutputFormat;
use crate::error::Result;
use crate::parse::ContentFeatures;
use std::io::{self, IsTerminal, Write};

pub use view::{AtOutput, SecMatch, SecOutput, TocDirEntry, TocDirOutput, TocFileOutput};

/// A command's output as typed data. Each output format renders it to the writer.
pub trait Render {
    fn human(&self, w: &mut dyn Write) -> io::Result<()>;
    fn agent(&self, w: &mut dyn Write) -> io::Result<()>;
    fn json(&self, w: &mut dyn Write) -> io::Result<()>;
}

/// Renders `view` in `format` to `out`. A failed write is [`MddError::Output`](crate::error::MddError::Output).
pub fn emit(format: OutputFormat, view: &dyn Render, out: &mut dyn Write) -> Result<()> {
    match format {
        OutputFormat::Human => view.human(out),
        OutputFormat::Agent => view.agent(out),
        OutputFormat::Json => view.json(out),
    }?;
    Ok(())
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

// -- Rendering dispatch (commands not yet on `Render`) --

pub fn render_sec(
    format: OutputFormat,
    output: &SecOutput<'_>,
    w: &mut dyn Write,
) -> io::Result<()> {
    match format {
        OutputFormat::Human => human::render_sec(output, w),
        OutputFormat::Agent => agent::render_sec(output, w),
        OutputFormat::Json => json::render_sec(output, w),
    }
}

pub fn render_at(format: OutputFormat, output: &AtOutput<'_>, w: &mut dyn Write) -> io::Result<()> {
    match format {
        OutputFormat::Human => human::render_at(output, w),
        OutputFormat::Agent => agent::render_at(output, w),
        OutputFormat::Json => json::render_at(output, w),
    }
}

// -- Shared helpers --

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
        let mut buf = Vec::new();
        emit(OutputFormat::Agent, &view, &mut buf).unwrap();
        assert_eq!(
            String::from_utf8(buf).unwrap(),
            "[d/a.md:3,5] # Top {words:7}\n  [d/a.md:3,5] ## Sub {words:7}\n"
        );
    }
}
