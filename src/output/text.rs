//! Plain text reports. Their commands ignore `-f`, so every format prints this.

use std::io::{self, Write};

use super::MapOutput;

pub fn render_map(output: &MapOutput, w: &mut dyn Write) -> io::Result<()> {
    writeln!(
        w,
        "=== {}/ ({} files, {}K lines) ===",
        output.dir_display,
        output.file_count,
        output.total_lines / 1000,
    )?;

    if !output.hot.is_empty() {
        writeln!(w, "\nHOT (modified last 3 days):")?;
        for hot in &output.hot {
            write!(w, "  {} [{}L]", hot.rel_path.display(), hot.total_lines)?;
            if let Some(topic) = &hot.topic {
                write!(w, " topic={topic}")?;
            }
            if !hot.headings.is_empty() {
                let headings: Vec<String> =
                    hot.headings.iter().map(|h| format!("## {h}")).collect();
                write!(w, " {}", headings.join(", "))?;
            }
            writeln!(w)?;
        }
    }

    if !output.structure.is_empty() {
        writeln!(w, "\nSTRUCTURE:")?;
        for row in &output.structure {
            let coverage = if row.file_count > 0 {
                row.with_frontmatter as f64 / row.file_count as f64 * 100.0
            } else {
                0.0
            };
            let fields_str = if row.fm_fields.is_empty() {
                String::new()
            } else {
                format!(", fields: {}", row.fm_fields.join(", "))
            };
            writeln!(
                w,
                "  {}/ ({} files) -- frontmatter: {:.0}%{}",
                row.dir, row.file_count, coverage, fields_str
            )?;
        }
    }

    if !output.top_topics.is_empty() {
        let top: Vec<String> = output
            .top_topics
            .iter()
            .map(|(k, v)| format!("{k}({v})"))
            .collect();
        writeln!(w, "\nTOP TOPICS: {}", top.join(", "))?;
    }

    writeln!(
        w,
        "TOTAL: {} files, {} with tables, {} with code blocks",
        output.file_count, output.with_tables, output.with_code
    )?;
    Ok(())
}
