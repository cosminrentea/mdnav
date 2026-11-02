use std::io::{self, Write};

use super::view::LINK_KIND;
use super::{
    AggOutput, AtOutput, FindOutput, LinksOutput, PartsOutput, SecOutput, TocDirOutput,
    TocFileOutput, fmt_size, format_signature, headings_suffix,
};

pub fn render_toc_file(output: &TocFileOutput, w: &mut dyn Write) -> io::Result<()> {
    let path_str = output.path.display();
    for section in &output.sections {
        let indent = "  ".repeat((section.level - output.min_level) as usize);
        let sig = format_signature(&section.features);
        let sig_suffix = if sig.is_empty() {
            String::new()
        } else {
            format!(" {sig}")
        };
        writeln!(
            w,
            "{}[{}:{},{}] {} {}{}",
            indent,
            path_str,
            section.offset,
            section.limit,
            "#".repeat(section.level as usize),
            section.title,
            sig_suffix,
        )?;
    }
    Ok(())
}

pub fn render_toc_dir(output: &TocDirOutput, w: &mut dyn Write) -> io::Result<()> {
    for entry in &output.entries {
        writeln!(
            w,
            "[{}] ({} lines, {}) {}",
            entry.rel_path.display(),
            entry.total_lines,
            fmt_size(entry.byte_size),
            entry.first_heading,
        )?;

        for s in &entry.sub_headings {
            let indent = "  ".repeat((s.level - entry.min_level) as usize);
            writeln!(w, "  {}{}", indent, s.title)?;
        }
    }

    eprintln!("\n{} files", output.total_files);
    Ok(())
}

pub fn render_sec(output: &SecOutput, w: &mut dyn Write) -> io::Result<()> {
    let mut first = true;
    for m in &output.matches {
        if !first {
            writeln!(w, "\n---\n")?;
        }
        first = false;
        writeln!(w, "[{}:{},{}]", output.path.display(), m.offset, m.limit)?;
        write!(w, "{}", m.content)?;
    }
    Ok(())
}

pub fn render_at(output: &AtOutput, w: &mut dyn Write) -> io::Result<()> {
    writeln!(
        w,
        "[{}:{},{}] {} {}",
        output.path.display(),
        output.section.offset,
        output.section.limit,
        "#".repeat(output.section.level as usize),
        output.breadcrumb.last().unwrap_or(&String::new()),
    )?;
    write!(w, "{}", output.content)?;
    Ok(())
}

pub fn render_find(output: &FindOutput, w: &mut dyn Write) -> io::Result<()> {
    for file in &output.files {
        for s in &file.sections {
            let sig = format_signature(&s.features);
            let sig_suffix = if sig.is_empty() {
                String::new()
            } else {
                format!(" {sig}")
            };
            writeln!(
                w,
                "[{}:{},{}] {} {}{}",
                file.rel_path.display(),
                s.offset,
                s.limit,
                "#".repeat(s.level as usize),
                s.title,
                sig_suffix,
            )?;
        }
    }
    Ok(())
}

/// Also the human format: `links` prints the same text for both.
pub fn render_links(output: &LinksOutput, w: &mut dyn Write) -> io::Result<()> {
    for row in &output.rows {
        let status = row.status.as_str();
        let status_suffix = if status.is_empty() {
            String::new()
        } else {
            format!(", {status}")
        };
        writeln!(
            w,
            "[{}:{}] -> {} ({}{})",
            row.file.display(),
            row.line,
            row.target,
            LINK_KIND,
            status_suffix,
        )?;
    }
    Ok(())
}

pub fn render_parts(output: &PartsOutput, w: &mut dyn Write) -> io::Result<()> {
    for e in &output.entries {
        writeln!(
            w,
            "[{}:{},{}] Entry {}: {}{}",
            output.file,
            e.offset,
            e.limit,
            e.index,
            e.frontmatter,
            headings_suffix(&e.headings),
        )?;
    }
    Ok(())
}

pub fn render_agg(output: &AggOutput, w: &mut dyn Write) -> io::Result<()> {
    for m in &output.sections {
        let sig = format_signature(&m.section.features);
        let sig_suffix = if sig.is_empty() {
            String::new()
        } else {
            format!(" {sig}")
        };
        writeln!(
            w,
            "[{}:{},{}] {} {}{}",
            m.rel_path.display(),
            m.section.offset,
            m.section.limit,
            "#".repeat(m.section.level as usize),
            m.section.title,
            sig_suffix,
        )?;
        writeln!(w, "{}\n", m.content)?;
    }
    Ok(())
}
