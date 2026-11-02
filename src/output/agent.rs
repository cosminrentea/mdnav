use std::io::{self, Write};
use std::path::Path;

use super::view::LINK_KIND;
use super::{
    AggOutput, AtOutput, FindOutput, LinksOutput, PartsOutput, SecOutput, Streams, TocDirOutput,
    TocFileOutput, fmt_size, headings_suffix, signature_suffix,
};
use crate::parse::Section;

pub fn render_toc_file(output: &TocFileOutput, w: &mut dyn Write) -> io::Result<()> {
    for section in &output.sections {
        let indent = "  ".repeat((section.level - output.min_level) as usize);
        heading_line(w, &indent, output.path, section)?;
    }
    Ok(())
}

/// `[path:offset,limit] ### Title {signature}`, indented.
fn heading_line(w: &mut dyn Write, indent: &str, path: &Path, s: &Section) -> io::Result<()> {
    writeln!(
        w,
        "{}[{}:{},{}] {} {}{}",
        indent,
        path.display(),
        s.offset,
        s.limit,
        "#".repeat(s.level as usize),
        s.title,
        signature_suffix(&s.features),
    )
}

pub fn render_toc_dir(output: &TocDirOutput, s: &mut Streams<'_>) -> io::Result<()> {
    for entry in &output.entries {
        writeln!(
            s.out,
            "[{}] ({} lines, {}) {}",
            entry.rel_path.display(),
            entry.total_lines,
            fmt_size(entry.byte_size),
            entry.first_heading,
        )?;

        for sub in &entry.sub_headings {
            let indent = "  ".repeat((sub.level - entry.min_level) as usize);
            writeln!(s.out, "  {}{}", indent, sub.title)?;
        }
    }

    writeln!(s.err, "\n{} files", output.total_files)?;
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
            heading_line(w, "", file.rel_path, s)?;
        }
    }
    Ok(())
}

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
        heading_line(w, "", m.rel_path, m.section)?;
        writeln!(w, "{}\n", m.content)?;
    }
    Ok(())
}
